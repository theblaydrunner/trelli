use crate::adblock::AdBlocker;
use crate::config::{
    normalize_link_rule_host, service_data_dir, validate_http_url, LinkRule, ServiceInstance,
    ServicePermissions,
};
use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, RwLock};
use tauri::webview::{NewWindowResponse, WebviewBuilder, WebviewWindowBuilder};
use tauri::{
    AppHandle, Emitter, LogicalPosition, LogicalSize, Manager, PhysicalPosition, PhysicalSize,
    WebviewUrl,
};
use url::Url;
use uuid::Uuid;

pub type RendererHostList = Vec<(u32, Vec<String>)>;
pub type RendererHostCache = Arc<RwLock<RendererHostList>>;

#[derive(Clone)]
pub struct RuntimePolicies {
    pub adblocker: AdBlocker,
    pub allow_media_calls: Arc<AtomicBool>,
    pub spellcheck_enabled: Arc<AtomicBool>,
    pub download_dir: Arc<RwLock<Option<String>>>,
    pub link_rules: Arc<RwLock<Vec<LinkRule>>>,
    pub preferred_mic_id: Arc<RwLock<Option<String>>>,
    pub preferred_cam_id: Arc<RwLock<Option<String>>>,
    pub preferred_speaker_id: Arc<RwLock<Option<String>>>,
    pub desktop_notifications: Arc<RwLock<HashMap<String, bool>>>,
    pub service_permissions: Arc<RwLock<HashMap<String, ServicePermissions>>>,
    /// Cached WebView2 renderer PID → active frame hostnames (updated non-blockingly via GetProcessExtendedInfos).
    pub renderer_hosts: RendererHostCache,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PermissionDecision {
    Allow,
    Ask,
    Deny,
}

pub fn normalized_origin(raw_url: &str) -> Option<String> {
    let parsed = Url::parse(raw_url).ok()?;
    match parsed.scheme() {
        "http" | "https" => {}
        _ => return None,
    }
    let host = parsed.host_str()?.to_ascii_lowercase();
    match parsed.port() {
        Some(p) => Some(format!("{}://{}:{p}", parsed.scheme(), host)),
        None => Some(format!("{}://{}", parsed.scheme(), host)),
    }
}

/// Evaluates permission grants with strict origin isolation:
/// - Explicit per-origin override wins.
/// - Same-origin requests follow the per-service default (gated by global toggles).
/// - Unrelated third-party or companion origins NEVER receive silent auto-allow.
pub fn resolve_permission_decision(
    service_origin: Option<&str>,
    requesting_origin: Option<&str>,
    kind: &str,
    global_allow_media: bool,
    svc_perms: &ServicePermissions,
    notif_enabled: bool,
) -> PermissionDecision {
    let to_decision = |s: &str| match s {
        "allow" => PermissionDecision::Allow,
        "deny" => PermissionDecision::Deny,
        _ => PermissionDecision::Ask,
    };

    if kind == "notifications" && !notif_enabled {
        return PermissionDecision::Deny;
    }
    if matches!(kind, "microphone" | "camera" | "clipboardRead") && !global_allow_media {
        return PermissionDecision::Ask;
    }

    if let Some(req_origin) = requesting_origin {
        if let Some(grant) = svc_perms.origin_grants.get(req_origin) {
            let override_state = match kind {
                "microphone" => grant.microphone.as_deref(),
                "camera" => grant.camera.as_deref(),
                "clipboardRead" => grant.clipboard_read.as_deref(),
                "notifications" => grant.notifications.as_deref(),
                _ => None,
            };
            if let Some(state) = override_state {
                return to_decision(state);
            }
        }
    }

    let base_state = match kind {
        "microphone" => svc_perms.microphone.as_str(),
        "camera" => svc_perms.camera.as_str(),
        "clipboardRead" => svc_perms.clipboard_read.as_str(),
        "notifications" => svc_perms.notifications.as_str(),
        _ => "ask",
    };
    let decision = to_decision(base_state);

    let is_same_origin = match (service_origin, requesting_origin) {
        (Some(s), Some(r)) => s.eq_ignore_ascii_case(r),
        _ => false,
    };

    if !is_same_origin && decision == PermissionDecision::Allow {
        // Never silently grant permissions to unrelated/third-party origins
        PermissionDecision::Ask
    } else {
        decision
    }
}

pub fn match_link_rule(url: &Url, rules: &[LinkRule]) -> Option<LinkRule> {
    let host = url.host_str()?.to_ascii_lowercase();
    for rule in rules {
        let Ok(pat) = normalize_link_rule_host(&rule.pattern) else {
            continue;
        };
        if host_matches(&host, &pat) {
            return Some(rule.clone());
        }
    }
    None
}

fn spawn_clean_command(program: &str, args: &[&str]) -> Result<(), String> {
    let mut cmd = std::process::Command::new(program);
    cmd.args(args)
        .env_remove("WEBVIEW2_USER_DATA_FOLDER")
        .env_remove("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd.spawn()
        .map(|_| ())
        .map_err(|e| format!("Failed to launch '{program}': {e}"))
}

#[cfg(windows)]
fn fallback_launch_default_https_browser(validated_url: &str) -> Result<(), String> {
    use winreg::enums::{HKEY_CLASSES_ROOT, HKEY_CURRENT_USER};
    use winreg::RegKey;

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let choice = hkcu
        .open_subkey(
            r"Software\Microsoft\Windows\Shell\Associations\UrlAssociations\https\UserChoice",
        )
        .map_err(|e| format!("Could not read HTTPS UserChoice: {e}"))?;
    let prog_id: String = choice
        .get_value("ProgId")
        .map_err(|e| format!("Could not read HTTPS ProgId: {e}"))?;

    let hkcr = RegKey::predef(HKEY_CLASSES_ROOT);
    let cmd_key = hkcr
        .open_subkey(format!(r"{prog_id}\shell\open\command"))
        .map_err(|e| format!("Could not read browser command for {prog_id}: {e}"))?;
    let raw_cmd: String = cmd_key
        .get_value("")
        .map_err(|e| format!("Empty browser command for {prog_id}: {e}"))?;

    let trimmed = raw_cmd.trim();
    let exe = if let Some(rest) = trimmed.strip_prefix('"') {
        rest.split('"').next().unwrap_or("")
    } else {
        trimmed.split_whitespace().next().unwrap_or("")
    };
    if exe.is_empty() || !Path::new(exe).is_file() {
        return Err(format!("Default browser executable not found: '{exe}'"));
    }
    spawn_clean_command(exe, &[validated_url])
}

#[cfg(windows)]
fn shell_execute_http_url(validated_url: &str) -> Result<(), String> {
    use windows::core::{w, HSTRING};
    use windows::Win32::System::Com::{
        CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE,
    };
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    unsafe {
        let hr = CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE);
        let should_uninit = hr.is_ok();
        let url_w = HSTRING::from(validated_url);
        let res = ShellExecuteW(None, w!("open"), &url_w, None, None, SW_SHOWNORMAL);
        if should_uninit {
            CoUninitialize();
        }
        if (res.0 as isize) > 32 {
            return Ok(());
        }
    }
    fallback_launch_default_https_browser(validated_url)
}

/// Opens an HTTP/HTTPS URL in the user's default browser without passing it through a shell.
/// Runs on a dedicated STA thread so it never hits `RPC_E_CANTCALLOUT_ININPUTSYNCCALL`
/// when invoked from a WebView2 COM callback.
pub fn open_external_clean(raw_url: &str) -> Result<(), String> {
    let validated = validate_http_url(raw_url)?;
    #[cfg(windows)]
    {
        let url_owned = validated.to_string();
        std::thread::spawn(move || shell_execute_http_url(&url_owned))
            .join()
            .map_err(|_| "External URL launcher thread panicked".to_string())?
    }
    #[cfg(not(windows))]
    {
        tauri_plugin_opener::open_url(validated.as_str(), None::<&str>)
            .map_err(|e| format!("Failed to open URL: {e}"))
    }
}

/// Fire-and-forget variant for WebView2 `on_navigation` / `on_new_window` COM callbacks so
/// launching the default browser never blocks or fails inside an input-synchronous COM call.
pub fn open_external_clean_async(raw_url: &str) {
    let Ok(validated) = validate_http_url(raw_url) else {
        return;
    };
    #[cfg(windows)]
    {
        let url_owned = validated.to_string();
        std::thread::spawn(move || {
            let _ = shell_execute_http_url(&url_owned);
        });
    }
    #[cfg(not(windows))]
    {
        let _ = tauri_plugin_opener::open_url(validated.as_str(), None::<&str>);
    }
}

fn open_with_rule(url: &Url, rule: &LinkRule) {
    let Ok(validated) = validate_http_url(url.as_str()) else {
        return;
    };
    match rule.action.as_str() {
        "custom-app" => {
            if let Some(app_path) = rule.app_path.as_deref().filter(|s| !s.trim().is_empty()) {
                if spawn_clean_command(app_path.trim(), &[validated.as_str()]).is_ok() {
                    return;
                }
            }
            open_external_clean_async(validated.as_str());
        }
        _ => {
            open_external_clean_async(validated.as_str());
        }
    }
}

#[derive(Debug, Clone)]
pub struct LayoutMetrics {
    pub sidebar_width: f64,
    pub horizontal_height: f64,
    pub titlebar_height: f64,
    pub address_bar_height: f64,
    pub layout_mode: String,
    pub split_ratio: f64,
}

pub fn service_label(service_id: &str) -> String {
    format!("svc-{service_id}")
}

pub fn popout_label(service_id: &str) -> String {
    format!("popout-{service_id}")
}

struct InitScriptConfig<'a> {
    dark_mode: &'a str,
    spellcheck: bool,
    mic_id: Option<&'a str>,
    cam_id: Option<&'a str>,
    speaker_id: Option<&'a str>,
    custom_css: Option<&'a str>,
    desktop_notifications: bool,
    notif_nonce: &'a str,
    perm_mic: &'a str,
    perm_cam: &'a str,
    open_external_in_browser: bool,
}

fn service_init_script(cfg: &InitScriptConfig<'_>) -> String {
    let mode_json = serde_json::to_string(cfg.dark_mode).unwrap_or_else(|_| "\"system\"".into());
    let mic_json = serde_json::to_string(&cfg.mic_id).unwrap_or_else(|_| "null".into());
    let cam_json = serde_json::to_string(&cfg.cam_id).unwrap_or_else(|_| "null".into());
    let spk_json = serde_json::to_string(&cfg.speaker_id).unwrap_or_else(|_| "null".into());
    let css_json =
        serde_json::to_string(cfg.custom_css.unwrap_or("")).unwrap_or_else(|_| "\"\"".into());
    let nonce_json = serde_json::to_string(cfg.notif_nonce).unwrap_or_else(|_| "\"\"".into());
    let perm_mic_json = serde_json::to_string(cfg.perm_mic).unwrap_or_else(|_| "\"ask\"".into());
    let perm_cam_json = serde_json::to_string(cfg.perm_cam).unwrap_or_else(|_| "\"ask\"".into());
    let spellcheck = cfg.spellcheck;
    let desktop_notifications = cfg.desktop_notifications;
    let open_external_in_browser = cfg.open_external_in_browser;
    format!(
        r#"(function() {{
  const STYLE_ID = 'trelli-force-dark-style';
  const LIGHT_STYLE_ID = 'trelli-force-light-style';
  const SCHEME_STYLE_ID = 'trelli-color-scheme-style';
  const CUSTOM_CSS_ID = 'trelli-custom-user-css';
  const NOTIF_TOKEN = '__trelli_notif_click__:' + {nonce_json};
  const OPEN_EXT_PREFIX = '__trelli_open_ext__:' + {nonce_json} + ':';
  const CSS = `
    html {{
      filter: invert(0.92) hue-rotate(180deg) !important;
      background: #111318 !important;
    }}
    img, video, picture, canvas, iframe, [style*="background-image"] {{
      filter: invert(1) hue-rotate(180deg) !important;
    }}
  `;
  const LIGHT_CSS = `
    html {{
      color-scheme: light !important;
      filter: invert(0.92) hue-rotate(180deg) !important;
      background: #ffffff !important;
    }}
    img, video, picture, canvas, iframe, [style*="background-image"] {{
      filter: invert(1) hue-rotate(180deg) !important;
    }}
  `;
  let activeThemeMode = {mode_json};
  if (typeof window.matchMedia === 'function') {{
    const origMM = window.matchMedia.bind(window);
    window.matchMedia = function(query) {{
      const mql = origMM(query);
      if (typeof query === 'string' && query.includes('prefers-color-scheme')) {{
        const wantDark = activeThemeMode === 'native-dark' || activeThemeMode === 'force-dark';
        const wantLight = activeThemeMode === 'native-light' || activeThemeMode === 'force-light';
        if (wantDark || wantLight) {{
          const matchesDark = query.includes('dark') ? wantDark : wantLight;
          return new Proxy(mql, {{
            get(target, prop) {{
              if (prop === 'matches') return matchesDark;
              const val = target[prop];
              return typeof val === 'function' ? val.bind(target) : val;
            }}
          }});
        }}
      }}
      return mql;
    }};
  }}
  function isPageCurrentlyDark() {{
    try {{
      const targets = [document.body, document.documentElement];
      for (const node of targets) {{
        if (!node) continue;
        const bg = getComputedStyle(node).backgroundColor;
        const m = bg && bg.match(/rgba?\((\d+),\s*(\d+),\s*(\d+)(?:,\s*([\d.]+))?/);
        if (!m) continue;
        const alpha = m[4] !== undefined ? parseFloat(m[4]) : 1;
        if (alpha < 0.2) continue;
        const lum = (0.2126 * Number(m[1]) + 0.7152 * Number(m[2]) + 0.0722 * Number(m[3])) / 255;
        return lum < 0.45;
      }}
    }} catch (_) {{}}
    return false;
  }}
  window.__trelliSetColorScheme = function(mode) {{
    activeThemeMode = mode || 'system';
    let el = document.getElementById(SCHEME_STYLE_ID);
    const scheme =
      mode === 'native-dark' || mode === 'force-dark' ? 'dark' :
      mode === 'native-light' || mode === 'force-light' ? 'light' : '';
    if (scheme) {{
      if (!el) {{
        el = document.createElement('style');
        el.id = SCHEME_STYLE_ID;
        (document.head || document.documentElement).appendChild(el);
      }}
      el.textContent = `:root {{ color-scheme: ${{scheme}} !important; }}`;
    }} else if (el) {{
      el.remove();
    }}
  }};
  window.__trelliSetForceDark = function(on) {{
    let el = document.getElementById(STYLE_ID);
    if (on) {{
      const lightEl = document.getElementById(LIGHT_STYLE_ID);
      if (lightEl) lightEl.remove();
      if (!el) {{
        el = document.createElement('style');
        el.id = STYLE_ID;
        el.textContent = CSS;
        (document.head || document.documentElement).appendChild(el);
      }}
    }} else if (el) {{
      el.remove();
    }}
  }};
  window.__trelliSetForceLight = function(on) {{
    let el = document.getElementById(LIGHT_STYLE_ID);
    if (on) {{
      const darkEl = document.getElementById(STYLE_ID);
      if (darkEl) darkEl.remove();
      // Only invert pages that are actually dark so light sites never turn dark!
      if (!isPageCurrentlyDark()) {{
        if (el) el.remove();
        return;
      }}
      if (!el) {{
        el = document.createElement('style');
        el.id = LIGHT_STYLE_ID;
        el.textContent = LIGHT_CSS;
        (document.head || document.documentElement).appendChild(el);
      }}
    }} else if (el) {{
      el.remove();
    }}
  }};
  window.__trelliSetCustomCss = function(cssText) {{
    let el = document.getElementById(CUSTOM_CSS_ID);
    if (cssText && cssText.trim()) {{
      if (!el) {{
        el = document.createElement('style');
        el.id = CUSTOM_CSS_ID;
        (document.head || document.documentElement).appendChild(el);
      }}
      el.textContent = cssText;
    }} else if (el) {{
      el.remove();
    }}
  }};
  window.__trelliSetSpellcheck = function(on) {{
    if (document.documentElement) document.documentElement.spellcheck = !!on;
    document.querySelectorAll('textarea, input, [contenteditable]').forEach(el => {{
      try {{ el.spellcheck = !!on; }} catch (_) {{}}
    }});
  }};
  let prefMic = {mic_json};
  let prefCam = {cam_json};
  let prefSpk = {spk_json};
  let permMicState = {perm_mic_json};
  let permCamState = {perm_cam_json};
  const activeMediaTracks = [];
  window.__trelliEnforceMediaPermissions = function(micState, camState) {{
    permMicState = micState || 'ask';
    permCamState = camState || 'ask';
    for (let i = activeMediaTracks.length - 1; i >= 0; i--) {{
      const tr = activeMediaTracks[i];
      if (!tr || tr.readyState === 'ended') {{
        activeMediaTracks.splice(i, 1);
        continue;
      }}
      if ((tr.kind === 'audio' && permMicState === 'deny') || (tr.kind === 'video' && permCamState === 'deny')) {{
        try {{ tr.stop(); }} catch (_) {{}}
        activeMediaTracks.splice(i, 1);
      }}
    }}
  }};
  window.__trelliSetMediaPrefs = function(mic, cam, spk) {{
    prefMic = mic || null;
    prefCam = cam || null;
    prefSpk = spk || null;
    if (prefSpk) {{
      document.querySelectorAll('audio, video').forEach(el => {{
        if (typeof el.setSinkId === 'function') {{
          el.setSinkId(prefSpk).catch(() => {{}});
        }}
      }});
    }}
  }};
  if (navigator.mediaDevices && typeof navigator.mediaDevices.getUserMedia === 'function') {{
    const origGUM = navigator.mediaDevices.getUserMedia.bind(navigator.mediaDevices);
    navigator.mediaDevices.getUserMedia = function(constraints) {{
      const trackStream = (p) => p.then((stream) => {{
        try {{
          stream.getTracks().forEach((t) => {{
            activeMediaTracks.push(t);
            t.addEventListener('ended', () => {{
              const idx = activeMediaTracks.indexOf(t);
              if (idx !== -1) activeMediaTracks.splice(idx, 1);
            }}, {{ once: true }});
          }});
        }} catch (_) {{}}
        return stream;
      }});
      if (constraints && typeof constraints === 'object') {{
        if (constraints.audio && permMicState === 'deny') {{
          return Promise.reject(new DOMException('Microphone denied by Trelli', 'NotAllowedError'));
        }}
        if (constraints.video && permCamState === 'deny') {{
          return Promise.reject(new DOMException('Camera denied by Trelli', 'NotAllowedError'));
        }}
        const c = {{ ...constraints }};
        if (c.audio === true && prefMic) c.audio = {{ deviceId: {{ ideal: prefMic }} }};
        if (c.video === true && prefCam) c.video = {{ deviceId: {{ ideal: prefCam }} }};
        return trackStream(origGUM(c).catch(() => origGUM(constraints)));
      }}
      return trackStream(origGUM(constraints));
    }};
  }}
  if (typeof HTMLMediaElement !== 'undefined' && typeof HTMLMediaElement.prototype.play === 'function') {{
    const origPlay = HTMLMediaElement.prototype.play;
    HTMLMediaElement.prototype.play = function() {{
      if (prefSpk && typeof this.setSinkId === 'function') {{
        this.setSinkId(prefSpk).catch(() => {{}});
      }}
      return origPlay.apply(this, arguments);
    }};
  }}
  let allowDesktopNotif = {desktop_notifications};
  window.__trelliSetDesktopNotifications = function(on) {{
    allowDesktopNotif = !!on;
  }};
  if (typeof window.Notification === 'function') {{
    const OrigNotification = window.Notification;
    function TrelliNotification(title, options) {{
      if (!allowDesktopNotif) {{
        return {{
          title: title || '',
          close() {{}},
          addEventListener() {{}},
          removeEventListener() {{}},
        }};
      }}
      const n = new OrigNotification(title, options);
      try {{
        n.addEventListener('click', function() {{
          if (window.chrome && window.chrome.webview) {{
            window.chrome.webview.postMessage(NOTIF_TOKEN);
          }}
        }});
      }} catch (_) {{}}
      return n;
    }}
    TrelliNotification.prototype = OrigNotification.prototype;
    Object.defineProperty(TrelliNotification, 'permission', {{
      get() {{ return allowDesktopNotif ? OrigNotification.permission : 'denied'; }},
      configurable: true,
    }});
    TrelliNotification.requestPermission = function(cb) {{
      if (!allowDesktopNotif) {{
        if (typeof cb === 'function') cb('denied');
        return Promise.resolve('denied');
      }}
      return OrigNotification.requestPermission(cb);
    }};
    try {{ window.Notification = TrelliNotification; }} catch (_) {{}}
  }}
  if ({open_external_in_browser} && window.chrome && window.chrome.webview) {{
    const baseDom = (h) => {{
      const p = String(h || '').toLowerCase().split('.');
      return p.length >= 2 ? p[p.length - 2] + '.' + p[p.length - 1] : p[0] || '';
    }};
    const isExternalTarget = (raw) => {{
      try {{
        const u = new URL(raw, window.location.href);
        if (u.protocol !== 'http:' && u.protocol !== 'https:') return null;
        const h = u.hostname.toLowerCase();
        if (h === 'l.facebook.com' || h === 'lm.facebook.com' || h === 'l.messenger.com' || h === 'l.instagram.com') {{
          return u.href;
        }}
        if (baseDom(h) === baseDom(window.location.hostname)) return null;
        const keepHints = [
          'google.', 'microsoft', 'live.com', 'office.com', 'office365.com', 'cloud.microsoft',
          'msauth.net', 'msftauth.net', 'apple.com', 'okta', 'onelogin.com', 'pingidentity.com',
          'pingone.com', 'auth0.com', 'duosecurity.com', 'openai.com', 'anthropic.com',
          'proton.me', 'protonmail.com', 'whatsapp.', 'facebook.com', 'messenger.com',
          'instagram.com', 'meta.com', 'recaptcha.net', 'hcaptcha.com', 'challenges.cloudflare.com'
        ];
        if (keepHints.some((k) => h.includes(k))) return null;
        return u.href;
      }} catch (_) {{
        return null;
      }}
    }};
    document.addEventListener('click', function(e) {{
      if (e.button !== 0 || e.ctrlKey || e.metaKey || e.shiftKey || e.altKey) return;
      const path = typeof e.composedPath === 'function' ? e.composedPath() : [e.target];
      let anchor = null;
      for (const node of path) {{
        if (node && node.tagName === 'A' && node.href) {{
          anchor = node;
          break;
        }}
      }}
      if (!anchor) return;
      const tgt = (anchor.getAttribute('target') || '').toLowerCase();
      const rel = (anchor.getAttribute('rel') || '').toLowerCase();
      if (tgt !== '_blank' && !rel.includes('noopener') && !rel.includes('noreferrer')) return;
      const extUrl = isExternalTarget(anchor.href);
      if (extUrl) {{
        e.preventDefault();
        e.stopImmediatePropagation();
        window.chrome.webview.postMessage(OPEN_EXT_PREFIX + extUrl);
      }}
    }}, true);
    const origOpen = window.open;
    if (typeof origOpen === 'function') {{
      window.open = function(url, target, features) {{
        if (typeof url === 'string' && url.trim()) {{
          const extUrl = isExternalTarget(url);
          if (extUrl) {{
            window.chrome.webview.postMessage(OPEN_EXT_PREFIX + extUrl);
            return null;
          }}
        }}
        return origOpen.apply(this, arguments);
      }};
    }}
  }}
  const applyInitial = () => {{
    window.__trelliSetColorScheme(activeThemeMode);
    if (activeThemeMode === 'force-dark') window.__trelliSetForceDark(true);
    if (activeThemeMode === 'force-light') {{
      window.__trelliSetForceLight(true);
      window.addEventListener('load', () => window.__trelliSetForceLight(true), {{ once: true }});
    }}
    window.__trelliSetCustomCss({css_json});
    window.__trelliSetSpellcheck({spellcheck});
  }};
  if (document.documentElement) {{
    applyInitial();
  }} else {{
    document.addEventListener('DOMContentLoaded', applyInitial, {{ once: true }});
  }}
}})();"#
    )
}

fn base_domain(host: &str) -> String {
    let lower = host.to_ascii_lowercase();
    let parts: Vec<&str> = lower.split('.').collect();
    if parts.len() >= 2 {
        format!("{}.{}", parts[parts.len() - 2], parts[parts.len() - 1])
    } else {
        lower
    }
}

fn host_matches(lower_host: &str, domain: &str) -> bool {
    lower_host == domain || lower_host.ends_with(&format!(".{domain}"))
}

fn host_in_list(lower_host: &str, domains: &[&str]) -> bool {
    domains.iter().any(|d| host_matches(lower_host, d))
}

/// Matches Google's global and regional ccTLD domains (e.g. `accounts.google.com.au`,
/// `www.google.com.au`, `accounts.google.co.uk`, `accounts.google.de`) used during
/// Passkey / SetSID cross-domain sign-in redirects.
fn is_google_domain(lower_host: &str) -> bool {
    if host_in_list(
        lower_host,
        &[
            "google.com",
            "accounts.youtube.com",
            "gstatic.com",
            "googleusercontent.com",
            "googleapis.com",
            "withgoogle.com",
        ],
    ) {
        return true;
    }
    let parts: Vec<&str> = lower_host.split('.').collect();
    if parts.len() >= 3 {
        let n = parts.len();
        // e.g. google.com.au, accounts.google.com.au, google.co.uk, accounts.google.co.jp
        if parts[n - 3] == "google"
            && (parts[n - 2] == "com" || parts[n - 2] == "co")
            && parts[n - 1].len() == 2
        {
            return true;
        }
    }
    if parts.len() >= 2 {
        let n = parts.len();
        // e.g. accounts.google.de, accounts.google.fr, www.google.ca
        if parts[n - 2] == "google" && parts[n - 1].len() == 2 {
            return true;
        }
    }
    false
}

fn is_auth_or_companion_host(host: &str, service_base_domain: &str) -> bool {
    let lower = host.to_ascii_lowercase();
    // Outbound external link-shim redirectors (Meta/Messenger/Instagram) should open in default browser
    if matches!(
        lower.as_str(),
        "l.facebook.com" | "lm.facebook.com" | "l.messenger.com" | "l.instagram.com"
    ) {
        return false;
    }
    if host_matches(&lower, service_base_domain) {
        return true;
    }

    // Any regional Google auth host (e.g. accounts.google.com.au) is always an OAuth/Passkey flow,
    // strictly validated against is_google_domain so spoofed hosts like accounts.google.attacker.com are rejected.
    if (lower.starts_with("accounts.") || lower.starts_with("myaccount."))
        && is_google_domain(&lower)
    {
        return true;
    }

    const MICROSOFT_SERVICES: &[&str] = &[
        "live.com",
        "outlook.com",
        "microsoft.com",
        "office.com",
        "office365.com",
        "cloud.microsoft",
    ];
    const MICROSOFT_COMPANIONS: &[&str] = &[
        "live.com",
        "outlook.com",
        "microsoft.com",
        "office.com",
        "office365.com",
        "cloud.microsoft",
        "microsoftonline.com",
        "microsoft365.com",
        "msauth.net",
        "msftauth.net",
        "msftidentity.com",
        "msidentity.com",
        "skype.com",
    ];

    if MICROSOFT_SERVICES.contains(&service_base_domain)
        && host_in_list(&lower, MICROSOFT_COMPANIONS)
    {
        return true;
    }

    let companion_match = match service_base_domain {
        "messenger.com" | "instagram.com" | "facebook.com" => host_in_list(
            &lower,
            &["facebook.com", "meta.com", "messenger.com", "instagram.com"],
        ),
        "whatsapp.com" => host_matches(&lower, "whatsapp.net"),
        "chatgpt.com" | "openai.com" => host_in_list(&lower, &["chatgpt.com", "openai.com"]),
        "claude.ai" | "anthropic.com" => host_in_list(&lower, &["claude.ai", "anthropic.com"]),
        "proton.me" | "protonmail.com" => {
            host_in_list(&lower, &["proton.me", "protonmail.com", "proton.ch"])
        }
        "icloud.com" => host_in_list(&lower, &["icloud.com", "apple.com", "apple-cloudkit.com"]),
        "wechat.com" | "qq.com" => host_in_list(&lower, &["wechat.com", "qq.com"]),
        "shopee.com" => host_in_list(
            &lower,
            &[
                "shopee.com",
                "shopeemobile.com",
                "shopee.sg",
                "shopee.com.my",
                "shopee.co.id",
                "shopee.ph",
                "shopee.co.th",
                "shopee.vn",
            ],
        ),
        "lazada.com" => host_in_list(
            &lower,
            &[
                "lazada.com",
                "lazada.sg",
                "lazada.com.my",
                "lazada.co.id",
                "lazada.com.ph",
                "lazada.co.th",
                "lazada.vn",
            ],
        ),
        "tiktok.com" | "tiktokshop.com" => host_in_list(
            &lower,
            &[
                "tiktok.com",
                "tiktokshop.com",
                "tiktokv.com",
                "bytedance.com",
            ],
        ),
        "google.com" => is_google_domain(&lower),
        _ => false,
    };
    if companion_match {
        return true;
    }

    const AUTH_SUFFIXES: &[&str] = &[
        "accounts.google.com",
        "accounts.youtube.com",
        "myaccount.google.com",
        "login.microsoftonline.com",
        "login.microsoft.com",
        "login.live.com",
        "account.live.com",
        "msauth.net",
        "msftauth.net",
        "msftidentity.com",
        "appleid.apple.com",
        "idmsa.apple.com",
        "auth.openai.com",
        "auth0.openai.com",
        "account.proton.me",
        "auth0.com",
        "okta.com",
        "oktapreview.com",
        "okta-emea.com",
        "okta.eu",
        "onelogin.com",
        "pingidentity.com",
        "pingone.com",
        "jumpcloud.com",
        "duosecurity.com",
        "recaptcha.net",
        "hcaptcha.com",
        "challenges.cloudflare.com",
    ];

    host_in_list(&lower, AUTH_SUFFIXES)
}

fn should_keep_in_webview(url: &Url, service_base_domain: &str) -> bool {
    match url.scheme() {
        "about" | "blob" => true,
        "http" | "https" => match url.host_str() {
            Some(host) => is_auth_or_companion_host(host, service_base_domain),
            None => false,
        },
        _ => false,
    }
}

pub fn compute_bounds(
    logical_w: f64,
    logical_h: f64,
    layout: &LayoutMetrics,
) -> (LogicalPosition<f64>, LogicalSize<f64>) {
    let tb = layout.titlebar_height;
    let ab = layout.address_bar_height;
    let sw = layout.sidebar_width;
    let hb = layout.horizontal_height;

    match layout.layout_mode.as_str() {
        "vertical-right" => (
            LogicalPosition::new(0.0, tb + ab),
            LogicalSize::new((logical_w - sw).max(1.0), (logical_h - tb - ab).max(1.0)),
        ),
        "horizontal-top" => (
            LogicalPosition::new(0.0, tb + hb + ab),
            LogicalSize::new(logical_w.max(1.0), (logical_h - tb - hb - ab).max(1.0)),
        ),
        "floating-island" => (
            LogicalPosition::new(0.0, tb + ab),
            LogicalSize::new(logical_w.max(1.0), (logical_h - tb - ab).max(1.0)),
        ),
        "horizontal-bottom" => (
            LogicalPosition::new(0.0, tb + ab),
            LogicalSize::new(logical_w.max(1.0), (logical_h - tb - hb - ab).max(1.0)),
        ),
        _ => (
            LogicalPosition::new(sw, tb + ab),
            LogicalSize::new((logical_w - sw).max(1.0), (logical_h - tb - ab).max(1.0)),
        ),
    }
}

pub type RectBounds = (LogicalPosition<f64>, LogicalSize<f64>);

pub fn compute_split_bounds(
    pos: LogicalPosition<f64>,
    size: LogicalSize<f64>,
    split_ratio: f64,
) -> (RectBounds, RectBounds) {
    let gap = 6.0;
    let ratio = if split_ratio.is_finite() {
        split_ratio.clamp(0.2, 0.8)
    } else {
        0.5
    };
    let avail = (size.width - gap).max(2.0);
    let left_w = (avail * ratio).floor().max(1.0);
    let right_w = (avail - left_w).max(1.0);
    let left = (pos, LogicalSize::new(left_w, size.height));
    let right = (
        LogicalPosition::new(pos.x + left_w + gap, pos.y),
        LogicalSize::new(right_w, size.height),
    );
    (left, right)
}

pub fn content_bounds(
    app: &AppHandle,
    layout: &LayoutMetrics,
) -> Result<(LogicalPosition<f64>, LogicalSize<f64>), String> {
    let window = app
        .get_window("main")
        .ok_or_else(|| "Main window not found".to_string())?;
    let physical_size = window
        .inner_size()
        .map_err(|e| format!("Failed to read window size: {e}"))?;
    let scale = window
        .scale_factor()
        .map_err(|e| format!("Failed to read scale factor: {e}"))?;

    let logical_w = (physical_size.width as f64) / scale;
    let logical_h = (physical_size.height as f64) / scale;
    Ok(compute_bounds(logical_w, logical_h, layout))
}

#[cfg(windows)]
fn apply_preferred_color_scheme(webview: &tauri::Webview, dark_mode: &str) {
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        ICoreWebView2_13, COREWEBVIEW2_PREFERRED_COLOR_SCHEME_AUTO,
        COREWEBVIEW2_PREFERRED_COLOR_SCHEME_DARK, COREWEBVIEW2_PREFERRED_COLOR_SCHEME_LIGHT,
    };
    use windows::core::Interface;

    let mode = dark_mode.to_string();
    let _ = webview.with_webview(move |platform_wv| unsafe {
        if let Ok(core) = platform_wv.controller().CoreWebView2() {
            if let Ok(core13) = core.cast::<ICoreWebView2_13>() {
                if let Ok(profile) = core13.Profile() {
                    let scheme = match mode.as_str() {
                        "native-dark" | "force-dark" => COREWEBVIEW2_PREFERRED_COLOR_SCHEME_DARK,
                        "native-light" | "force-light" => COREWEBVIEW2_PREFERRED_COLOR_SCHEME_LIGHT,
                        _ => COREWEBVIEW2_PREFERRED_COLOR_SCHEME_AUTO,
                    };
                    let _ = profile.SetPreferredColorScheme(scheme);
                }
            }
        }
    });
}

#[cfg(not(windows))]
fn apply_preferred_color_scheme(_webview: &tauri::Webview, _dark_mode: &str) {}

#[cfg(windows)]
fn apply_memory_target(webview: &tauri::Webview, low: bool) {
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        ICoreWebView2_19, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW,
        COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL,
    };
    use windows::core::Interface;

    let _ = webview.with_webview(move |platform_wv| unsafe {
        if let Ok(core) = platform_wv.controller().CoreWebView2() {
            if let Ok(core19) = core.cast::<ICoreWebView2_19>() {
                let level = if low {
                    COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW
                } else {
                    COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL
                };
                let _ = core19.SetMemoryUsageTargetLevel(level);
            }
        }
    });
}

#[cfg(not(windows))]
fn apply_memory_target(_webview: &tauri::Webview, _low: bool) {}

#[cfg(windows)]
pub fn is_service_playing_audio(app: &AppHandle, service_id: &str) -> bool {
    use std::sync::mpsc;
    use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2_8;
    use windows::core::{Interface, BOOL};

    let Some(wv) = app.get_webview(&service_label(service_id)) else {
        return false;
    };
    let (tx, rx) = mpsc::channel();
    let _ = wv.with_webview(move |platform_wv| unsafe {
        let mut playing = false;
        if let Ok(core) = platform_wv.controller().CoreWebView2() {
            if let Ok(core8) = core.cast::<ICoreWebView2_8>() {
                let mut flag = BOOL(0);
                if core8.IsDocumentPlayingAudio(&mut flag).is_ok() {
                    playing = flag.as_bool();
                }
            }
        }
        let _ = tx.send(playing);
    });
    rx.recv_timeout(std::time::Duration::from_millis(120))
        .unwrap_or(false)
}

#[cfg(not(windows))]
pub fn is_service_playing_audio(_app: &AppHandle, _service_id: &str) -> bool {
    false
}

/// Fast Sleep via `ICoreWebView2_3::TrySuspend` — freezes JS/timers to minimal RAM with instant resume.
#[cfg(windows)]
pub fn suspend_service_webview(app: &AppHandle, service_id: &str) {
    use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2_3;
    use webview2_com::TrySuspendCompletedHandler;
    use windows::core::Interface;

    if let Some(wv) = app.get_webview(&service_label(service_id)) {
        let _ = wv.hide();
        let _ = wv.with_webview(|platform_wv| unsafe {
            if let Ok(core) = platform_wv.controller().CoreWebView2() {
                if let Ok(core3) = core.cast::<ICoreWebView2_3>() {
                    let handler = TrySuspendCompletedHandler::create(Box::new(|_, _| Ok(())));
                    let _ = core3.TrySuspend(&handler);
                }
            }
        });
    }
}

#[cfg(not(windows))]
pub fn suspend_service_webview(_app: &AppHandle, _service_id: &str) {}

#[cfg(windows)]
pub fn resume_service_webview(app: &AppHandle, service_id: &str) {
    use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2_3;
    use windows::core::Interface;

    if let Some(wv) = app.get_webview(&service_label(service_id)) {
        let _ = wv.with_webview(|platform_wv| unsafe {
            if let Ok(core) = platform_wv.controller().CoreWebView2() {
                if let Ok(core3) = core.cast::<ICoreWebView2_3>() {
                    let _ = core3.Resume();
                }
            }
        });
    }
}

#[cfg(not(windows))]
pub fn resume_service_webview(_app: &AppHandle, _service_id: &str) {}

#[cfg(windows)]
fn apply_webview_audio_mute(webview: &tauri::Webview, muted: bool) {
    use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2_8;
    use windows::core::Interface;

    let _ = webview.with_webview(move |platform_wv| unsafe {
        if let Ok(core) = platform_wv.controller().CoreWebView2() {
            if let Ok(core8) = core.cast::<ICoreWebView2_8>() {
                let _ = core8.SetIsMuted(muted);
            }
        }
    });
}

#[cfg(not(windows))]
fn apply_webview_audio_mute(_webview: &tauri::Webview, _muted: bool) {}

struct NativeHookConfig {
    service_id: String,
    service_origin: Option<String>,
    dark_mode: String,
    audio_muted: bool,
    isolated_profile: bool,
    notif_nonce: String,
    custom_user_agent: Option<String>,
}

#[cfg(windows)]
fn attach_native_hooks(
    webview: &tauri::Webview,
    app: AppHandle,
    policies: RuntimePolicies,
    cfg: NativeHookConfig,
) {
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        ICoreWebView2Controller2, ICoreWebView2Settings2, ICoreWebView2_13, ICoreWebView2_4,
        ICoreWebView2_8, COREWEBVIEW2_COLOR, COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN,
        COREWEBVIEW2_PERMISSION_KIND_CAMERA, COREWEBVIEW2_PERMISSION_KIND_CLIPBOARD_READ,
        COREWEBVIEW2_PERMISSION_KIND_MICROPHONE, COREWEBVIEW2_PERMISSION_KIND_NOTIFICATIONS,
        COREWEBVIEW2_PERMISSION_STATE_ALLOW, COREWEBVIEW2_PERMISSION_STATE_DEFAULT,
        COREWEBVIEW2_PERMISSION_STATE_DENY, COREWEBVIEW2_PREFERRED_COLOR_SCHEME_AUTO,
        COREWEBVIEW2_PREFERRED_COLOR_SCHEME_DARK, COREWEBVIEW2_PREFERRED_COLOR_SCHEME_LIGHT,
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL,
    };
    use webview2_com::{
        take_pwstr, AcceleratorKeyPressedEventHandler, DocumentTitleChangedEventHandler,
        DownloadStartingEventHandler, PermissionRequestedEventHandler, SourceChangedEventHandler,
        WebMessageReceivedEventHandler, WebResourceRequestedEventHandler,
    };
    use windows::core::{w, Interface, HSTRING, PWSTR};
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        GetKeyState, VK_ADD, VK_CONTROL, VK_MENU, VK_OEM_COMMA, VK_OEM_MINUS, VK_OEM_PLUS,
        VK_SHIFT, VK_SUBTRACT,
    };

    let _ = webview.with_webview(move |platform_wv| unsafe {
        let controller = platform_wv.controller();
        let env = platform_wv.environment();

        // 0. Ensure an opaque DirectComposition background on child service WebViews so a
        //    cold-boot / GPU-driver-init race can never leave the surface alpha-transparent
        //    (visible mouse tooltips over Trelli's blank shell background).
        if let Ok(ctrl2) = controller.cast::<ICoreWebView2Controller2>() {
            let is_light = matches!(cfg.dark_mode.as_str(), "native-light" | "force-light");
            let bg = if is_light {
                COREWEBVIEW2_COLOR {
                    A: 255,
                    R: 255,
                    G: 255,
                    B: 255,
                }
            } else {
                COREWEBVIEW2_COLOR {
                    A: 255,
                    R: 11,
                    G: 15,
                    B: 23,
                }
            };
            let _ = ctrl2.SetDefaultBackgroundColor(bg);
        }
        let _ = controller.NotifyParentWindowPositionChanged();

        // 1. Native keyboard shortcuts even when child webview has focus
        let mut key_token = 0i64;
        let key_app = app.clone();
        let key_handler =
            AcceleratorKeyPressedEventHandler::create(Box::new(move |_sender, args| {
                let Some(args) = args else {
                    return Ok(());
                };

                let mut kind = Default::default();
                if args.KeyEventKind(&mut kind).is_err()
                    || kind != COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN
                {
                    return Ok(());
                }

                let ctrl_down = GetKeyState(VK_CONTROL.0 as i32) < 0;
                let alt_down = GetKeyState(VK_MENU.0 as i32) < 0;
                let shift_down = GetKeyState(VK_SHIFT.0 as i32) < 0;
                if !ctrl_down || alt_down || shift_down {
                    return Ok(());
                }

                let mut vk = 0u32;
                if args.VirtualKey(&mut vk).is_err() {
                    return Ok(());
                }

                let shortcut: Option<String> = match vk {
                    0x31..=0x39 => Some(format!("switch:{}", vk - 0x31)),
                    0x30 => Some("zoom:reset".to_string()),
                    0x4B => Some("quick-switcher".to_string()), // Ctrl+K
                    0x52 => Some("reload".to_string()),         // Ctrl+R
                    0x4E => Some("add".to_string()),            // Ctrl+N
                    0x55 => Some("next-unread".to_string()),    // Ctrl+U
                    v if v == VK_OEM_COMMA.0 as u32 => Some("settings".to_string()),
                    v if v == VK_OEM_PLUS.0 as u32 || v == VK_ADD.0 as u32 => {
                        Some("zoom:in".to_string())
                    }
                    v if v == VK_OEM_MINUS.0 as u32 || v == VK_SUBTRACT.0 as u32 => {
                        Some("zoom:out".to_string())
                    }
                    _ => None,
                };

                if let Some(action) = shortcut {
                    let _ = key_app.emit("trelli://shortcut", action);
                    let _ = args.SetHandled(true);
                }

                Ok(())
            }));
        let _ = controller.add_AcceleratorKeyPressed(&key_handler, &mut key_token);

        if let Ok(core) = controller.CoreWebView2() {
            // 1b. Per-Service Custom User-Agent (ICoreWebView2Settings2::SetUserAgent)
            if let Some(ref ua) = cfg.custom_user_agent {
                if !ua.trim().is_empty() {
                    if let Ok(settings) = core.Settings() {
                        if let Ok(settings2) = settings.cast::<ICoreWebView2Settings2>() {
                            let _ = settings2.SetUserAgent(&HSTRING::from(ua.trim()));
                        }
                    }
                }
            }

            // 2. Native WebView2 Preferred Color Scheme — ONLY set on isolated profiles so
            //    per-service changes never overwrite the shared profile for other services!
            //    Shared-profile services use per-webview CSS color-scheme + matchMedia shim.
            if cfg.isolated_profile {
                if let Ok(core13) = core.cast::<ICoreWebView2_13>() {
                    if let Ok(profile) = core13.Profile() {
                        let scheme = match cfg.dark_mode.as_str() {
                            "native-dark" | "force-dark" => {
                                COREWEBVIEW2_PREFERRED_COLOR_SCHEME_DARK
                            }
                            "native-light" | "force-light" => {
                                COREWEBVIEW2_PREFERRED_COLOR_SCHEME_LIGHT
                            }
                            _ => COREWEBVIEW2_PREFERRED_COLOR_SCHEME_AUTO,
                        };
                        let _ = profile.SetPreferredColorScheme(scheme);
                    }
                }
            }

            // 3. Native Network-Layer EasyList / ABP Ad & Tracker Blocker
            let adblocker = policies.adblocker.clone();
            let ad_origin = cfg.service_origin.clone();
            let _ =
                core.AddWebResourceRequestedFilter(w!("*"), COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL);
            let mut req_token = 0i64;
            let req_handler =
                WebResourceRequestedEventHandler::create(Box::new(move |_sender, args| {
                    let Some(args) = args else {
                        return Ok(());
                    };
                    if !adblocker.is_enabled() {
                        return Ok(());
                    }
                    if let Ok(req) = args.Request() {
                        let mut uri_ptr = PWSTR::null();
                        if req.Uri(&mut uri_ptr).is_ok() {
                            let uri = take_pwstr(uri_ptr);
                            if adblocker.should_block_request(&uri, ad_origin.as_deref()) {
                                adblocker.record_block();
                                if let Ok(resp) =
                                    env.CreateWebResourceResponse(None, 403, w!("Blocked"), w!(""))
                                {
                                    let _ = args.SetResponse(&resp);
                                }
                            }
                        }
                    }
                    Ok(())
                }));
            let _ = core.add_WebResourceRequested(&req_handler, &mut req_token);

            // 4. Event-Driven Unread Badge Detection via DocumentTitleChanged (0% polling)
            let mut title_token = 0i64;
            let title_app = app.clone();
            let title_svc_id = cfg.service_id.clone();
            let title_handler =
                DocumentTitleChangedEventHandler::create(Box::new(move |sender, _args| {
                    if let Some(wv_core) = sender {
                        let mut ptr = PWSTR::null();
                        if wv_core.DocumentTitle(&mut ptr).is_ok() {
                            let title = take_pwstr(ptr);
                            let count = crate::notifications::parse_unread_from_title(&title);
                            crate::on_service_unread(&title_app, &title_svc_id, count);
                        }
                    }
                    Ok(())
                }));
            let _ = core.add_DocumentTitleChanged(&title_handler, &mut title_token);

            // 5. Origin-Scoped Mic, Camera, Clipboard & Native Windows Notifications Permissions
            let allow_media_calls = policies.allow_media_calls.clone();
            let notif_map = policies.desktop_notifications.clone();
            let perms_map = policies.service_permissions.clone();
            let perm_svc_id = cfg.service_id.clone();
            let perm_svc_origin = cfg.service_origin.clone();
            let perm_app = app.clone();
            let mut perm_token = 0i64;
            let perm_handler =
                PermissionRequestedEventHandler::create(Box::new(move |_sender, args| {
                    let Some(args) = args else {
                        return Ok(());
                    };
                    let mut kind = Default::default();
                    if args.PermissionKind(&mut kind).is_ok() {
                        let kind_name = if kind == COREWEBVIEW2_PERMISSION_KIND_NOTIFICATIONS {
                            Some("notifications")
                        } else if kind == COREWEBVIEW2_PERMISSION_KIND_MICROPHONE {
                            Some("microphone")
                        } else if kind == COREWEBVIEW2_PERMISSION_KIND_CAMERA {
                            Some("camera")
                        } else if kind == COREWEBVIEW2_PERMISSION_KIND_CLIPBOARD_READ {
                            Some("clipboardRead")
                        } else {
                            None
                        };

                        if let Some(kname) = kind_name {
                            let mut uri_ptr = PWSTR::null();
                            let req_origin = if args.Uri(&mut uri_ptr).is_ok() {
                                normalized_origin(&take_pwstr(uri_ptr))
                            } else {
                                None
                            };
                            let notif_enabled = notif_map
                                .read()
                                .ok()
                                .and_then(|m| m.get(&perm_svc_id).copied())
                                .unwrap_or(true);
                            let svc_perms = perms_map
                                .read()
                                .ok()
                                .and_then(|m| m.get(&perm_svc_id).cloned())
                                .unwrap_or_default();
                            let decision = resolve_permission_decision(
                                perm_svc_origin.as_deref(),
                                req_origin.as_deref(),
                                kname,
                                allow_media_calls.load(Ordering::Relaxed),
                                &svc_perms,
                                notif_enabled,
                            );
                            let state = match decision {
                                PermissionDecision::Allow => COREWEBVIEW2_PERMISSION_STATE_ALLOW,
                                PermissionDecision::Deny => COREWEBVIEW2_PERMISSION_STATE_DENY,
                                PermissionDecision::Ask => COREWEBVIEW2_PERMISSION_STATE_DEFAULT,
                            };
                            let _ = args.SetState(state);
                            if let Some(origin) = req_origin {
                                let decision_str = match decision {
                                    PermissionDecision::Allow => "allow",
                                    PermissionDecision::Deny => "deny",
                                    PermissionDecision::Ask => "ask",
                                };
                                let _ = perm_app.emit(
                                    "trelli://permission-request",
                                    serde_json::json!({
                                        "serviceId": perm_svc_id,
                                        "origin": origin,
                                        "kind": kname,
                                        "decision": decision_str,
                                    }),
                                );
                            }
                        }
                    }
                    Ok(())
                }));
            let _ = core.add_PermissionRequested(&perm_handler, &mut perm_token);

            // 6. Custom Download Directory routing (auto-creates directory if missing)
            if let Ok(core4) = core.cast::<ICoreWebView2_4>() {
                let dl_dir_lock = policies.download_dir.clone();
                let mut dl_token = 0i64;
                let dl_handler =
                    DownloadStartingEventHandler::create(Box::new(move |_sender, args| {
                        let Some(args) = args else {
                            return Ok(());
                        };
                        let custom_dir = dl_dir_lock
                            .read()
                            .ok()
                            .and_then(|g| g.clone())
                            .filter(|s| !s.trim().is_empty());
                        if let Some(dir) = custom_dir {
                            let target_dir = Path::new(&dir);
                            let _ = std::fs::create_dir_all(target_dir);
                            if target_dir.is_dir() {
                                let mut orig_ptr = PWSTR::null();
                                if args.ResultFilePath(&mut orig_ptr).is_ok() {
                                    let orig = take_pwstr(orig_ptr);
                                    if let Some(fname) = Path::new(&orig).file_name() {
                                        let dest = target_dir.join(fname);
                                        let wide = HSTRING::from(dest.as_os_str());
                                        let _ = args.SetResultFilePath(&wide);
                                    }
                                }
                            }
                        }
                        Ok(())
                    }));
                let _ = core4.add_DownloadStarting(&dl_handler, &mut dl_token);
            }

            // 7. Per-Tab Audio Mute (ICoreWebView2_8::SetIsMuted)
            if cfg.audio_muted {
                if let Ok(core8) = core.cast::<ICoreWebView2_8>() {
                    let _ = core8.SetIsMuted(true);
                }
            }

            // 8. Live Address Bar URL sync (SourceChanged)
            let mut src_token = 0i64;
            let src_app = app.clone();
            let src_svc_id = cfg.service_id.clone();
            let src_handler = SourceChangedEventHandler::create(Box::new(move |sender, _args| {
                if let Some(wv_core) = sender {
                    let mut ptr = PWSTR::null();
                    if wv_core.Source(&mut ptr).is_ok() {
                        let url = take_pwstr(ptr);
                        let _ = src_app.emit(
                            "trelli://service-url",
                            serde_json::json!({ "id": src_svc_id, "url": url }),
                        );
                    }
                }
                Ok(())
            }));
            let _ = core.add_SourceChanged(&src_handler, &mut src_token);

            // 9. Authenticated WebMessage bridge:
            //    - Notification click restores Trelli & jumps to that service/chat
            //    - External link click/window.open opens directly in default browser (or link rule)
            let mut msg_token = 0i64;
            let msg_app = app.clone();
            let msg_svc_id = cfg.service_id;
            let msg_rules = policies.link_rules.clone();
            let expected_token = format!("__trelli_notif_click__:{}", cfg.notif_nonce);
            let expected_link_prefix = format!("__trelli_open_ext__:{}:", cfg.notif_nonce);
            let msg_handler =
                WebMessageReceivedEventHandler::create(Box::new(move |_sender, args| {
                    if let Some(args) = args {
                        let mut ptr = PWSTR::null();
                        if args.TryGetWebMessageAsString(&mut ptr).is_ok() {
                            let msg = take_pwstr(ptr);
                            if msg == expected_token {
                                crate::focus_service_from_notification(&msg_app, &msg_svc_id);
                            } else if let Some(raw_url) = msg.strip_prefix(&expected_link_prefix) {
                                if let Ok(parsed) = validate_http_url(raw_url) {
                                    if let Ok(rules) = msg_rules.read() {
                                        if let Some(rule) = match_link_rule(&parsed, &rules) {
                                            if rule.action == "in-app" {
                                                if let Some(wv) =
                                                    msg_app.get_webview(&service_label(&msg_svc_id))
                                                {
                                                    let _ = wv.navigate(parsed);
                                                }
                                                return Ok(());
                                            }
                                            open_with_rule(&parsed, &rule);
                                            return Ok(());
                                        }
                                    }
                                    open_external_clean_async(parsed.as_str());
                                }
                            }
                        }
                    }
                    Ok(())
                }));
            let _ = core.add_WebMessageReceived(&msg_handler, &mut msg_token);
        }
    });
}

#[cfg(not(windows))]
fn attach_native_hooks(
    _webview: &tauri::Webview,
    _app: AppHandle,
    _policies: RuntimePolicies,
    _cfg: NativeHookConfig,
) {
}

#[cfg(windows)]
fn attach_popup_media_hooks(
    win: &tauri::WebviewWindow,
    policies: RuntimePolicies,
    service_id: String,
    service_base: String,
) {
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        ICoreWebView2Controller2, COREWEBVIEW2_COLOR, COREWEBVIEW2_PERMISSION_KIND_CAMERA,
        COREWEBVIEW2_PERMISSION_KIND_CLIPBOARD_READ, COREWEBVIEW2_PERMISSION_KIND_MICROPHONE,
        COREWEBVIEW2_PERMISSION_KIND_NOTIFICATIONS, COREWEBVIEW2_PERMISSION_STATE_ALLOW,
        COREWEBVIEW2_PERMISSION_STATE_DEFAULT, COREWEBVIEW2_PERMISSION_STATE_DENY,
    };
    use webview2_com::{take_pwstr, PermissionRequestedEventHandler};
    use windows::core::{Interface, PWSTR};

    let _ = win.with_webview(move |platform_wv| unsafe {
        let controller = platform_wv.controller();
        if let Ok(ctrl2) = controller.cast::<ICoreWebView2Controller2>() {
            let _ = ctrl2.SetDefaultBackgroundColor(COREWEBVIEW2_COLOR {
                A: 255,
                R: 17,
                G: 19,
                B: 24,
            });
        }
        let _ = controller.NotifyParentWindowPositionChanged();

        if let Ok(core) = controller.CoreWebView2() {
            let allow_media = policies.allow_media_calls.clone();
            let perms_map = policies.service_permissions.clone();
            let svc_id = service_id.clone();
            let svc_base = service_base.clone();
            let mut perm_token = 0i64;
            let perm_handler =
                PermissionRequestedEventHandler::create(Box::new(move |_sender, args| {
                    let Some(args) = args else {
                        return Ok(());
                    };
                    let mut kind = Default::default();
                    if args.PermissionKind(&mut kind).is_ok() {
                        let is_media = kind == COREWEBVIEW2_PERMISSION_KIND_MICROPHONE
                            || kind == COREWEBVIEW2_PERMISSION_KIND_CAMERA;
                        let is_clip = kind == COREWEBVIEW2_PERMISSION_KIND_CLIPBOARD_READ;
                        let is_notif = kind == COREWEBVIEW2_PERMISSION_KIND_NOTIFICATIONS;
                        if is_media || is_clip || is_notif {
                            let mut uri_ptr = PWSTR::null();
                            let host_ok = if args.Uri(&mut uri_ptr).is_ok() {
                                let uri = take_pwstr(uri_ptr);
                                Url::parse(&uri)
                                    .ok()
                                    .and_then(|u| u.host_str().map(|h| h.to_ascii_lowercase()))
                                    .map(|h| is_auth_or_companion_host(&h, &svc_base))
                                    .unwrap_or(false)
                            } else {
                                false
                            };
                            let svc_perms = perms_map
                                .read()
                                .ok()
                                .and_then(|m| m.get(&svc_id).cloned())
                                .unwrap_or_default();
                            let explicit = if kind == COREWEBVIEW2_PERMISSION_KIND_MICROPHONE {
                                svc_perms.microphone.as_str()
                            } else if kind == COREWEBVIEW2_PERMISSION_KIND_CAMERA {
                                svc_perms.camera.as_str()
                            } else if is_clip {
                                svc_perms.clipboard_read.as_str()
                            } else {
                                svc_perms.notifications.as_str()
                            };
                            let state = if explicit == "deny" {
                                COREWEBVIEW2_PERMISSION_STATE_DENY
                            } else if host_ok && is_media && allow_media.load(Ordering::Relaxed) {
                                // Video/voice call popups (e.g. Messenger groupcall, WhatsApp/Teams call)
                                // auto-grant camera & mic when global media calls are enabled and not denied.
                                COREWEBVIEW2_PERMISSION_STATE_ALLOW
                            } else if host_ok && explicit == "allow" {
                                COREWEBVIEW2_PERMISSION_STATE_ALLOW
                            } else {
                                COREWEBVIEW2_PERMISSION_STATE_DEFAULT
                            };
                            let _ = args.SetState(state);
                        }
                    }
                    Ok(())
                }));
            let _ = core.add_PermissionRequested(&perm_handler, &mut perm_token);
        }
    });
}

#[cfg(not(windows))]
fn attach_popup_media_hooks(
    _win: &tauri::WebviewWindow,
    _policies: RuntimePolicies,
    _service_id: String,
    _service_base: String,
) {
}

pub fn ensure_service_webview(
    app: &AppHandle,
    service: &ServiceInstance,
    layout: &LayoutMetrics,
    policies: &RuntimePolicies,
    open_external_in_browser: bool,
    visible: bool,
) -> Result<(), String> {
    let label = service_label(&service.id);
    let (pos, size) = content_bounds(app, layout)?;

    if let Some(existing) = app.get_webview(&label) {
        let _ = existing.set_position(pos);
        let _ = existing.set_size(size);
        let _ = existing.set_zoom(service.zoom_factor.clamp(0.5, 2.0));
        if visible {
            let _ = existing.show();
            let _ = existing.set_focus();
        } else {
            let _ = existing.hide();
        }
        return Ok(());
    }

    let parsed_url =
        Url::parse(&service.url).map_err(|e| format!("Invalid URL '{}': {e}", service.url))?;
    let service_base = parsed_url.host_str().map(base_domain).unwrap_or_default();

    let data_dir = service_data_dir(app, service)?;
    let window = app
        .get_window("main")
        .ok_or_else(|| "Main window not found".to_string())?;

    let nav_base = service_base.clone();
    let nav_rules = policies.link_rules.clone();
    let popup_base = service_base;
    let popup_rules = policies.link_rules.clone();
    let popup_policies = policies.clone();
    let popup_service_id = service.id.clone();
    let popup_service_name = service.name.clone();
    let popup_app = app.clone();
    let popup_label = label.clone();
    let mic_pref = policies
        .preferred_mic_id
        .read()
        .ok()
        .and_then(|g| g.clone());
    let cam_pref = policies
        .preferred_cam_id
        .read()
        .ok()
        .and_then(|g| g.clone());
    let spk_pref = policies
        .preferred_speaker_id
        .read()
        .ok()
        .and_then(|g| g.clone());
    let notif_nonce = Uuid::new_v4().to_string();
    let init_script = service_init_script(&InitScriptConfig {
        dark_mode: &service.dark_mode,
        spellcheck: policies.spellcheck_enabled.load(Ordering::Relaxed),
        mic_id: mic_pref.as_deref(),
        cam_id: cam_pref.as_deref(),
        speaker_id: spk_pref.as_deref(),
        custom_css: service.custom_css.as_deref(),
        desktop_notifications: service.desktop_notifications && !service.muted,
        notif_nonce: &notif_nonce,
        perm_mic: &service.permissions.microphone,
        perm_cam: &service.permissions.camera,
        open_external_in_browser,
    });

    let mut builder = WebviewBuilder::new(&label, WebviewUrl::External(parsed_url))
        .data_directory(data_dir)
        .disable_drag_drop_handler()
        .initialization_script(&init_script);
    if let Some(ref proxy) = service.proxy_server {
        if !proxy.trim().is_empty() {
            builder = builder.additional_browser_args(&format!("--proxy-server={}", proxy.trim()));
        }
    }
    let builder = builder
        .on_navigation(move |url| {
            if let Ok(rules) = nav_rules.read() {
                if let Some(rule) = match_link_rule(url, &rules) {
                    if rule.action == "in-app" {
                        return true;
                    }
                    open_with_rule(url, &rule);
                    return false;
                }
            }
            if !open_external_in_browser || should_keep_in_webview(url, &nav_base) {
                matches!(url.scheme(), "http" | "https" | "about" | "blob")
            } else {
                open_external_clean_async(url.as_str());
                false
            }
        })
        .on_new_window(move |url, features| {
            if let Ok(rules) = popup_rules.read() {
                if let Some(rule) = match_link_rule(&url, &rules) {
                    if rule.action == "in-app" {
                        if let Some(wv) = popup_app.get_webview(&popup_label) {
                            let _ = wv.navigate(url);
                        }
                        return NewWindowResponse::Deny;
                    }
                    open_with_rule(&url, &rule);
                    return NewWindowResponse::Deny;
                }
            }

            if should_keep_in_webview(&url, &popup_base) {
                let is_about_blank = url.scheme() == "about";
                let is_call_popup = url.path().to_ascii_lowercase().contains("call")
                    || url.path().to_ascii_lowercase().contains("groupcall")
                    || url.path().to_ascii_lowercase().contains("rtc");
                let is_oauth_or_call_popup = is_about_blank
                    || is_call_popup
                    || url
                        .host_str()
                        .map(|h| {
                            let l = h.to_ascii_lowercase();
                            (l.starts_with("accounts.") && is_google_domain(&l))
                                || host_matches(&l, "login.microsoftonline.com")
                                || host_matches(&l, "login.microsoft.com")
                                || host_matches(&l, "login.live.com")
                                || host_matches(&l, "appleid.apple.com")
                                || host_matches(&l, "auth.openai.com")
                                || (popup_base == "messenger.com"
                                    && host_matches(&l, "facebook.com"))
                        })
                        .unwrap_or(false);

                if is_oauth_or_call_popup {
                    // Use a real managed Tauri WebviewWindow linked via window_features(features)
                    // so call popups (e.g. Messenger video calls) preserve window.opener, get an
                    // opaque DirectComposition background, and have camera/mic PermissionRequested hooked!
                    if let Ok(blank) = "about:blank".parse::<Url>() {
                        let win_label = format!("popup-{}", Uuid::new_v4());
                        let title = if is_call_popup {
                            format!("{} Call — Trelli", popup_service_name)
                        } else {
                            format!("{} — Trelli", popup_service_name)
                        };
                        if let Ok(win) = WebviewWindowBuilder::new(
                            &popup_app,
                            &win_label,
                            WebviewUrl::External(blank),
                        )
                        .title(title)
                        .inner_size(980.0, 680.0)
                        .min_inner_size(420.0, 360.0)
                        .window_features(features)
                        .build()
                        {
                            attach_popup_media_hooks(
                                &win,
                                popup_policies.clone(),
                                popup_service_id.clone(),
                                popup_base.clone(),
                            );
                            return NewWindowResponse::Create { window: win };
                        }
                    }
                    return NewWindowResponse::Allow;
                }

                if let Some(wv) = popup_app.get_webview(&popup_label) {
                    let _ = wv.navigate(url);
                }
                return NewWindowResponse::Deny;
            }

            if !open_external_in_browser {
                if matches!(url.scheme(), "http" | "https") {
                    NewWindowResponse::Allow
                } else {
                    NewWindowResponse::Deny
                }
            } else {
                open_external_clean_async(url.as_str());
                NewWindowResponse::Deny
            }
        });

    let webview = window
        .add_child(builder, pos, size)
        .map_err(|e| format!("Failed to create child webview for '{}': {e}", service.name))?;

    let _ = webview.set_zoom(service.zoom_factor.clamp(0.5, 2.0));
    attach_native_hooks(
        &webview,
        app.clone(),
        policies.clone(),
        NativeHookConfig {
            service_id: service.id.clone(),
            service_origin: normalized_origin(&service.url),
            dark_mode: service.dark_mode.clone(),
            audio_muted: service.audio_muted,
            isolated_profile: service.isolated_profile,
            notif_nonce,
            custom_user_agent: service.custom_user_agent.clone(),
        },
    );

    apply_memory_target(&webview, !visible);
    if visible {
        let _ = webview.show();
        let _ = webview.set_focus();
    } else {
        let _ = webview.hide();
    }

    Ok(())
}

pub fn apply_spellcheck_all(app: &AppHandle, services: &[ServiceInstance], enabled: bool) {
    let js = format!("window.__trelliSetSpellcheck && window.__trelliSetSpellcheck({enabled});");
    for svc in services {
        if let Some(wv) = app.get_webview(&service_label(&svc.id)) {
            let _ = wv.eval(&js);
        }
    }
}

pub fn apply_media_prefs_all(
    app: &AppHandle,
    services: &[ServiceInstance],
    mic: Option<&str>,
    cam: Option<&str>,
    speaker: Option<&str>,
) {
    let m = serde_json::to_string(&mic).unwrap_or_else(|_| "null".into());
    let c = serde_json::to_string(&cam).unwrap_or_else(|_| "null".into());
    let s = serde_json::to_string(&speaker).unwrap_or_else(|_| "null".into());
    let js =
        format!("window.__trelliSetMediaPrefs && window.__trelliSetMediaPrefs({m}, {c}, {s});");
    for svc in services {
        if let Some(wv) = app.get_webview(&service_label(&svc.id)) {
            let _ = wv.eval(&js);
        }
    }
}

pub fn apply_service_audio_mute(app: &AppHandle, service_id: &str, muted: bool) {
    if let Some(wv) = app.get_webview(&service_label(service_id)) {
        apply_webview_audio_mute(&wv, muted);
    }
}

pub fn apply_service_desktop_notifications(app: &AppHandle, service_id: &str, enabled: bool) {
    if let Some(wv) = app.get_webview(&service_label(service_id)) {
        let _ = wv.eval(format!(
            "window.__trelliSetDesktopNotifications && window.__trelliSetDesktopNotifications({enabled});"
        ));
    }
}

pub fn apply_service_media_permissions(
    app: &AppHandle,
    service_id: &str,
    perms: &ServicePermissions,
) {
    if let Some(wv) = app.get_webview(&service_label(service_id)) {
        let mic = serde_json::to_string(&perms.microphone).unwrap_or_else(|_| "\"ask\"".into());
        let cam = serde_json::to_string(&perms.camera).unwrap_or_else(|_| "\"ask\"".into());
        let _ = wv.eval(format!(
            "window.__trelliEnforceMediaPermissions && window.__trelliEnforceMediaPermissions({mic}, {cam});"
        ));
    }
}

pub fn set_all_memory_target_low(app: &AppHandle, services: &[ServiceInstance], low: bool) {
    for svc in services {
        if let Some(wv) = app.get_webview(&service_label(&svc.id)) {
            apply_memory_target(&wv, low);
        }
    }
}

pub fn apply_service_dark_mode(
    app: &AppHandle,
    service_id: &str,
    dark_mode: &str,
    isolated_profile: bool,
) {
    if let Some(wv) = app.get_webview(&service_label(service_id)) {
        if isolated_profile {
            apply_preferred_color_scheme(&wv, dark_mode);
        }
        let mode_json = serde_json::to_string(dark_mode).unwrap_or_else(|_| "\"system\"".into());
        let force_dark = dark_mode == "force-dark";
        let force_light = dark_mode == "force-light";
        let _ = wv.eval(format!(
            "window.__trelliSetColorScheme && window.__trelliSetColorScheme({mode_json}); window.__trelliSetForceDark && window.__trelliSetForceDark({force_dark}); window.__trelliSetForceLight && window.__trelliSetForceLight({force_light});"
        ));
    }
}

pub fn apply_service_custom_css(app: &AppHandle, service_id: &str, css: Option<&str>) {
    if let Some(wv) = app.get_webview(&service_label(service_id)) {
        let css_json = serde_json::to_string(&css.unwrap_or("")).unwrap_or_else(|_| "\"\"".into());
        let _ = wv.eval(format!(
            "window.__trelliSetCustomCss && window.__trelliSetCustomCss({css_json});"
        ));
    }
}

#[allow(clippy::too_many_arguments)]
pub fn sync_visibility(
    app: &AppHandle,
    services: &[ServiceInstance],
    active_service_id: Option<&str>,
    split_service_id: Option<&str>,
    sleeping_ids: &std::collections::HashSet<String>,
    overlay_open: bool,
    layout: &LayoutMetrics,
    policies: &RuntimePolicies,
    open_external_in_browser: bool,
) {
    let bounds = content_bounds(app, layout).ok();
    let effective_split = split_service_id.filter(|sid| {
        Some(*sid) != active_service_id
            && !sleeping_ids.contains(*sid)
            && services.iter().any(|s| s.id == *sid)
    });
    let split_pair = bounds.map(|(p, s)| compute_split_bounds(p, s, layout.split_ratio));

    for svc in services {
        if app.get_webview_window(&popout_label(&svc.id)).is_some() {
            // Service is popped out into its own floating window; keep embedded child closed.
            close_service_webview(app, &svc.id);
            continue;
        }
        let label = service_label(&svc.id);
        let is_sleeping = sleeping_ids.contains(&svc.id);
        let is_primary =
            !overlay_open && !is_sleeping && active_service_id == Some(svc.id.as_str());
        let is_secondary =
            !overlay_open && !is_sleeping && effective_split == Some(svc.id.as_str());
        let target_bounds = if is_primary && effective_split.is_some() {
            split_pair.map(|(l, _)| l)
        } else if is_secondary {
            split_pair.map(|(_, r)| r)
        } else {
            bounds
        };

        if let Some(wv) = app.get_webview(&label) {
            if is_sleeping {
                let _ = wv.hide();
                continue;
            }
            if let Some((pos, size)) = target_bounds {
                let _ = wv.set_position(pos);
                let _ = wv.set_size(size);
            }
            if is_primary || is_secondary {
                resume_service_webview(app, &svc.id);
                apply_memory_target(&wv, false);
                let _ = wv.show();
                poke_webview_compositor(&wv);
                if is_primary {
                    let _ = wv.set_focus();
                }
            } else {
                let _ = wv.hide();
                apply_memory_target(&wv, true);
            }
        } else if is_primary || is_secondary {
            let _ =
                ensure_service_webview(app, svc, layout, policies, open_external_in_browser, true);
            if let (Some(wv), Some((pos, size))) = (app.get_webview(&label), target_bounds) {
                let _ = wv.set_position(pos);
                let _ = wv.set_size(size);
            }
        }
    }
}

pub fn resize_all(
    app: &AppHandle,
    services: &[ServiceInstance],
    active_service_id: Option<&str>,
    split_service_id: Option<&str>,
    layout: &LayoutMetrics,
) {
    let Ok((pos, size)) = content_bounds(app, layout) else {
        return;
    };
    let effective_split = split_service_id
        .filter(|sid| Some(*sid) != active_service_id && services.iter().any(|s| s.id == *sid));
    let (left, right) = compute_split_bounds(pos, size, layout.split_ratio);

    for svc in services {
        if let Some(wv) = app.get_webview(&service_label(&svc.id)) {
            let (p, s) = if effective_split.is_some() && active_service_id == Some(svc.id.as_str())
            {
                left
            } else if effective_split == Some(svc.id.as_str()) {
                right
            } else {
                (pos, size)
            };
            let _ = wv.set_position(p);
            let _ = wv.set_size(s);
            if active_service_id == Some(svc.id.as_str())
                || effective_split == Some(svc.id.as_str())
            {
                poke_webview_compositor(&wv);
            }
        }
    }
}

/// Nudges WebView2's DirectComposition controller (`NotifyParentWindowPositionChanged` +
/// `SetIsVisible(true)`) so child surfaces always paint reliably after cold Windows boot,
/// tray restore, or display/GPU wake.
#[cfg(windows)]
pub fn poke_webview_compositor(webview: &tauri::Webview) {
    let _ = webview.with_webview(|platform_wv| unsafe {
        let ctrl = platform_wv.controller();
        let _ = ctrl.SetIsVisible(true);
        let _ = ctrl.NotifyParentWindowPositionChanged();
    });
}

#[cfg(not(windows))]
pub fn poke_webview_compositor(_webview: &tauri::Webview) {}

pub fn set_service_zoom_webview(
    app: &AppHandle,
    service_id: &str,
    zoom: f64,
) -> Result<(), String> {
    if let Some(wv) = app.get_webview(&service_label(service_id)) {
        wv.set_zoom(zoom.clamp(0.5, 2.0))
            .map_err(|e| format!("Failed to set zoom: {e}"))?;
    }
    Ok(())
}

pub fn close_service_webview(app: &AppHandle, service_id: &str) {
    if let Some(wv) = app.get_webview(&service_label(service_id)) {
        let _ = wv.close();
    }
}

pub fn navigate_service_history(app: &AppHandle, service_id: &str, direction: &str) {
    if let Some(wv) = app.get_webview(&service_label(service_id)) {
        let js = if direction == "back" {
            "history.back();"
        } else {
            "history.forward();"
        };
        let _ = wv.eval(js);
    }
}

pub fn reload_service_webview(app: &AppHandle, service_id: &str) -> Result<(), String> {
    let label = service_label(service_id);
    if let Some(wv) = app.get_webview(&label) {
        wv.reload()
            .map_err(|e| format!("Failed to reload webview: {e}"))?;
    }
    Ok(())
}

pub const ISLAND_WINDOW_LABEL: &str = "island";

#[cfg(windows)]
fn attach_island_owner(main_win: &tauri::Window, island_win: &tauri::WebviewWindow) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{SetWindowLongPtrW, GWLP_HWNDPARENT};
    if let (Ok(main_hwnd), Ok(island_hwnd)) = (main_win.hwnd(), island_win.hwnd()) {
        unsafe {
            let _ = SetWindowLongPtrW(HWND(island_hwnd.0), GWLP_HWNDPARENT, main_hwnd.0 as isize);
        }
    }
}

#[cfg(not(windows))]
fn attach_island_owner(_main_win: &tauri::Window, _island_win: &tauri::WebviewWindow) {}

/// Synchronizes the true transparent floating Dynamic Notch overlay window above full-bleed webpages.
/// Closed immediately when not in `floating-island` mode so it uses 0 MB RAM in all other layouts.
pub fn sync_island_window(
    app: &AppHandle,
    layout: &LayoutMetrics,
    island_offset_pct: f64,
    service_count: usize,
    overlay_open: bool,
) {
    if layout.layout_mode != "floating-island" {
        if let Some(island) = app.get_webview_window(ISLAND_WINDOW_LABEL) {
            let _ = island.close();
        }
        return;
    }

    let Some(main_win) = app.get_window("main") else {
        return;
    };
    let main_visible = main_win.is_visible().unwrap_or(false);
    let main_minimized = main_win.is_minimized().unwrap_or(false);

    let island = if let Some(existing) = app.get_webview_window(ISLAND_WINDOW_LABEL) {
        existing
    } else {
        let Ok(created) = WebviewWindowBuilder::new(
            app,
            ISLAND_WINDOW_LABEL,
            WebviewUrl::App("index.html?mode=island".into()),
        )
        .title("Trelli Notch")
        .transparent(true)
        .decorations(false)
        .shadow(false)
        .skip_taskbar(true)
        .resizable(false)
        .visible(false)
        .build() else {
            return;
        };
        attach_island_owner(&main_win, &created);
        created
    };

    if !main_visible || main_minimized || overlay_open {
        let _ = island.hide();
        return;
    }

    let Ok(phys_pos) = main_win.inner_position() else {
        return;
    };
    let Ok(phys_size) = main_win.inner_size() else {
        return;
    };
    let scale = main_win.scale_factor().unwrap_or(1.0);
    let logical_w = (phys_size.width as f64) / scale;

    let island_w =
        ((service_count as f64) * 40.0 + 244.0).clamp(260.0, (logical_w - 24.0).max(260.0));
    let island_h = 56.0;
    let max_x_logical = (logical_w - island_w).max(0.0);
    let offset_x_logical = max_x_logical * (island_offset_pct.clamp(0.0, 100.0) / 100.0);

    let phys_x = phys_pos.x + (offset_x_logical * scale).round() as i32;
    let phys_y = phys_pos.y
        + ((layout.titlebar_height + layout.address_bar_height + 6.0) * scale).round() as i32;

    let phys_w = (island_w * scale).round().max(1.0) as u32;
    let phys_h = (island_h * scale).round().max(1.0) as u32;

    // Position BEFORE sizing in Physical coordinates so mixed-DPI multi-monitor setups
    // never apply the wrong monitor's scale factor to the floating Dynamic Notch.
    let _ = island.set_position(PhysicalPosition::new(phys_x, phys_y));
    let _ = island.set_size(PhysicalSize::new(phys_w, phys_h));
    let _ = island.show();
}

/// Applies a custom User-Agent live to an existing embedded or popped-out service WebView.
#[cfg(windows)]
pub fn apply_service_user_agent(app: &AppHandle, service_id: &str, ua: Option<&str>) {
    use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2Settings2;
    use windows::core::{Interface, HSTRING};

    let ua_owned = ua.map(|s| s.trim().to_string()).unwrap_or_default();
    if let Some(wv) = app.get_webview(&service_label(service_id)) {
        let ua_str = ua_owned;
        let _ = wv.with_webview(move |platform_wv| unsafe {
            if let Ok(core) = platform_wv.controller().CoreWebView2() {
                if let Ok(settings) = core.Settings() {
                    if let Ok(settings2) = settings.cast::<ICoreWebView2Settings2>() {
                        let _ = settings2.SetUserAgent(&HSTRING::from(ua_str));
                    }
                }
            }
        });
    } else if let Some(win) = app.get_webview_window(&popout_label(service_id)) {
        let ua_str = ua_owned;
        let _ = win.with_webview(move |platform_wv| unsafe {
            if let Ok(core) = platform_wv.controller().CoreWebView2() {
                if let Ok(settings) = core.Settings() {
                    if let Ok(settings2) = settings.cast::<ICoreWebView2Settings2>() {
                        let _ = settings2.SetUserAgent(&HSTRING::from(ua_str));
                    }
                }
            }
        });
    }
}

#[cfg(not(windows))]
pub fn apply_service_user_agent(_app: &AppHandle, _service_id: &str, _ua: Option<&str>) {}

/// Non-blockingly refreshes the WebView2 renderer PID → active frame hostnames map
/// using `ICoreWebView2Environment13::GetProcessExtendedInfos` so per-service RAM
/// attribution uses exact Windows Private Working Set measurements with 0ms UI blocking.
#[cfg(windows)]
pub fn refresh_renderer_host_cache(
    app: &AppHandle,
    services: &[ServiceInstance],
    renderer_hosts: RendererHostCache,
) {
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        ICoreWebView2Environment13, COREWEBVIEW2_PROCESS_KIND_RENDERER,
    };
    use webview2_com::{take_pwstr, GetProcessExtendedInfosCompletedHandler};
    use windows::core::{Interface, PWSTR};

    // Collect one representative webview per distinct environment (shared + each isolated profile)
    let mut seen_shared = false;
    let mut targets: Vec<tauri::Webview> = Vec::new();
    for svc in services {
        if !svc.isolated_profile {
            if seen_shared {
                continue;
            }
            if let Some(wv) = app.get_webview(&service_label(&svc.id)) {
                seen_shared = true;
                targets.push(wv);
            }
        } else if let Some(wv) = app.get_webview(&service_label(&svc.id)) {
            targets.push(wv);
        }
    }

    if targets.is_empty() {
        if let Ok(mut g) = renderer_hosts.write() {
            g.clear();
        }
        return;
    }

    let accum: Arc<std::sync::Mutex<RendererHostList>> =
        Arc::new(std::sync::Mutex::new(Vec::new()));
    let remaining = Arc::new(std::sync::atomic::AtomicUsize::new(targets.len()));

    for wv in targets {
        let accum_c = accum.clone();
        let rem_c = remaining.clone();
        let dest_c = renderer_hosts.clone();
        let _ = wv.with_webview(move |platform_wv| unsafe {
            let env = platform_wv.environment();
            let Ok(env13) = env.cast::<ICoreWebView2Environment13>() else {
                if rem_c.fetch_sub(1, Ordering::AcqRel) == 1 {
                    if let (Ok(src), Ok(mut dst)) = (accum_c.lock(), dest_c.write()) {
                        *dst = src.clone();
                    }
                }
                return;
            };

            let accum_cb = accum_c.clone();
            let rem_cb = rem_c.clone();
            let dest_cb = dest_c.clone();
            let handler =
                GetProcessExtendedInfosCompletedHandler::create(Box::new(move |_hr, list| {
                    if let Some(list) = list {
                        let mut count = 0u32;
                        if list.Count(&mut count).is_ok() {
                            let mut batch: Vec<(u32, Vec<String>)> = Vec::new();
                            for i in 0..count {
                                let Ok(ext) = list.GetValueAtIndex(i) else {
                                    continue;
                                };
                                let Ok(info) = ext.ProcessInfo() else {
                                    continue;
                                };
                                let mut kind = Default::default();
                                if info.Kind(&mut kind).is_err()
                                    || kind != COREWEBVIEW2_PROCESS_KIND_RENDERER
                                {
                                    continue;
                                }
                                let mut pid = 0i32;
                                if info.ProcessId(&mut pid).is_err() || pid <= 0 {
                                    continue;
                                }
                                let mut hosts = Vec::new();
                                if let Ok(frames) = ext.AssociatedFrameInfos() {
                                    if let Ok(iter) = frames.GetIterator() {
                                        let mut has_current = windows::core::BOOL::from(false);
                                        while iter.HasCurrent(&mut has_current).is_ok()
                                            && has_current.as_bool()
                                        {
                                            if let Ok(frame) = iter.GetCurrent() {
                                                let mut ptr = PWSTR::null();
                                                if frame.Source(&mut ptr).is_ok() {
                                                    let src = take_pwstr(ptr);
                                                    if let Ok(u) = Url::parse(&src) {
                                                        if let Some(h) = u.host_str() {
                                                            hosts.push(h.to_ascii_lowercase());
                                                        }
                                                    }
                                                }
                                            }
                                            let mut moved = windows::core::BOOL::from(false);
                                            if iter.MoveNext(&mut moved).is_err()
                                                || !moved.as_bool()
                                            {
                                                break;
                                            }
                                        }
                                    }
                                }
                                if !hosts.is_empty() {
                                    batch.push((pid as u32, hosts));
                                }
                            }
                            if let Ok(mut guard) = accum_cb.lock() {
                                guard.extend(batch);
                            }
                        }
                    }
                    if rem_cb.fetch_sub(1, Ordering::AcqRel) == 1 {
                        if let (Ok(src), Ok(mut dst)) = (accum_cb.lock(), dest_cb.write()) {
                            *dst = src.clone();
                        }
                    }
                    Ok(())
                }));

            if env13.GetProcessExtendedInfos(&handler).is_err()
                && rem_c.fetch_sub(1, Ordering::AcqRel) == 1
            {
                if let (Ok(src), Ok(mut dst)) = (accum_c.lock(), dest_c.write()) {
                    *dst = src.clone();
                }
            }
        });
    }
}

#[cfg(not(windows))]
pub fn refresh_renderer_host_cache(
    _app: &AppHandle,
    _services: &[ServiceInstance],
    _renderer_hosts: Arc<RwLock<Vec<(u32, Vec<String>)>>>,
) {
}

/// Detaches a service into its own native floating Tauri window sharing the exact same
/// local WebView2 profile so logins stay intact while closing the embedded child to avoid
/// duplicate renderer RAM.
pub fn open_popout_service_window(
    app: &AppHandle,
    service: &ServiceInstance,
    policies: &RuntimePolicies,
    open_external_in_browser: bool,
) -> Result<(), String> {
    let label = popout_label(&service.id);
    if let Some(existing) = app.get_webview_window(&label) {
        let _ = existing.unminimize();
        let _ = existing.show();
        let _ = existing.set_focus();
        return Ok(());
    }

    // Close embedded child webview first so we never run two renderers for the same service.
    close_service_webview(app, &service.id);

    let parsed_url =
        Url::parse(&service.url).map_err(|e| format!("Invalid URL '{}': {e}", service.url))?;
    let service_base = parsed_url.host_str().map(base_domain).unwrap_or_default();
    let data_dir = service_data_dir(app, service)?;

    let nav_base = service_base.clone();
    let nav_rules = policies.link_rules.clone();
    let popup_base = service_base;
    let popup_rules = policies.link_rules.clone();
    let mic_pref = policies
        .preferred_mic_id
        .read()
        .ok()
        .and_then(|g| g.clone());
    let cam_pref = policies
        .preferred_cam_id
        .read()
        .ok()
        .and_then(|g| g.clone());
    let spk_pref = policies
        .preferred_speaker_id
        .read()
        .ok()
        .and_then(|g| g.clone());
    let notif_nonce = Uuid::new_v4().to_string();
    let init_script = service_init_script(&InitScriptConfig {
        dark_mode: &service.dark_mode,
        spellcheck: policies.spellcheck_enabled.load(Ordering::Relaxed),
        mic_id: mic_pref.as_deref(),
        cam_id: cam_pref.as_deref(),
        speaker_id: spk_pref.as_deref(),
        custom_css: service.custom_css.as_deref(),
        desktop_notifications: service.desktop_notifications && !service.muted,
        notif_nonce: &notif_nonce,
        perm_mic: &service.permissions.microphone,
        perm_cam: &service.permissions.camera,
        open_external_in_browser,
    });

    let mut builder = WebviewWindowBuilder::new(app, &label, WebviewUrl::External(parsed_url))
        .title(format!("{} — Trelli", service.name))
        .inner_size(1040.0, 740.0)
        .min_inner_size(420.0, 360.0)
        .center()
        .data_directory(data_dir)
        .disable_drag_drop_handler()
        .initialization_script(&init_script);

    if let Some(ref proxy) = service.proxy_server {
        if !proxy.trim().is_empty() {
            builder = builder.additional_browser_args(&format!("--proxy-server={}", proxy.trim()));
        }
    }

    let win = builder
        .on_navigation(move |url| {
            if let Ok(rules) = nav_rules.read() {
                if let Some(rule) = match_link_rule(url, &rules) {
                    if rule.action == "in-app" {
                        return true;
                    }
                    open_with_rule(url, &rule);
                    return false;
                }
            }
            if !open_external_in_browser || should_keep_in_webview(url, &nav_base) {
                matches!(url.scheme(), "http" | "https" | "about" | "blob")
            } else {
                open_external_clean_async(url.as_str());
                false
            }
        })
        .on_new_window(move |url, _features| {
            if let Ok(rules) = popup_rules.read() {
                if let Some(rule) = match_link_rule(&url, &rules) {
                    if rule.action == "in-app" {
                        return NewWindowResponse::Allow;
                    }
                    open_with_rule(&url, &rule);
                    return NewWindowResponse::Deny;
                }
            }
            if should_keep_in_webview(&url, &popup_base)
                || (!open_external_in_browser && matches!(url.scheme(), "http" | "https"))
            {
                NewWindowResponse::Allow
            } else {
                open_external_clean_async(url.as_str());
                NewWindowResponse::Deny
            }
        })
        .build()
        .map_err(|e| format!("Failed to pop out '{}': {e}", service.name))?;

    let _ = win.set_zoom(service.zoom_factor.clamp(0.5, 2.0));
    if let Some(wv) = app.get_webview(&label) {
        attach_native_hooks(
            &wv,
            app.clone(),
            policies.clone(),
            NativeHookConfig {
                service_id: service.id.clone(),
                service_origin: normalized_origin(&service.url),
                dark_mode: service.dark_mode.clone(),
                audio_muted: service.audio_muted,
                isolated_profile: service.isolated_profile,
                notif_nonce,
                custom_user_agent: service.custom_user_agent.clone(),
            },
        );
    }

    let close_app = app.clone();
    let close_svc_id = service.id.clone();
    win.on_window_event(move |event| {
        if let tauri::WindowEvent::Destroyed = event {
            crate::on_popout_closed(&close_app, &close_svc_id);
        }
    });

    Ok(())
}

pub fn close_popout_service_window(app: &AppHandle, service_id: &str) {
    if let Some(win) = app.get_webview_window(&popout_label(service_id)) {
        let _ = win.close();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base_domain_extracts_root() {
        assert_eq!(base_domain("web.whatsapp.com"), "whatsapp.com");
        assert_eq!(base_domain("messages.google.com"), "google.com");
        assert_eq!(base_domain("localhost"), "localhost");
    }

    #[test]
    fn external_link_policy_keeps_same_domain_and_auth() {
        let wa = Url::parse("https://web.whatsapp.com/send").unwrap();
        assert!(should_keep_in_webview(&wa, "whatsapp.com"));

        let google_auth = Url::parse("https://accounts.google.com/signin").unwrap();
        assert!(should_keep_in_webview(&google_auth, "slack.com"));

        let gmail_passkey_redirect = Url::parse("https://mail.google.com/mail/u/0/").unwrap();
        assert!(should_keep_in_webview(
            &gmail_passkey_redirect,
            "google.com"
        ));

        // Regional Google Passkey SetSID cookie-sync redirects (e.g. Australia .com.au / UK .co.uk)
        for google_regional in [
            "https://accounts.google.com.au/accounts/SetSID?ssdc=1",
            "https://www.google.com.au/accounts/SetSID?ssdc=1",
            "https://accounts.google.co.uk/signin/v2/identifier",
            "https://accounts.google.de/ServiceLogin",
        ] {
            let u = Url::parse(google_regional).unwrap();
            assert!(
                should_keep_in_webview(&u, "google.com"),
                "expected Google service to keep {google_regional} in-webview"
            );
        }

        // Outlook (outlook.live.com -> base domain "live.com") redirects through
        // Microsoft / Office / Cloud.Microsoft / Entra auth hosts before sign-in.
        for ms_url in [
            "https://www.microsoft.com/en-us/microsoft-365/outlook/email-and-calendar-software-microsoft-outlook",
            "https://outlook.office.com/mail/",
            "https://outlook.cloud.microsoft/mail/",
            "https://login.microsoftonline.com/common/oauth2/authorize",
            "https://login.live.com/login.srf",
        ] {
            let u = Url::parse(ms_url).unwrap();
            assert!(
                should_keep_in_webview(&u, "live.com"),
                "expected Outlook to keep {ms_url} in-webview"
            );
        }

        // ChatGPT / Claude / Proton companion auth flows
        let openai_auth = Url::parse("https://auth.openai.com/log-in").unwrap();
        assert!(should_keep_in_webview(&openai_auth, "chatgpt.com"));
        let proton_auth = Url::parse("https://account.proton.me/login").unwrap();
        assert!(should_keep_in_webview(&proton_auth, "protonmail.com"));

        let external = Url::parse("https://news.ycombinator.com/item?id=1").unwrap();
        assert!(!should_keep_in_webview(&external, "whatsapp.com"));
        assert!(!should_keep_in_webview(&external, "live.com"));

        // Enterprise SSO (Okta/OneLogin/Ping) & iCloud/WeChat/Shopee companions stay in-webview
        let okta = Url::parse("https://acme.okta.com/app/slack/sso/saml").unwrap();
        assert!(should_keep_in_webview(&okta, "slack.com"));
        let icloud_auth = Url::parse("https://idmsa.apple.com/appleauth/auth").unwrap();
        assert!(should_keep_in_webview(&icloud_auth, "icloud.com"));
        let wechat_qr = Url::parse("https://login.weixin.qq.com/l/xyz").unwrap();
        assert!(should_keep_in_webview(&wechat_qr, "wechat.com"));

        // Security: spoofed lookalike Google auth domains MUST NOT stay in-webview!
        let spoofed = Url::parse("https://accounts.google.attacker.com/login").unwrap();
        assert!(!should_keep_in_webview(&spoofed, "google.com"));
        assert!(!should_keep_in_webview(&spoofed, "whatsapp.com"));
        let spoofed2 = Url::parse("https://myaccount.google.evil.org/phish").unwrap();
        assert!(!should_keep_in_webview(&spoofed2, "google.com"));
    }

    #[test]
    fn computes_all_four_layout_bounds() {
        let mut m = LayoutMetrics {
            sidebar_width: 64.0,
            horizontal_height: 60.0,
            titlebar_height: 36.0,
            address_bar_height: 0.0,
            layout_mode: "vertical-left".into(),
            split_ratio: 0.5,
        };
        let (p, s) = compute_bounds(1200.0, 800.0, &m);
        assert_eq!((p.x, p.y, s.width, s.height), (64.0, 36.0, 1136.0, 764.0));

        m.layout_mode = "vertical-right".into();
        let (p, s) = compute_bounds(1200.0, 800.0, &m);
        assert_eq!((p.x, p.y, s.width, s.height), (0.0, 36.0, 1136.0, 764.0));

        m.layout_mode = "horizontal-top".into();
        let (p, s) = compute_bounds(1200.0, 800.0, &m);
        assert_eq!((p.x, p.y, s.width, s.height), (0.0, 96.0, 1200.0, 704.0));

        m.layout_mode = "horizontal-bottom".into();
        let (p, s) = compute_bounds(1200.0, 800.0, &m);
        assert_eq!((p.x, p.y, s.width, s.height), (0.0, 36.0, 1200.0, 704.0));

        m.layout_mode = "floating-island".into();
        let (p, s) = compute_bounds(1200.0, 800.0, &m);
        assert_eq!((p.x, p.y, s.width, s.height), (0.0, 36.0, 1200.0, 764.0));

        let ((lp, ls), (rp, rs)) = compute_split_bounds(p, s, 0.5);
        assert_eq!((lp.x, lp.y, ls.width, ls.height), (0.0, 36.0, 597.0, 764.0));
        assert_eq!(
            (rp.x, rp.y, rs.width, rs.height),
            (603.0, 36.0, 597.0, 764.0)
        );
    }

    #[test]
    fn matches_custom_link_routing_rules() {
        let rules = vec![
            LinkRule {
                pattern: "zoom.us".into(),
                action: "custom-app".into(),
                app_path: Some("chrome.exe".into()),
            },
            LinkRule {
                pattern: "docs.google.com".into(),
                action: "in-app".into(),
                app_path: None,
            },
        ];
        let u1 = Url::parse("https://us02web.zoom.us/j/12345").unwrap();
        let r1 = match_link_rule(&u1, &rules).expect("should match zoom.us");
        assert_eq!(r1.action, "custom-app");
        assert_eq!(r1.app_path.as_deref(), Some("chrome.exe"));

        let u2 = Url::parse("https://docs.google.com/document/d/abc").unwrap();
        let r2 = match_link_rule(&u2, &rules).expect("should match docs.google.com");
        assert_eq!(r2.action, "in-app");

        let u3 = Url::parse("https://example.org/hello").unwrap();
        assert!(match_link_rule(&u3, &rules).is_none());

        // Security regressions: query-string substring & lookalike host MUST NOT match!
        let query_trick = Url::parse("https://evil.com/?next=https://zoom.us/j/1").unwrap();
        assert!(match_link_rule(&query_trick, &rules).is_none());
        let lookalike = Url::parse("https://notzoom.us/j/12345").unwrap();
        assert!(match_link_rule(&lookalike, &rules).is_none());
        let with_port = Url::parse("https://zoom.us:8443/j/12345").unwrap();
        assert!(match_link_rule(&with_port, &rules).is_some());

        // Unexpected schemes MUST NOT be kept in webview
        let js_url = Url::parse("javascript:alert(1)").unwrap();
        assert!(!should_keep_in_webview(&js_url, "google.com"));
        let file_url = Url::parse("file:///C:/Windows/System32/cmd.exe").unwrap();
        assert!(!should_keep_in_webview(&file_url, "google.com"));

        // Origin-scoped permission boundary regression
        let perms = ServicePermissions {
            microphone: "allow".into(),
            ..Default::default()
        };
        // Same-origin allowed when global media is enabled
        assert_eq!(
            resolve_permission_decision(
                Some("https://web.whatsapp.com"),
                Some("https://web.whatsapp.com"),
                "microphone",
                true,
                &perms,
                true,
            ),
            PermissionDecision::Allow
        );
        // Unrelated companion/third-party origin MUST NOT be silently auto-allowed!
        assert_eq!(
            resolve_permission_decision(
                Some("https://web.whatsapp.com"),
                Some("https://evil.whatsapp.net"),
                "microphone",
                true,
                &perms,
                true,
            ),
            PermissionDecision::Ask
        );
    }
}
