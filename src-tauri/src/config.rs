use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use tauri::{AppHandle, Manager};

pub const DEFAULT_SIDEBAR_WIDTH: f64 = 64.0;
pub const DEFAULT_ICON_SIZE: f64 = 42.0;
pub const CUSTOM_TITLEBAR_HEIGHT: f64 = 36.0;
pub const ADDRESS_BAR_HEIGHT: f64 = 34.0;
pub const EXPANDED_SIDEBAR_WIDTH: f64 = 196.0;
pub const MAX_BACKUP_JSON_BYTES: usize = 2 * 1024 * 1024; // 2 MiB

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct OriginPermissions {
    #[serde(default)]
    pub microphone: Option<String>,
    #[serde(default)]
    pub camera: Option<String>,
    #[serde(default)]
    pub clipboard_read: Option<String>,
    #[serde(default)]
    pub notifications: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ServicePermissions {
    /// `"allow"` | `"ask"` | `"deny"` (default `"ask"` for least privilege)
    #[serde(default = "default_perm_ask")]
    pub microphone: String,
    #[serde(default = "default_perm_ask")]
    pub camera: String,
    #[serde(default = "default_perm_ask")]
    pub clipboard_read: String,
    /// `"allow"` | `"ask"` | `"deny"` (default `"allow"` to preserve live chat alerts)
    #[serde(default = "default_perm_allow")]
    pub notifications: String,
    /// Explicit per-origin permission overrides (key: normalized `scheme://host[:port]`)
    #[serde(default)]
    pub origin_grants: HashMap<String, OriginPermissions>,
}

fn default_perm_ask() -> String {
    "ask".to_string()
}

fn default_perm_allow() -> String {
    "allow".to_string()
}

impl Default for ServicePermissions {
    fn default() -> Self {
        Self {
            microphone: default_perm_ask(),
            camera: default_perm_ask(),
            clipboard_read: default_perm_ask(),
            notifications: default_perm_allow(),
            origin_grants: HashMap::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct WorkspacePreset {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub group: Option<String>,
    #[serde(default)]
    pub active_service_id: Option<String>,
    #[serde(default)]
    pub split_service_id: Option<String>,
    #[serde(default)]
    pub global_mute: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServiceInstance {
    pub id: String,
    pub catalog_id: String,
    pub name: String,
    pub url: String,
    pub icon_color: String,
    pub icon_label: String,
    #[serde(default)]
    pub emoji_tag: Option<String>,
    #[serde(default = "default_zoom")]
    pub zoom_factor: f64,
    /// `"system"` | `"native-dark"` | `"force-dark"`
    #[serde(default = "default_dark_mode")]
    pub dark_mode: String,
    #[serde(default)]
    pub muted: bool,
    #[serde(default)]
    pub audio_muted: bool,
    /// Mute Trelli's notification chime for this specific service.
    #[serde(default)]
    pub sound_muted: bool,
    /// Allow this service to fire native Windows toast notifications via WebView2.
    #[serde(default = "default_true")]
    pub desktop_notifications: bool,
    /// Permanently hide the sidebar unread count pill (e.g. 99+) & tray badge for this service.
    #[serde(default)]
    pub hide_badge: bool,
    #[serde(default)]
    pub mute_during_quiet_hours: bool,
    /// Optional idle auto-sleep timer in minutes (legacy, migrated via effective_auto_sleep_seconds).
    #[serde(default)]
    pub auto_sleep_minutes: Option<u32>,
    /// Optional idle auto-sleep timer in seconds (e.g. 20, 30, 60, 300). 0 or None = use global default / never.
    #[serde(default)]
    pub auto_sleep_seconds: Option<u32>,
    /// Automatically sleep this service when Trelli is minimized or closed to tray.
    #[serde(default)]
    pub sleep_on_minimize: bool,
    /// Start this service asleep (0 MiB) when Trelli launches; wakes cleanly on click.
    #[serde(default)]
    pub start_asleep: bool,
    /// Keep this service warm for live background notifications (excluded from adaptive memory-saver sleep).
    #[serde(default)]
    pub keep_active_for_notifications: bool,
    /// Per-service and per-origin privacy/permission controls (mic, cam, clipboard, notifications).
    #[serde(default)]
    pub permissions: ServicePermissions,
    /// When true, uses a dedicated WebView2 data_directory (for 2nd+ accounts of the same service).
    /// When false, shares the single low-RAM WebView2 engine (~50% less RAM across unique apps).
    #[serde(default)]
    pub isolated_profile: bool,
    #[serde(default)]
    pub group: Option<String>,
    #[serde(default)]
    pub divider_after: bool,
    #[serde(default)]
    pub custom_css: Option<String>,
    /// Optional custom User-Agent string applied to this service's WebView2 instance.
    #[serde(default)]
    pub custom_user_agent: Option<String>,
    /// Optional per-service proxy server (e.g. `http://127.0.0.1:8080` or `socks5://127.0.0.1:1080`).
    /// Automatically uses an isolated WebView2 profile so the proxy never affects other services.
    #[serde(default)]
    pub proxy_server: Option<String>,
}

fn default_zoom() -> f64 {
    1.0
}

fn default_dark_mode() -> String {
    "native-dark".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LinkRule {
    pub pattern: String,
    /// `"default-browser"` | `"in-app"` | `"custom-app"`
    pub action: String,
    #[serde(default)]
    pub app_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    #[serde(default = "default_true")]
    pub custom_titlebar: bool,
    #[serde(default = "default_sidebar_width")]
    pub sidebar_width: f64,
    #[serde(default = "default_icon_size")]
    pub icon_size: f64,
    #[serde(default)]
    pub mini_mode: bool,
    #[serde(default)]
    pub expanded_sidebar: bool,
    #[serde(default)]
    pub simple_settings: bool,
    #[serde(default)]
    pub show_address_bar: bool,
    #[serde(default = "default_island_offset")]
    pub island_offset_pct: f64,
    #[serde(default = "default_layout_mode")]
    pub layout_mode: String,
    #[serde(default = "default_theme")]
    pub theme: String,
    #[serde(default = "default_ui_font")]
    pub ui_font: String,
    #[serde(default = "default_ui_mode")]
    pub ui_mode: String,
    #[serde(default = "default_true")]
    pub show_splash: bool,
    #[serde(default)]
    pub splash_shown_once: bool,
    #[serde(default)]
    pub quick_start_dismissed: bool,
    #[serde(default)]
    pub custom_accent: Option<String>,
    #[serde(default = "default_icon_pack")]
    pub icon_pack: String,
    #[serde(default = "default_tile_shape")]
    pub tile_shape: String,
    #[serde(default = "default_icon_gap")]
    pub icon_gap: f64,
    #[serde(default = "default_glass_blur")]
    pub glass_blur: String,
    #[serde(default = "default_true")]
    pub show_active_glow: bool,
    #[serde(default)]
    pub show_horizontal_labels: bool,
    #[serde(default = "default_true")]
    pub show_titlebar_pill: bool,
    #[serde(default = "default_tray_style")]
    pub tray_icon_style: String,
    #[serde(default = "default_dark_mode")]
    pub default_dark_mode: String,
    #[serde(default = "default_true")]
    pub adblock_enabled: bool,
    #[serde(default = "default_true")]
    pub minimize_to_tray: bool,
    #[serde(default)]
    pub always_on_top: bool,
    #[serde(default = "default_true")]
    pub flash_taskbar_on_unread: bool,
    #[serde(default = "default_true")]
    pub allow_media_calls: bool,
    #[serde(default)]
    pub confirm_on_quit: bool,
    #[serde(default)]
    pub launch_on_startup: bool,
    #[serde(default)]
    pub start_minimized: bool,
    #[serde(default)]
    pub global_mute: bool,
    #[serde(default)]
    pub pause_until_epoch: Option<u64>,
    #[serde(default)]
    pub quiet_hours_enabled: bool,
    #[serde(default = "default_quiet_start")]
    pub quiet_hours_start: String,
    #[serde(default = "default_quiet_end")]
    pub quiet_hours_end: String,
    #[serde(default = "default_true")]
    pub open_external_in_browser: bool,
    #[serde(default = "default_true")]
    pub spellcheck_enabled: bool,
    #[serde(default)]
    pub download_dir: Option<String>,
    #[serde(default)]
    pub link_rules: Vec<LinkRule>,
    #[serde(default)]
    pub eco_mode: bool,
    #[serde(default)]
    pub lazy_startup: bool,
    #[serde(default = "default_notif_sound")]
    pub notification_sound: String,
    #[serde(default)]
    pub preferred_mic_id: Option<String>,
    #[serde(default)]
    pub preferred_cam_id: Option<String>,
    #[serde(default)]
    pub preferred_speaker_id: Option<String>,
    /// `"deep"` (close webview = 0 MiB) | `"fast"` (TrySuspend = instant resume)
    #[serde(default = "default_sleep_mode")]
    pub sleep_mode: String,
    /// Optional global default idle auto-sleep in seconds for services without a per-service timer.
    #[serde(default)]
    pub default_auto_sleep_seconds: Option<u32>,
    #[serde(default = "default_true")]
    pub global_hotkey_enabled: bool,
    #[serde(default)]
    pub active_workspace: Option<String>,
    #[serde(default)]
    pub auto_sleep_hidden_workspace: bool,
    #[serde(default)]
    pub split_service_id: Option<String>,
    /// Split-View primary pane width ratio (`0.2..=0.8`, default `0.5`).
    #[serde(default = "default_split_ratio")]
    pub split_ratio: f64,
    /// Optional user-defined EasyList/ABP ad-blocker rules (`||domain^`, `@@||allow.com^`).
    #[serde(default)]
    pub adblock_custom_rules: Vec<String>,
    #[serde(default)]
    pub window_x: Option<i32>,
    #[serde(default)]
    pub window_y: Option<i32>,
    #[serde(default)]
    pub window_w: Option<u32>,
    #[serde(default)]
    pub window_h: Option<u32>,
    #[serde(default)]
    pub window_maximized: bool,
    #[serde(default = "default_true")]
    pub show_shortcut_hints: bool,
    #[serde(default = "default_true")]
    pub confirm_before_remove: bool,
    /// Named workspace presets combining group filter, active tab, optional split view & DND state.
    #[serde(default)]
    pub workspace_presets: Vec<WorkspacePreset>,
    /// Memory-saver preset: `"balanced"` | `"lazy-on-demand"` | `"adaptive"`
    #[serde(default = "default_memory_saver_preset")]
    pub memory_saver_preset: String,
    /// When true, monitors Windows memory pressure with hysteresis to move eligible inactive tabs to sleep.
    #[serde(default)]
    pub adaptive_memory_saver: bool,
}

fn default_true() -> bool {
    true
}

fn default_sidebar_width() -> f64 {
    DEFAULT_SIDEBAR_WIDTH
}

fn default_icon_size() -> f64 {
    DEFAULT_ICON_SIZE
}

fn default_island_offset() -> f64 {
    50.0
}

fn default_layout_mode() -> String {
    "vertical-left".to_string()
}

fn default_theme() -> String {
    "liquid-glass".to_string()
}

fn default_ui_mode() -> String {
    "dark".to_string()
}

fn default_ui_font() -> String {
    "theme-default".to_string()
}

fn default_icon_pack() -> String {
    "glass".to_string()
}

fn default_tile_shape() -> String {
    "squircle".to_string()
}

fn default_icon_gap() -> f64 {
    9.0
}

fn default_glass_blur() -> String {
    "full".to_string()
}

fn default_tray_style() -> String {
    "glass".to_string()
}

fn default_quiet_start() -> String {
    "19:00".to_string()
}

fn default_quiet_end() -> String {
    "08:00".to_string()
}

fn default_notif_sound() -> String {
    "none".to_string()
}

fn default_sleep_mode() -> String {
    "deep".to_string()
}

fn default_memory_saver_preset() -> String {
    "balanced".to_string()
}

fn default_split_ratio() -> f64 {
    0.5
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            custom_titlebar: true,
            sidebar_width: DEFAULT_SIDEBAR_WIDTH,
            icon_size: DEFAULT_ICON_SIZE,
            mini_mode: false,
            expanded_sidebar: false,
            simple_settings: false,
            show_address_bar: false,
            island_offset_pct: 50.0,
            layout_mode: default_layout_mode(),
            theme: default_theme(),
            ui_font: default_ui_font(),
            ui_mode: default_ui_mode(),
            show_splash: true,
            splash_shown_once: false,
            quick_start_dismissed: false,
            custom_accent: None,
            icon_pack: default_icon_pack(),
            tile_shape: default_tile_shape(),
            icon_gap: default_icon_gap(),
            glass_blur: default_glass_blur(),
            show_active_glow: true,
            show_horizontal_labels: false,
            show_titlebar_pill: true,
            tray_icon_style: default_tray_style(),
            default_dark_mode: default_dark_mode(),
            adblock_enabled: true,
            minimize_to_tray: true,
            always_on_top: false,
            flash_taskbar_on_unread: true,
            allow_media_calls: true,
            confirm_on_quit: false,
            launch_on_startup: false,
            start_minimized: false,
            global_mute: false,
            pause_until_epoch: None,
            quiet_hours_enabled: false,
            quiet_hours_start: default_quiet_start(),
            quiet_hours_end: default_quiet_end(),
            open_external_in_browser: true,
            spellcheck_enabled: true,
            download_dir: None,
            link_rules: Vec::new(),
            eco_mode: false,
            lazy_startup: false,
            notification_sound: default_notif_sound(),
            preferred_mic_id: None,
            preferred_cam_id: None,
            preferred_speaker_id: None,
            sleep_mode: default_sleep_mode(),
            default_auto_sleep_seconds: None,
            global_hotkey_enabled: true,
            active_workspace: None,
            auto_sleep_hidden_workspace: false,
            split_service_id: None,
            split_ratio: default_split_ratio(),
            adblock_custom_rules: Vec::new(),
            window_x: None,
            window_y: None,
            window_w: None,
            window_h: None,
            window_maximized: false,
            show_shortcut_hints: true,
            confirm_before_remove: true,
            workspace_presets: Vec::new(),
            memory_saver_preset: default_memory_saver_preset(),
            adaptive_memory_saver: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum RailItem {
    Service {
        id: String,
    },
    Separator {
        id: String,
    },
    Folder {
        id: String,
        name: String,
        #[serde(default)]
        collapsed: bool,
        #[serde(default, rename = "serviceIds")]
        service_ids: Vec<String>,
    },
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppConfig {
    pub services: Vec<ServiceInstance>,
    pub active_service_id: Option<String>,
    #[serde(default)]
    pub rail_items: Vec<RailItem>,
    #[serde(default)]
    pub settings: AppSettings,
}

impl AppConfig {
    /// Ensures `rail_items` stays 100% consistent with `services` (auto-migrating legacy
    /// configs and `divider_after` flags without ever losing or duplicating services).
    pub fn reconcile_rail_items(&mut self) {
        use std::collections::HashSet;
        let valid_ids: HashSet<String> = self.services.iter().map(|s| s.id.clone()).collect();
        let mut seen: HashSet<String> = HashSet::new();

        if self.rail_items.is_empty() {
            for (idx, svc) in self.services.iter().enumerate() {
                self.rail_items
                    .push(RailItem::Service { id: svc.id.clone() });
                if svc.divider_after {
                    self.rail_items.push(RailItem::Separator {
                        id: format!("sep-migrated-{idx}"),
                    });
                }
            }
            return;
        }

        let mut cleaned: Vec<RailItem> = Vec::with_capacity(self.rail_items.len());
        for item in self.rail_items.drain(..) {
            match item {
                RailItem::Service { id } => {
                    if valid_ids.contains(&id) && seen.insert(id.clone()) {
                        cleaned.push(RailItem::Service { id });
                    }
                }
                RailItem::Separator { id } => {
                    cleaned.push(RailItem::Separator { id });
                }
                RailItem::Folder {
                    id,
                    name,
                    collapsed,
                    service_ids,
                } => {
                    let kept: Vec<String> = service_ids
                        .into_iter()
                        .filter(|sid| valid_ids.contains(sid) && seen.insert(sid.clone()))
                        .collect();
                    cleaned.push(RailItem::Folder {
                        id,
                        name,
                        collapsed,
                        service_ids: kept,
                    });
                }
            }
        }

        // Append any newly added service not yet in rail_items
        for svc in &self.services {
            if seen.insert(svc.id.clone()) {
                cleaned.push(RailItem::Service { id: svc.id.clone() });
            }
        }
        self.rail_items = cleaned;
    }
    pub fn titlebar_height(&self) -> f64 {
        if self.settings.custom_titlebar {
            CUSTOM_TITLEBAR_HEIGHT
        } else {
            0.0
        }
    }

    pub fn address_bar_height(&self) -> f64 {
        if self.settings.show_address_bar {
            ADDRESS_BAR_HEIGHT
        } else {
            0.0
        }
    }

    pub fn effective_sidebar_width(&self) -> f64 {
        if self.settings.expanded_sidebar {
            EXPANDED_SIDEBAR_WIDTH
        } else if self.settings.mini_mode {
            44.0
        } else {
            self.settings.sidebar_width.clamp(40.0, 110.0)
        }
    }

    pub fn effective_horizontal_height(&self) -> f64 {
        if self.settings.layout_mode == "floating-island" {
            return 0.0;
        }
        let icon = if self.settings.mini_mode {
            28.0
        } else {
            self.settings.icon_size.clamp(24.0, 64.0)
        };
        (icon + 18.0).max(42.0)
    }
}

pub fn data_root(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .app_local_data_dir()
        .map_err(|e| format!("Failed to resolve local app data dir: {e}"))?;
    fs::create_dir_all(&dir).map_err(|e| format!("Failed to create app data dir: {e}"))?;
    Ok(dir)
}

pub fn config_path(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(data_root(app)?.join("config.json"))
}

/// Validates that a service ID is safe to use as a single directory component under `profiles/`.
/// Allows UUIDs and legacy alphanumeric IDs (e.g. `"abc"`, `"svc-123"`) while blocking traversal,
/// path separators, reserved Windows device names, and the `"shared"` profile folder name.
pub fn is_safe_service_id(id: &str) -> bool {
    if id.is_empty() || id.len() > 128 {
        return false;
    }
    if !id
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        return false;
    }
    let upper = id.to_ascii_uppercase();
    !(upper == "SHARED"
        || matches!(
            upper.as_str(),
            "CON"
                | "PRN"
                | "AUX"
                | "NUL"
                | "COM1"
                | "COM2"
                | "COM3"
                | "COM4"
                | "COM5"
                | "COM6"
                | "COM7"
                | "COM8"
                | "COM9"
                | "LPT1"
                | "LPT2"
                | "LPT3"
                | "LPT4"
                | "LPT5"
                | "LPT6"
                | "LPT7"
                | "LPT8"
                | "LPT9"
        ))
}

pub fn is_valid_hex_color(color: &str) -> bool {
    let bytes = color.as_bytes();
    if bytes.first() != Some(&b'#') {
        return false;
    }
    let hex = &bytes[1..];
    (hex.len() == 3 || hex.len() == 6) && hex.iter().all(|b| b.is_ascii_hexdigit())
}

pub fn validate_http_url(raw: &str) -> Result<url::Url, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.len() > 2048 {
        return Err("URL must be between 1 and 2048 characters".into());
    }
    if trimmed.chars().any(|c| c.is_control()) {
        return Err("URL contains invalid control characters".into());
    }
    let parsed = url::Url::parse(trimmed).map_err(|e| format!("Invalid URL '{trimmed}': {e}"))?;
    match parsed.scheme() {
        "http" | "https" => {}
        other => {
            return Err(format!(
                "Unsupported URL scheme '{other}:' — only http:// and https:// are allowed"
            ))
        }
    }
    if parsed.host_str().map(|h| h.is_empty()).unwrap_or(true) {
        return Err("URL must include a valid hostname".into());
    }
    Ok(parsed)
}

/// Normalizes and validates a hostname-only link rule pattern (e.g. `zoom.us`, `docs.google.com`).
pub fn normalize_link_rule_host(raw: &str) -> Result<String, String> {
    let mut s = raw.trim().to_ascii_lowercase();
    if let Some(rest) = s
        .strip_prefix("https://")
        .or_else(|| s.strip_prefix("http://"))
    {
        s = rest.to_string();
    }
    if let Some((before_slash, _)) = s.split_once('/') {
        s = before_slash.to_string();
    }
    if let Some((before_port, _)) = s.split_once(':') {
        s = before_port.to_string();
    }
    s = s.trim_start_matches("*.").trim_matches('.').to_string();
    if s.is_empty() || s.len() > 253 {
        return Err("Link rule domain must be a valid hostname (e.g. zoom.us)".into());
    }
    if !s.contains('.') && s != "localhost" {
        return Err(format!(
            "Link rule pattern '{raw}' must be a hostname (e.g. zoom.us)"
        ));
    }
    if !s
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-')
        || s.contains("..")
    {
        return Err(format!(
            "Link rule pattern '{raw}' contains invalid hostname characters"
        ));
    }
    Ok(s)
}

pub fn validate_custom_css(css: &str) -> Result<(), String> {
    if css.len() > 32_768 {
        return Err("Custom CSS exceeds 32 KiB limit".into());
    }
    let lower = css.to_ascii_lowercase();
    for forbidden in [
        "@import",
        "javascript:",
        "expression(",
        "behavior:",
        "-moz-binding",
        "</style",
    ] {
        if lower.contains(forbidden) {
            return Err(format!(
                "Custom CSS contains disallowed construct '{forbidden}'"
            ));
        }
    }
    Ok(())
}
pub fn validate_custom_user_agent(ua: &str) -> Result<String, String> {
    let trimmed = ua.trim();
    if trimmed.len() > 512 {
        return Err("Custom User-Agent exceeds 512 characters".into());
    }
    if trimmed.chars().any(|c| c.is_control()) {
        return Err("Custom User-Agent must not contain control characters".into());
    }
    Ok(trimmed.to_string())
}

pub fn validate_proxy_server(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.len() > 256 {
        return Err("Proxy server exceeds 256 characters".into());
    }
    if trimmed.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err("Proxy server must not contain spaces or control characters".into());
    }
    let parsed = url::Url::parse(trimmed).map_err(|_| {
        "Proxy server must be a valid URL like http://127.0.0.1:8080 or socks5://127.0.0.1:1080"
            .to_string()
    })?;
    if !matches!(parsed.scheme(), "http" | "https" | "socks4" | "socks5") {
        return Err("Proxy scheme must be http://, https://, socks4://, or socks5://".into());
    }
    if parsed.host_str().is_none() {
        return Err("Proxy server must include a hostname or IP address".into());
    }
    Ok(trimmed.to_string())
}

fn is_valid_perm_state(s: &str) -> bool {
    matches!(s, "allow" | "ask" | "deny")
}

pub fn validate_and_normalize_config(cfg: &mut AppConfig) -> Result<(), String> {
    if cfg.services.len() > 100 {
        return Err("Backup exceeds maximum of 100 services".into());
    }
    if cfg.rail_items.len() > 300 {
        return Err("Backup exceeds maximum of 300 sidebar items".into());
    }

    let mut seen_ids = HashSet::new();
    for svc in &mut cfg.services {
        if !is_safe_service_id(&svc.id) {
            return Err(format!(
                "Invalid or unsafe service ID '{}' (only letters, numbers, '-' and '_' allowed)",
                svc.id
            ));
        }
        if !seen_ids.insert(svc.id.clone()) {
            return Err(format!("Duplicate service ID '{}'", svc.id));
        }
        let name = svc.name.trim().to_string();
        if name.is_empty() || name.chars().count() > 80 {
            return Err(format!(
                "Service '{}' must have a name between 1 and 80 characters",
                svc.id
            ));
        }
        svc.name = name;
        let parsed = validate_http_url(&svc.url)?;
        svc.url = parsed.to_string();

        if !is_valid_hex_color(&svc.icon_color) {
            return Err(format!(
                "Service '{}' has invalid hex color '{}'",
                svc.name, svc.icon_color
            ));
        }
        if svc.icon_label.chars().count() > 8 {
            svc.icon_label = svc.icon_label.chars().take(8).collect();
        }
        if let Some(ref tag) = svc.emoji_tag {
            if tag.chars().count() > 16 {
                return Err(format!("Service '{}' emoji tag is too long", svc.name));
            }
        }
        if let Some(ref g) = svc.group {
            if g.chars().count() > 40 {
                return Err(format!("Service '{}' group name is too long", svc.name));
            }
        }
        if let Some(ref css) = svc.custom_css {
            validate_custom_css(css).map_err(|e| format!("Service '{}': {e}", svc.name))?;
        }
        if let Some(ref ua) = svc.custom_user_agent {
            if !ua.trim().is_empty() {
                svc.custom_user_agent = Some(
                    validate_custom_user_agent(ua)
                        .map_err(|e| format!("Service '{}': {e}", svc.name))?,
                );
            } else {
                svc.custom_user_agent = None;
            }
        }
        if let Some(ref proxy) = svc.proxy_server {
            if !proxy.trim().is_empty() {
                svc.proxy_server = Some(
                    validate_proxy_server(proxy)
                        .map_err(|e| format!("Service '{}': {e}", svc.name))?,
                );
                svc.isolated_profile = true;
            } else {
                svc.proxy_server = None;
            }
        }
        if !svc.zoom_factor.is_finite() || !(0.5..=2.0).contains(&svc.zoom_factor) {
            return Err(format!(
                "Service '{}' zoomFactor must be between 0.5 and 2.0",
                svc.name
            ));
        }
        if !matches!(
            svc.dark_mode.as_str(),
            "system" | "native-light" | "native-dark" | "force-light" | "force-dark"
        ) {
            return Err(format!(
                "Service '{}' has invalid darkMode '{}'",
                svc.name, svc.dark_mode
            ));
        }
        if !is_valid_perm_state(&svc.permissions.microphone)
            || !is_valid_perm_state(&svc.permissions.camera)
            || !is_valid_perm_state(&svc.permissions.clipboard_read)
            || !is_valid_perm_state(&svc.permissions.notifications)
        {
            return Err(format!(
                "Service '{}' has invalid permission state (expected allow, ask, or deny)",
                svc.name
            ));
        }
        if svc.permissions.origin_grants.len() > 32 {
            return Err(format!(
                "Service '{}' exceeds maximum of 32 per-origin permission overrides",
                svc.name
            ));
        }
        for (origin, grant) in &svc.permissions.origin_grants {
            validate_http_url(origin)?;
            for opt in [
                grant.microphone.as_deref(),
                grant.camera.as_deref(),
                grant.clipboard_read.as_deref(),
                grant.notifications.as_deref(),
            ]
            .into_iter()
            .flatten()
            {
                if !is_valid_perm_state(opt) {
                    return Err(format!(
                        "Service '{}' origin '{}' has invalid permission state '{}'",
                        svc.name, origin, opt
                    ));
                }
            }
        }
    }

    // Validate settings enums & numeric ranges
    let s = &mut cfg.settings;
    if !s.split_ratio.is_finite() {
        s.split_ratio = 0.5;
    } else {
        s.split_ratio = s.split_ratio.clamp(0.2, 0.8);
    }
    if s.adblock_custom_rules.len() > 200 {
        return Err("Backup exceeds maximum of 200 custom ad-blocker rules".into());
    }
    for rule in &s.adblock_custom_rules {
        if rule.len() > 256 {
            return Err("Custom ad-blocker rule exceeds 256 characters".into());
        }
    }
    if !s.sidebar_width.is_finite() || !(36.0..=260.0).contains(&s.sidebar_width) {
        return Err("sidebarWidth out of valid range (36..260)".into());
    }
    if !s.icon_size.is_finite() || !(20.0..=72.0).contains(&s.icon_size) {
        return Err("iconSize out of valid range (20..72)".into());
    }
    if !s.icon_gap.is_finite() || !(0.0..=32.0).contains(&s.icon_gap) {
        return Err("iconGap out of valid range (0..32)".into());
    }
    if !s.island_offset_pct.is_finite() || !(0.0..=100.0).contains(&s.island_offset_pct) {
        return Err("islandOffsetPct out of valid range (0..100)".into());
    }
    if !matches!(
        s.layout_mode.as_str(),
        "vertical-left"
            | "vertical-right"
            | "horizontal-top"
            | "horizontal-bottom"
            | "floating-island"
    ) {
        return Err(format!("Invalid layoutMode '{}'", s.layout_mode));
    }
    if !matches!(s.ui_mode.as_str(), "dark" | "light") {
        return Err(format!("Invalid uiMode '{}'", s.ui_mode));
    }
    if !matches!(
        s.theme.as_str(),
        "liquid-glass"
            | "swiss-minimal"
            | "neo-brutalist"
            | "soft-clay"
            | "cyber-oled"
            | "apple-light"
            | "oled"
            | "ocean"
            | "forest"
            | "lavender"
            | "sakura"
            | "paper"
    ) {
        return Err(format!("Invalid theme '{}'", s.theme));
    }
    if !matches!(
        s.icon_pack.as_str(),
        "glass" | "oled-neon" | "vivid" | "mono" | "brand-hq"
    ) {
        return Err(format!("Invalid iconPack '{}'", s.icon_pack));
    }
    if !matches!(
        s.tile_shape.as_str(),
        "squircle" | "rounded" | "circle" | "sharp"
    ) {
        return Err(format!("Invalid tileShape '{}'", s.tile_shape));
    }
    if !matches!(s.glass_blur.as_str(), "off" | "subtle" | "full") {
        return Err(format!("Invalid glassBlur '{}'", s.glass_blur));
    }
    if !matches!(s.sleep_mode.as_str(), "deep" | "fast") {
        return Err(format!("Invalid sleepMode '{}'", s.sleep_mode));
    }
    if !matches!(
        s.memory_saver_preset.as_str(),
        "balanced" | "lazy-on-demand" | "adaptive"
    ) {
        return Err(format!(
            "Invalid memorySaverPreset '{}'",
            s.memory_saver_preset
        ));
    }
    if let Some(ref accent) = s.custom_accent {
        if !is_valid_hex_color(accent) {
            return Err(format!("Invalid customAccent hex color '{accent}'"));
        }
    }
    if s.link_rules.len() > 100 {
        return Err("Backup exceeds maximum of 100 link rules".into());
    }
    for rule in &mut s.link_rules {
        rule.pattern = normalize_link_rule_host(&rule.pattern)?;
        if !matches!(
            rule.action.as_str(),
            "default-browser" | "in-app" | "custom-app"
        ) {
            return Err(format!("Invalid link rule action '{}'", rule.action));
        }
        if rule.action == "custom-app" {
            let path = rule.app_path.as_deref().unwrap_or("").trim();
            if path.is_empty() || path.len() > 512 || path.chars().any(|c| c.is_control()) {
                return Err(format!(
                    "Link rule '{}' with action custom-app requires a valid executable path",
                    rule.pattern
                ));
            }
        }
    }
    if s.workspace_presets.len() > 30 {
        return Err("Backup exceeds maximum of 30 workspace presets".into());
    }
    let mut preset_ids = HashSet::new();
    for preset in &mut s.workspace_presets {
        if preset.id.trim().is_empty()
            || preset.id.len() > 64
            || !preset_ids.insert(preset.id.clone())
        {
            return Err(format!(
                "Invalid or duplicate workspace preset ID '{}'",
                preset.id
            ));
        }
        preset.name = preset.name.trim().to_string();
        if preset.name.is_empty() || preset.name.chars().count() > 60 {
            return Err("Workspace preset name must be between 1 and 60 characters".into());
        }
        if let Some(ref aid) = preset.active_service_id {
            if !seen_ids.contains(aid) {
                preset.active_service_id = None;
            }
        }
        if let Some(ref sid) = preset.split_service_id {
            if !seen_ids.contains(sid) {
                preset.split_service_id = None;
            }
        }
    }

    // Validate active / split references
    if let Some(ref aid) = cfg.active_service_id {
        if !seen_ids.contains(aid) {
            return Err(format!(
                "activeServiceId '{aid}' references unknown service"
            ));
        }
    }
    if let Some(ref sid) = cfg.settings.split_service_id {
        if !seen_ids.contains(sid) {
            return Err(format!("splitServiceId '{sid}' references unknown service"));
        }
    }

    for item in &mut cfg.rail_items {
        if let RailItem::Folder { id, name, .. } = item {
            if id.trim().is_empty() || id.len() > 80 {
                return Err("Folder item has invalid ID".into());
            }
            let trimmed = name.trim().to_string();
            if trimmed.is_empty() || trimmed.chars().count() > 60 {
                return Err("Folder name must be between 1 and 60 characters".into());
            }
            *name = trimmed;
        }
    }

    migrate_service_urls(&mut cfg.services);
    cfg.reconcile_rail_items();
    Ok(())
}

pub fn validate_and_normalize_backup_json(raw: &str) -> Result<AppConfig, String> {
    if raw.len() > MAX_BACKUP_JSON_BYTES {
        return Err("Backup file exceeds the 2 MiB size limit".into());
    }
    let mut cfg: AppConfig =
        serde_json::from_str(raw).map_err(|e| format!("Invalid Trelli backup JSON: {e}"))?;
    validate_and_normalize_config(&mut cfg)?;
    Ok(cfg)
}

pub fn profile_dir(app: &AppHandle, service_id: &str) -> Result<PathBuf, String> {
    if !is_safe_service_id(service_id) {
        return Err(format!(
            "Refusing unsafe profile directory ID '{service_id}'"
        ));
    }
    let profiles_root = data_root(app)?.join("profiles");
    let dir = profiles_root.join(service_id);
    if !dir.starts_with(&profiles_root) {
        return Err("Profile path escaped profiles directory".into());
    }
    fs::create_dir_all(&dir).map_err(|e| format!("Failed to create profile dir: {e}"))?;
    Ok(dir)
}

pub fn service_data_dir(app: &AppHandle, service: &ServiceInstance) -> Result<PathBuf, String> {
    // Stable deterministic profile folder — preserved across all future Trelli updates.
    let folder = resolved_profile_folder(service);
    if folder != "shared" && !is_safe_service_id(&folder) {
        return Err(format!("Refusing unsafe profile folder '{folder}'"));
    }
    let profiles_root = data_root(app)?.join("profiles");
    let dir = profiles_root.join(folder);
    if !dir.starts_with(&profiles_root) {
        return Err("Profile path escaped profiles directory".into());
    }
    fs::create_dir_all(&dir).map_err(|e| format!("Failed to create profile dir: {e}"))?;
    Ok(dir)
}

/// Resolves the deterministic profile folder name for a service so upgrades never break sessions.
pub fn resolved_profile_folder(service: &ServiceInstance) -> String {
    if service.isolated_profile {
        service.id.clone()
    } else {
        "shared".to_string()
    }
}

pub fn load_config(app: &AppHandle) -> AppConfig {
    let Ok(path) = config_path(app) else {
        return AppConfig::default();
    };
    let Ok(contents) = fs::read_to_string(path) else {
        return AppConfig::default();
    };
    let mut cfg: AppConfig = serde_json::from_str(&contents).unwrap_or_default();
    migrate_service_urls(&mut cfg.services);
    cfg.reconcile_rail_items();
    cfg
}

pub fn migrate_service_urls(services: &mut [ServiceInstance]) {
    for svc in services {
        if let Ok(parsed) = url::Url::parse(&svc.url) {
            if parsed
                .host_str()
                .map(|h| h.eq_ignore_ascii_case("teams.microsoft.com"))
                .unwrap_or(false)
            {
                svc.url = "https://teams.cloud.microsoft".to_string();
            }
        }
    }
}

pub fn save_config(app: &AppHandle, config: &AppConfig) -> Result<(), String> {
    let path = config_path(app)?;
    let json = serde_json::to_string_pretty(config)
        .map_err(|e| format!("Failed to serialize config: {e}"))?;
    let tmp_path = path.with_extension(format!("json.tmp.{}", std::process::id()));
    {
        let mut file = fs::File::create(&tmp_path)
            .map_err(|e| format!("Failed to create temp config file: {e}"))?;
        file.write_all(json.as_bytes())
            .map_err(|e| format!("Failed to write temp config: {e}"))?;
        file.sync_all()
            .map_err(|e| format!("Failed to flush temp config: {e}"))?;
    }
    if let Err(err) = atomic_replace_file(&tmp_path, &path) {
        let _ = fs::remove_file(&tmp_path);
        return Err(err);
    }
    Ok(())
}

#[cfg(windows)]
fn atomic_replace_file(src: &std::path::Path, dst: &std::path::Path) -> Result<(), String> {
    use windows::core::HSTRING;
    use windows::Win32::Storage::FileSystem::{
        MoveFileExW, MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH,
    };
    let src_w = HSTRING::from(src.as_os_str());
    let dst_w = HSTRING::from(dst.as_os_str());
    unsafe {
        MoveFileExW(
            &src_w,
            &dst_w,
            MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
        )
        .map_err(|e| format!("Failed to atomically replace config: {e}"))
    }
}

#[cfg(not(windows))]
fn atomic_replace_file(src: &std::path::Path, dst: &std::path::Path) -> Result<(), String> {
    fs::rename(src, dst).map_err(|e| format!("Failed to replace config: {e}"))
}

/// Configure Windows Startup (HKCU\Software\Microsoft\Windows\CurrentVersion\Run).
#[cfg(windows)]
pub fn sync_windows_startup(enabled: bool, start_minimized: bool) -> Result<(), String> {
    use winreg::enums::HKEY_CURRENT_USER;
    use winreg::RegKey;

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let (run_key, _) = hkcu
        .create_subkey(r"Software\Microsoft\Windows\CurrentVersion\Run")
        .map_err(|e| format!("Failed to open Windows Run key: {e}"))?;

    if enabled {
        let exe = std::env::current_exe()
            .map_err(|e| format!("Failed to locate Trelli executable: {e}"))?;
        let cmd = if start_minimized {
            format!("\"{}\" --minimized", exe.display())
        } else {
            format!("\"{}\"", exe.display())
        };
        run_key
            .set_value("Trelli", &cmd)
            .map_err(|e| format!("Failed to register startup entry: {e}"))?;
    } else {
        let _ = run_key.delete_value("Trelli");
    }
    Ok(())
}

#[cfg(not(windows))]
pub fn sync_windows_startup(_enabled: bool, _start_minimized: bool) -> Result<(), String> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migrates_v01_config_with_defaults() {
        let legacy = r##"{
            "services": [{
                "id": "abc",
                "catalogId": "whatsapp",
                "name": "WhatsApp",
                "url": "https://web.whatsapp.com",
                "iconColor": "#25D366",
                "iconLabel": "WA"
            }],
            "activeServiceId": "abc",
            "sidebarWidth": 64.0
        }"##;
        let parsed: AppConfig = serde_json::from_str(legacy).expect("should parse v0.1 config");
        assert_eq!(parsed.services.len(), 1);
        assert_eq!(parsed.services[0].emoji_tag, None);
        assert_eq!(parsed.services[0].zoom_factor, 1.0);
        assert_eq!(parsed.services[0].dark_mode, "native-dark");
        assert!(!parsed.services[0].isolated_profile);
        assert_eq!(parsed.settings.icon_size, DEFAULT_ICON_SIZE);
        assert!(parsed.settings.adblock_enabled);
        assert_eq!(parsed.settings.layout_mode, "vertical-left");
        assert_eq!(parsed.settings.theme, "liquid-glass");
        assert!(parsed.settings.custom_titlebar);
        assert_eq!(parsed.titlebar_height(), CUSTOM_TITLEBAR_HEIGHT);
    }

    #[test]
    fn titlebar_and_mini_mode_metrics() {
        let mut cfg = AppConfig::default();
        cfg.settings.custom_titlebar = false;
        assert_eq!(cfg.titlebar_height(), 0.0);

        cfg.settings.mini_mode = true;
        assert_eq!(cfg.effective_sidebar_width(), 44.0);
        assert_eq!(cfg.effective_horizontal_height(), 46.0);
    }

    #[test]
    fn profile_folder_is_stable_across_upgrades() {
        let mut svc = ServiceInstance {
            id: "svc-123".into(),
            catalog_id: "whatsapp".into(),
            name: "WhatsApp".into(),
            url: "https://web.whatsapp.com".into(),
            icon_color: "#25D366".into(),
            icon_label: "WA".into(),
            emoji_tag: None,
            zoom_factor: 1.0,
            dark_mode: "native-dark".into(),
            muted: false,
            audio_muted: false,
            sound_muted: false,
            desktop_notifications: true,
            hide_badge: false,
            mute_during_quiet_hours: false,
            auto_sleep_minutes: None,
            auto_sleep_seconds: None,
            sleep_on_minimize: false,
            start_asleep: false,
            keep_active_for_notifications: false,
            permissions: ServicePermissions::default(),
            isolated_profile: false,
            group: None,
            divider_after: false,
            custom_css: None,
            custom_user_agent: None,
            proxy_server: None,
        };
        assert_eq!(resolved_profile_folder(&svc), "shared");
        svc.isolated_profile = true;
        assert_eq!(resolved_profile_folder(&svc), "svc-123");

        // Teams URL migration handles both bare root and paths like /v2/
        svc.url = "https://teams.microsoft.com/v2/".into();
        let mut list = vec![svc];
        migrate_service_urls(&mut list);
        assert_eq!(list[0].url, "https://teams.cloud.microsoft");
    }

    #[test]
    fn reconciles_rail_items_with_folders_and_separators() {
        let mut cfg = AppConfig::default();
        cfg.services.push(ServiceInstance {
            id: "s1".into(),
            catalog_id: "whatsapp".into(),
            name: "WhatsApp".into(),
            url: "https://web.whatsapp.com".into(),
            icon_color: "#25D366".into(),
            icon_label: "WA".into(),
            emoji_tag: None,
            zoom_factor: 1.0,
            dark_mode: "native-dark".into(),
            muted: false,
            audio_muted: false,
            sound_muted: false,
            desktop_notifications: true,
            hide_badge: false,
            mute_during_quiet_hours: false,
            auto_sleep_minutes: None,
            auto_sleep_seconds: None,
            sleep_on_minimize: false,
            start_asleep: false,
            keep_active_for_notifications: false,
            permissions: ServicePermissions::default(),
            isolated_profile: false,
            group: None,
            divider_after: true,
            custom_css: None,
            custom_user_agent: None,
            proxy_server: None,
        });
        cfg.reconcile_rail_items();
        assert_eq!(cfg.rail_items.len(), 2); // Service s1 + migrated Separator

        cfg.rail_items = vec![
            RailItem::Folder {
                id: "f1".into(),
                name: "Work".into(),
                collapsed: false,
                service_ids: vec!["s1".into(), "stale".into()],
            },
            RailItem::Separator { id: "sep1".into() },
        ];
        cfg.reconcile_rail_items();
        assert_eq!(cfg.rail_items.len(), 2);
        if let RailItem::Folder { service_ids, .. } = &cfg.rail_items[0] {
            assert_eq!(service_ids, &vec!["s1".to_string()]);
        } else {
            panic!("expected folder");
        }
    }

    #[test]
    fn rejects_path_traversal_and_unsafe_service_ids() {
        for bad in [
            "",
            "../evil",
            "..\\..\\Windows",
            "a/b",
            "a\\b",
            "CON",
            "nul",
            "shared",
            "SHARED",
            "id with spaces",
        ] {
            assert!(!is_safe_service_id(bad), "expected '{bad}' to be rejected");
        }
        for good in [
            "abc",
            "svc-123",
            "550e8400-e29b-41d4-a716-446655440000",
            "work_mail_2",
        ] {
            assert!(is_safe_service_id(good), "expected '{good}' to be accepted");
        }
    }

    #[test]
    fn validates_backups_and_rejects_malicious_inputs() {
        // Traversal ID in backup JSON must fail before touching state
        let traversal = r##"{
            "services": [{
                "id": "../../Windows",
                "catalogId": "custom",
                "name": "Evil",
                "url": "https://example.com",
                "iconColor": "#25D366",
                "iconLabel": "EV",
                "isolatedProfile": true
            }]
        }"##;
        assert!(validate_and_normalize_backup_json(traversal).is_err());

        // javascript: and file: URLs must be rejected
        let js_url = r##"{
            "services": [{
                "id": "s1",
                "catalogId": "custom",
                "name": "XSS",
                "url": "javascript:alert(1)",
                "iconColor": "#25D366",
                "iconLabel": "XS"
            }]
        }"##;
        assert!(validate_and_normalize_backup_json(js_url).is_err());

        let file_url = r##"{
            "services": [{
                "id": "s1",
                "catalogId": "custom",
                "name": "Local",
                "url": "file:///C:/Windows/win.ini",
                "iconColor": "#25D366",
                "iconLabel": "LC"
            }]
        }"##;
        assert!(validate_and_normalize_backup_json(file_url).is_err());

        // Malicious CSS color injection must be rejected
        let bad_color = r##"{
            "services": [{
                "id": "s1",
                "catalogId": "custom",
                "name": "BadColor",
                "url": "https://example.com",
                "iconColor": "#fff; background:url(javascript:alert(1))",
                "iconLabel": "BC"
            }]
        }"##;
        assert!(validate_and_normalize_backup_json(bad_color).is_err());

        // Disallowed @import / expression() in customCss must be rejected
        let bad_css = r##"{
            "services": [{
                "id": "s1",
                "catalogId": "custom",
                "name": "BadCSS",
                "url": "https://example.com",
                "iconColor": "#25D366",
                "iconLabel": "BC",
                "customCss": "@import url('https://evil.com/leak.css');"
            }]
        }"##;
        assert!(validate_and_normalize_backup_json(bad_css).is_err());

        // Oversized backup (> 2 MiB) must be rejected
        let huge = " ".repeat(MAX_BACKUP_JSON_BYTES + 16);
        assert!(validate_and_normalize_backup_json(&huge).is_err());

        // Valid backup with permissions & preset passes cleanly
        let valid = r##"{
            "services": [{
                "id": "svc-1",
                "catalogId": "whatsapp",
                "name": "WhatsApp",
                "url": "https://web.whatsapp.com",
                "iconColor": "#25D366",
                "iconLabel": "WA",
                "keepActiveForNotifications": true
            }],
            "activeServiceId": "svc-1",
            "settings": {
                "linkRules": [{"pattern": "https://Zoom.US:443/j/123", "action": "default-browser"}],
                "workspacePresets": [{"id": "p1", "name": "Focus", "globalMute": true}]
            }
        }"##;
        let parsed = validate_and_normalize_backup_json(valid).expect("valid backup should pass");
        assert_eq!(parsed.settings.link_rules[0].pattern, "zoom.us");
        assert_eq!(parsed.settings.workspace_presets.len(), 1);
    }

    #[test]
    fn validates_custom_user_agent_and_proxy_server() {
        assert!(validate_custom_user_agent("Mozilla/5.0 Chrome/131.0").is_ok());
        assert!(validate_custom_user_agent("Bad\nHeader").is_err());
        assert!(validate_proxy_server("http://127.0.0.1:8080").is_ok());
        assert!(validate_proxy_server("socks5://127.0.0.1:1080").is_ok());
        assert!(validate_proxy_server("javascript:alert(1)").is_err());
        assert!(validate_proxy_server("http://127.0.0.1:8080 --evil-flag").is_err());
    }
}
