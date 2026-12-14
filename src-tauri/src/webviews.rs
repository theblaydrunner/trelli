use crate::config::{profile_dir, ServiceInstance};
use tauri::webview::{NewWindowResponse, WebviewBuilder};
use tauri::{AppHandle, LogicalPosition, LogicalSize, Manager, WebviewUrl};
use url::Url;

pub fn service_label(service_id: &str) -> String {
    format!("svc-{service_id}")
}

/// Extract a rough registrable domain (e.g. `web.whatsapp.com` -> `whatsapp.com`).
fn base_domain(host: &str) -> String {
    let lower = host.to_ascii_lowercase();
    let parts: Vec<&str> = lower.split('.').collect();
    if parts.len() >= 2 {
        format!("{}.{}", parts[parts.len() - 2], parts[parts.len() - 1])
    } else {
        lower
    }
}

/// Common OAuth / SSO / service-companion domains that should stay inside the webview
/// rather than kicking the user out to the external browser during login.
fn is_auth_or_companion_host(host: &str, service_base_domain: &str) -> bool {
    let lower = host.to_ascii_lowercase();
    if lower == service_base_domain || lower.ends_with(&format!(".{service_base_domain}")) {
        return true;
    }

    // Companion domain pairs (e.g. Messenger <-> Facebook/Meta, WhatsApp <-> Meta/WhatsApp.net)
    if (service_base_domain == "messenger.com"
        && (lower.ends_with("facebook.com") || lower.ends_with("meta.com")))
        || (service_base_domain == "whatsapp.com" && lower.ends_with("whatsapp.net"))
        || (service_base_domain == "instagram.com"
            && (lower.ends_with("facebook.com") || lower.ends_with("meta.com")))
    {
        return true;
    }

    // Standard SSO / OAuth identity providers
    const AUTH_SUFFIXES: &[&str] = &[
        "accounts.google.com",
        "accounts.youtube.com",
        "login.microsoftonline.com",
        "login.live.com",
        "account.live.com",
        "appleid.apple.com",
        "idmsa.apple.com",
        "auth0.com",
        "okta.com",
        "duosecurity.com",
        "recaptcha.net",
        "hcaptcha.com",
        "challenges.cloudflare.com",
    ];

    AUTH_SUFFIXES
        .iter()
        .any(|suffix| lower == *suffix || lower.ends_with(&format!(".{suffix}")))
}

fn should_keep_in_webview(url: &Url, service_base_domain: &str) -> bool {
    match url.scheme() {
        "about" | "blob" | "data" | "javascript" => true,
        "http" | "https" => match url.host_str() {
            Some(host) => is_auth_or_companion_host(host, service_base_domain),
            None => false,
        },
        _ => false,
    }
}

pub fn content_bounds(
    app: &AppHandle,
    sidebar_width: f64,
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

    let pos = LogicalPosition::new(sidebar_width, 0.0);
    let size = LogicalSize::new((logical_w - sidebar_width).max(1.0), logical_h.max(1.0));
    Ok((pos, size))
}

pub fn ensure_service_webview(
    app: &AppHandle,
    service: &ServiceInstance,
    sidebar_width: f64,
    visible: bool,
) -> Result<(), String> {
    let label = service_label(&service.id);
    let (pos, size) = content_bounds(app, sidebar_width)?;

    if let Some(existing) = app.get_webview(&label) {
        let _ = existing.set_position(pos);
        let _ = existing.set_size(size);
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
    let service_base = parsed_url
        .host_str()
        .map(base_domain)
        .unwrap_or_default();

    let data_dir = profile_dir(app, &service.id)?;
    let window = app
        .get_window("main")
        .ok_or_else(|| "Main window not found".to_string())?;

    let nav_base = service_base.clone();
    let popup_base = service_base;

    let builder = WebviewBuilder::new(&label, WebviewUrl::External(parsed_url))
        .data_directory(data_dir)
        .disable_drag_drop_handler()
        .on_navigation(move |url| {
            if should_keep_in_webview(url, &nav_base) {
                true
            } else {
                let _ = tauri_plugin_opener::open_url(url.as_str(), None::<&str>);
                false
            }
        })
        .on_new_window(move |url, _features| {
            // Allow OAuth popups in-app; send regular external links to default Windows browser.
            let is_auth_popup = url
                .host_str()
                .map(|h| {
                    let l = h.to_ascii_lowercase();
                    l.contains("accounts.google.com")
                        || l.contains("login.microsoftonline.com")
                        || l.contains("appleid.apple.com")
                        || (popup_base == "messenger.com" && l.ends_with("facebook.com"))
                })
                .unwrap_or(false);

            if is_auth_popup {
                NewWindowResponse::Allow
            } else {
                let _ = tauri_plugin_opener::open_url(url.as_str(), None::<&str>);
                NewWindowResponse::Deny
            }
        });

    let webview = window
        .add_child(builder, pos, size)
        .map_err(|e| format!("Failed to create child webview for '{}': {e}", service.name))?;

    if visible {
        let _ = webview.show();
        let _ = webview.set_focus();
    } else {
        let _ = webview.hide();
    }

    Ok(())
}

pub fn sync_visibility(
    app: &AppHandle,
    services: &[ServiceInstance],
    active_service_id: Option<&str>,
    overlay_open: bool,
    sidebar_width: f64,
) {
    let bounds = content_bounds(app, sidebar_width).ok();

    for svc in services {
        let label = service_label(&svc.id);
        let is_active = !overlay_open && active_service_id == Some(svc.id.as_str());

        if let Some(wv) = app.get_webview(&label) {
            if let Some((pos, size)) = bounds {
                let _ = wv.set_position(pos);
                let _ = wv.set_size(size);
            }
            if is_active {
                let _ = wv.show();
                let _ = wv.set_focus();
            } else {
                let _ = wv.hide();
            }
        } else if is_active {
            let _ = ensure_service_webview(app, svc, sidebar_width, true);
        }
    }
}

pub fn resize_all(app: &AppHandle, services: &[ServiceInstance], sidebar_width: f64) {
    let Ok((pos, size)) = content_bounds(app, sidebar_width) else {
        return;
    };

    for svc in services {
        if let Some(wv) = app.get_webview(&service_label(&svc.id)) {
            let _ = wv.set_position(pos);
            let _ = wv.set_size(size);
        }
    }
}

pub fn close_service_webview(app: &AppHandle, service_id: &str) {
    if let Some(wv) = app.get_webview(&service_label(service_id)) {
        let _ = wv.close();
    }
}

pub fn reload_service_webview(app: &AppHandle, service_id: &str) -> Result<(), String> {
    let label = service_label(service_id);
    if let Some(wv) = app.get_webview(&label) {
        wv.reload().map_err(|e| format!("Failed to reload webview: {e}"))?;
    }
    Ok(())
}
