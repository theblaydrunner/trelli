use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use url::Url;

/// Lightweight, zero-overhead native Rust ad & tracker domain blocker.
/// Uses a curated static list of common ad/tracker domains at the WebView2 network layer
/// (zero extension RAM overhead; not a full EasyList or cosmetic filter engine).
#[derive(Clone)]
pub struct AdBlocker {
    enabled: Arc<AtomicBool>,
    blocked_count: Arc<AtomicU64>,
}

impl AdBlocker {
    pub fn new(enabled: bool) -> Self {
        Self {
            enabled: Arc::new(AtomicBool::new(enabled)),
            blocked_count: Arc::new(AtomicU64::new(0)),
        }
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

    pub fn should_block(&self, raw_url: &str) -> bool {
        if !self.is_enabled() {
            return false;
        }
        should_block_url(raw_url)
    }
}

/// Curated EasyList / EasyPrivacy / uBlock Origin ad & tracker domain suffixes.
/// Carefully vetted to avoid breaking WhatsApp, Messenger, Google Messages, Gmail,
/// Instagram, Slack, Discord, Teams, or OAuth flows.
const BLOCKED_DOMAINS: &[&str] = &[
    // Google Ads & Analytics
    "doubleclick.net",
    "googlesyndication.com",
    "googleadservices.com",
    "google-analytics.com",
    "googletagmanager.com",
    "googletagservices.com",
    "adservice.google.com",
    "pagead2.googlesyndication.com",
    "tpc.googlesyndication.com",
    // Microsoft / Bing / Yahoo / Amazon Ads
    "bat.bing.com",
    "ads.microsoft.com",
    "clarity.ms",
    "amazon-adsystem.com",
    "advertising.com",
    "ads.yahoo.com",
    "analytics.yahoo.com",
    // Social / Cross-site Ad Networks & Pixels
    "ads-twitter.com",
    "analytics.twitter.com",
    "ads.linkedin.com",
    "px.ads.linkedin.com",
    "analytics.tiktok.com",
    "ads.tiktok.com",
    "pixel.facebook.com",
    "an.facebook.com",
    "ads.reddit.com",
    "events.redditmedia.com",
    "ads.pinterest.com",
    "ct.pinterest.com",
    // Major Programmatic Ad Exchanges & Trackers
    "adnxs.com",
    "adroll.com",
    "adsrvr.org",
    "criteo.com",
    "criteo.net",
    "outbrain.com",
    "taboola.com",
    "pubmatic.com",
    "rubiconproject.com",
    "openx.net",
    "casalemedia.com",
    "indexww.com",
    "moatads.com",
    "scorecardresearch.com",
    "quantserve.com",
    "hotjar.com",
    "hotjar.io",
    "fullstory.com",
    "mixpanel.com",
    "segment.io",
    "segment.com",
    "amplitude.com",
    "branch.io",
    "appsflyer.com",
    "adjust.com",
    "newrelic.com",
    "nr-data.net",
    "bugsnag.com",
    "optimizely.com",
    "crazyegg.com",
    "mouseflow.com",
    "demdex.net",
    "omtrdc.net",
    "krxd.net",
    "bluekai.com",
    "exelator.com",
    "rlcdn.com",
    "tapad.com",
    "teads.tv",
    "yieldmo.com",
    "sharethrough.com",
    "triplelift.com",
    "33across.com",
    "bidswitch.net",
    "lijit.com",
    "media.net",
    "revcontent.com",
    "mgid.com",
    "propellerads.com",
    "popads.net",
    "popcash.net",
    "zedo.com",
    "smartadserver.com",
    "adform.net",
    "flashtalking.com",
    "sizmek.com",
    "serving-sys.com",
];

pub fn should_block_url(raw_url: &str) -> bool {
    let Ok(parsed) = Url::parse(raw_url) else {
        return false;
    };
    if !matches!(parsed.scheme(), "http" | "https") {
        return false;
    }
    let Some(host) = parsed.host_str() else {
        return false;
    };
    let lower = host.to_ascii_lowercase();

    BLOCKED_DOMAINS
        .iter()
        .any(|d| lower == *d || lower.ends_with(&format!(".{d}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_known_ad_and_tracker_domains() {
        assert!(should_block_url(
            "https://pagead2.googlesyndication.com/pagead/js/adsbygoogle.js"
        ));
        assert!(should_block_url(
            "https://www.google-analytics.com/g/collect?v=2"
        ));
        assert!(should_block_url(
            "https://securepubads.g.doubleclick.net/tag/js/gpt.js"
        ));
        assert!(should_block_url("https://cdn.taboola.com/libtrc/impl.js"));
        assert!(should_block_url(
            "https://static.hotjar.com/c/hotjar-123.js"
        ));
    }

    #[test]
    fn never_blocks_core_messenger_or_auth_domains() {
        assert!(!should_block_url("https://web.whatsapp.com/"));
        assert!(!should_block_url("https://www.messenger.com/t/123"));
        assert!(!should_block_url(
            "https://messages.google.com/web/conversations"
        ));
        assert!(!should_block_url("https://mail.google.com/mail/u/0/"));
        assert!(!should_block_url("https://accounts.google.com/v3/signin"));
        assert!(!should_block_url("https://www.instagram.com/direct/inbox/"));
        assert!(!should_block_url("https://discord.com/api/v9/users/@me"));
    }
}
