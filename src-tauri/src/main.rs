// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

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
    if std::env::var_os("WEBVIEW2_ADDITIONAL_BROWSER_ARGS").is_none() {
        std::env::set_var(
            "WEBVIEW2_ADDITIONAL_BROWSER_ARGS",
            "--disable-background-networking --disable-component-update --disable-sync --disable-domain-reliability --disable-gpu-shader-disk-cache --no-first-run --disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection,Translate,OptimizationHints,MediaRouter,DialMediaRouteProvider",
        );
    }
}

fn main() {
    #[cfg(windows)]
    configure_lean_webview2_env();
    trelli_lib::run()
}
