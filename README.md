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

## Benchmarks (`v0.3.0`)

| Metric | Trelli `v0.3.0` |
| :--- | :--- |
| **Windows Installer (NSIS `.exe`)** | **1.24 MiB** |
| **Standalone Portable Binary (`trelli.exe`)** | **3.31 MiB** |
| **Frontend Shell Bundle (gzipped)** | **22.3 kB** |
| **Rust Shell Process (Private RAM)** | **~5.5 MiB** *(~29 MiB Working Set)* |

---

## Features (`v0.3.0`)
- **Moddable Layout Engine:** Switch live between **Left Rail**, **Right Rail**, **Top Bar**, and **Bottom Dock** — all child WebView2 instances reposition immediately without reload.
- **8 Crafted Themes + Custom Accents:** *Liquid Glass*, *Apple Light*, *OLED Black*, *Ocean*, *Forest*, *Lavender*, *Sakura*, and *Paper*, plus custom accent color override and an optional **Integrated Glass vs. Native Windows Titlebar**.
- **4 Live Icon Packs:** Switch across all 31 built-in services between **Glass Prism**, **Neon Glow** (transparent adaptive glow), **Solid Vivid**, and **Minimal Mono**.
- **31-Service Categorized Catalog + Custom Web Apps:** Personal, Work & Business, AI Assistants, Selling / Business, and any custom URL — with `"Add another · you have N"` multi-account support.
- **Multi-Account Identity & Per-Service Zoom:** Isolated `%LOCALAPPDATA%` profile per service, custom display name, 24 emoji account tags, accent tints, and persisted per-service zoom (`Ctrl + +` / `-` / `0`).
- **Native Desktop Polish:** Drag-and-drop reordering, context-aware right-click menus, single-instance lock, external browser link routing, and native Win32/WebView2 shortcuts (`Ctrl+1..9`, `Ctrl+R`, `Ctrl+N`, `Ctrl+,`).

---

## Install

Download from [**GitHub Releases**](https://github.com/theblaydrunner/trelli/releases):
- **Windows Installer (Recommended):** `Trelli_0.3.0_x64-setup.exe` (~1.24 MiB) — installs cleanly to `%LOCALAPPDATA%\Trelli\` with Start Menu & Desktop shortcuts.
- **Portable `.zip`:** `Trelli_0.3.0_x64-portable.zip` — contains only `trelli.exe` and `README.md`. Extract and run anywhere.

---

## Roadmap

- **`v0.1.0`** — Core Rust/Tauri v2 multi-webview MVP, isolated profiles, single-instance lock, NSIS installer.
- **`v0.2.0`** — Liquid Glass UI, custom glass logo, 4 Icon Packs, 31-service catalog, emoji tags, Settings menu, context menus, native Win32 shortcuts.
- **`v0.3.0`** *(Current)* — Moddable Layout Engine (Left/Right/Top/Bottom), 8 Themes + custom accents, transparent Neon Glow icons, per-service zoom (`Ctrl +`/`-`/`0`).
- **`v0.4.0`** — General-first Settings, continuous Icon Size & Sidebar Width sliders, Per-Site Dark Mode (Native + Force-Dark CSS), and Built-In Native Ad & Tracker Blocker (uBlock / EasyList filters).
- **`v0.5.0`** — System tray, minimize-to-tray, live unread count badges, tray/taskbar red dot, per-service mute & Quiet Hours schedule.
- **`v0.6.0`** — RAM-saving manual & idle auto-sleep timers, `Ctrl+K` Quick Switcher, Launch with Windows, Start minimized to tray, global summon hotkey.
- **`v1.0.0`** — Public release, automated GitHub Actions release pipeline, full screenshots & showcase.

---

## Development

**Prerequisites:** [Rust](https://rustup.rs/), [Node.js](https://nodejs.org/), and [pnpm](https://pnpm.io/) on Windows 10/11.

```powershell
pnpm install
pnpm tauri dev
```

Build the optimized release binary & NSIS installer:
```powershell
pnpm tauri build
```

---

## Contributing & Bug Reports
Found a bug or want a service, icon pack, or theme added? Open an issue in [**Issues**](https://github.com/theblaydrunner/trelli/issues).

## License
[MIT](LICENSE)
