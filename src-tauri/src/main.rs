// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(windows)]
fn is_eco_mode_enabled() -> bool {
    let Ok(local_app_data) = std::env::var("LOCALAPPDATA") else {
        return false;
    };
    let cfg_path = std::path::PathBuf::from(local_app_data)
        .join("app.trelli.desktop")
        .join("config.json");
    let Ok(raw) = std::fs::read_to_string(cfg_path) else {
        return false;
    };
    serde_json::from_str::<serde_json::Value>(&raw)
        .ok()
        .and_then(|v| v.get("settings")?.get("ecoMode")?.as_bool())
        .unwrap_or(false)
}

#[cfg(windows)]
fn configure_lean_webview2_env() {
    // 1. Unify the main shell WebView2 and shared service WebView2s into ONE Chromium
    //    environment (%LOCALAPPDATA%\app.trelli.desktop\profiles\shared).
    //    Eliminates a duplicate Browser + GPU + Network + Storage stack (~180-220 MB RAM)
    //    while preserving 100% of existing logins in profiles/shared.
    if std::env::var_os("WEBVIEW2_USER_DATA_FOLDER").is_none() {
        if let Ok(local_app_data) = std::env::var("LOCALAPPDATA") {
            let shared_dir = std::path::PathBuf::from(local_app_data)
                .join("app.trelli.desktop")
                .join("profiles")
                .join("shared");
            if std::fs::create_dir_all(&shared_dir).is_ok() {
                std::env::set_var("WEBVIEW2_USER_DATA_FOLDER", &shared_dir);
            }
        }
    }

    // 2. Strip unused Edge/Chromium background services & UI bloat for lower idle RAM.
    //    If Eco / Ultra-Low RAM Mode is enabled, also disable the Chromium GPU process
    //    (~200-260 MB RAM savings via software compositing).
    if std::env::var_os("WEBVIEW2_ADDITIONAL_BROWSER_ARGS").is_none() {
        let mut args = String::from(
            "--disable-background-networking --disable-component-update --disable-sync --disable-domain-reliability --disable-gpu-shader-disk-cache --gpu-program-cache-size-kb=16384 --renderer-process-limit=10 --js-flags=--max-old-space-size=512 --no-first-run --disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection,Translate,OptimizationHints,MediaRouter,DialMediaRouteProvider,SpareRendererForSitePerProcess,BackForwardCache",
        );
        if is_eco_mode_enabled() {
            args.push_str(" --disable-gpu --disable-gpu-compositing");
        }
        std::env::set_var("WEBVIEW2_ADDITIONAL_BROWSER_ARGS", args);
    }
}

fn main() {
    #[cfg(windows)]
    configure_lean_webview2_env();
    trelli_lib::run()
}
