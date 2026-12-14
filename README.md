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

## Benchmarks (`v0.2.0`)

| Metric | Trelli `v0.2.0` |
| :--- | :--- |
| **Windows Installer (NSIS `.exe`)** | **~1.23 MiB** |
| **Standalone Portable Binary (`trelli.exe`)** | **~3.28 MiB** |
| **Frontend Shell Bundle (gzipped)** | **~18 kB** |
| **Rust Shell Process (Private RAM)** | **~5.5 MiB** *(~29 MiB Working Set)* |

---

## Features (`v0.2.0`)
- **Sleek Liquid Glass UI:** Translucent obsidian-glass frosted rail, subtle specular hairlines, spotlight-style modals, and an optional **Integrated Glass Titlebar** (toggleable live to Native Windows Titlebar in Settings).
- **4 Built-In Icon Packs:** Switch live across all 30+ services between **Glass Prism**, **OLED Neon**, **Solid Vivid**, and **Minimal Mono**.
- **31-Service Categorized Catalog + Custom Web Apps:** Personal (*WhatsApp, Telegram, Instagram, Messenger, TikTok, WeChat, Discord, X, Google Messages*), Work (*Gmail, Outlook, Slack, Teams, Google Chat, LinkedIn, Proton, iCloud*), AI (*ChatGPT, Claude, Gemini, Perplexity, Copilot, DeepSeek, Grok*), and Selling (*WhatsApp Business, Meta Business, Shopee, TikTok Shop, Lazada, Temu, Carousell*).
- **Multi-Account Identity:** Add the same app multiple times — each instance gets an isolated `%LOCALAPPDATA%` profile, custom name, **Emoji Tile Tag**, and custom accent color.
- **Native Desktop Feel:** Drag-and-drop sidebar reordering, context-aware right-click menus (zero browser "Reload/Inspect" clutter), single-instance lock, and Win32/WebView2 `Ctrl+1..9` / `Ctrl+R` / `Ctrl+N` / `Ctrl+,` shortcuts that work even while typing inside a chat.
- **Robust Settings Menu:** Tune titlebar style, sidebar width, icon pack, external link routing, shortcut hints, and open your local data directory in one click.

---

## Install

Download from [**GitHub Releases**](https://github.com/theblaydrunner/trelli/releases):
- **Windows Installer (Recommended):** `Trelli_0.2.0_x64-setup.exe` (~1.23 MiB) — installs cleanly to `%LOCALAPPDATA%\Trelli\` with Start Menu & Desktop shortcuts.
- **Portable `.zip`:** `Trelli_0.2.0_x64-portable.zip` — contains only `trelli.exe` and `README.md`. Extract and run anywhere.

---

## Roadmap

- **`v0.1.0`** — Core Rust/Tauri v2 multi-webview MVP, isolated profiles, single-instance lock, NSIS installer.
- **`v0.2.0`** *(Current)* — Liquid Glass UI, custom frosted glass logo, 4 Icon Packs (**Glass Prism, OLED Neon, Solid Vivid, Minimal Mono**), 31-service catalog, per-service emoji tags & color tints, 5-tab Settings menu, optional glass/native titlebar, drag-and-drop reordering, native Win32 shortcuts, context-aware right-click menus.
- **`v0.3.0`** — Moddable layout engine (Vertical Left/Right, Horizontal Top Tabs, Auto-Hide) & full Theme Engine (Liquid Glass Light/Dark, OLED, Ocean, Forest, Lavender, Sakura, Paper) + per-service zoom.
- **`v0.4.0`** — System tray, minimize-to-tray, live unread count badges, tray/taskbar red dot, per-service mute & Quiet Hours schedule.
- **`v0.5.0`** — RAM-saving manual & idle auto-sleep timers, `Ctrl+K` Quick Switcher, multi-app Argus RAM benchmarks.
- **`v0.6.0`** — Launch with Windows, start minimized to tray, global summon hotkey, config export/import.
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
