# Changelog

All notable changes to **Trelli** will be documented in this file.

## [0.3.0] - 2026-12-14
### Added
- **Moddable Layout Engine:** Switch live between **Left Rail**, **Right Rail**, **Top Bar**, and **Bottom Dock** (repositioning all child WebView2 instances instantaneously).
- **8 Crafted Themes + Custom Accent Override:** *Liquid Glass*, *Apple Light*, *OLED Black*, *Ocean*, *Forest*, *Lavender*, *Sakura*, and *Paper*, plus custom accent color swatches with one-click reset.
- **Per-Service Zoom (`Ctrl + +` / `-` / `0`):** Native Win32/WebView2 zoom shortcuts and per-service zoom controls persisted across restarts.
- **Unified Appearance Tab & Transparent Neon Glow Icons:** Merged window chrome controls into *Appearance*, updated **Neon Glow** icons to use transparent tinted fills so they adapt cleanly on both dark and light themes, and added custom thin translucent scrollbars.

### Fixed
- Scoped theme, layout, and icon pack CSS selectors strictly to `:root[data-*]` so theme preview buttons never collide with theme variables.

## [0.2.0] - 2026-12-14
### Added
- **Liquid Glass UI Redesign:** Frosted obsidian-glass rail, spotlight modals, custom interlocking liquid-glass **Trelli** logo (`assets/trelli-logo.png`).
- **4 Live Icon Packs:** *Glass Prism*, *Neon Glow*, *Solid Vivid*, and *Minimal Mono* with crisp SVG glyphs across all 31 services.
- **31-Service Categorized Catalog**, per-service emoji tags & accent tints, 5-tab Settings menu, optional glass/native titlebar toggle, drag-and-drop sidebar reordering, context-aware right-click menus, and native Win32 shortcuts.

### Fixed
- Resolved Windows WebView2 STA deadlock by making webview-mutating Tauri commands `async fn`.

## [0.1.0] - 2026-12-14
### Added
- Initial Rust + Tauri v2 single-window multi-webview MVP with isolated `%LOCALAPPDATA%` profiles, single-instance lock, external link routing, and Windows NSIS installer.
