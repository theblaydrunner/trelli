use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use tauri::{AppHandle, Manager};

pub const DEFAULT_SIDEBAR_WIDTH: f64 = 64.0;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServiceInstance {
    pub id: String,
    pub catalog_id: String,
    pub name: String,
    pub url: String,
    pub icon_color: String,
    pub icon_label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppConfig {
    pub services: Vec<ServiceInstance>,
    pub active_service_id: Option<String>,
    #[serde(default = "default_sidebar_width")]
    pub sidebar_width: f64,
}

fn default_sidebar_width() -> f64 {
    DEFAULT_SIDEBAR_WIDTH
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            services: Vec::new(),
            active_service_id: None,
            sidebar_width: DEFAULT_SIDEBAR_WIDTH,
        }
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

pub fn load_config(app: &AppHandle) -> AppConfig {
    let Ok(path) = config_path(app) else {
        return AppConfig::default();
    };
    let Ok(contents) = fs::read_to_string(path) else {
        return AppConfig::default();
    };
    serde_json::from_str(&contents).unwrap_or_default()
}

pub fn save_config(app: &AppHandle, config: &AppConfig) -> Result<(), String> {
    let path = config_path(app)?;
    let json = serde_json::to_string_pretty(config)
        .map_err(|e| format!("Failed to serialize config: {e}"))?;
    fs::write(path, json).map_err(|e| format!("Failed to write config: {e}"))?;
    Ok(())
}
