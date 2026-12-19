use std::time::{SystemTime, UNIX_EPOCH};
use tauri::image::Image;

pub fn current_epoch_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

#[cfg(windows)]
pub fn current_local_minutes() -> u16 {
    use windows::Win32::System::SystemInformation::GetLocalTime;
    let st = unsafe { GetLocalTime() };
    (st.wHour * 60) + st.wMinute
}

#[cfg(not(windows))]
pub fn current_local_minutes() -> u16 {
    0
}

fn parse_hhmm(s: &str) -> Option<u16> {
    let mut parts = s.trim().split(':');
    let h: u16 = parts.next()?.parse().ok()?;
    let m: u16 = parts.next()?.parse().ok()?;
    if h < 24 && m < 60 {
        Some(h * 60 + m)
    } else {
        None
    }
}

pub fn is_in_quiet_hours(now_minutes: u16, start_hhmm: &str, end_hhmm: &str) -> bool {
    let (Some(start), Some(end)) = (parse_hhmm(start_hhmm), parse_hhmm(end_hhmm)) else {
        return false;
    };
    if start == end {
        return false;
    }
    if start < end {
        now_minutes >= start && now_minutes < end
    } else {
        // Wraps across midnight (e.g., 19:00 -> 08:00)
        now_minutes >= start || now_minutes < end
    }
}

/// Extract unread count from standard web-messenger `document.title` formats:
/// - `(3) WhatsApp`, `(99+) Messenger`, `[5] Telegram`, `Inbox (12) - Gmail`
/// - `• Slack`, `* Discord` -> 1
///
/// Ignores 4-digit years like `(2026)`.
pub fn parse_unread_from_title(title: &str) -> u32 {
    let trimmed = title.trim();
    if trimmed.is_empty() {
        return 0;
    }

    // Look for parenthesized or bracketed numeric counters: (3), (99+), [5]
    let bytes = trimmed.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'(' || bytes[i] == b'[' {
            let close = if bytes[i] == b'(' { b')' } else { b']' };
            if let Some(rel_end) = bytes[i + 1..].iter().position(|&b| b == close) {
                let inner = &trimmed[i + 1..i + 1 + rel_end];
                let digits: String = inner.chars().take_while(|c| c.is_ascii_digit()).collect();
                if !digits.is_empty() {
                    let rest = &inner[digits.len()..];
                    if rest.is_empty() || rest == "+" {
                        if let Ok(n) = digits.parse::<u32>() {
                            if n > 0 && !(1900..=2100).contains(&n) {
                                return n.min(999);
                            }
                        }
                    }
                }
                i += rel_end + 2;
                continue;
            }
        }
        i += 1;
    }

    // Dot/asterisk unread indicators (Slack, Teams, etc.)
    if trimmed.starts_with("• ")
        || trimmed.starts_with("* ")
        || trimmed.starts_with("● ")
        || trimmed.starts_with("🔴")
    {
        return 1;
    }

    0
}

fn build_styled_tray_rgba(style: &str) -> Option<(Vec<u8>, u32, u32)> {
    match style {
        "mono-white" | "neon-cyan" | "minimal-dot" => {
            let w = 32u32;
            let h = 32u32;
            let mut rgba = vec![0u8; (w * h * 4) as usize];

            let set_px = |buf: &mut [u8], x: u32, y: u32, r: u8, g: u8, b: u8, a: u8| {
                if x < w && y < h {
                    let idx = ((y * w + x) * 4) as usize;
                    buf[idx] = r;
                    buf[idx + 1] = g;
                    buf[idx + 2] = b;
                    buf[idx + 3] = a;
                }
            };

            if style == "minimal-dot" {
                for y in 0..h {
                    for x in 0..w {
                        let dx = (x as f32 + 0.5) - 16.0;
                        let dy = (y as f32 + 0.5) - 16.0;
                        let d = (dx * dx + dy * dy).sqrt();
                        if (7.5..=12.5).contains(&d) {
                            set_px(&mut rgba, x, y, 56, 189, 248, 255);
                        } else if d < 7.5 {
                            set_px(&mut rgba, x, y, 15, 23, 42, 235);
                        }
                    }
                }
            } else {
                let (fg_r, fg_g, fg_b, bg_on) = if style == "neon-cyan" {
                    (56u8, 189u8, 248u8, true)
                } else {
                    (248u8, 250u8, 252u8, false)
                };

                if bg_on {
                    for y in 2..30 {
                        for x in 2..30 {
                            set_px(&mut rgba, x, y, 5, 8, 14, 245);
                        }
                    }
                    // Neon border
                    for i in 2..30 {
                        set_px(&mut rgba, i, 2, fg_r, fg_g, fg_b, 255);
                        set_px(&mut rgba, i, 29, fg_r, fg_g, fg_b, 255);
                        set_px(&mut rgba, 2, i, fg_r, fg_g, fg_b, 255);
                        set_px(&mut rgba, 29, i, fg_r, fg_g, fg_b, 255);
                    }
                }

                // Crisp geometric "T"
                for y in 7..12 {
                    for x in 7..25 {
                        set_px(&mut rgba, x, y, fg_r, fg_g, fg_b, 255);
                    }
                }
                for y in 12..26 {
                    for x in 13..19 {
                        set_px(&mut rgba, x, y, fg_r, fg_g, fg_b, 255);
                    }
                }
            }

            Some((rgba, w, h))
        }
        "dark-glass" => {
            let base = Image::from_bytes(include_bytes!("../icons/dark-128.png")).ok()?;
            Some((base.rgba().to_vec(), base.width(), base.height()))
        }
        _ => {
            let base = Image::from_bytes(include_bytes!("../icons/32x32.png")).ok()?;
            Some((base.rgba().to_vec(), base.width(), base.height()))
        }
    }
}

/// High-resolution icon for the Windows taskbar & window titlebar (128x128 for Glass styles).
pub fn styled_taskbar_icon(style: &str) -> Option<Image<'static>> {
    match style {
        "dark-glass" => Image::from_bytes(include_bytes!("../icons/dark-128.png"))
            .ok()
            .map(|img| img.to_owned()),
        "mono-white" | "neon-cyan" | "minimal-dot" => styled_tray_icon(style, false),
        _ => Image::from_bytes(include_bytes!("../icons/128x128.png"))
            .ok()
            .map(|img| img.to_owned()),
    }
}

pub fn styled_tray_icon(style: &str, unread: bool) -> Option<Image<'static>> {
    let (mut rgba, w, h) = build_styled_tray_rgba(style)?;

    if unread {
        let cx = (w as f32) * 0.77;
        let cy = (h as f32) * 0.24;
        let r_outer = (w as f32) * 0.24;
        let r_inner = (w as f32) * 0.18;

        for y in 0..h {
            for x in 0..w {
                let dx = (x as f32 + 0.5) - cx;
                let dy = (y as f32 + 0.5) - cy;
                let dist = (dx * dx + dy * dy).sqrt();
                let idx = ((y * w + x) * 4) as usize;
                if dist <= r_inner {
                    rgba[idx] = 239;
                    rgba[idx + 1] = 68;
                    rgba[idx + 2] = 68;
                    rgba[idx + 3] = 255;
                } else if dist <= r_outer {
                    rgba[idx] = 10;
                    rgba[idx + 1] = 12;
                    rgba[idx + 2] = 18;
                    rgba[idx + 3] = 240;
                }
            }
        }
    }

    Some(Image::new_owned(rgba, w, h))
}

pub fn normal_tray_icon() -> Option<Image<'static>> {
    styled_tray_icon("glass", false)
}

/// 16x16 Windows taskbar overlay badge (red dot).
pub fn taskbar_unread_badge() -> Image<'static> {
    let w = 16u32;
    let h = 16u32;
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    let cx = 8.0f32;
    let cy = 8.0f32;
    for y in 0..h {
        for x in 0..w {
            let dx = (x as f32 + 0.5) - cx;
            let dy = (y as f32 + 0.5) - cy;
            let dist = (dx * dx + dy * dy).sqrt();
            let idx = ((y * w + x) * 4) as usize;
            if dist <= 6.2 {
                rgba[idx] = 239;
                rgba[idx + 1] = 68;
                rgba[idx + 2] = 68;
                rgba[idx + 3] = 255;
            } else if dist <= 7.4 {
                rgba[idx] = 255;
                rgba[idx + 1] = 255;
                rgba[idx + 2] = 255;
                rgba[idx + 3] = 220;
            }
        }
    }
    Image::new_owned(rgba, w, h)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_common_messenger_titles() {
        assert_eq!(parse_unread_from_title("(3) WhatsApp"), 3);
        assert_eq!(parse_unread_from_title("(99+) Messenger"), 99);
        assert_eq!(
            parse_unread_from_title("Inbox (12) - you@gmail.com - Gmail"),
            12
        );
        assert_eq!(parse_unread_from_title("[7] Telegram"), 7);
        assert_eq!(parse_unread_from_title("• Slack | General"), 1);
        assert_eq!(parse_unread_from_title("* Discord"), 1);
        assert_eq!(parse_unread_from_title("WhatsApp"), 0);
        assert_eq!(parse_unread_from_title("Annual Report (2026)"), 0);
    }

    #[test]
    fn quiet_hours_handles_midnight_wrap_and_daytime() {
        // 19:00 -> 08:00
        assert!(is_in_quiet_hours(22 * 60, "19:00", "08:00"));
        assert!(is_in_quiet_hours(3 * 60, "19:00", "08:00"));
        assert!(!is_in_quiet_hours(12 * 60, "19:00", "08:00"));
        assert!(!is_in_quiet_hours(8 * 60, "19:00", "08:00"));

        // 13:00 -> 15:00
        assert!(is_in_quiet_hours(14 * 60, "13:00", "15:00"));
        assert!(!is_in_quiet_hours(16 * 60, "13:00", "15:00"));
    }

    #[test]
    fn generates_valid_tray_and_taskbar_icons() {
        for style in ["glass", "mono-white", "neon-cyan", "minimal-dot"] {
            assert!(styled_tray_icon(style, false).is_some());
            let unread = styled_tray_icon(style, true).expect("unread tray icon should build");
            assert_eq!(unread.width(), 32);
            assert_eq!(unread.height(), 32);
        }
        let badge = taskbar_unread_badge();
        assert_eq!(badge.width(), 16);
    }
}
