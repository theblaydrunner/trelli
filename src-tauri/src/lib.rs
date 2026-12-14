mod adblock;
mod config;
mod webviews;

use adblock::AdBlocker;
use config::{
    data_root, load_config, profile_dir, save_config, AppConfig, AppSettings, ServiceInstance,
};
use serde::{Deserialize, Serialize};
use std::fs;
use std::sync::Mutex;
use tauri::{AppHandle, Manager, State, WindowEvent};
use url::Url;
use uuid::Uuid;
use webviews::LayoutMetrics;

struct AppStateInner {
    config: AppConfig,
    overlay_open: bool,
    adblocker: AdBlocker,
}

struct AppState(Mutex<AppStateInner>);

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct AppStateSnapshot {
    services: Vec<ServiceInstance>,
    active_service_id: Option<String>,
    settings: AppSettings,
    data_dir: String,
    version: String,
    blocked_requests: u64,
}

impl AppStateInner {
    fn layout(&self) -> LayoutMetrics {
        LayoutMetrics {
            sidebar_width: self.config.settings.sidebar_width,
            titlebar_height: self.config.titlebar_height(),
            layout_mode: self.config.settings.layout_mode.clone(),
        }
    }

    fn snapshot(&self, app: &AppHandle) -> AppStateSnapshot {
        let data_dir = data_root(app)
            .map(|p| p.display().to_string())
            .unwrap_or_default();
        AppStateSnapshot {
            services: self.config.services.clone(),
            active_service_id: self.config.active_service_id.clone(),
            settings: self.config.settings.clone(),
            data_dir,
            version: env!("CARGO_PKG_VERSION").to_string(),
            blocked_requests: self.adblocker.blocked_count(),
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
}

#[tauri::command]
fn get_state(app: AppHandle, state: State<'_, AppState>) -> AppStateSnapshot {
    let inner = state.0.lock().expect("state lock poisoned");
    inner.snapshot(&app)
}

#[tauri::command]
async fn add_service(
    app: AppHandle,
    state: State<'_, AppState>,
    payload: AddServicePayload,
) -> Result<AppStateSnapshot, String> {
    let trimmed_url = payload.url.trim();
    let normalized_url = if trimmed_url.starts_with("http://") || trimmed_url.starts_with("https://")
    {
        trimmed_url.to_string()
    } else {
        format!("https://{trimmed_url}")
    };

    Url::parse(&normalized_url).map_err(|e| format!("Please enter a valid URL: {e}"))?;

    let (service, services, active_id, layout, adblocker, open_ext, snapshot) = {
        let mut inner = state.0.lock().expect("state lock poisoned");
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
        };
        inner.config.services.push(service.clone());
        inner.config.active_service_id = Some(service.id.clone());
        inner.overlay_open = false;
        save_config(&app, &inner.config)?;
        (
            service,
            inner.config.services.clone(),
            inner.config.active_service_id.clone(),
            inner.layout(),
            inner.adblocker.clone(),
            inner.config.settings.open_external_in_browser,
            inner.snapshot(&app),
        )
    };

    webviews::ensure_service_webview(&app, &service, &layout, &adblocker, open_ext, true)?;
    webviews::sync_visibility(
        &app,
        &services,
        active_id.as_deref(),
        false,
        &layout,
        &adblocker,
        open_ext,
    );

    Ok(snapshot)
}

#[tauri::command]
async fn switch_service(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> Result<AppStateSnapshot, String> {
    let (services, active_id, overlay_open, layout, adblocker, open_ext, snapshot) = {
        let mut inner = state.0.lock().expect("state lock poisoned");
        if !inner.config.services.iter().any(|s| s.id == id) {
            return Err("Service not found".into());
        }
        inner.config.active_service_id = Some(id);
        inner.overlay_open = false;
        save_config(&app, &inner.config)?;
        (
            inner.config.services.clone(),
            inner.config.active_service_id.clone(),
            inner.overlay_open,
            inner.layout(),
            inner.adblocker.clone(),
            inner.config.settings.open_external_in_browser,
            inner.snapshot(&app),
        )
    };

    webviews::sync_visibility(
        &app,
        &services,
        active_id.as_deref(),
        overlay_open,
        &layout,
        &adblocker,
        open_ext,
    );

    Ok(snapshot)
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

    let (zoom_to_apply, dark_mode_to_apply, snapshot) = {
        let mut inner = state.0.lock().expect("state lock poisoned");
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
        let z = svc.zoom_factor;
        let dm = svc.dark_mode.clone();
        save_config(&app, &inner.config)?;
        (z, dm, inner.snapshot(&app))
    };

    let _ = webviews::set_service_zoom_webview(&app, &payload.id, zoom_to_apply);
    webviews::apply_service_dark_mode(&app, &payload.id, &dark_mode_to_apply);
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
        let mut inner = state.0.lock().expect("state lock poisoned");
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
    let mut inner = state.0.lock().expect("state lock poisoned");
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
async fn remove_service(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> Result<AppStateSnapshot, String> {
    webviews::close_service_webview(&app, &id);

    let (services, active_id, overlay_open, layout, adblocker, open_ext, snapshot) = {
        let mut inner = state.0.lock().expect("state lock poisoned");
        inner.config.services.retain(|s| s.id != id);
        if inner.config.active_service_id.as_deref() == Some(id.as_str()) {
            inner.config.active_service_id = inner.config.services.first().map(|s| s.id.clone());
        }
        save_config(&app, &inner.config)?;
        (
            inner.config.services.clone(),
            inner.config.active_service_id.clone(),
            inner.overlay_open,
            inner.layout(),
            inner.adblocker.clone(),
            inner.config.settings.open_external_in_browser,
            inner.snapshot(&app),
        )
    };

    if let Ok(dir) = profile_dir(&app, &id) {
        let _ = fs::remove_dir_all(dir);
    }

    webviews::sync_visibility(
        &app,
        &services,
        active_id.as_deref(),
        overlay_open,
        &layout,
        &adblocker,
        open_ext,
    );

    Ok(snapshot)
}

#[tauri::command]
async fn reload_service(
    app: AppHandle,
    state: State<'_, AppState>,
    id: Option<String>,
) -> Result<(), String> {
    let target_id = {
        let inner = state.0.lock().expect("state lock poisoned");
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
    settings.sidebar_width = settings.sidebar_width.clamp(48.0, 96.0);
    settings.icon_size = settings.icon_size.clamp(32.0, 64.0);

    let (services, layout, custom_titlebar, snapshot) = {
        let mut inner = state.0.lock().expect("state lock poisoned");
        inner.adblocker.set_enabled(settings.adblock_enabled);
        inner.config.settings = settings;
        save_config(&app, &inner.config)?;
        (
            inner.config.services.clone(),
            inner.layout(),
            inner.config.settings.custom_titlebar,
            inner.snapshot(&app),
        )
    };

    if let Some(win) = app.get_window("main") {
        let _ = win.set_decorations(!custom_titlebar);
    }
    webviews::resize_all(&app, &services, &layout);

    Ok(snapshot)
}

#[tauri::command]
async fn set_overlay_open(
    app: AppHandle,
    state: State<'_, AppState>,
    open: bool,
) -> Result<(), String> {
    let (services, active_id, layout, adblocker, open_ext) = {
        let mut inner = state.0.lock().expect("state lock poisoned");
        inner.overlay_open = open;
        (
            inner.config.services.clone(),
            inner.config.active_service_id.clone(),
            inner.layout(),
            inner.adblocker.clone(),
            inner.config.settings.open_external_in_browser,
        )
    };

    webviews::sync_visibility(
        &app,
        &services,
        active_id.as_deref(),
        open,
        &layout,
        &adblocker,
        open_ext,
    );
    Ok(())
}

#[tauri::command]
fn open_data_folder(app: AppHandle) -> Result<(), String> {
    let dir = data_root(&app)?;
    tauri_plugin_opener::open_path(dir, None::<&str>)
        .map_err(|e| format!("Failed to open data folder: {e}"))
}

#[tauri::command]
fn open_external_url(url: String) -> Result<(), String> {
    tauri_plugin_opener::open_url(url, None::<&str>)
        .map_err(|e| format!("Failed to open URL: {e}"))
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
            let adblocker = AdBlocker::new(config.settings.adblock_enabled);
            let layout = LayoutMetrics {
                sidebar_width: config.settings.sidebar_width,
                titlebar_height: config.titlebar_height(),
                layout_mode: config.settings.layout_mode.clone(),
            };

            app.manage(AppState(Mutex::new(AppStateInner {
                config,
                overlay_open: false,
                adblocker: adblocker.clone(),
            })));

            if let Some(main_win) = app.get_window("main") {
                let _ = main_win.set_decorations(!custom_titlebar);

                let resize_handle = handle.clone();
                main_win.on_window_event(move |event| match event {
                    WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => {
                        let state = resize_handle.state::<AppState>();
                        let (svcs, metrics) = {
                            let inner = state.0.lock().expect("state lock poisoned");
                            (inner.config.services.clone(), inner.layout())
                        };
                        webviews::resize_all(&resize_handle, &svcs, &metrics);
                    }
                    _ => {}
                });
            }

            for svc in &services {
                let is_active = active_id.as_deref() == Some(svc.id.as_str());
                let _ = webviews::ensure_service_webview(
                    &handle, svc, &layout, &adblocker, open_ext, is_active,
                );
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_state,
            add_service,
            switch_service,
            update_service,
            set_service_zoom,
            reorder_services,
            remove_service,
            reload_service,
            update_settings,
            set_overlay_open,
            open_data_folder,
            open_external_url,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Trelli");
}
