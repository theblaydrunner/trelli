use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use tauri::{AppHandle, Manager};

pub const DEFAULT_SIDEBAR_WIDTH: f64 = 64.0;
pub const DEFAULT_ICON_SIZE: f64 = 42.0;
pub const CUSTOM_TITLEBAR_HEIGHT: f64 = 36.0;
pub const ADDRESS_BAR_HEIGHT: f64 = 34.0;
pub const EXPANDED_SIDEBAR_WIDTH: f64 = 196.0;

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
    "glass-drop".to_string()
}

fn default_sleep_mode() -> String {
    "deep".to_string()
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
            window_x: None,
            window_y: None,
            window_w: None,
            window_h: None,
            window_maximized: false,
            show_shortcut_hints: true,
            confirm_before_remove: true,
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
                self.rail_items.push(RailItem::Service { id: svc.id.clone() });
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

pub fn profile_dir(app: &AppHandle, service_id: &str) -> Result<PathBuf, String> {
    let dir = data_root(app)?.join("profiles").join(service_id);
    fs::create_dir_all(&dir).map_err(|e| format!("Failed to create profile dir: {e}"))?;
    Ok(dir)
}

pub fn service_data_dir(app: &AppHandle, service: &ServiceInstance) -> Result<PathBuf, String> {
    // Stable deterministic profile folder — preserved across all future Trelli updates.
    let folder = resolved_profile_folder(service);
    let dir = data_root(app)?.join("profiles").join(folder);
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
    fs::write(path, json).map_err(|e| format!("Failed to write config: {e}"))?;
    Ok(())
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
            desktop_notifications: true,
            hide_badge: false,
            mute_during_quiet_hours: false,
            auto_sleep_minutes: None,
            auto_sleep_seconds: None,
            sleep_on_minimize: false,
            start_asleep: false,
            isolated_profile: false,
            group: None,
            divider_after: false,
            custom_css: None,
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
            desktop_notifications: true,
            hide_badge: false,
            mute_during_quiet_hours: false,
            auto_sleep_minutes: None,
            auto_sleep_seconds: None,
            sleep_on_minimize: false,
            start_asleep: false,
            isolated_profile: false,
            group: None,
            divider_after: true,
            custom_css: None,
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
}
