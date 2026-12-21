mod adblock;
mod config;
mod notifications;
mod stats;
mod webviews;

use adblock::AdBlocker;
use config::{
    data_root, load_config, profile_dir, save_config, sync_windows_startup,
    validate_and_normalize_backup_json, validate_and_normalize_config, validate_http_url,
    AppConfig, AppSettings, RailItem, ServiceInstance, ServicePermissions, WorkspacePreset,
};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use std::time::{Duration, Instant};
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, State, UserAttentionType, WindowEvent};
use uuid::Uuid;
use webviews::{LayoutMetrics, RuntimePolicies};

const TRAY_ID: &str = "main-tray";

struct AppStateInner {
    config: AppConfig,
    overlay_open: bool,
    policies: RuntimePolicies,
    unread_counts: HashMap<String, u32>,
    last_chime_at: HashMap<String, Instant>,
    last_nonzero_unread_at: HashMap<String, Instant>,
    last_blurred_at: Option<Instant>,
    sleeping_ids: HashSet<String>,
    popped_out_ids: HashSet<String>,
    last_active: HashMap<String, Instant>,
}

struct AppState {
    inner: Mutex<AppStateInner>,
    quitting: AtomicBool,
    global_hotkey_enabled: Arc<AtomicBool>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct AppStateSnapshot {
    services: Vec<ServiceInstance>,
    active_service_id: Option<String>,
    rail_items: Vec<RailItem>,
    settings: AppSettings,
    data_dir: String,
    version: String,
    blocked_requests: u64,
    adblock_rule_count: usize,
    unread_counts: HashMap<String, u32>,
    sleeping_ids: Vec<String>,
    popped_out_ids: Vec<String>,
    in_quiet_hours: bool,
    is_portable_install: bool,
}

fn detect_is_portable() -> bool {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|dir| !dir.join("uninstall.exe").exists()))
        .unwrap_or(true)
}

impl AppStateInner {
    fn layout(&self) -> LayoutMetrics {
        LayoutMetrics {
            sidebar_width: self.config.effective_sidebar_width(),
            horizontal_height: self.config.effective_horizontal_height(),
            titlebar_height: self.config.titlebar_height(),
            address_bar_height: self.config.address_bar_height(),
            layout_mode: self.config.settings.layout_mode.clone(),
            split_ratio: self.config.settings.split_ratio,
        }
    }

    fn is_in_quiet_hours(&self) -> bool {
        if !self.config.settings.quiet_hours_enabled {
            return false;
        }
        notifications::is_in_quiet_hours(
            notifications::current_local_minutes(),
            &self.config.settings.quiet_hours_start,
            &self.config.settings.quiet_hours_end,
        )
    }

    fn is_globally_silenced(&self) -> bool {
        if self.config.settings.global_mute {
            return true;
        }
        if let Some(until) = self.config.settings.pause_until_epoch {
            if notifications::current_epoch_secs() < until {
                return true;
            }
        }
        false
    }

    fn alertable_unread_total(&self) -> u32 {
        if self.is_globally_silenced() {
            return 0;
        }
        let quiet = self.is_in_quiet_hours();
        let mut total = 0u32;
        for svc in &self.config.services {
            if svc.muted || svc.hide_badge || (quiet && svc.mute_during_quiet_hours) {
                continue;
            }
            total = total.saturating_add(*self.unread_counts.get(&svc.id).unwrap_or(&0));
        }
        total
    }

    fn snapshot(&self, app: &AppHandle) -> AppStateSnapshot {
        let data_dir = data_root(app)
            .map(|p| p.display().to_string())
            .unwrap_or_default();
        AppStateSnapshot {
            services: self.config.services.clone(),
            active_service_id: self.config.active_service_id.clone(),
            rail_items: self.config.rail_items.clone(),
            settings: self.config.settings.clone(),
            data_dir,
            version: env!("CARGO_PKG_VERSION").to_string(),
            blocked_requests: self.policies.adblocker.blocked_count(),
            adblock_rule_count: self.policies.adblocker.rule_count(),
            unread_counts: self.unread_counts.clone(),
            sleeping_ids: self.sleeping_ids.iter().cloned().collect(),
            popped_out_ids: self.popped_out_ids.iter().cloned().collect(),
            in_quiet_hours: self.is_in_quiet_hours(),
            is_portable_install: detect_is_portable(),
        }
    }
}

pub fn refresh_tray_and_badges(app: &AppHandle) {
    let state = app.state::<AppState>();
    let (alert_total, tray_style, unread_breakdown, snapshot) = {
        let inner = state.inner.lock().expect("state lock poisoned");
        let quiet = inner.is_in_quiet_hours();
        let silenced = inner.is_globally_silenced();
        let breakdown: Vec<String> = if silenced {
            Vec::new()
        } else {
            inner
                .config
                .services
                .iter()
                .filter_map(|s| {
                    if s.muted || s.hide_badge || (quiet && s.mute_during_quiet_hours) {
                        return None;
                    }
                    let c = *inner.unread_counts.get(&s.id).unwrap_or(&0);
                    if c > 0 {
                        Some(format!("{} ({c})", s.name))
                    } else {
                        None
                    }
                })
                .collect()
        };
        (
            inner.alertable_unread_total(),
            inner.config.settings.tray_icon_style.clone(),
            breakdown,
            inner.snapshot(app),
        )
    };

    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        let icon = notifications::styled_tray_icon(&tray_style, alert_total > 0)
            .or_else(notifications::normal_tray_icon);
        if let Some(img) = icon {
            let _ = tray.set_icon(Some(img));
        }
        let tip = if !unread_breakdown.is_empty() {
            let joined = unread_breakdown.join(", ");
            if joined.len() > 110 {
                format!("Trelli — {alert_total} unread")
            } else {
                format!("Trelli — {joined}")
            }
        } else if alert_total > 0 {
            format!("Trelli — {alert_total} unread")
        } else {
            "Trelli".to_string()
        };
        let _ = tray.set_tooltip(Some(tip));
    }

    if let Some(win) = app.get_window("main") {
        if let Some(tb_icon) = notifications::styled_taskbar_icon(&tray_style) {
            let _ = win.set_icon(tb_icon);
        }
        if alert_total > 0 {
            let _ = win.set_overlay_icon(Some(notifications::taskbar_unread_badge()));
        } else {
            let _ = win.set_overlay_icon(None);
        }
    }

    let _ = app.emit("trelli://state-sync", snapshot);
}

pub fn on_service_unread(app: &AppHandle, service_id: &str, count: u32) {
    let (changed, should_flash, sound_to_play) = {
        let state = app.state::<AppState>();
        let mut inner = state.inner.lock().expect("state lock poisoned");
        let prev = inner.unread_counts.get(service_id).copied().unwrap_or(0);
        let now = Instant::now();
        let prev_nonzero_at = inner.last_nonzero_unread_at.get(service_id).copied();
        if count > 0 {
            inner
                .last_nonzero_unread_at
                .insert(service_id.to_string(), now);
        }
        if prev != count {
            // Detect web apps that flash document.title every 1-2s ("(1) WhatsApp" <-> "John sent a message"):
            // If count drops to 0 briefly and jumps right back within 6s, treat it as title-flash jitter, not a new message!
            let was_title_flash = prev == 0
                && count > 0
                && prev_nonzero_at
                    .map(|t| now.duration_since(t) < Duration::from_secs(6))
                    .unwrap_or(false);
            inner.unread_counts.insert(service_id.to_string(), count);
            let increased = count > prev && !was_title_flash;
            let (svc_silenced, svc_sound_muted) = inner
                .config
                .services
                .iter()
                .find(|s| s.id == service_id)
                .map(|s| {
                    let silenced = inner.is_globally_silenced()
                        || s.muted
                        || s.hide_badge
                        || (inner.is_in_quiet_hours() && s.mute_during_quiet_hours);
                    (silenced, s.sound_muted)
                })
                .unwrap_or((inner.is_globally_silenced(), false));
            let flash = increased && !svc_silenced && inner.config.settings.flash_taskbar_on_unread;
            let on_cooldown = inner
                .last_chime_at
                .get(service_id)
                .map(|t| now.duration_since(*t) < Duration::from_secs(15))
                .unwrap_or(false);
            let sound = if increased
                && !svc_silenced
                && !svc_sound_muted
                && !on_cooldown
                && inner.config.settings.notification_sound != "none"
            {
                inner.last_chime_at.insert(service_id.to_string(), now);
                Some(inner.config.settings.notification_sound.clone())
            } else {
                None
            };
            (true, flash, sound)
        } else {
            (false, false, None)
        }
    };

    if changed {
        refresh_tray_and_badges(app);
        if let Some(sound_id) = sound_to_play {
            let _ = app.emit("trelli://play-sound", sound_id);
        }
        if should_flash {
            if let Some(win) = app.get_window("main") {
                if !win.is_focused().unwrap_or(false) {
                    let _ = win.request_user_attention(Some(UserAttentionType::Informational));
                }
            }
        }
    }
}

fn schedule_memory_trim() {
    std::thread::spawn(|| {
        std::thread::sleep(Duration::from_millis(1500));
        stats::trim_process_tree_memory();
    });
}

fn sync_island_from_state(app: &AppHandle) {
    let state = app.state::<AppState>();
    let (layout, offset_pct, count, overlay_open) = {
        let inner = state.inner.lock().expect("state lock poisoned");
        (
            inner.layout(),
            inner.config.settings.island_offset_pct,
            inner.config.services.len(),
            inner.overlay_open,
        )
    };
    webviews::sync_island_window(app, &layout, offset_pct, count, overlay_open);
}

fn sleep_webview_by_mode(app: &AppHandle, id: &str, sleep_mode: &str) {
    if sleep_mode == "fast" {
        webviews::suspend_service_webview(app, id);
    } else {
        webviews::close_service_webview(app, id);
    }
}

fn effective_auto_sleep_secs(svc: &ServiceInstance, global_default: Option<u32>) -> Option<u32> {
    if let Some(s) = svc.auto_sleep_seconds {
        return if s > 0 { Some(s) } else { None };
    }
    if let Some(m) = svc.auto_sleep_minutes.filter(|&m| m > 0) {
        return Some(m.saturating_mul(60));
    }
    global_default.filter(|&s| s > 0)
}

fn schedule_minimize_sleep(app: AppHandle) {
    std::thread::spawn(move || {
        // Short 3s grace window so rapid hide/show toggles don't thrash webviews
        std::thread::sleep(Duration::from_secs(3));
        let still_hidden = app
            .get_window("main")
            .map(|w| !w.is_visible().unwrap_or(true) || w.is_minimized().unwrap_or(false))
            .unwrap_or(false);
        if !still_hidden {
            return;
        }
        let (to_sleep, sleep_mode) = {
            let state = app.state::<AppState>();
            let inner = state.inner.lock().expect("state lock poisoned");
            let list: Vec<String> = inner
                .config
                .services
                .iter()
                .filter(|s| s.sleep_on_minimize && !inner.sleeping_ids.contains(&s.id))
                .map(|s| s.id.clone())
                .collect();
            (list, inner.config.settings.sleep_mode.clone())
        };
        if to_sleep.is_empty() {
            return;
        }
        let mut actually_slept = Vec::new();
        for id in to_sleep {
            if webviews::is_service_playing_audio(&app, &id) {
                continue;
            }
            sleep_webview_by_mode(&app, &id, &sleep_mode);
            actually_slept.push(id);
        }
        if !actually_slept.is_empty() {
            {
                let state = app.state::<AppState>();
                let mut inner = state.inner.lock().expect("state lock poisoned");
                for id in actually_slept {
                    inner.sleeping_ids.insert(id);
                }
            }
            schedule_memory_trim();
            refresh_tray_and_badges(&app);
        }
    });
}

pub fn focus_service_from_notification(app: &AppHandle, service_id: &str) {
    let (services, active_id, split_id, sleeping, layout, policies, open_ext, snapshot) = {
        let state = app.state::<AppState>();
        let mut inner = state.inner.lock().expect("state lock poisoned");
        if !inner.config.services.iter().any(|s| s.id == service_id) {
            return;
        }
        let now = Instant::now();
        if let Some(prev_id) = inner.config.active_service_id.clone() {
            if prev_id != service_id {
                inner.last_active.insert(prev_id, now);
            }
        }
        inner.last_active.insert(service_id.to_string(), now);
        inner.sleeping_ids.remove(service_id);
        inner.config.active_service_id = Some(service_id.to_string());
        inner.overlay_open = false;
        let _ = save_config(app, &inner.config);
        (
            inner.config.services.clone(),
            inner.config.active_service_id.clone(),
            inner.config.settings.split_service_id.clone(),
            inner.sleeping_ids.clone(),
            inner.layout(),
            inner.policies.clone(),
            inner.config.settings.open_external_in_browser,
            inner.snapshot(app),
        )
    };

    if let Some(win) = app.get_window("main") {
        let _ = win.unminimize();
        let _ = win.show();
        let _ = win.set_focus();
    }
    webviews::sync_visibility(
        app,
        &services,
        active_id.as_deref(),
        split_id.as_deref(),
        &sleeping,
        false,
        &layout,
        &policies,
        open_ext,
    );
    sync_island_from_state(app);
    let _ = app.emit("trelli://state-sync", snapshot);
}

pub fn toggle_main_window(app: &AppHandle) {
    if let Some(win) = app.get_window("main") {
        let is_visible = win.is_visible().unwrap_or(false);
        let is_minimized = win.is_minimized().unwrap_or(false);
        let is_focused = win.is_focused().unwrap_or(false);
        let (services, active_id, split_id, layout, overlay_open, recently_focused) = {
            let state = app.state::<AppState>();
            let inner = state.inner.lock().expect("state lock poisoned");
            // Clicking the Windows system tray icon briefly transfers focus to Shell_TrayWnd
            // right before the click event fires (~50-250ms). Only treat the window as
            // "already foreground" if it is focused right now or was blurred < 350ms ago.
            let recent = inner
                .last_blurred_at
                .map(|t| t.elapsed() < Duration::from_millis(350))
                .unwrap_or(false);
            (
                inner.config.services.clone(),
                inner.config.active_service_id.clone(),
                inner.config.settings.split_service_id.clone(),
                inner.layout(),
                inner.overlay_open,
                is_focused || recent,
            )
        };
        if is_visible && !is_minimized && recently_focused {
            let _ = win.hide();
            webviews::set_all_memory_target_low(app, &services, true);
            sync_island_from_state(app);
            schedule_minimize_sleep(app.clone());
            schedule_memory_trim();
        } else {
            let _ = win.unminimize();
            let _ = win.show();
            let _ = win.set_focus();
            if let Some(ref aid) = active_id {
                if let Some(active_svc) = services.iter().find(|s| &s.id == aid) {
                    webviews::set_all_memory_target_low(
                        app,
                        std::slice::from_ref(active_svc),
                        false,
                    );
                }
            }
            if !overlay_open {
                webviews::resize_all(
                    app,
                    &services,
                    active_id.as_deref(),
                    split_id.as_deref(),
                    &layout,
                );
            }
            sync_island_from_state(app);
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AddServicePayload {
    catalog_id: String,
    name: String,
    url: String,
    icon_color: String,
    icon_label: String,
    emoji_tag: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct UpdateServicePayload {
    id: String,
    name: String,
    icon_color: String,
    emoji_tag: Option<String>,
    zoom_factor: Option<f64>,
    dark_mode: Option<String>,
    muted: Option<bool>,
    sound_muted: Option<bool>,
    desktop_notifications: Option<bool>,
    hide_badge: Option<bool>,
    mute_during_quiet_hours: Option<bool>,
    auto_sleep_minutes: Option<u32>,
    auto_sleep_seconds: Option<u32>,
    sleep_on_minimize: Option<bool>,
    start_asleep: Option<bool>,
    keep_active_for_notifications: Option<bool>,
    permissions: Option<ServicePermissions>,
    group: Option<String>,
    divider_after: Option<bool>,
    custom_css: Option<String>,
    custom_user_agent: Option<String>,
    proxy_server: Option<String>,
}

#[tauri::command]
fn get_state(app: AppHandle, state: State<'_, AppState>) -> AppStateSnapshot {
    let inner = state.inner.lock().expect("state lock poisoned");
    inner.snapshot(&app)
}

#[tauri::command]
async fn add_service(
    app: AppHandle,
    state: State<'_, AppState>,
    payload: AddServicePayload,
) -> Result<AppStateSnapshot, String> {
    let trimmed_url = payload.url.trim();
    let normalized_url =
        if trimmed_url.starts_with("http://") || trimmed_url.starts_with("https://") {
            trimmed_url.to_string()
        } else {
            format!("https://{trimmed_url}")
        };

    let parsed_url = validate_http_url(&normalized_url)?;
    let normalized_url = parsed_url.to_string();

    let (service, services, active_id, split_id, sleeping, layout, policies, open_ext, snapshot) = {
        let mut inner = state.inner.lock().expect("state lock poisoned");
        let has_duplicate = inner
            .config
            .services
            .iter()
            .any(|s| s.catalog_id == payload.catalog_id && payload.catalog_id != "custom");
        let service = ServiceInstance {
            id: Uuid::new_v4().to_string(),
            catalog_id: payload.catalog_id,
            name: payload.name.trim().to_string(),
            url: normalized_url,
            icon_color: payload.icon_color,
            icon_label: payload.icon_label,
            emoji_tag: payload.emoji_tag.filter(|s| !s.trim().is_empty()),
            zoom_factor: 1.0,
            dark_mode: inner.config.settings.default_dark_mode.clone(),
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
            isolated_profile: has_duplicate,
            group: None,
            divider_after: false,
            custom_css: None,
            custom_user_agent: None,
            proxy_server: None,
        };
        inner.last_active.insert(service.id.clone(), Instant::now());
        if let Ok(mut map) = inner.policies.desktop_notifications.write() {
            map.insert(
                service.id.clone(),
                service.desktop_notifications && !service.muted,
            );
        }
        if let Ok(mut pmap) = inner.policies.service_permissions.write() {
            pmap.insert(service.id.clone(), service.permissions.clone());
        }
        inner.config.services.push(service.clone());
        inner.config.reconcile_rail_items();
        inner.config.active_service_id = Some(service.id.clone());
        inner.overlay_open = false;
        save_config(&app, &inner.config)?;
        (
            service,
            inner.config.services.clone(),
            inner.config.active_service_id.clone(),
            inner.config.settings.split_service_id.clone(),
            inner.sleeping_ids.clone(),
            inner.layout(),
            inner.policies.clone(),
            inner.config.settings.open_external_in_browser,
            inner.snapshot(&app),
        )
    };

    webviews::ensure_service_webview(&app, &service, &layout, &policies, open_ext, true)?;
    webviews::sync_visibility(
        &app,
        &services,
        active_id.as_deref(),
        split_id.as_deref(),
        &sleeping,
        false,
        &layout,
        &policies,
        open_ext,
    );
    sync_island_from_state(&app);
    refresh_tray_and_badges(&app);

    Ok(snapshot)
}

#[tauri::command]
async fn switch_service(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> Result<AppStateSnapshot, String> {
    let (
        services,
        active_id,
        split_id,
        sleeping,
        overlay_open,
        layout,
        policies,
        open_ext,
        snapshot,
    ) = {
        let mut inner = state.inner.lock().expect("state lock poisoned");
        if !inner.config.services.iter().any(|s| s.id == id) {
            return Err("Service not found".into());
        }
        inner.sleeping_ids.remove(&id);
        let now = Instant::now();
        // Stamp the service we are LEAVING so its idle auto-sleep countdown starts right now!
        if let Some(prev_id) = inner.config.active_service_id.clone() {
            inner.last_active.insert(prev_id, now);
        }
        inner.last_active.insert(id.clone(), now);
        inner.config.active_service_id = Some(id);
        inner.overlay_open = false;
        save_config(&app, &inner.config)?;
        (
            inner.config.services.clone(),
            inner.config.active_service_id.clone(),
            inner.config.settings.split_service_id.clone(),
            inner.sleeping_ids.clone(),
            inner.overlay_open,
            inner.layout(),
            inner.policies.clone(),
            inner.config.settings.open_external_in_browser,
            inner.snapshot(&app),
        )
    };

    webviews::sync_visibility(
        &app,
        &services,
        active_id.as_deref(),
        split_id.as_deref(),
        &sleeping,
        overlay_open,
        &layout,
        &policies,
        open_ext,
    );

    Ok(snapshot)
}

#[tauri::command]
async fn sleep_service(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> Result<AppStateSnapshot, String> {
    let sleep_mode = {
        let inner = state.inner.lock().expect("state lock poisoned");
        inner.config.settings.sleep_mode.clone()
    };
    sleep_webview_by_mode(&app, &id, &sleep_mode);

    let (
        services,
        active_id,
        split_id,
        sleeping,
        overlay_open,
        layout,
        policies,
        open_ext,
        snapshot,
    ) = {
        let mut inner = state.inner.lock().expect("state lock poisoned");
        inner.sleeping_ids.insert(id.clone());
        if inner.config.settings.split_service_id.as_deref() == Some(id.as_str()) {
            inner.config.settings.split_service_id = None;
        }
        if inner.config.active_service_id.as_deref() == Some(id.as_str()) {
            inner.config.active_service_id = inner
                .config
                .services
                .iter()
                .find(|s| !inner.sleeping_ids.contains(&s.id))
                .map(|s| s.id.clone());
        }
        (
            inner.config.services.clone(),
            inner.config.active_service_id.clone(),
            inner.config.settings.split_service_id.clone(),
            inner.sleeping_ids.clone(),
            inner.overlay_open,
            inner.layout(),
            inner.policies.clone(),
            inner.config.settings.open_external_in_browser,
            inner.snapshot(&app),
        )
    };

    webviews::sync_visibility(
        &app,
        &services,
        active_id.as_deref(),
        split_id.as_deref(),
        &sleeping,
        overlay_open,
        &layout,
        &policies,
        open_ext,
    );
    schedule_memory_trim();
    refresh_tray_and_badges(&app);
    Ok(snapshot)
}

/// Wakes a sleeping service quietly in the background without switching the active tab or closing modals.
#[tauri::command]
async fn wake_service(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> Result<AppStateSnapshot, String> {
    let (service, layout, policies, open_ext, snapshot) = {
        let mut inner = state.inner.lock().expect("state lock poisoned");
        let svc = inner
            .config
            .services
            .iter()
            .find(|s| s.id == id)
            .cloned()
            .ok_or_else(|| "Service not found".to_string())?;
        inner.sleeping_ids.remove(&id);
        inner.last_active.insert(id.clone(), Instant::now());
        (
            svc,
            inner.layout(),
            inner.policies.clone(),
            inner.config.settings.open_external_in_browser,
            inner.snapshot(&app),
        )
    };

    // Resume if fast-suspended, or spawn hidden in the background with Low Memory Target
    webviews::resume_service_webview(&app, &id);
    let _ = webviews::ensure_service_webview(&app, &service, &layout, &policies, open_ext, false);
    refresh_tray_and_badges(&app);
    Ok(snapshot)
}

#[tauri::command]
async fn toggle_service_audio_mute(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> Result<AppStateSnapshot, String> {
    let (new_muted, snapshot) = {
        let mut inner = state.inner.lock().expect("state lock poisoned");
        let svc = inner
            .config
            .services
            .iter_mut()
            .find(|s| s.id == id)
            .ok_or_else(|| "Service not found".to_string())?;
        svc.audio_muted = !svc.audio_muted;
        let m = svc.audio_muted;
        save_config(&app, &inner.config)?;
        (m, inner.snapshot(&app))
    };

    webviews::apply_service_audio_mute(&app, &id, new_muted);
    refresh_tray_and_badges(&app);
    Ok(snapshot)
}

#[tauri::command]
async fn sleep_all_inactive(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<AppStateSnapshot, String> {
    let (to_sleep, sleep_mode) = {
        let inner = state.inner.lock().expect("state lock poisoned");
        let list: Vec<String> = inner
            .config
            .services
            .iter()
            .filter(|s| {
                inner.config.active_service_id.as_deref() != Some(s.id.as_str())
                    && inner.config.settings.split_service_id.as_deref() != Some(s.id.as_str())
                    && !inner.sleeping_ids.contains(&s.id)
            })
            .map(|s| s.id.clone())
            .collect();
        (list, inner.config.settings.sleep_mode.clone())
    };

    let mut actually_slept = Vec::new();
    for id in to_sleep {
        if webviews::is_service_playing_audio(&app, &id) {
            continue;
        }
        sleep_webview_by_mode(&app, &id, &sleep_mode);
        actually_slept.push(id);
    }

    let snapshot = {
        let mut inner = state.inner.lock().expect("state lock poisoned");
        for id in actually_slept {
            inner.sleeping_ids.insert(id);
        }
        inner.snapshot(&app)
    };

    schedule_memory_trim();
    refresh_tray_and_badges(&app);
    Ok(snapshot)
}

#[tauri::command]
fn mark_service_read(app: AppHandle, id: String) {
    on_service_unread(&app, &id, 0);
}

#[tauri::command]
async fn update_service(
    app: AppHandle,
    state: State<'_, AppState>,
    payload: UpdateServicePayload,
) -> Result<AppStateSnapshot, String> {
    let trimmed = payload.name.trim();
    if trimmed.is_empty() {
        return Err("Name cannot be empty".into());
    }

    let (
        zoom_to_apply,
        dark_mode_to_apply,
        isolated_profile,
        custom_css_to_apply,
        ua_to_apply,
        proxy_changed,
        perms_to_apply,
        allow_notif,
        recreate_ctx,
        snapshot,
    ) = {
        let mut inner = state.inner.lock().expect("state lock poisoned");
        let globally_silenced = inner.is_globally_silenced();
        let svc = inner
            .config
            .services
            .iter_mut()
            .find(|s| s.id == payload.id)
            .ok_or_else(|| "Service not found".to_string())?;
        svc.name = trimmed.to_string();
        svc.icon_color = payload.icon_color;
        svc.emoji_tag = payload.emoji_tag.filter(|s| !s.trim().is_empty());
        if let Some(z) = payload.zoom_factor {
            svc.zoom_factor = z.clamp(0.5, 2.0);
        }
        if let Some(dm) = payload.dark_mode {
            svc.dark_mode = dm;
        }
        if let Some(m) = payload.muted {
            svc.muted = m;
        }
        if let Some(sm) = payload.sound_muted {
            svc.sound_muted = sm;
        }
        if let Some(dn) = payload.desktop_notifications {
            svc.desktop_notifications = dn;
        }
        if let Some(hb) = payload.hide_badge {
            svc.hide_badge = hb;
        }
        if let Some(mq) = payload.mute_during_quiet_hours {
            svc.mute_during_quiet_hours = mq;
        }
        svc.auto_sleep_minutes = payload.auto_sleep_minutes.filter(|&m| m > 0);
        if let Some(secs) = payload.auto_sleep_seconds {
            svc.auto_sleep_seconds = if secs > 0 { Some(secs) } else { None };
            // Clear legacy minutes field once seconds is explicitly saved
            svc.auto_sleep_minutes = None;
        }
        if let Some(som) = payload.sleep_on_minimize {
            svc.sleep_on_minimize = som;
        }
        if let Some(sa) = payload.start_asleep {
            svc.start_asleep = sa;
        }
        if let Some(ka) = payload.keep_active_for_notifications {
            svc.keep_active_for_notifications = ka;
        }
        if let Some(perms) = payload.permissions {
            svc.permissions = perms;
        }
        svc.group = payload.group.filter(|g| !g.trim().is_empty());
        if let Some(div) = payload.divider_after {
            svc.divider_after = div;
        }
        if let Some(css) = payload.custom_css {
            if css.trim().is_empty() {
                svc.custom_css = None;
            } else {
                config::validate_custom_css(&css)?;
                svc.custom_css = Some(css);
            }
        }
        if let Some(ua) = payload.custom_user_agent {
            if ua.trim().is_empty() {
                svc.custom_user_agent = None;
            } else {
                svc.custom_user_agent = Some(config::validate_custom_user_agent(&ua)?);
            }
        }
        let mut proxy_changed = false;
        if let Some(proxy) = payload.proxy_server {
            let new_proxy = if proxy.trim().is_empty() {
                None
            } else {
                Some(config::validate_proxy_server(&proxy)?)
            };
            if svc.proxy_server != new_proxy {
                proxy_changed = true;
                svc.proxy_server = new_proxy;
                if svc.proxy_server.is_some() {
                    svc.isolated_profile = true;
                }
            }
        }
        let z = svc.zoom_factor;
        let dm = svc.dark_mode.clone();
        let iso = svc.isolated_profile;
        let css = svc.custom_css.clone();
        let ua = svc.custom_user_agent.clone();
        let perms_clone = svc.permissions.clone();
        let allow_n = svc.desktop_notifications && !svc.muted && !globally_silenced;
        if let Ok(mut map) = inner.policies.desktop_notifications.write() {
            map.insert(payload.id.clone(), allow_n);
        }
        if let Ok(mut pmap) = inner.policies.service_permissions.write() {
            pmap.insert(payload.id.clone(), perms_clone.clone());
        }
        save_config(&app, &inner.config)?;
        let recreate_ctx = if proxy_changed {
            Some((
                inner.config.services.clone(),
                inner.config.active_service_id.clone(),
                inner.config.settings.split_service_id.clone(),
                inner.sleeping_ids.clone(),
                inner.overlay_open,
                inner.layout(),
                inner.policies.clone(),
                inner.config.settings.open_external_in_browser,
            ))
        } else {
            None
        };
        (
            z,
            dm,
            iso,
            css,
            ua,
            proxy_changed,
            perms_clone,
            allow_n,
            recreate_ctx,
            inner.snapshot(&app),
        )
    };

    if proxy_changed {
        webviews::close_service_webview(&app, &payload.id);
        webviews::close_popout_service_window(&app, &payload.id);
        if let Some((
            services,
            active_id,
            split_id,
            sleeping,
            overlay_open,
            layout,
            policies,
            open_ext,
        )) = recreate_ctx
        {
            webviews::sync_visibility(
                &app,
                &services,
                active_id.as_deref(),
                split_id.as_deref(),
                &sleeping,
                overlay_open,
                &layout,
                &policies,
                open_ext,
            );
        }
    } else {
        let _ = webviews::set_service_zoom_webview(&app, &payload.id, zoom_to_apply);
        webviews::apply_service_dark_mode(&app, &payload.id, &dark_mode_to_apply, isolated_profile);
        webviews::apply_service_custom_css(&app, &payload.id, custom_css_to_apply.as_deref());
        webviews::apply_service_user_agent(&app, &payload.id, ua_to_apply.as_deref());
        webviews::apply_service_media_permissions(&app, &payload.id, &perms_to_apply);
        webviews::apply_service_desktop_notifications(&app, &payload.id, allow_notif);
    }
    refresh_tray_and_badges(&app);
    Ok(snapshot)
}

#[tauri::command]
async fn set_service_zoom(
    app: AppHandle,
    state: State<'_, AppState>,
    id: Option<String>,
    zoom_factor: f64,
) -> Result<AppStateSnapshot, String> {
    let clamped = (zoom_factor.clamp(0.5, 2.0) * 100.0).round() / 100.0;
    let (target_id, snapshot) = {
        let mut inner = state.inner.lock().expect("state lock poisoned");
        let target = id
            .or_else(|| inner.config.active_service_id.clone())
            .ok_or_else(|| "No active service".to_string())?;
        let svc = inner
            .config
            .services
            .iter_mut()
            .find(|s| s.id == target)
            .ok_or_else(|| "Service not found".to_string())?;
        svc.zoom_factor = clamped;
        save_config(&app, &inner.config)?;
        (target, inner.snapshot(&app))
    };

    webviews::set_service_zoom_webview(&app, &target_id, clamped)?;
    Ok(snapshot)
}

#[tauri::command]
fn reorder_services(
    app: AppHandle,
    state: State<'_, AppState>,
    ordered_ids: Vec<String>,
) -> Result<AppStateSnapshot, String> {
    let mut inner = state.inner.lock().expect("state lock poisoned");
    let mut reordered = Vec::with_capacity(inner.config.services.len());

    for id in &ordered_ids {
        if let Some(svc) = inner.config.services.iter().find(|s| &s.id == id) {
            reordered.push(svc.clone());
        }
    }
    for svc in &inner.config.services {
        if !reordered.iter().any(|r| r.id == svc.id) {
            reordered.push(svc.clone());
        }
    }

    inner.config.services = reordered;
    save_config(&app, &inner.config)?;
    Ok(inner.snapshot(&app))
}

#[tauri::command]
fn update_rail_items(
    app: AppHandle,
    state: State<'_, AppState>,
    rail_items: Vec<RailItem>,
) -> Result<AppStateSnapshot, String> {
    let snapshot = {
        let mut inner = state.inner.lock().expect("state lock poisoned");
        inner.config.rail_items = rail_items;
        inner.config.reconcile_rail_items();
        save_config(&app, &inner.config)?;
        inner.snapshot(&app)
    };
    refresh_tray_and_badges(&app);
    Ok(snapshot)
}

#[tauri::command]
async fn remove_service(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> Result<AppStateSnapshot, String> {
    webviews::close_service_webview(&app, &id);
    webviews::close_popout_service_window(&app, &id);

    let (
        was_isolated,
        services,
        active_id,
        split_id,
        sleeping,
        overlay_open,
        layout,
        policies,
        open_ext,
        snapshot,
    ) = {
        let mut inner = state.inner.lock().expect("state lock poisoned");
        let was_isolated = inner
            .config
            .services
            .iter()
            .find(|s| s.id == id)
            .map(|s| s.isolated_profile)
            .unwrap_or(false);
        inner.config.services.retain(|s| s.id != id);
        inner.config.reconcile_rail_items();
        inner.unread_counts.remove(&id);
        inner.sleeping_ids.remove(&id);
        inner.popped_out_ids.remove(&id);
        inner.last_active.remove(&id);
        if let Ok(mut map) = inner.policies.desktop_notifications.write() {
            map.remove(&id);
        }
        if let Ok(mut pmap) = inner.policies.service_permissions.write() {
            pmap.remove(&id);
        }
        for preset in &mut inner.config.settings.workspace_presets {
            if preset.active_service_id.as_deref() == Some(id.as_str()) {
                preset.active_service_id = None;
            }
            if preset.split_service_id.as_deref() == Some(id.as_str()) {
                preset.split_service_id = None;
            }
        }
        if inner.config.settings.split_service_id.as_deref() == Some(id.as_str()) {
            inner.config.settings.split_service_id = None;
        }
        if inner.config.active_service_id.as_deref() == Some(id.as_str()) {
            inner.config.active_service_id = inner.config.services.first().map(|s| s.id.clone());
        }
        save_config(&app, &inner.config)?;
        (
            was_isolated,
            inner.config.services.clone(),
            inner.config.active_service_id.clone(),
            inner.config.settings.split_service_id.clone(),
            inner.sleeping_ids.clone(),
            inner.overlay_open,
            inner.layout(),
            inner.policies.clone(),
            inner.config.settings.open_external_in_browser,
            inner.snapshot(&app),
        )
    };

    if was_isolated {
        if let Ok(dir) = profile_dir(&app, &id) {
            let _ = fs::remove_dir_all(dir);
        }
    }

    webviews::sync_visibility(
        &app,
        &services,
        active_id.as_deref(),
        split_id.as_deref(),
        &sleeping,
        overlay_open,
        &layout,
        &policies,
        open_ext,
    );
    sync_island_from_state(&app);
    refresh_tray_and_badges(&app);

    Ok(snapshot)
}

#[tauri::command]
async fn reload_service(
    app: AppHandle,
    state: State<'_, AppState>,
    id: Option<String>,
) -> Result<(), String> {
    let target_id = {
        let inner = state.inner.lock().expect("state lock poisoned");
        id.or_else(|| inner.config.active_service_id.clone())
    };

    if let Some(svc_id) = target_id {
        webviews::reload_service_webview(&app, &svc_id)?;
    }
    Ok(())
}

#[tauri::command]
async fn update_settings(
    app: AppHandle,
    state: State<'_, AppState>,
    mut settings: AppSettings,
) -> Result<AppStateSnapshot, String> {
    settings.sidebar_width = settings.sidebar_width.clamp(40.0, 110.0);
    settings.icon_size = settings.icon_size.clamp(24.0, 64.0);
    for rule in &mut settings.link_rules {
        rule.pattern = config::normalize_link_rule_host(&rule.pattern)?;
    }

    let (
        services,
        active_id,
        split_id,
        layout,
        custom_titlebar,
        always_on_top,
        launch_on_startup,
        start_minimized,
        spellcheck,
        mic_pref,
        cam_pref,
        spk_pref,
        snapshot,
    ) = {
        let mut inner = state.inner.lock().expect("state lock poisoned");
        inner
            .policies
            .adblocker
            .set_enabled(settings.adblock_enabled);
        inner
            .policies
            .allow_media_calls
            .store(settings.allow_media_calls, Ordering::Relaxed);
        inner
            .policies
            .spellcheck_enabled
            .store(settings.spellcheck_enabled, Ordering::Relaxed);
        state
            .global_hotkey_enabled
            .store(settings.global_hotkey_enabled, Ordering::Relaxed);
        if let Ok(mut dl) = inner.policies.download_dir.write() {
            *dl = settings.download_dir.clone();
        }
        if let Ok(mut lr) = inner.policies.link_rules.write() {
            *lr = settings.link_rules.clone();
        }
        if let Ok(mut nmap) = inner.policies.desktop_notifications.write() {
            for svc in &inner.config.services {
                nmap.insert(
                    svc.id.clone(),
                    svc.desktop_notifications && !svc.muted && !settings.global_mute,
                );
            }
        }
        if let Ok(mut m) = inner.policies.preferred_mic_id.write() {
            *m = settings.preferred_mic_id.clone();
        }
        if let Ok(mut c) = inner.policies.preferred_cam_id.write() {
            *c = settings.preferred_cam_id.clone();
        }
        if let Ok(mut s) = inner.policies.preferred_speaker_id.write() {
            *s = settings.preferred_speaker_id.clone();
        }
        let launch = settings.launch_on_startup;
        let minimized = settings.start_minimized;
        let aot = settings.always_on_top;
        let sc = settings.spellcheck_enabled;
        let mic = settings.preferred_mic_id.clone();
        let cam = settings.preferred_cam_id.clone();
        let spk = settings.preferred_speaker_id.clone();
        inner.config.settings = settings;
        save_config(&app, &inner.config)?;
        (
            inner.config.services.clone(),
            inner.config.active_service_id.clone(),
            inner.config.settings.split_service_id.clone(),
            inner.layout(),
            inner.config.settings.custom_titlebar,
            aot,
            launch,
            minimized,
            sc,
            mic,
            cam,
            spk,
            inner.snapshot(&app),
        )
    };

    let _ = sync_windows_startup(launch_on_startup, start_minimized);

    if let Some(win) = app.get_window("main") {
        let _ = win.set_decorations(!custom_titlebar);
        let _ = win.set_always_on_top(always_on_top);
    }
    webviews::resize_all(
        &app,
        &services,
        active_id.as_deref(),
        split_id.as_deref(),
        &layout,
    );
    webviews::apply_spellcheck_all(&app, &services, spellcheck);
    webviews::apply_media_prefs_all(
        &app,
        &services,
        mic_pref.as_deref(),
        cam_pref.as_deref(),
        spk_pref.as_deref(),
    );
    sync_island_from_state(&app);
    refresh_tray_and_badges(&app);

    Ok(snapshot)
}

#[tauri::command]
async fn pause_notifications_1h(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<AppStateSnapshot, String> {
    let snapshot = {
        let mut inner = state.inner.lock().expect("state lock poisoned");
        let now = notifications::current_epoch_secs();
        let already_paused = inner
            .config
            .settings
            .pause_until_epoch
            .map(|t| t > now)
            .unwrap_or(false);
        inner.config.settings.pause_until_epoch = if already_paused {
            None
        } else {
            Some(now + 3600)
        };
        save_config(&app, &inner.config)?;
        inner.snapshot(&app)
    };
    refresh_tray_and_badges(&app);
    Ok(snapshot)
}

/// Simulates 3 unread messages on the first service for 6 seconds so users can test
/// sidebar badges, tray red dot, taskbar overlay, Per-Service Mute, and Quiet Hours in 1 click.
#[tauri::command]
async fn test_unread_badge(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    let target_id = {
        let inner = state.inner.lock().expect("state lock poisoned");
        inner
            .config
            .services
            .first()
            .map(|s| s.id.clone())
            .ok_or_else(|| "Add at least one service first to test badges".to_string())?
    };

    let prev = {
        let mut inner = state.inner.lock().expect("state lock poisoned");
        let p = inner.unread_counts.get(&target_id).copied().unwrap_or(0);
        inner.unread_counts.insert(target_id.clone(), 3);
        p
    };
    refresh_tray_and_badges(&app);

    let clear_app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(6));
        on_service_unread(&clear_app, &target_id, prev);
    });

    Ok(())
}

#[tauri::command]
async fn set_overlay_open(
    app: AppHandle,
    state: State<'_, AppState>,
    open: bool,
) -> Result<(), String> {
    let (services, active_id, split_id, sleeping, layout, policies, open_ext) = {
        let mut inner = state.inner.lock().expect("state lock poisoned");
        inner.overlay_open = open;
        (
            inner.config.services.clone(),
            inner.config.active_service_id.clone(),
            inner.config.settings.split_service_id.clone(),
            inner.sleeping_ids.clone(),
            inner.layout(),
            inner.policies.clone(),
            inner.config.settings.open_external_in_browser,
        )
    };

    webviews::sync_visibility(
        &app,
        &services,
        active_id.as_deref(),
        split_id.as_deref(),
        &sleeping,
        open,
        &layout,
        &policies,
        open_ext,
    );
    sync_island_from_state(&app);
    Ok(())
}

#[tauri::command]
fn export_config_json(state: State<'_, AppState>) -> Result<String, String> {
    let inner = state.inner.lock().expect("state lock poisoned");
    serde_json::to_string_pretty(&inner.config)
        .map_err(|e| format!("Failed to serialize backup: {e}"))
}

#[tauri::command]
async fn import_config_json(
    app: AppHandle,
    state: State<'_, AppState>,
    json: String,
) -> Result<AppStateSnapshot, String> {
    // Validate and normalize the complete backup BEFORE mutating live state or writing config.
    let imported = validate_and_normalize_backup_json(&json)?;

    let (
        removed_ids,
        services,
        active_id,
        split_id,
        sleeping,
        layout,
        policies,
        open_ext,
        custom_titlebar,
        always_on_top,
        launch_on_startup,
        start_minimized,
        spellcheck,
        mic_pref,
        cam_pref,
        spk_pref,
        snapshot,
    ) = {
        let mut inner = state.inner.lock().expect("state lock poisoned");
        let new_ids: HashSet<String> = imported.services.iter().map(|s| s.id.clone()).collect();
        let removed_ids: Vec<String> = inner
            .config
            .services
            .iter()
            .filter(|s| !new_ids.contains(&s.id))
            .map(|s| s.id.clone())
            .collect();

        // Persist first so a disk error leaves in-memory state untouched
        save_config(&app, &imported)?;

        inner
            .policies
            .adblocker
            .set_enabled(imported.settings.adblock_enabled);
        inner
            .policies
            .adblocker
            .set_custom_rules(&imported.settings.adblock_custom_rules);
        inner
            .policies
            .allow_media_calls
            .store(imported.settings.allow_media_calls, Ordering::Relaxed);
        inner
            .policies
            .spellcheck_enabled
            .store(imported.settings.spellcheck_enabled, Ordering::Relaxed);
        state
            .global_hotkey_enabled
            .store(imported.settings.global_hotkey_enabled, Ordering::Relaxed);
        if let Ok(mut dl) = inner.policies.download_dir.write() {
            *dl = imported.settings.download_dir.clone();
        }
        if let Ok(mut lr) = inner.policies.link_rules.write() {
            *lr = imported.settings.link_rules.clone();
        }
        if let Ok(mut m) = inner.policies.preferred_mic_id.write() {
            *m = imported.settings.preferred_mic_id.clone();
        }
        if let Ok(mut c) = inner.policies.preferred_cam_id.write() {
            *c = imported.settings.preferred_cam_id.clone();
        }
        if let Ok(mut s) = inner.policies.preferred_speaker_id.write() {
            *s = imported.settings.preferred_speaker_id.clone();
        }
        if let Ok(mut nmap) = inner.policies.desktop_notifications.write() {
            nmap.clear();
            for svc in &imported.services {
                nmap.insert(
                    svc.id.clone(),
                    svc.desktop_notifications && !svc.muted && !imported.settings.global_mute,
                );
            }
        }
        if let Ok(mut pmap) = inner.policies.service_permissions.write() {
            pmap.clear();
            for svc in &imported.services {
                pmap.insert(svc.id.clone(), svc.permissions.clone());
            }
        }

        inner.config = imported;
        inner.unread_counts.retain(|id, _| new_ids.contains(id));
        inner.popped_out_ids.retain(|id| new_ids.contains(id));
        inner.sleeping_ids.clear();
        inner.last_active.clear();
        let now = Instant::now();
        let svc_boot_info: Vec<(String, bool)> = inner
            .config
            .services
            .iter()
            .map(|s| (s.id.clone(), s.start_asleep))
            .collect();
        let lazy_boot = inner.config.settings.lazy_startup;
        let active_boot = inner.config.active_service_id.clone();
        let split_boot = inner.config.settings.split_service_id.clone();
        for (sid, start_asleep) in svc_boot_info {
            inner.last_active.insert(sid.clone(), now);
            if (lazy_boot || start_asleep)
                && active_boot.as_deref() != Some(sid.as_str())
                && split_boot.as_deref() != Some(sid.as_str())
            {
                inner.sleeping_ids.insert(sid);
            }
        }

        (
            removed_ids,
            inner.config.services.clone(),
            inner.config.active_service_id.clone(),
            inner.config.settings.split_service_id.clone(),
            inner.sleeping_ids.clone(),
            inner.layout(),
            inner.policies.clone(),
            inner.config.settings.open_external_in_browser,
            inner.config.settings.custom_titlebar,
            inner.config.settings.always_on_top,
            inner.config.settings.launch_on_startup,
            inner.config.settings.start_minimized,
            inner.config.settings.spellcheck_enabled,
            inner.config.settings.preferred_mic_id.clone(),
            inner.config.settings.preferred_cam_id.clone(),
            inner.config.settings.preferred_speaker_id.clone(),
            inner.snapshot(&app),
        )
    };

    // Safely close stale WebViews for removed services WITHOUT deleting unrelated profiles or logins
    for stale_id in removed_ids {
        webviews::close_service_webview(&app, &stale_id);
    }
    let _ = sync_windows_startup(launch_on_startup, start_minimized);
    if let Some(win) = app.get_window("main") {
        let _ = win.set_decorations(!custom_titlebar);
        let _ = win.set_always_on_top(always_on_top);
    }
    webviews::sync_visibility(
        &app,
        &services,
        active_id.as_deref(),
        split_id.as_deref(),
        &sleeping,
        false,
        &layout,
        &policies,
        open_ext,
    );
    webviews::apply_spellcheck_all(&app, &services, spellcheck);
    webviews::apply_media_prefs_all(
        &app,
        &services,
        mic_pref.as_deref(),
        cam_pref.as_deref(),
        spk_pref.as_deref(),
    );
    sync_island_from_state(&app);
    refresh_tray_and_badges(&app);
    Ok(snapshot)
}

#[tauri::command]
fn open_data_folder(app: AppHandle) -> Result<(), String> {
    let dir = data_root(&app)?;
    tauri_plugin_opener::open_path(dir, None::<&str>)
        .map_err(|e| format!("Failed to open data folder: {e}"))
}

#[tauri::command]
fn open_external_url(url: String) -> Result<(), String> {
    webviews::open_external_clean(&url)
}

#[tauri::command]
fn get_ram_stats(app: AppHandle, state: State<'_, AppState>) -> stats::RamStats {
    let (services, active_svc_hosts, renderer_hosts_arc) = {
        let inner = state.inner.lock().expect("state lock poisoned");
        let svcs = inner.config.services.clone();
        let hosts: Vec<(String, String)> = svcs
            .iter()
            .filter(|s| !inner.sleeping_ids.contains(&s.id))
            .filter_map(|s| {
                url::Url::parse(&s.url)
                    .ok()
                    .and_then(|u| u.host_str().map(|h| (s.id.clone(), h.to_string())))
            })
            .collect();
        (svcs, hosts, inner.policies.renderer_hosts.clone())
    };
    // Trigger non-blocking refresh of WebView2 renderer PID → frame hosts cache
    webviews::refresh_renderer_host_cache(&app, &services, renderer_hosts_arc.clone());
    let snapshot_hosts = renderer_hosts_arc
        .read()
        .map(|g| g.clone())
        .unwrap_or_default();
    stats::collect_ram_stats_with_attribution(&snapshot_hosts, &active_svc_hosts)
}

#[tauri::command]
async fn set_split_ratio(
    app: AppHandle,
    state: State<'_, AppState>,
    ratio: f64,
) -> Result<AppStateSnapshot, String> {
    let clamped = if ratio.is_finite() {
        (ratio.clamp(0.2, 0.8) * 1000.0).round() / 1000.0
    } else {
        0.5
    };
    let (services, active_id, split_id, layout, snapshot) = {
        let mut inner = state.inner.lock().expect("state lock poisoned");
        inner.config.settings.split_ratio = clamped;
        let _ = save_config(&app, &inner.config);
        (
            inner.config.services.clone(),
            inner.config.active_service_id.clone(),
            inner.config.settings.split_service_id.clone(),
            inner.layout(),
            inner.snapshot(&app),
        )
    };
    webviews::resize_all(
        &app,
        &services,
        active_id.as_deref(),
        split_id.as_deref(),
        &layout,
    );
    Ok(snapshot)
}

pub fn on_popout_closed(app: &AppHandle, service_id: &str) {
    let (services, active_id, split_id, sleeping, overlay_open, layout, policies, open_ext) = {
        let state = app.state::<AppState>();
        let mut inner = state.inner.lock().expect("state lock poisoned");
        if !inner.popped_out_ids.remove(service_id) {
            return;
        }
        (
            inner.config.services.clone(),
            inner.config.active_service_id.clone(),
            inner.config.settings.split_service_id.clone(),
            inner.sleeping_ids.clone(),
            inner.overlay_open,
            inner.layout(),
            inner.policies.clone(),
            inner.config.settings.open_external_in_browser,
        )
    };
    webviews::sync_visibility(
        app,
        &services,
        active_id.as_deref(),
        split_id.as_deref(),
        &sleeping,
        overlay_open,
        &layout,
        &policies,
        open_ext,
    );
    refresh_tray_and_badges(app);
}

#[tauri::command]
async fn popout_service(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> Result<AppStateSnapshot, String> {
    let (service, policies, open_ext) = {
        let mut inner = state.inner.lock().expect("state lock poisoned");
        let svc = inner
            .config
            .services
            .iter()
            .find(|s| s.id == id)
            .cloned()
            .ok_or_else(|| "Service not found".to_string())?;
        inner.sleeping_ids.remove(&id);
        inner.popped_out_ids.insert(id.clone());
        if inner.config.settings.split_service_id.as_deref() == Some(id.as_str()) {
            inner.config.settings.split_service_id = None;
            let _ = save_config(&app, &inner.config);
        }
        (
            svc,
            inner.policies.clone(),
            inner.config.settings.open_external_in_browser,
        )
    };

    if let Err(err) = webviews::open_popout_service_window(&app, &service, &policies, open_ext) {
        let mut inner = state.inner.lock().expect("state lock poisoned");
        inner.popped_out_ids.remove(&id);
        return Err(err);
    }

    let snapshot = {
        let inner = state.inner.lock().expect("state lock poisoned");
        inner.snapshot(&app)
    };
    refresh_tray_and_badges(&app);
    Ok(snapshot)
}

#[tauri::command]
async fn dock_popout_service(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> Result<AppStateSnapshot, String> {
    webviews::close_popout_service_window(&app, &id);
    let (
        services,
        active_id,
        split_id,
        sleeping,
        overlay_open,
        layout,
        policies,
        open_ext,
        snapshot,
    ) = {
        let mut inner = state.inner.lock().expect("state lock poisoned");
        inner.popped_out_ids.remove(&id);
        inner.sleeping_ids.remove(&id);
        inner.config.active_service_id = Some(id.clone());
        inner.overlay_open = false;
        let _ = save_config(&app, &inner.config);
        (
            inner.config.services.clone(),
            inner.config.active_service_id.clone(),
            inner.config.settings.split_service_id.clone(),
            inner.sleeping_ids.clone(),
            inner.overlay_open,
            inner.layout(),
            inner.policies.clone(),
            inner.config.settings.open_external_in_browser,
            inner.snapshot(&app),
        )
    };
    webviews::sync_visibility(
        &app,
        &services,
        active_id.as_deref(),
        split_id.as_deref(),
        &sleeping,
        overlay_open,
        &layout,
        &policies,
        open_ext,
    );
    refresh_tray_and_badges(&app);
    Ok(snapshot)
}

#[tauri::command]
fn set_adblock_custom_rules(
    app: AppHandle,
    state: State<'_, AppState>,
    rules: Vec<String>,
) -> Result<AppStateSnapshot, String> {
    if rules.len() > 200 {
        return Err("Maximum of 200 custom ad-blocker rules allowed".into());
    }
    let cleaned: Vec<String> = rules
        .into_iter()
        .map(|r| r.trim().to_string())
        .filter(|r| !r.is_empty())
        .collect();
    for r in &cleaned {
        if r.len() > 256 {
            return Err("Custom ad-blocker rule exceeds 256 characters".into());
        }
    }
    let snapshot = {
        let mut inner = state.inner.lock().expect("state lock poisoned");
        inner.policies.adblocker.set_custom_rules(&cleaned);
        inner.config.settings.adblock_custom_rules = cleaned;
        save_config(&app, &inner.config)?;
        inner.snapshot(&app)
    };
    refresh_tray_and_badges(&app);
    Ok(snapshot)
}

/// Downloads an official Trelli Windows NSIS installer from GitHub Releases and launches it.
/// Strictly restricts downloads to `https://github.com/theblaydrunner/trelli/releases/download/..._x64-setup.exe`.
#[tauri::command]
async fn download_and_install_update(
    app: AppHandle,
    state: State<'_, AppState>,
    asset_url: String,
) -> Result<(), String> {
    let parsed = validate_http_url(&asset_url)?;
    let url_str = parsed.as_str().to_string();
    if !url_str.starts_with("https://github.com/theblaydrunner/trelli/releases/download/")
        || !url_str.ends_with("_x64-setup.exe")
    {
        return Err(
            "Refused to download untrusted installer URL (must be an official Trelli GitHub Release asset)"
                .into(),
        );
    }

    let dest = std::env::temp_dir().join("Trelli-Update-x64-setup.exe");
    let dest_clone = dest.clone();
    let url_clone = url_str.clone();

    tauri::async_runtime::spawn_blocking(move || -> Result<(), String> {
        let mut cmd = std::process::Command::new("curl.exe");
        cmd.args([
            "-fSL",
            "--max-time",
            "120",
            "-o",
            &dest_clone.to_string_lossy(),
            &url_clone,
        ]);
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }
        let status = cmd
            .status()
            .map_err(|e| format!("Failed to run Windows downloader: {e}"))?;
        if !status.success() {
            return Err(format!("Download failed (exit code {:?})", status.code()));
        }
        let meta = std::fs::metadata(&dest_clone)
            .map_err(|e| format!("Downloaded installer missing: {e}"))?;
        if meta.len() < 100_000 {
            let _ = std::fs::remove_file(&dest_clone);
            return Err("Downloaded installer is unexpectedly small; aborted".into());
        }
        Ok(())
    })
    .await
    .map_err(|e| format!("Downloader task failed: {e}"))??;

    #[cfg(windows)]
    {
        use windows::core::{w, HSTRING};
        use windows::Win32::UI::Shell::ShellExecuteW;
        use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

        let path_w = HSTRING::from(dest.to_string_lossy().as_ref());
        let res = unsafe { ShellExecuteW(None, w!("open"), &path_w, None, None, SW_SHOWNORMAL) };
        if (res.0 as isize) <= 32 {
            return Err(format!(
                "Failed to launch installer (ShellExecuteW code {})",
                res.0 as isize
            ));
        }
    }

    state.quitting.store(true, Ordering::SeqCst);
    app.exit(0);
    Ok(())
}

#[tauri::command]
async fn get_storage_stats(app: AppHandle) -> Result<stats::StorageStats, String> {
    let profiles_dir = data_root(&app)?.join("profiles");
    tauri::async_runtime::spawn_blocking(move || stats::inspect_profile_storage(&profiles_dir))
        .await
        .map_err(|e| format!("Failed to inspect storage: {e}"))
}

#[tauri::command]
async fn clear_app_cache(app: AppHandle) -> Result<f64, String> {
    let profiles_dir = data_root(&app)?.join("profiles");
    tauri::async_runtime::spawn_blocking(move || stats::clear_profile_caches(&profiles_dir))
        .await
        .map_err(|e| format!("Failed to clear cache: {e}"))
}

#[tauri::command]
async fn set_split_service(
    app: AppHandle,
    state: State<'_, AppState>,
    id: Option<String>,
) -> Result<AppStateSnapshot, String> {
    let (
        services,
        active_id,
        split_id,
        sleeping,
        overlay_open,
        layout,
        policies,
        open_ext,
        snapshot,
    ) = {
        let mut inner = state.inner.lock().expect("state lock poisoned");
        let target =
            id.filter(|sid| inner.config.active_service_id.as_deref() != Some(sid.as_str()));
        if let Some(ref sid) = target {
            inner.sleeping_ids.remove(sid);
            inner.last_active.insert(sid.clone(), Instant::now());
        }
        inner.config.settings.split_service_id = target;
        save_config(&app, &inner.config)?;
        (
            inner.config.services.clone(),
            inner.config.active_service_id.clone(),
            inner.config.settings.split_service_id.clone(),
            inner.sleeping_ids.clone(),
            inner.overlay_open,
            inner.layout(),
            inner.policies.clone(),
            inner.config.settings.open_external_in_browser,
            inner.snapshot(&app),
        )
    };

    webviews::sync_visibility(
        &app,
        &services,
        active_id.as_deref(),
        split_id.as_deref(),
        &sleeping,
        overlay_open,
        &layout,
        &policies,
        open_ext,
    );
    refresh_tray_and_badges(&app);
    Ok(snapshot)
}

#[tauri::command]
async fn set_workspace_profile(
    app: AppHandle,
    state: State<'_, AppState>,
    group: Option<String>,
) -> Result<AppStateSnapshot, String> {
    let target_group = group.filter(|g| !g.trim().is_empty());
    let (to_sleep, sleep_mode) = {
        let mut inner = state.inner.lock().expect("state lock poisoned");
        inner.config.settings.active_workspace = target_group.clone();
        let mut sleep_list = Vec::new();
        if let Some(ref grp) = target_group {
            if inner.config.settings.auto_sleep_hidden_workspace {
                for s in &inner.config.services {
                    let matches = s
                        .group
                        .as_deref()
                        .map(|g| g.eq_ignore_ascii_case(grp))
                        .unwrap_or(false);
                    if !matches && !inner.sleeping_ids.contains(&s.id) {
                        sleep_list.push(s.id.clone());
                    }
                }
            }
            // If current active service isn't in this workspace, switch to first matching service
            let active_in_ws = inner
                .config
                .active_service_id
                .as_deref()
                .and_then(|aid| inner.config.services.iter().find(|s| s.id == aid))
                .and_then(|s| s.group.as_deref())
                .map(|g| g.eq_ignore_ascii_case(grp))
                .unwrap_or(false);
            if !active_in_ws {
                let first_match_id = inner
                    .config
                    .services
                    .iter()
                    .find(|s| {
                        s.group
                            .as_deref()
                            .map(|g| g.eq_ignore_ascii_case(grp))
                            .unwrap_or(false)
                    })
                    .map(|s| s.id.clone());
                if let Some(first_id) = first_match_id {
                    inner.sleeping_ids.remove(&first_id);
                    inner.config.active_service_id = Some(first_id);
                }
            }
        }
        let _ = save_config(&app, &inner.config);
        (sleep_list, inner.config.settings.sleep_mode.clone())
    };

    for id in &to_sleep {
        if !webviews::is_service_playing_audio(&app, id) {
            sleep_webview_by_mode(&app, id, &sleep_mode);
        }
    }

    let (
        services,
        active_id,
        split_id,
        sleeping,
        overlay_open,
        layout,
        policies,
        open_ext,
        snapshot,
    ) = {
        let mut inner = state.inner.lock().expect("state lock poisoned");
        for id in to_sleep {
            inner.sleeping_ids.insert(id);
        }
        (
            inner.config.services.clone(),
            inner.config.active_service_id.clone(),
            inner.config.settings.split_service_id.clone(),
            inner.sleeping_ids.clone(),
            inner.overlay_open,
            inner.layout(),
            inner.policies.clone(),
            inner.config.settings.open_external_in_browser,
            inner.snapshot(&app),
        )
    };

    webviews::sync_visibility(
        &app,
        &services,
        active_id.as_deref(),
        split_id.as_deref(),
        &sleeping,
        overlay_open,
        &layout,
        &policies,
        open_ext,
    );
    schedule_memory_trim();
    refresh_tray_and_badges(&app);
    Ok(snapshot)
}

#[tauri::command]
async fn save_workspace_preset(
    app: AppHandle,
    state: State<'_, AppState>,
    preset: WorkspacePreset,
) -> Result<AppStateSnapshot, String> {
    let mut preset = preset;
    preset.name = preset.name.trim().to_string();
    if preset.name.is_empty() || preset.name.chars().count() > 60 {
        return Err("Preset name must be between 1 and 60 characters".into());
    }
    if preset.id.trim().is_empty() {
        preset.id = format!("ws-{}", Uuid::new_v4());
    }
    let snapshot = {
        let mut inner = state.inner.lock().expect("state lock poisoned");
        let mut candidate = inner.config.clone();
        if let Some(existing) = candidate
            .settings
            .workspace_presets
            .iter_mut()
            .find(|p| p.id == preset.id)
        {
            *existing = preset;
        } else {
            candidate.settings.workspace_presets.push(preset);
        }
        validate_and_normalize_config(&mut candidate)?;
        save_config(&app, &candidate)?;
        inner.config = candidate;
        inner.snapshot(&app)
    };
    refresh_tray_and_badges(&app);
    Ok(snapshot)
}

#[tauri::command]
async fn delete_workspace_preset(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> Result<AppStateSnapshot, String> {
    let snapshot = {
        let mut inner = state.inner.lock().expect("state lock poisoned");
        inner
            .config
            .settings
            .workspace_presets
            .retain(|p| p.id != id);
        save_config(&app, &inner.config)?;
        inner.snapshot(&app)
    };
    refresh_tray_and_badges(&app);
    Ok(snapshot)
}

#[tauri::command]
async fn apply_workspace_preset(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> Result<AppStateSnapshot, String> {
    let (preset, to_sleep, sleep_mode) = {
        let inner = state.inner.lock().expect("state lock poisoned");
        let preset = inner
            .config
            .settings
            .workspace_presets
            .iter()
            .find(|p| p.id == id)
            .cloned()
            .ok_or_else(|| "Workspace preset not found".to_string())?;
        let mut sleep_list = Vec::new();
        if let Some(ref grp) = preset.group {
            if inner.config.settings.auto_sleep_hidden_workspace {
                for s in &inner.config.services {
                    let matches = s
                        .group
                        .as_deref()
                        .map(|g| g.eq_ignore_ascii_case(grp))
                        .unwrap_or(false);
                    if !matches
                        && !s.keep_active_for_notifications
                        && !inner.sleeping_ids.contains(&s.id)
                    {
                        sleep_list.push(s.id.clone());
                    }
                }
            }
        }
        (preset, sleep_list, inner.config.settings.sleep_mode.clone())
    };

    let mut actually_slept = Vec::new();
    for sid in to_sleep {
        if webviews::is_service_playing_audio(&app, &sid) {
            continue;
        }
        sleep_webview_by_mode(&app, &sid, &sleep_mode);
        actually_slept.push(sid);
    }

    let (
        services,
        active_id,
        split_id,
        sleeping,
        overlay_open,
        layout,
        policies,
        open_ext,
        snapshot,
    ) = {
        let mut inner = state.inner.lock().expect("state lock poisoned");
        for sid in actually_slept {
            inner.sleeping_ids.insert(sid);
        }
        inner.config.settings.active_workspace = preset.group.clone();
        inner.config.settings.global_mute = preset.global_mute;

        let valid_active = preset
            .active_service_id
            .filter(|aid| inner.config.services.iter().any(|s| s.id == *aid))
            .or_else(|| {
                preset.group.as_deref().and_then(|grp| {
                    inner
                        .config
                        .services
                        .iter()
                        .find(|s| {
                            s.group
                                .as_deref()
                                .map(|g| g.eq_ignore_ascii_case(grp))
                                .unwrap_or(false)
                        })
                        .map(|s| s.id.clone())
                })
            });
        if let Some(aid) = valid_active {
            inner.sleeping_ids.remove(&aid);
            inner.last_active.insert(aid.clone(), Instant::now());
            inner.config.active_service_id = Some(aid);
        }

        let valid_split = preset.split_service_id.filter(|sid| {
            inner.config.active_service_id.as_deref() != Some(sid.as_str())
                && inner.config.services.iter().any(|s| s.id == *sid)
        });
        if let Some(ref sid) = valid_split {
            inner.sleeping_ids.remove(sid);
            inner.last_active.insert(sid.clone(), Instant::now());
        }
        inner.config.settings.split_service_id = valid_split;

        save_config(&app, &inner.config)?;
        (
            inner.config.services.clone(),
            inner.config.active_service_id.clone(),
            inner.config.settings.split_service_id.clone(),
            inner.sleeping_ids.clone(),
            inner.overlay_open,
            inner.layout(),
            inner.policies.clone(),
            inner.config.settings.open_external_in_browser,
            inner.snapshot(&app),
        )
    };

    webviews::sync_visibility(
        &app,
        &services,
        active_id.as_deref(),
        split_id.as_deref(),
        &sleeping,
        overlay_open,
        &layout,
        &policies,
        open_ext,
    );
    schedule_memory_trim();
    refresh_tray_and_badges(&app);
    Ok(snapshot)
}

#[tauri::command]
async fn jump_next_unread(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<Option<AppStateSnapshot>, String> {
    let next_id = {
        let inner = state.inner.lock().expect("state lock poisoned");
        let svcs = &inner.config.services;
        if svcs.is_empty() {
            None
        } else {
            let start = inner
                .config
                .active_service_id
                .as_deref()
                .and_then(|aid| svcs.iter().position(|s| s.id == aid))
                .map(|i| (i + 1) % svcs.len())
                .unwrap_or(0);
            (0..svcs.len())
                .map(|offset| &svcs[(start + offset) % svcs.len()])
                .find(|s| {
                    !s.hide_badge && !s.muted && *inner.unread_counts.get(&s.id).unwrap_or(&0) > 0
                })
                .map(|s| s.id.clone())
        }
    };
    if let Some(id) = next_id {
        let snap = switch_service(app, state, id).await?;
        Ok(Some(snap))
    } else {
        Ok(None)
    }
}

#[tauri::command]
async fn pick_download_dir() -> Result<Option<String>, String> {
    tauri::async_runtime::spawn_blocking(stats::pick_folder_dialog)
        .await
        .map_err(|e| format!("Folder dialog failed: {e}"))
}

#[tauri::command]
async fn set_island_offset(
    app: AppHandle,
    state: State<'_, AppState>,
    offset_pct: f64,
    persist: bool,
) -> Result<(), String> {
    let clamped = offset_pct.clamp(0.0, 100.0);
    {
        let mut inner = state.inner.lock().expect("state lock poisoned");
        inner.config.settings.island_offset_pct = clamped;
        if persist {
            let _ = save_config(&app, &inner.config);
        }
    }
    sync_island_from_state(&app);
    Ok(())
}

#[tauri::command]
fn island_action(app: AppHandle, action: String) {
    if let Some(main_win) = app.get_window("main") {
        let _ = main_win.set_focus();
    }
    let _ = app.emit("trelli://island-action", action);
}

#[tauri::command]
async fn navigate_service(
    app: AppHandle,
    state: State<'_, AppState>,
    direction: String,
) -> Result<(), String> {
    let target_id = {
        let inner = state.inner.lock().expect("state lock poisoned");
        inner.config.active_service_id.clone()
    };
    if let Some(id) = target_id {
        webviews::navigate_service_history(&app, &id, &direction);
    }
    Ok(())
}

#[tauri::command]
fn quit_app(app: AppHandle, state: State<'_, AppState>) {
    state.quitting.store(true, Ordering::SeqCst);
    app.exit(0);
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(window) = app.get_window("main") {
                let _ = window.unminimize();
                let _ = window.show();
                let _ = window.set_focus();
            }
        }))
        .setup(|app| {
            let handle = app.handle().clone();
            let config = load_config(&handle);

            let services = config.services.clone();
            let active_id = config.active_service_id.clone();
            let open_ext = config.settings.open_external_in_browser;
            let custom_titlebar = config.settings.custom_titlebar;
            let always_on_top = config.settings.always_on_top;
            let start_minimized =
                config.settings.start_minimized || std::env::args().any(|a| a == "--minimized");
            let lazy_startup = config.settings.lazy_startup;
            let mut notif_map = HashMap::new();
            let mut perms_map = HashMap::new();
            for s in &services {
                notif_map.insert(
                    s.id.clone(),
                    s.desktop_notifications && !s.muted && !config.settings.global_mute,
                );
                perms_map.insert(s.id.clone(), s.permissions.clone());
            }
            let adblocker = AdBlocker::new(config.settings.adblock_enabled);
            adblocker.set_custom_rules(&config.settings.adblock_custom_rules);
            let policies = RuntimePolicies {
                adblocker,
                allow_media_calls: Arc::new(AtomicBool::new(config.settings.allow_media_calls)),
                spellcheck_enabled: Arc::new(AtomicBool::new(config.settings.spellcheck_enabled)),
                download_dir: Arc::new(RwLock::new(config.settings.download_dir.clone())),
                link_rules: Arc::new(RwLock::new(config.settings.link_rules.clone())),
                preferred_mic_id: Arc::new(RwLock::new(config.settings.preferred_mic_id.clone())),
                preferred_cam_id: Arc::new(RwLock::new(config.settings.preferred_cam_id.clone())),
                preferred_speaker_id: Arc::new(RwLock::new(
                    config.settings.preferred_speaker_id.clone(),
                )),
                desktop_notifications: Arc::new(RwLock::new(notif_map)),
                service_permissions: Arc::new(RwLock::new(perms_map)),
                renderer_hosts: Arc::new(RwLock::new(Vec::new())),
            };
            let layout = LayoutMetrics {
                sidebar_width: config.effective_sidebar_width(),
                horizontal_height: config.effective_horizontal_height(),
                titlebar_height: config.titlebar_height(),
                address_bar_height: config.address_bar_height(),
                layout_mode: config.settings.layout_mode.clone(),
                split_ratio: config.settings.split_ratio,
            };

            let mut last_active = HashMap::new();
            let mut initial_sleeping = HashSet::new();
            let now = Instant::now();
            for s in &services {
                last_active.insert(s.id.clone(), now);
                if (lazy_startup || s.start_asleep) && active_id.as_deref() != Some(s.id.as_str()) {
                    initial_sleeping.insert(s.id.clone());
                }
            }

            let hotkey_enabled = Arc::new(AtomicBool::new(config.settings.global_hotkey_enabled));
            let saved_win = (
                config.settings.window_x,
                config.settings.window_y,
                config.settings.window_w,
                config.settings.window_h,
                config.settings.window_maximized,
            );
            let split_id = config.settings.split_service_id.clone();

            app.manage(AppState {
                inner: Mutex::new(AppStateInner {
                    config,
                    overlay_open: false,
                    policies: policies.clone(),
                    unread_counts: HashMap::new(),
                    last_chime_at: HashMap::new(),
                    last_nonzero_unread_at: HashMap::new(),
                    last_blurred_at: None,
                    sleeping_ids: initial_sleeping.clone(),
                    popped_out_ids: HashSet::new(),
                    last_active,
                }),
                quitting: AtomicBool::new(false),
                global_hotkey_enabled: hotkey_enabled.clone(),
            });

            stats::start_global_hotkey_listener(handle.clone(), hotkey_enabled);

            // System Tray
            let show_item =
                MenuItem::with_id(app, "tray-show", "Show / Hide Trelli", true, None::<&str>)?;
            let pause_item = MenuItem::with_id(
                app,
                "tray-pause",
                "Pause Notifications (1h)",
                true,
                None::<&str>,
            )?;
            let mute_item = MenuItem::with_id(
                app,
                "tray-mute",
                "Toggle Mute All (DND)",
                true,
                None::<&str>,
            )?;
            let sep = PredefinedMenuItem::separator(app)?;
            let quit_item = MenuItem::with_id(app, "tray-quit", "Quit Trelli", true, None::<&str>)?;
            let tray_menu = Menu::with_items(
                app,
                &[&show_item, &pause_item, &mute_item, &sep, &quit_item],
            )?;

            let mut tray_builder = TrayIconBuilder::with_id(TRAY_ID)
                .menu(&tray_menu)
                .tooltip("Trelli")
                .show_menu_on_left_click(false)
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        toggle_main_window(tray.app_handle());
                    }
                })
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "tray-show" => toggle_main_window(app),
                    "tray-pause" => {
                        let state = app.state::<AppState>();
                        {
                            let mut inner = state.inner.lock().expect("state lock poisoned");
                            let now = notifications::current_epoch_secs();
                            let paused = inner
                                .config
                                .settings
                                .pause_until_epoch
                                .map(|t| t > now)
                                .unwrap_or(false);
                            inner.config.settings.pause_until_epoch =
                                if paused { None } else { Some(now + 3600) };
                            let _ = save_config(app, &inner.config);
                        }
                        refresh_tray_and_badges(app);
                    }
                    "tray-mute" => {
                        let state = app.state::<AppState>();
                        {
                            let mut inner = state.inner.lock().expect("state lock poisoned");
                            inner.config.settings.global_mute = !inner.config.settings.global_mute;
                            let _ = save_config(app, &inner.config);
                        }
                        refresh_tray_and_badges(app);
                    }
                    "tray-quit" => {
                        let state = app.state::<AppState>();
                        let confirm = {
                            let inner = state.inner.lock().expect("state lock poisoned");
                            inner.config.settings.confirm_on_quit
                        };
                        if confirm {
                            if let Some(w) = app.get_window("main") {
                                let _ = w.unminimize();
                                let _ = w.show();
                                let _ = w.set_focus();
                            }
                            let _ = app.emit("trelli://confirm-quit", ());
                        } else {
                            state.quitting.store(true, Ordering::SeqCst);
                            app.exit(0);
                        }
                    }
                    _ => {}
                });

            if let Some(icon) = notifications::styled_tray_icon(
                &app.state::<AppState>()
                    .inner
                    .lock()
                    .expect("state lock poisoned")
                    .config
                    .settings
                    .tray_icon_style,
                false,
            ) {
                tray_builder = tray_builder.icon(icon);
            }
            tray_builder.build(app)?;

            if let Some(main_win) = app.get_window("main") {
                if let (Some(w), Some(h)) = (saved_win.2, saved_win.3) {
                    if w >= 720 && h >= 500 {
                        let _ = main_win.set_size(tauri::PhysicalSize::new(w, h));
                    }
                }
                if let (Some(x), Some(y)) = (saved_win.0, saved_win.1) {
                    if x > -3000 && y > -3000 && x < 10000 && y < 10000 {
                        let _ = main_win.set_position(tauri::PhysicalPosition::new(x, y));
                    }
                }
                if saved_win.4 {
                    let _ = main_win.maximize();
                }
                let _ = main_win.set_decorations(!custom_titlebar);
                let _ = main_win.set_always_on_top(always_on_top);
                if start_minimized {
                    let _ = main_win.hide();
                }

                let evt_handle = handle.clone();
                let save_seq = Arc::new(std::sync::atomic::AtomicU64::new(0));
                main_win.on_window_event(move |event| match event {
                    WindowEvent::Moved(_)
                    | WindowEvent::Resized(_)
                    | WindowEvent::ScaleFactorChanged { .. } => {
                        let state = evt_handle.state::<AppState>();
                        let (svcs, active_id, split_id, metrics, should_save) = {
                            let mut inner = state.inner.lock().expect("state lock poisoned");
                            let mut dirty = false;
                            if let Some(w) = evt_handle.get_window("main") {
                                let is_min = w.is_minimized().unwrap_or(false);
                                let is_max = w.is_maximized().unwrap_or(false);
                                if is_min {
                                    schedule_minimize_sleep(evt_handle.clone());
                                } else {
                                    inner.config.settings.window_maximized = is_max;
                                    if !is_max {
                                        if let Ok(pos) = w.outer_position() {
                                            inner.config.settings.window_x = Some(pos.x);
                                            inner.config.settings.window_y = Some(pos.y);
                                        }
                                        if let Ok(sz) = w.inner_size() {
                                            inner.config.settings.window_w = Some(sz.width);
                                            inner.config.settings.window_h = Some(sz.height);
                                        }
                                    }
                                    dirty = true;
                                }
                            }
                            (
                                inner.config.services.clone(),
                                inner.config.active_service_id.clone(),
                                inner.config.settings.split_service_id.clone(),
                                inner.layout(),
                                dirty,
                            )
                        };
                        if should_save {
                            let seq = save_seq.fetch_add(1, Ordering::SeqCst) + 1;
                            let seq_ref = save_seq.clone();
                            let h = evt_handle.clone();
                            std::thread::spawn(move || {
                                std::thread::sleep(Duration::from_millis(500));
                                if seq_ref.load(Ordering::SeqCst) == seq {
                                    let st = h.state::<AppState>();
                                    let cfg = st
                                        .inner
                                        .lock()
                                        .expect("state lock poisoned")
                                        .config
                                        .clone();
                                    let _ = save_config(&h, &cfg);
                                }
                            });
                        }
                        webviews::resize_all(
                            &evt_handle,
                            &svcs,
                            active_id.as_deref(),
                            split_id.as_deref(),
                            &metrics,
                        );
                        sync_island_from_state(&evt_handle);
                    }
                    WindowEvent::Focused(false) => {
                        let state = evt_handle.state::<AppState>();
                        let mut inner = state.inner.lock().expect("state lock poisoned");
                        inner.last_blurred_at = Some(Instant::now());
                    }
                    WindowEvent::Focused(true) => {
                        let state = evt_handle.state::<AppState>();
                        let (should_sync, svcs, active_id, split_id, metrics) = {
                            let inner = state.inner.lock().expect("state lock poisoned");
                            let active_sleeping = inner
                                .config
                                .active_service_id
                                .as_ref()
                                .map(|id| inner.sleeping_ids.contains(id))
                                .unwrap_or(true);
                            (
                                !inner.overlay_open && !active_sleeping,
                                inner.config.services.clone(),
                                inner.config.active_service_id.clone(),
                                inner.config.settings.split_service_id.clone(),
                                inner.layout(),
                            )
                        };
                        if should_sync {
                            webviews::resize_all(
                                &evt_handle,
                                &svcs,
                                active_id.as_deref(),
                                split_id.as_deref(),
                                &metrics,
                            );
                        }
                    }
                    WindowEvent::CloseRequested { api, .. } => {
                        let state = evt_handle.state::<AppState>();
                        if state.quitting.load(Ordering::SeqCst) {
                            return;
                        }
                        let (should_minimize, confirm_quit) = {
                            let inner = state.inner.lock().expect("state lock poisoned");
                            (
                                inner.config.settings.minimize_to_tray,
                                inner.config.settings.confirm_on_quit,
                            )
                        };
                        if should_minimize {
                            api.prevent_close();
                            if let Some(w) = evt_handle.get_window("main") {
                                let _ = w.hide();
                            }
                            let svcs = {
                                let inner = state.inner.lock().expect("state lock poisoned");
                                inner.config.services.clone()
                            };
                            webviews::set_all_memory_target_low(&evt_handle, &svcs, true);
                            sync_island_from_state(&evt_handle);
                            schedule_minimize_sleep(evt_handle.clone());
                            schedule_memory_trim();
                        } else if confirm_quit {
                            api.prevent_close();
                            let _ = evt_handle.emit("trelli://confirm-quit", ());
                        }
                    }
                    _ => {}
                });
            }

            // Lightweight idle auto-sleep reaper (5s resolution, 0% CPU)
            // + Adaptive Memory-Saver with hysteresis (engages >= 82% RAM load, stands down <= 72%)
            let reaper_handle = handle.clone();
            std::thread::spawn(move || {
                let mut adaptive_active = false;
                let mut last_adaptive_sleep = Instant::now() - Duration::from_secs(60);
                loop {
                    std::thread::sleep(Duration::from_secs(5));
                    let (to_sleep, adaptive_candidate, sleep_mode) = {
                        let state = reaper_handle.state::<AppState>();
                        let inner = state.inner.lock().expect("state lock poisoned");
                        let now = Instant::now();
                        let global_default = inner.config.settings.default_auto_sleep_seconds;
                        let idle_list: Vec<String> = inner
                            .config
                            .services
                            .iter()
                            .filter(|s| {
                                let Some(secs) = effective_auto_sleep_secs(s, global_default)
                                else {
                                    return false;
                                };
                                if inner.sleeping_ids.contains(&s.id)
                                    || inner.config.active_service_id.as_deref()
                                        == Some(s.id.as_str())
                                    || inner.config.settings.split_service_id.as_deref()
                                        == Some(s.id.as_str())
                                {
                                    return false;
                                }
                                inner
                                    .last_active
                                    .get(&s.id)
                                    .map(|t| {
                                        now.duration_since(*t)
                                            >= Duration::from_secs(u64::from(secs))
                                    })
                                    .unwrap_or(false)
                            })
                            .map(|s| s.id.clone())
                            .collect();

                        // Adaptive memory-saver with hysteresis: engage >= 82%, release <= 72%
                        let mut adaptive_pick: Option<String> = None;
                        if inner.config.settings.adaptive_memory_saver {
                            if let Some(load) = stats::system_memory_load_percent() {
                                if load >= 82 {
                                    adaptive_active = true;
                                } else if load <= 72 {
                                    adaptive_active = false;
                                }
                            }
                            if adaptive_active
                                && now.duration_since(last_adaptive_sleep)
                                    >= Duration::from_secs(30)
                            {
                                adaptive_pick = inner
                                    .config
                                    .services
                                    .iter()
                                    .filter(|s| {
                                        !s.keep_active_for_notifications
                                            && !inner.sleeping_ids.contains(&s.id)
                                            && !idle_list.contains(&s.id)
                                            && inner.config.active_service_id.as_deref()
                                                != Some(s.id.as_str())
                                            && inner.config.settings.split_service_id.as_deref()
                                                != Some(s.id.as_str())
                                    })
                                    .min_by_key(|s| {
                                        inner.last_active.get(&s.id).copied().unwrap_or(now)
                                    })
                                    .map(|s| s.id.clone());
                            }
                        } else {
                            adaptive_active = false;
                        }

                        (
                            idle_list,
                            adaptive_pick,
                            inner.config.settings.sleep_mode.clone(),
                        )
                    };

                    let mut candidates = to_sleep;
                    let used_adaptive = if let Some(aid) = adaptive_candidate {
                        candidates.push(aid);
                        true
                    } else {
                        false
                    };

                    if !candidates.is_empty() {
                        let mut actually_slept = Vec::new();
                        for id in candidates {
                            // Audio guardrail: NEVER auto-sleep a service currently playing audio or in a call!
                            if webviews::is_service_playing_audio(&reaper_handle, &id) {
                                continue;
                            }
                            sleep_webview_by_mode(&reaper_handle, &id, &sleep_mode);
                            actually_slept.push(id);
                        }
                        if !actually_slept.is_empty() {
                            if used_adaptive {
                                last_adaptive_sleep = Instant::now();
                            }
                            {
                                let state = reaper_handle.state::<AppState>();
                                let mut inner = state.inner.lock().expect("state lock poisoned");
                                for id in actually_slept {
                                    inner.sleeping_ids.insert(id);
                                }
                            }
                            schedule_memory_trim();
                            refresh_tray_and_badges(&reaper_handle);
                        }
                    }
                }
            });

            for svc in &services {
                if initial_sleeping.contains(&svc.id) {
                    continue;
                }
                let is_active = active_id.as_deref() == Some(svc.id.as_str())
                    || split_id.as_deref() == Some(svc.id.as_str());
                let _ = webviews::ensure_service_webview(
                    &handle, svc, &layout, &policies, open_ext, is_active,
                );
            }
            webviews::resize_all(
                &handle,
                &services,
                active_id.as_deref(),
                split_id.as_deref(),
                &layout,
            );

            // Post-boot compositor sync: on a cold Windows restart, DWM/GPU initialization can
            // finish slightly after Tauri's setup() returns. Re-sync bounds & DirectComposition
            // visibility shortly after startup so the active service never stays blank.
            let boot_handle = handle.clone();
            std::thread::spawn(move || {
                for delay_ms in [350u64, 1400u64] {
                    std::thread::sleep(Duration::from_millis(delay_ms));
                    let (should_sync, svcs, act_id, spl_id, metrics) = {
                        let state = boot_handle.state::<AppState>();
                        let inner = state.inner.lock().expect("state lock poisoned");
                        let active_sleeping = inner
                            .config
                            .active_service_id
                            .as_ref()
                            .map(|id| inner.sleeping_ids.contains(id))
                            .unwrap_or(true);
                        (
                            !inner.overlay_open && !active_sleeping,
                            inner.config.services.clone(),
                            inner.config.active_service_id.clone(),
                            inner.config.settings.split_service_id.clone(),
                            inner.layout(),
                        )
                    };
                    if should_sync {
                        webviews::resize_all(
                            &boot_handle,
                            &svcs,
                            act_id.as_deref(),
                            spl_id.as_deref(),
                            &metrics,
                        );
                    }
                }
            });

            sync_island_from_state(&handle);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_state,
            add_service,
            switch_service,
            sleep_service,
            wake_service,
            sleep_all_inactive,
            toggle_service_audio_mute,
            mark_service_read,
            update_service,
            set_service_zoom,
            reorder_services,
            update_rail_items,
            remove_service,
            reload_service,
            update_settings,
            pause_notifications_1h,
            test_unread_badge,
            set_overlay_open,
            export_config_json,
            import_config_json,
            open_data_folder,
            open_external_url,
            get_ram_stats,
            set_split_ratio,
            popout_service,
            dock_popout_service,
            set_adblock_custom_rules,
            download_and_install_update,
            get_storage_stats,
            clear_app_cache,
            set_split_service,
            set_workspace_profile,
            save_workspace_preset,
            delete_workspace_preset,
            apply_workspace_preset,
            jump_next_unread,
            pick_download_dir,
            set_island_offset,
            island_action,
            navigate_service,
            quit_app,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Trelli");
}
