use crate::config::{profile_dir, ServiceInstance, HORIZONTAL_BAR_HEIGHT};
use tauri::webview::{NewWindowResponse, WebviewBuilder};
use tauri::{AppHandle, Emitter, LogicalPosition, LogicalSize, Manager, WebviewUrl};
use url::Url;

#[derive(Debug, Clone)]
pub struct LayoutMetrics {
    pub sidebar_width: f64,
    pub titlebar_height: f64,
    pub layout_mode: String,
}

pub fn service_label(service_id: &str) -> String {
    format!("svc-{service_id}")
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

fn is_auth_or_companion_host(host: &str, service_base_domain: &str) -> bool {
    let lower = host.to_ascii_lowercase();
    if lower == service_base_domain || lower.ends_with(&format!(".{service_base_domain}")) {
        return true;
    }

    if (service_base_domain == "messenger.com"
        && (lower.ends_with("facebook.com") || lower.ends_with("meta.com")))
        || (service_base_domain == "whatsapp.com" && lower.ends_with("whatsapp.net"))
        || (service_base_domain == "instagram.com"
            && (lower.ends_with("facebook.com") || lower.ends_with("meta.com")))
        || (service_base_domain == "facebook.com"
            && (lower.ends_with("meta.com") || lower.ends_with("messenger.com")))
        || (service_base_domain == "outlook.com"
            && (lower.ends_with("live.com") || lower.ends_with("microsoft.com")))
        || (service_base_domain == "microsoft.com"
            && (lower.ends_with("live.com")
                || lower.ends_with("microsoftonline.com")
                || lower.ends_with("office.com")))
    {
        return true;
    }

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

pub fn compute_bounds(
    logical_w: f64,
    logical_h: f64,
    layout: &LayoutMetrics,
) -> (LogicalPosition<f64>, LogicalSize<f64>) {
    let tb = layout.titlebar_height;
    let sw = layout.sidebar_width;
    let hb = HORIZONTAL_BAR_HEIGHT;

    match layout.layout_mode.as_str() {
        "vertical-right" => (
            LogicalPosition::new(0.0, tb),
            LogicalSize::new((logical_w - sw).max(1.0), (logical_h - tb).max(1.0)),
        ),
        "horizontal-top" => (
            LogicalPosition::new(0.0, tb + hb),
            LogicalSize::new(logical_w.max(1.0), (logical_h - tb - hb).max(1.0)),
        ),
        "horizontal-bottom" => (
            LogicalPosition::new(0.0, tb),
            LogicalSize::new(logical_w.max(1.0), (logical_h - tb - hb).max(1.0)),
        ),
        // Default: vertical-left
        _ => (
            LogicalPosition::new(sw, tb),
            LogicalSize::new((logical_w - sw).max(1.0), (logical_h - tb).max(1.0)),
        ),
    }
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
fn attach_shortcut_hook(webview: &tauri::Webview, app: AppHandle) {
    use webview2_com::AcceleratorKeyPressedEventHandler;
    use webview2_com::Microsoft::Web::WebView2::Win32::COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN;
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        GetKeyState, VK_ADD, VK_CONTROL, VK_MENU, VK_OEM_COMMA, VK_OEM_MINUS, VK_OEM_PLUS,
        VK_SHIFT, VK_SUBTRACT,
    };

    let _ = webview.with_webview(move |platform_wv| unsafe {
        let controller = platform_wv.controller();
        let mut token = 0i64;
        let handler = AcceleratorKeyPressedEventHandler::create(Box::new(move |_sender, args| {
            let Some(args) = args else {
                return Ok(());
            };

            let mut kind = Default::default();
            if args.KeyEventKind(&mut kind).is_err() || kind != COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN {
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
                0x30 => Some("zoom:reset".to_string()), // Ctrl+0
                0x52 => Some("reload".to_string()),     // Ctrl+R
                0x4E => Some("add".to_string()),        // Ctrl+N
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
                let _ = app.emit("trelli://shortcut", action);
                let _ = args.SetHandled(true);
            }

            Ok(())
        }));
        let _ = controller.add_AcceleratorKeyPressed(&handler, &mut token);
    });
}

#[cfg(not(windows))]
fn attach_shortcut_hook(_webview: &tauri::Webview, _app: AppHandle) {}

pub fn ensure_service_webview(
    app: &AppHandle,
    service: &ServiceInstance,
    layout: &LayoutMetrics,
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
            if !open_external_in_browser || should_keep_in_webview(url, &nav_base) {
                true
            } else {
                let _ = tauri_plugin_opener::open_url(url.as_str(), None::<&str>);
                false
            }
        })
        .on_new_window(move |url, _features| {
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

            if is_auth_popup || !open_external_in_browser {
                NewWindowResponse::Allow
            } else {
                let _ = tauri_plugin_opener::open_url(url.as_str(), None::<&str>);
                NewWindowResponse::Deny
            }
        });

    let webview = window
        .add_child(builder, pos, size)
        .map_err(|e| format!("Failed to create child webview for '{}': {e}", service.name))?;

    let _ = webview.set_zoom(service.zoom_factor.clamp(0.5, 2.0));
    attach_shortcut_hook(&webview, app.clone());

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
    layout: &LayoutMetrics,
    open_external_in_browser: bool,
) {
    let bounds = content_bounds(app, layout).ok();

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
            let _ = ensure_service_webview(app, svc, layout, open_external_in_browser, true);
        }
    }
}

pub fn resize_all(app: &AppHandle, services: &[ServiceInstance], layout: &LayoutMetrics) {
    let Ok((pos, size)) = content_bounds(app, layout) else {
        return;
    };

    for svc in services {
        if let Some(wv) = app.get_webview(&service_label(&svc.id)) {
            let _ = wv.set_position(pos);
            let _ = wv.set_size(size);
        }
    }
}

pub fn set_service_zoom_webview(app: &AppHandle, service_id: &str, zoom: f64) -> Result<(), String> {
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

pub fn reload_service_webview(app: &AppHandle, service_id: &str) -> Result<(), String> {
    let label = service_label(service_id);
    if let Some(wv) = app.get_webview(&label) {
        wv.reload()
            .map_err(|e| format!("Failed to reload webview: {e}"))?;
    }
    Ok(())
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

        let external = Url::parse("https://news.ycombinator.com/item?id=1").unwrap();
        assert!(!should_keep_in_webview(&external, "whatsapp.com"));
    }

    #[test]
    fn computes_all_four_layout_bounds() {
        let mut m = LayoutMetrics {
            sidebar_width: 64.0,
            titlebar_height: 36.0,
            layout_mode: "vertical-left".into(),
        };
        let (p, s) = compute_bounds(1200.0, 800.0, &m);
        assert_eq!((p.x, p.y, s.width, s.height), (64.0, 36.0, 1136.0, 764.0));

        m.layout_mode = "vertical-right".into();
        let (p, s) = compute_bounds(1200.0, 800.0, &m);
        assert_eq!((p.x, p.y, s.width, s.height), (0.0, 36.0, 1136.0, 764.0));

        m.layout_mode = "horizontal-top".into();
        let (p, s) = compute_bounds(1200.0, 800.0, &m);
        assert_eq!((p.x, p.y, s.width, s.height), (0.0, 88.0, 1200.0, 712.0));

        m.layout_mode = "horizontal-bottom".into();
        let (p, s) = compute_bounds(1200.0, 800.0, &m);
        assert_eq!((p.x, p.y, s.width, s.height), (0.0, 36.0, 1200.0, 712.0));
    }
}
