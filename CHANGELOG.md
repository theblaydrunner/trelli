# Changelog

All notable changes to **Trelli** will be documented in this file.

## [0.4.0] - 2026-12-14
### Added
- **Built-In Native Rust Ad & Tracker Blocker:** Intercepts and blocks ads & trackers at the WebView2 network layer (`AddWebResourceRequested`) using curated uBlock Origin / EasyList rules with zero JS extension RAM overhead and a live blocked-requests counter in *Settings → General*.
- **Per-Site Dark Mode:** Choose *System*, *Native Dark* (`prefers-color-scheme: dark`), or *Force Dark CSS* (Dark Reader–style inversion with image/video/SVG protection) globally or per individual service — applied live with zero reload.
- **Continuous Live Sliders:** Smoothly adjust **Sidebar Width (`48px–96px`)** and **Icon Size (`32px–64px`)** in *Settings → Appearance*.
- **General-First Settings Navigation:** Reordered Settings so *General* is the default first tab.

## [0.3.0] - 2026-12-14
### Added
- **Moddable Layout Engine:** Switch live between **Left Rail**, **Right Rail**, **Top Bar**, and **Bottom Dock**.
- **8 Crafted Themes + Custom Accent Override:** *Liquid Glass*, *Apple Light*, *OLED Black*, *Ocean*, *Forest*, *Lavender*, *Sakura*, and *Paper*.
- **Per-Service Zoom (`Ctrl + +` / `-` / `0`)** and **Transparent Neon Glow Icons**.

## [0.2.0] - 2026-12-14
### Added
- Liquid Glass UI redesign, custom frosted glass logo, 4 Icon Packs, 31-service catalog, per-service emoji tags, Settings menu, context-aware right-click menus, drag-and-drop reordering, native Win32 shortcuts, and Windows WebView2 STA deadlock fix.

## [0.1.0] - 2026-12-14
### Added
- Initial Rust + Tauri v2 multi-webview MVP with isolated `%LOCALAPPDATA%` profiles, single-instance lock, external link routing, and Windows NSIS installer.
