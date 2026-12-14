# Changelog

All notable changes to **Trelli** will be documented in this file.

## [0.5.0] - 2026-12-14
### Added
- **System Tray & Minimize-to-Tray:** Native Windows tray icon with left-click Show/Hide toggle, right-click menu (*Show / Hide*, *Pause Notifications 1h*, *Toggle Mute All (DND)*, *Quit Trelli*), and configurable close-to-tray behavior in *Settings → General*.
- **Event-Driven Live Unread Badges:** Uses WebView2's native `DocumentTitleChanged` hook (0% CPU polling) to detect unread counts across messengers and display live red badge pills on sidebar icons.
- **Dynamic Tray Red Dot & Taskbar Overlay Badge:** Automatically draws a crisp red unread dot onto the tray icon and Windows taskbar button whenever any unmuted service has unread messages.
- **Per-Service Mute, DND & Quiet Hours:** Mute individual apps (badge updates quietly), toggle global Do Not Disturb from the sidebar bell or tray, pause notifications for 1 hour, or schedule Quiet Hours (supports midnight wrap-around like `19:00` → `08:00`).

## [0.4.0] - 2026-12-14
### Added
- **Built-In Native Rust Ad & Tracker Blocker** (uBlock / EasyList rules at WebView2 network layer + live blocked counter).
- **Per-Site Dark Mode** (*System*, *Native Dark*, *Force Dark CSS* with image/video protection).
- **Continuous Live Sliders** for Sidebar Width (`48–96px`) and Icon Size (`32–64px`), and General-first Settings tab order.

## [0.3.0] - 2026-12-14
### Added
- Moddable Layout Engine (*Left Rail, Right Rail, Top Bar, Bottom Dock*), 8 Themes + custom accents, transparent Neon Glow icons, and Per-Service Zoom (`Ctrl + +`/`-`/`0`).

## [0.2.0] - 2026-12-14
### Added
- Liquid Glass UI redesign, custom frosted glass logo, 4 Icon Packs, 31-service catalog, emoji tags, Settings menu, context-aware right-click menus, drag-and-drop reordering, native Win32 shortcuts, and Windows WebView2 STA deadlock fix.

## [0.1.0] - 2026-12-14
### Added
- Initial Rust + Tauri v2 multi-webview MVP with isolated `%LOCALAPPDATA%` profiles, single-instance lock, external link routing, and Windows NSIS installer.
