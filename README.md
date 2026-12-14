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

## Live Benchmarks (`v0.6.0` — 4 Active Services: WhatsApp, Messenger, Google Messages, Gmail)

| Metric | `v0.5.0` (Isolated Env/App) | `v0.6.0` (Shared WebView2 Engine) |
| :--- | :--- | :--- |
| **Windows Installer (NSIS `.exe`)** | `1.35 MiB` | **`1.36 MiB`** |
| **Standalone Portable (`trelli.exe`)** | `3.59 MiB` | **`3.62 MiB`** |
| **Rust Shell Process (`trelli.exe`)** | `5.86 MiB` private | **`6.29 MiB` private** *(flat over 30s — zero leak)* |
| **Total Process Count (4 Active Apps)** | `36 processes` | **`18 processes` (-50%)** |
| **Full Tree Private RAM (4 Active Apps)** | `2,855 MiB` | **`987 MiB` (-65%)** *(even lower with Sleep Mode!)* |

---

## Highlights (`v0.8.0`)
- **Shared Low-RAM WebView2 Engine + Auto-Isolated Multi-Account:** Unique apps share one browser/GPU/network process group (~65% less RAM) with deterministic upgrade-safe session persistence, while adding a 2nd account of any service automatically isolates its profile.
- **RAM-Saving Sleep Mode & Auto-Sleep Timers:** Middle-click any icon (or right-click → *Put to sleep*) to reclaim RAM immediately, or set per-service idle auto-sleep (*15m / 30m / 1h / 2h*).
- **Deep Appearance Customization:** 4 Moddable Layouts (**Left Rail, Right Rail, Top Bar, Bottom Dock**), Draggable Sidebar Edge, crisp **Mini Mode**, 8 Themes + custom accents, 4 Icon Packs, 4 Tile Shapes, 4 System Tray Icon Styles, Glass Blur intensity, Icon Spacing slider, Horizontal Tab Labels, and Service Groups with auto/manual dividers.
- **System Tray, Live Unread Badges, Red Dot & Quiet Hours:** Minimize-to-tray, event-driven unread counts (0% CPU polling) shown on sidebar icons & Settings → Services, red dot on tray & Windows taskbar, per-service mute, DND, 1-hour Pause, Quiet Hours, and 1-click *Test Badge*.
- **Built-In Native Ad & Tracker Blocker + Per-Site Dark Mode:** Network-layer WebView2 uBlock/EasyList blocking (zero JS extension RAM) + *System / Native Dark / Force Dark CSS* per site.
- **Backup/Restore, Update Checker & Power Shortcuts:** Export/Restore local `.json` backups, dedicated **About** tab with live GitHub *Check for Updates*, `Ctrl+K` Quick Switcher, `Ctrl+1..9`, `Ctrl + +`/`-`/`0` per-service zoom, *Launch with Windows*, and *Start minimized to tray*.

---

## Install

Download from [**GitHub Releases**](https://github.com/theblaydrunner/trelli/releases):
- **Windows Installer (Recommended):** `Trelli_0.6.0_x64-setup.exe` (**1.36 MiB**) — installs cleanly to `%LOCALAPPDATA%\Trelli\` with Start Menu & Desktop shortcuts.
- **Portable `.zip`:** `Trelli_0.6.0_x64-portable.zip` — contains only `trelli.exe` and `README.md`.

---

## Roadmap

- **`v0.1.0` – `v0.8.0`** *(Shipped)* — Core multi-webview engine, Shared Low-RAM WebView2 Engine (-65% RAM) with upgrade-safe session persistence, Sleep Mode, Liquid Glass UI, 4 Icon Packs, 8 Themes, 4 Moddable Layouts, Draggable Sidebar & crisp Mini Mode, Service Groups & Dividers, 4 Tray Icon Styles, Native Ad Blocker, Per-Site Dark Mode, System Tray + Unread Badges + Quiet Hours, Backup/Restore `.json`, `Ctrl+K` Quick Switcher, Startup, Dedicated About + Live Update Checker.
- **`v0.9.0`** *(Next)* — Full Mic/Camera/Call permissions & click-to-focus alerts, Mark as Read, 1-click Light/Dark UI toggle, 5 distinct design-system themes (*Liquid Glass, Swiss Minimal, Neo-Brutalist, Soft Clay, Cyber OLED*) with alternate fonts, OG HQ transparent brand icon pack, animated neon splash screen, Quick Start Guide, Always on Top, Flash Taskbar on new message, Confirm on Quit, and Argus RAM optimization pass.
- **`v1.0.0`** *(Public Launch)* — Top-right live RAM Stats bubble with high-usage warnings & 1-click Sleep, Simple vs. Advanced Settings & Sidebar (with service names), toggleable Address Bar, Custom Download Directory, Spell Checker toggle, Custom Link Routing Rules (per-domain browser/app), GitHub Actions automated releases, and full showcase screenshots.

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
