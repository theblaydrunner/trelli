# Changelog

All notable changes to **Trelli** will be documented in this file.

## [0.2.0] - 2026-12-14
### Added
- **Liquid Glass UI Redesign:** Frosted translucent obsidian-glass sidebar rail, spotlight-style modals, subtle specular borders, and a custom interlocking liquid-glass **Trelli** app logo (`assets/trelli-logo.png`).
- **4 Built-In Icon Packs:** Switch live across all 31 services between **Glass Prism**, **OLED Neon**, **Solid Vivid**, and **Minimal Mono** (with crisp custom vector glyphs for every built-in service).
- **31-Service Categorized Catalog:** Personal, Work & Business, AI Assistants, Selling / Business, and Custom Website, displaying `"Add another · you have N"` for already-added services.
- **Per-Service Identity Customizer:** Customize display name, 24 emoji account tags (rendered on tile corners), and 11 accent color tints.
- **Robust 5-Tab Settings Menu (`Ctrl+,`):** Live toggle between **Integrated Glass Titlebar** and **Native Windows Titlebar**, rail width presets (*Compact / Default / Wide*), Icon Pack picker, external link policy, shortcut hints, and one-click *Open in File Explorer* for local data.
- **Drag-and-Drop Sidebar Reordering** persisted automatically.
- **Context-Aware Right-Click Menus:** Suppresses WebView2's default browser context menu on Trelli chrome and provides tailored right-click actions for service tiles, sidebar/stage, and titlebar.
- **Native Win32/WebView2 Accelerator Hook:** `Ctrl+1..9`, `Ctrl+R`, `Ctrl+N`, and `Ctrl+,` work reliably even when a child service webview has keyboard focus.

### Fixed
- **Windows WebView2 STA Deadlock:** Converted webview-creating/mutating Tauri commands to `async fn` so adding or switching services never freezes the UI thread.

## [0.1.0] - 2026-12-14
### Added
- Initial Rust + Tauri v2 single-window multi-webview MVP with isolated `%LOCALAPPDATA%` profiles, single-instance lock, external link routing, starter presets, and Windows NSIS installer.
