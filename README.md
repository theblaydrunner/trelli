<p align="center">
  <img src="assets/trelli-logo.png" alt="Trelli Logo" width="128" height="128" />
</p>

<h1 align="center">Trelli</h1>

<p align="center">
  <strong>Ultra-lightweight, 100% local, open-source desktop messenger &amp; web-app hub for Windows.</strong><br/>
  Built with <strong>Rust + Tauri v2</strong> and native Windows <strong>WebView2</strong> — zero Electron, zero telemetry, zero paywalls.
</p>

<p align="center">
  <a href="https://github.com/theblaydrunner/trelli/releases/latest">Download Latest Release</a> ·
  <a href="CHANGELOG.md">Changelog</a> ·
  <a href="docs/DESIGN.md">Design System</a> ·
  <a href="https://github.com/theblaydrunner/trelli/issues">Report a Bug</a>
</p>

---

## Highlights (`v0.5.0`)
- **System Tray, Red Dot & Live Unread Badges:** Minimize-to-tray on close, left-click tray to toggle window, event-driven live unread counts on every service icon (0% polling), dynamic red unread dot on the tray icon & Windows taskbar, per-service mute, global DND, 1-hour Pause, and Quiet Hours scheduling.
- **Built-In Native Rust Ad & Tracker Blocker:** Blocks ads & trackers at the WebView2 network layer (`AddWebResourceRequested`) using curated uBlock / EasyList rules with zero JS extension RAM overhead.
- **Per-Site Dark Mode:** Choose *System*, *Native Dark* (`prefers-color-scheme: dark`), or *Force Dark CSS* (with image/video protection) globally or per service.
- **Moddable Layout Engine & 8 Themes:** Switch live between **Left Rail**, **Right Rail**, **Top Bar**, and **Bottom Dock**; 8 themes (*Liquid Glass, Apple Light, OLED Black, Ocean, Forest, Lavender, Sakura, Paper*) + custom accent colors + smooth **Sidebar Width** & **Icon Size** sliders + optional **Glass vs. Native Titlebar**.
- **4 Live Icon Packs:** *Glass Prism*, *Neon Glow* (transparent adaptive), *Solid Vivid*, and *Minimal Mono* across all 31 built-in services.
- **100% Local Multi-Account Profiles:** Isolated `%LOCALAPPDATA%` profile per service, custom display names, 24 emoji account tags, drag-and-drop reordering, per-service zoom (`Ctrl + +`/`-`/`0`), and native Win32 shortcuts (`Ctrl+1..9`, `Ctrl+R`, `Ctrl+N`, `Ctrl+,`).

---

## Install

Download from [**GitHub Releases**](https://github.com/theblaydrunner/trelli/releases):
- **Windows Installer (Recommended):** `Trelli_0.5.0_x64-setup.exe` (~1.35 MiB) — installs cleanly to `%LOCALAPPDATA%\Trelli\` with Start Menu & Desktop shortcuts.
- **Portable `.zip`:** `Trelli_0.5.0_x64-portable.zip` — contains only `trelli.exe` and `README.md`. Extract and run anywhere.

---

## Roadmap

- **`v0.1.0`** — Core Rust/Tauri v2 multi-webview MVP, isolated profiles, single-instance lock, NSIS installer.
- **`v0.2.0`** — Liquid Glass UI, custom glass logo, 4 Icon Packs, 31-service catalog, emoji tags, Settings menu, context menus, native Win32 shortcuts.
- **`v0.3.0`** — Moddable Layout Engine (Left/Right/Top/Bottom), 8 Themes + custom accents, transparent Neon Glow icons, per-service zoom.
- **`v0.4.0`** — General-first Settings, live Icon Size & Sidebar Width sliders, Per-Site Dark Mode, Built-In Native Ad & Tracker Blocker.
- **`v0.5.0`** *(Current)* — System tray, minimize-to-tray, live unread badges, tray & taskbar red dot, per-service mute, DND / 1h Pause & Quiet Hours.
- **`v0.6.0`** — RAM-saving manual & idle auto-sleep timers, WebView2 shared-environment memory optimization, `Ctrl+K` Quick Switcher, Launch with Windows, Start minimized to tray, Global Summon Hotkey.
- **`v1.0.0`** — Public release, automated GitHub Actions release pipeline, full screenshots & showcase.

---

## Development

```powershell
pnpm install
pnpm tauri dev
```

Build the optimized release binary & NSIS installer:
```powershell
pnpm tauri build
```

## License
[MIT](LICENSE)
