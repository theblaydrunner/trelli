<p align="center">
  <img src="assets/trelli-logo.png" alt="Trelli Logo" width="128" height="128" />
</p>

<h1 align="center">Trelli v1.0.0</h1>

<p align="center">
  <strong>Ultra-lightweight, 100% local, open-source desktop messenger &amp; web-app hub for Windows.</strong><br/>
  Built with <strong>Rust + Tauri v2</strong> and native Windows <strong>WebView2</strong> — zero Electron, zero telemetry, zero paywalls.
</p>

<p align="center">
  <a href="https://github.com/theblaydrunner/trelli/releases/latest">Download v1.0.0</a> ·
  <a href="CHANGELOG.md">Changelog</a> ·
  <a href="docs/DESIGN.md">Design System</a> ·
  <a href="https://github.com/theblaydrunner/trelli/issues">Report a Bug</a>
</p>

---

## Live Benchmarks (`v1.0.0` — 4 Active Services: WhatsApp, Messenger, Google Messages, Gmail)

| Metric | Trelli `v1.0.0` |
| :--- | :--- |
| **Windows Installer (NSIS `.exe`)** | **~1.4 MiB** |
| **Standalone Portable (`trelli.exe`)** | **~3.7 MiB** |
| **Rust Shell Process (`trelli.exe`)** | **~6.5 MiB private** *(0.0% idle CPU, zero leak)* |
| **Shared WebView2 Engine (4 Active Apps)** | **~950 MiB private** *(-65% vs isolated envs; sleep idle tabs to 0 MiB)* |

---

## Key Features (`v1.0.0`)
- **Ultra-Low RAM Engine + Live RAM Monitor:** Shared WebView2 engine for unique apps + automatic isolated profiles for 2nd+ accounts, middle-click & idle auto-sleep timers, and a **Top-Right Live RAM Stats Bubble** with emerald/amber/red usage alerts & 1-click Sleep/Wake.
- **5 Moddable Layouts & Draggable Chrome:** Switch live between **Left Rail**, **Right Rail**, **Top Bar**, **Bottom Dock**, and **Floating Dynamic Island / Notch Dock**; drag the sidebar edge live (auto-snaps into **Mini Mode**), or toggle **Detailed Sidebar** (with service names) & **Address Bar**.
- **5 Distinct Design-System Themes + Light/Dark Toggle + Custom Fonts:** *Liquid Glass*, *Swiss Minimal*, *Neo-Brutalist*, *Soft Clay*, and *Cyber OLED* (plus classic palettes), 1-click Light/Dark UI switch, custom accents, **Custom UI Font Picker**, **5 Icon Packs** (including **OG Brand HQ**), 4 Tile Shapes, Glass Blur intensity, animated neon splash screen, and Quick Start Guide.
- **Calls, Notifications, Tray & Focus Mode:** Native WebView2 Mic/Camera/Call permissions, System Tray with 4 customizable icon styles + dynamic red unread dot, Windows taskbar badge & flash on new message, **Mark as Read**, Per-Service Mute, Focus Mode (DND / 1h Pause), and Quiet Hours.
- **Built-In Privacy & Power Controls:** Native Rust network-layer Ad & Tracker Blocker (uBlock/EasyList rules), Per-Site Dark Mode (*System / Native Dark / Force Dark CSS*), **Custom Download Directory**, **Spell Checker toggle**, **Custom Link Routing Rules** (per-domain browser/app), Service Groups & Dividers, Backup/Restore `.json`, `Ctrl+K` Quick Switcher, Always on Top, Confirm on Quit, Launch with Windows, and live GitHub *Check for Updates*.

---

## Install

Download from [**GitHub Releases**](https://github.com/theblaydrunner/trelli/releases/latest):
- **Windows Installer (Recommended):** `Trelli_1.0.0_x64-setup.exe` (~1.4 MiB) — installs cleanly to `%LOCALAPPDATA%\Trelli\` with Start Menu & Desktop shortcuts.
- **Portable `.zip`:** `Trelli_1.0.0_x64-portable.zip` — contains only `trelli.exe` and `README.md`.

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
