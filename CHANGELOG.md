# Changelog

All notable changes to **Trelli** will be documented in this file.

## [0.1.0] - 2026-12-14
### Added
- **Rust + Tauri v2** single-window multi-webview core using Windows native **WebView2** (zero Electron).
- Isolated per-service persistent profiles in `%LOCALAPPDATA%\app.trelli.desktop\profiles\<id>` supporting multiple accounts of the same service.
- Instant tab switching via show/hide child webviews (zero reload) with services active by default.
- Single-instance lock (`tauri-plugin-single-instance`) focusing the existing window on relaunch.
- External link & `target="_blank"` routing to the default Windows browser while preserving in-app OAuth/SSO flows.
- Native HTML5 drag-and-drop file uploads, clipboard paste, media permissions, and downloads.
- Lightweight Vanilla TypeScript + Vite dark sidebar shell (~6.6 kB gzipped) with quick-add presets (WhatsApp, Messenger, Google Messages + starter catalog) and Custom Website support.
- Right-click context menu (Reload, Rename, Remove) and keyboard shortcuts (`Ctrl+1..9`, `Ctrl+R`, `Ctrl+N`, `Esc`).
- Windows NSIS installer (`.exe`) and standalone portable `trelli.exe`.
