use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, RwLock};
use url::Url;

/// Fast, zero-bloat native Rust EasyList / ABP-compatible network ad & tracker engine.
/// Supports:
/// - Domain anchors (`||example.com^`) with O(1) suffix HashSet lookup
/// - Exception / allow rules (`@@||example.com^`)
/// - `$third-party` modifier (compares request base domain against page origin)
/// - Path / URL substring patterns (`/pagead/`, `/fbevents.js`, etc.)
/// - Live user custom rules (add/edit without restarting)
///
/// Runs directly in WebView2's `WebResourceRequested` hook with zero browser extension RAM.
#[derive(Clone)]
pub struct AdBlocker {
    enabled: Arc<AtomicBool>,
    blocked_count: Arc<AtomicU64>,
    engine: Arc<RwLock<CompiledRules>>,
}

#[derive(Default)]
struct CompiledRules {
    block_domains: HashSet<String>,
    block_third_party_domains: HashSet<String>,
    allow_domains: HashSet<String>,
    block_patterns: Vec<(String, bool)>, // (pattern, third_party_only)
    allow_patterns: Vec<String>,
    total_rules: usize,
}

impl CompiledRules {
    fn from_rules(builtin: &[&str], custom: &[String]) -> Self {
        let mut out = Self::default();
        for r in builtin {
            out.add_rule(r);
        }
        for r in custom {
            out.add_rule(r);
        }
        out
    }

    fn add_rule(&mut self, raw: &str) {
        let line = raw.trim();
        if line.is_empty()
            || line.starts_with('!')
            || line.starts_with('#')
            || line.starts_with('[')
        {
            return;
        }
        // Cosmetic element-hiding filters (`##`, `#@#`) are ignored at the network layer.
        if line.contains("##") || line.contains("#@#") {
            return;
        }

        let (is_allow, rest) = if let Some(stripped) = line.strip_prefix("@@") {
            (true, stripped)
        } else {
            (false, line)
        };

        let (pattern_part, opts_part) = match rest.split_once('$') {
            Some((p, o)) => (p, Some(o)),
            None => (rest, None),
        };

        let third_party_only = opts_part
            .map(|o| {
                o.split(',').any(|flag| {
                    flag.trim().eq_ignore_ascii_case("third-party") || flag.trim() == "3p"
                })
            })
            .unwrap_or(false);

        if let Some(after_anchor) = pattern_part.strip_prefix("||") {
            let domain = after_anchor
                .trim_end_matches('^')
                .trim_end_matches('/')
                .to_ascii_lowercase();
            if !domain.is_empty() && !domain.contains('/') && !domain.contains('*') {
                if is_allow {
                    self.allow_domains.insert(domain);
                } else if third_party_only {
                    self.block_third_party_domains.insert(domain);
                } else {
                    self.block_domains.insert(domain);
                }
                self.total_rules += 1;
                return;
            }
        }

        let cleaned = pattern_part
            .trim_start_matches("||")
            .trim_end_matches('^')
            .to_ascii_lowercase();
        if cleaned.len() >= 4 {
            if is_allow {
                self.allow_patterns.push(cleaned);
            } else {
                self.block_patterns.push((cleaned, third_party_only));
            }
            self.total_rules += 1;
        }
    }

    fn host_in_set(host: &str, set: &HashSet<String>) -> bool {
        if set.contains(host) {
            return true;
        }
        let mut rest = host;
        while let Some(idx) = rest.find('.') {
            rest = &rest[idx + 1..];
            if set.contains(rest) {
                return true;
            }
        }
        false
    }

    fn matches(&self, parsed: &Url, source_host: Option<&str>) -> bool {
        let Some(host) = parsed.host_str() else {
            return false;
        };
        let lower_host = host.to_ascii_lowercase();
        let lower_url = parsed.as_str().to_ascii_lowercase();

        // 1. Exception / allow rules always win
        if Self::host_in_set(&lower_host, &self.allow_domains) {
            return false;
        }
        if self.allow_patterns.iter().any(|p| lower_url.contains(p)) {
            return false;
        }

        // 2. Unconditional domain block (O(1) per DNS label)
        if Self::host_in_set(&lower_host, &self.block_domains) {
            return true;
        }

        let is_third_party = match source_host {
            Some(src) => !same_base_domain(&lower_host, &src.to_ascii_lowercase()),
            None => true,
        };

        // 3. Third-party-only domain block
        if is_third_party && Self::host_in_set(&lower_host, &self.block_third_party_domains) {
            return true;
        }

        // 4. URL path / substring patterns
        for (pat, tp_only) in &self.block_patterns {
            if *tp_only && !is_third_party {
                continue;
            }
            if lower_url.contains(pat) {
                return true;
            }
        }

        false
    }
}

fn same_base_domain(a: &str, b: &str) -> bool {
    let base = |h: &str| -> String {
        let parts: Vec<&str> = h.split('.').collect();
        if parts.len() >= 2 {
            format!("{}.{}", parts[parts.len() - 2], parts[parts.len() - 1])
        } else {
            h.to_string()
        }
    };
    let ba = base(a);
    let bb = base(b);
    if ba == bb {
        return true;
    }
    // Treat Meta CDN siblings (facebook.net <-> facebook.com / messenger.com / instagram.com)
    // as first-party so $third-party rules never interfere with Messenger/Instagram embeds.
    let is_meta = |d: &str| {
        matches!(
            d,
            "facebook.com" | "facebook.net" | "fbcdn.net" | "messenger.com" | "instagram.com"
        )
    };
    is_meta(&ba) && is_meta(&bb)
}

impl AdBlocker {
    pub fn new(enabled: bool) -> Self {
        Self {
            enabled: Arc::new(AtomicBool::new(enabled)),
            blocked_count: Arc::new(AtomicU64::new(0)),
            engine: Arc::new(RwLock::new(CompiledRules::from_rules(
                BUILTIN_EASYLIST_RULES,
                &[],
            ))),
        }
    }

    pub fn set_custom_rules(&self, custom_rules: &[String]) {
        let compiled = CompiledRules::from_rules(BUILTIN_EASYLIST_RULES, custom_rules);
        if let Ok(mut guard) = self.engine.write() {
            *guard = compiled;
        }
    }

    pub fn rule_count(&self) -> usize {
        self.engine.read().map(|g| g.total_rules).unwrap_or(0)
    }

    pub fn set_enabled(&self, enabled: bool) {
        self.enabled.store(enabled, Ordering::Relaxed);
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled.load(Ordering::Relaxed)
    }

    pub fn blocked_count(&self) -> u64 {
        self.blocked_count.load(Ordering::Relaxed)
    }

    pub fn record_block(&self) {
        self.blocked_count.fetch_add(1, Ordering::Relaxed);
    }

    #[cfg(test)]
    pub fn should_block(&self, raw_url: &str) -> bool {
        self.should_block_request(raw_url, None)
    }

    pub fn should_block_request(&self, raw_url: &str, source_origin: Option<&str>) -> bool {
        if !self.is_enabled() {
            return false;
        }
        let Ok(parsed) = Url::parse(raw_url) else {
            return false;
        };
        if !matches!(parsed.scheme(), "http" | "https") {
            return false;
        }
        let src_host = source_origin
            .and_then(|o| Url::parse(o).ok())
            .and_then(|u| u.host_str().map(|s| s.to_string()));
        self.engine
            .read()
            .map(|g| g.matches(&parsed, src_host.as_deref()))
            .unwrap_or(false)
    }
}

/// Curated EasyList + EasyPrivacy + Peter Lowe's network rules in ABP syntax.
/// Vetted to preserve WhatsApp, Messenger, Google Messages, Gmail, Outlook, Teams,
/// Instagram, Slack, Discord, Proton, and OAuth/Passkey sign-in flows.
const BUILTIN_EASYLIST_RULES: &[&str] = &[
    // Google Ads & Analytics
    "||doubleclick.net^",
    "||googlesyndication.com^",
    "||googleadservices.com^",
    "||google-analytics.com^",
    "||googletagmanager.com^",
    "||googletagservices.com^",
    "||adservice.google.com^",
    "||pagead2.googlesyndication.com^",
    "||tpc.googlesyndication.com^",
    "||fundingchoicesmessages.google.com^",
    // Microsoft / Bing / Yahoo / Amazon Ads
    "||bat.bing.com^",
    "||ads.microsoft.com^",
    "||clarity.ms^",
    "||amazon-adsystem.com^",
    "||aax.amazon-adsystem.com^",
    "||advertising.com^",
    "||ads.yahoo.com^",
    "||analytics.yahoo.com^",
    "||gemini.yahoo.com^",
    // Social / Cross-site Ad Networks & Tracking Pixels
    "||ads-twitter.com^",
    "||analytics.twitter.com^",
    "||ads-api.twitter.com^",
    "||ads.linkedin.com^",
    "||px.ads.linkedin.com^",
    "||snap.licdn.com^$third-party",
    "||analytics.tiktok.com^",
    "||ads.tiktok.com^",
    "||business-api.tiktok.com^$third-party",
    "||pixel.facebook.com^",
    "||an.facebook.com^",
    "||connect.facebook.net^$third-party",
    "||ads.reddit.com^",
    "||events.redditmedia.com^",
    "||ads.pinterest.com^",
    "||ct.pinterest.com^",
    "||tr.snapchat.com^",
    "||sc-static.net^$third-party",
    // Programmatic Ad Exchanges & SSPs
    "||adnxs.com^",
    "||adroll.com^",
    "||adsrvr.org^",
    "||criteo.com^",
    "||criteo.net^",
    "||outbrain.com^",
    "||taboola.com^",
    "||pubmatic.com^",
    "||rubiconproject.com^",
    "||openx.net^",
    "||casalemedia.com^",
    "||indexww.com^",
    "||moatads.com^",
    "||teads.tv^",
    "||yieldmo.com^",
    "||sharethrough.com^",
    "||triplelift.com^",
    "||33across.com^",
    "||bidswitch.net^",
    "||lijit.com^",
    "||media.net^",
    "||revcontent.com^",
    "||mgid.com^",
    "||propellerads.com^",
    "||popads.net^",
    "||popcash.net^",
    "||zedo.com^",
    "||smartadserver.com^",
    "||adform.net^",
    "||flashtalking.com^",
    "||sizmek.com^",
    "||serving-sys.com^",
    "||contextweb.com^",
    "||gumgum.com^",
    "||kargo.com^",
    "||sovrn.com^",
    "||spotxchange.com^",
    "||springserve.com^",
    "||stickyadstv.com^",
    "||turn.com^",
    "||zemanta.com^",
    "||mediavine.com^",
    "||adthrive.com^",
    "||ezoic.net^",
    "||buysellads.com^",
    "||carbonads.net^",
    // Session Replay, Telemetry & Attribution Trackers (EasyPrivacy)
    "||scorecardresearch.com^",
    "||quantserve.com^",
    "||hotjar.com^",
    "||hotjar.io^",
    "||fullstory.com^",
    "||mixpanel.com^",
    "||segment.io^",
    "||segment.com^$third-party",
    "||amplitude.com^$third-party",
    "||branch.io^$third-party",
    "||appsflyer.com^",
    "||adjust.com^",
    "||newrelic.com^$third-party",
    "||nr-data.net^",
    "||bugsnag.com^$third-party",
    "||optimizely.com^$third-party",
    "||crazyegg.com^",
    "||mouseflow.com^",
    "||luckyorange.com^",
    "||inspectlet.com^",
    "||logrocket.io^",
    "||smartlook.com^",
    "||heap.io^",
    "||heapanalytics.com^",
    "||kissmetrics.com^",
    "||chartbeat.com^",
    "||chartbeat.net^",
    "||parsely.com^",
    "||comscore.com^",
    "||demdex.net^",
    "||omtrdc.net^",
    "||krxd.net^",
    "||bluekai.com^",
    "||exelator.com^",
    "||rlcdn.com^",
    "||tapad.com^",
    "||crwdcntrl.net^",
    "||agkn.com^",
    "||mathtag.com^",
    "||rfihub.com^",
    "||simpli.fi^",
    "||pippio.com^",
    "||liadm.com^",
    "||id5-sync.com^",
    "||liveramp.com^",
    "||adcolony.com^",
    "||applovin.com^",
    "||unityads.unity3d.com^",
    "||vungle.com^",
    "||inmobi.com^",
    "||chartboost.com^",
    "||flurry.com^",
    "||braze.com^$third-party",
    "||onesignal.com^$third-party",
    "||clevertap.com^$third-party",
    "||datadoghq-browser-agent.com^",
    "||browser-intake-datadoghq.com^",
    // High-confidence EasyList / EasyPrivacy URL path patterns (third-party)
    "/pagead/js/adsbygoogle.js",
    "/gtag/js?id=$third-party",
    "/fbevents.js$third-party",
    "/tr/?id=$third-party",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_known_ad_and_tracker_domains() {
        let blocker = AdBlocker::new(true);
        assert!(
            blocker.should_block("https://pagead2.googlesyndication.com/pagead/js/adsbygoogle.js")
        );
        assert!(blocker.should_block("https://www.google-analytics.com/g/collect?v=2"));
        assert!(blocker.should_block("https://securepubads.g.doubleclick.net/tag/js/gpt.js"));
        assert!(blocker.should_block("https://cdn.taboola.com/libtrc/impl.js"));
        assert!(blocker.should_block("https://static.hotjar.com/c/hotjar-123.js"));
        assert!(blocker.rule_count() > 100);
    }

    #[test]
    fn never_blocks_core_messenger_or_auth_domains() {
        let blocker = AdBlocker::new(true);
        assert!(!blocker.should_block("https://web.whatsapp.com/"));
        assert!(!blocker.should_block("https://www.messenger.com/t/123"));
        assert!(!blocker.should_block("https://messages.google.com/web/conversations"));
        assert!(!blocker.should_block("https://mail.google.com/mail/u/0/"));
        assert!(!blocker.should_block("https://accounts.google.com/v3/signin"));
        assert!(!blocker.should_block("https://www.instagram.com/direct/inbox/"));
        assert!(!blocker.should_block("https://discord.com/api/v9/users/@me"));
    }

    #[test]
    fn supports_third_party_modifier_and_custom_exception_rules() {
        let blocker = AdBlocker::new(true);
        // connect.facebook.net is $third-party only: blocked on unrelated sites, allowed on facebook.com
        assert!(blocker.should_block_request(
            "https://connect.facebook.net/en_US/fbevents.js",
            Some("https://example-shop.com")
        ));
        assert!(!blocker.should_block_request(
            "https://connect.facebook.net/en_US/sdk.js",
            Some("https://www.facebook.com")
        ));

        // Custom block & exception rules
        blocker.set_custom_rules(&[
            "||custom-tracker.example^".into(),
            "@@||taboola.com^".into(),
        ]);
        assert!(blocker.should_block("https://sub.custom-tracker.example/pixel.gif"));
        assert!(!blocker.should_block("https://cdn.taboola.com/libtrc/impl.js"));
    }
}
