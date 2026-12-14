mod config;
mod webviews;

use config::{load_config, profile_dir, save_config, AppConfig, ServiceInstance};
use serde::{Deserialize, Serialize};
use std::fs;
use std::sync::Mutex;
use tauri::{AppHandle, Manager, State, WindowEvent};
use url::Url;
use uuid::Uuid;

struct AppStateInner {
    config: AppConfig,
    overlay_open: bool,
}

struct AppState(Mutex<AppStateInner>);

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct AppStateSnapshot {
    services: Vec<ServiceInstance>,
    active_service_id: Option<String>,
    sidebar_width: f64,
}

impl AppStateInner {
    fn snapshot(&self) -> AppStateSnapshot {
        AppStateSnapshot {
            services: self.config.services.clone(),
            active_service_id: self.config.active_service_id.clone(),
            sidebar_width: self.config.sidebar_width,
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
}

#[tauri::command]
fn get_state(state: State<'_, AppState>) -> AppStateSnapshot {
    let inner = state.0.lock().expect("state lock poisoned");
    inner.snapshot()
}

#[tauri::command]
fn add_service(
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

    let service = ServiceInstance {
        id: Uuid::new_v4().to_string(),
        catalog_id: payload.catalog_id,
        name: payload.name.trim().to_string(),
        url: normalized_url,
        icon_color: payload.icon_color,
        icon_label: payload.icon_label,
    };

    let (services, active_id, sidebar_width, snapshot) = {
        let mut inner = state.0.lock().expect("state lock poisoned");
        inner.config.services.push(service.clone());
        inner.config.active_service_id = Some(service.id.clone());
        inner.overlay_open = false;
        save_config(&app, &inner.config)?;
        (
            inner.config.services.clone(),
            inner.config.active_service_id.clone(),
            inner.config.sidebar_width,
            inner.snapshot(),
        )
    };

    webviews::ensure_service_webview(&app, &service, sidebar_width, true)?;
    webviews::sync_visibility(&app, &services, active_id.as_deref(), false, sidebar_width);

    Ok(snapshot)
}

#[tauri::command]
fn switch_service(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> Result<AppStateSnapshot, String> {
    let (services, active_id, overlay_open, sidebar_width, snapshot) = {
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
            inner.config.sidebar_width,
            inner.snapshot(),
        )
    };

    webviews::sync_visibility(
        &app,
        &services,
        active_id.as_deref(),
        overlay_open,
        sidebar_width,
    );

    Ok(snapshot)
}

#[tauri::command]
fn rename_service(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
    name: String,
) -> Result<AppStateSnapshot, String> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err("Name cannot be empty".into());
    }

    let mut inner = state.0.lock().expect("state lock poisoned");
    let svc = inner
        .config
        .services
        .iter_mut()
        .find(|s| s.id == id)
        .ok_or_else(|| "Service not found".to_string())?;
    svc.name = trimmed.to_string();
    save_config(&app, &inner.config)?;
    Ok(inner.snapshot())
}

#[tauri::command]
fn remove_service(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> Result<AppStateSnapshot, String> {
    webviews::close_service_webview(&app, &id);

    let (services, active_id, overlay_open, sidebar_width, snapshot) = {
        let mut inner = state.0.lock().expect("state lock poisoned");
        inner.config.services.retain(|s| s.id != id);
        if inner.config.active_service_id.as_deref() == Some(id.as_str()) {
            inner.config.active_service_id =
                inner.config.services.first().map(|s| s.id.clone());
        }
        save_config(&app, &inner.config)?;
        (
            inner.config.services.clone(),
            inner.config.active_service_id.clone(),
            inner.overlay_open,
            inner.config.sidebar_width,
            inner.snapshot(),
        )
    };

    // Best-effort cleanup of the isolated profile folder.
    if let Ok(dir) = profile_dir(&app, &id) {
        let _ = fs::remove_dir_all(dir);
    }

    webviews::sync_visibility(
        &app,
        &services,
        active_id.as_deref(),
        overlay_open,
        sidebar_width,
    );

    Ok(snapshot)
}

#[tauri::command]
fn reload_service(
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
fn set_overlay_open(
    app: AppHandle,
    state: State<'_, AppState>,
    open: bool,
) -> Result<(), String> {
    let (services, active_id, sidebar_width) = {
        let mut inner = state.0.lock().expect("state lock poisoned");
        inner.overlay_open = open;
        (
            inner.config.services.clone(),
            inner.config.active_service_id.clone(),
            inner.config.sidebar_width,
        )
    };

    webviews::sync_visibility(&app, &services, active_id.as_deref(), open, sidebar_width);
    Ok(())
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
            let sidebar_width = config.sidebar_width;

            app.manage(AppState(Mutex::new(AppStateInner {
                config,
                overlay_open: false,
            })));

            // Spawn all configured services so they stay active by default.
            for svc in &services {
                let is_active = active_id.as_deref() == Some(svc.id.as_str());
                let _ = webviews::ensure_service_webview(&handle, svc, sidebar_width, is_active);
            }

            if let Some(main_win) = app.get_window("main") {
                let resize_handle = handle.clone();
                main_win.on_window_event(move |event| match event {
                    WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => {
                        let state = resize_handle.state::<AppState>();
                        let (svcs, width) = {
                            let inner = state.0.lock().expect("state lock poisoned");
                            (inner.config.services.clone(), inner.config.sidebar_width)
                        };
                        webviews::resize_all(&resize_handle, &svcs, width);
                    }
                    _ => {}
                });
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_state,
            add_service,
            switch_service,
            rename_service,
            remove_service,
            reload_service,
            set_overlay_open,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Trelli");
}
