# Trelli

**Ultra-lightweight, 100% local, open-source desktop messenger & web-app hub for Windows.**

Built with **Rust + Tauri v2** and native Windows **WebView2** (zero Electron). Instant startup, instant tab switching, isolated multi-account profiles, and a tiny footprint — no accounts, no telemetry, no paywalls.

---

## Benchmarks (`v0.1.0`)

| Metric | Trelli `v0.1.0` |
| :--- | :--- |
| **Windows Installer (NSIS `.exe`)** | **1.13 MiB** |
| **Standalone Portable Binary (`trelli.exe`)** | **3.15 MiB** |
| **Frontend Shell Bundle (gzipped)** | **6.6 kB** |
| **Rust Shell Process (Private RAM)** | **~5.5 MiB** *(~29 MiB Working Set)* |

> Multi-service RAM benchmarks (e.g., WhatsApp + Messenger + Google Messages + Gmail + Slack, before & after sleep mode) will be tracked and published at every release using [Argus](https://github.com) process telemetry.

---

## Features (`v0.1.0`)
- **Native WebView2 Multi-WebView Architecture:** Switching services simply shows/hides child webviews (instant, zero reload).
- **100% Local & Multi-Account Ready:** Every service instance gets its own isolated profile in `%LOCALAPPDATA%\app.trelli.desktop\profiles\<id>`. Add WhatsApp, Instagram, Gmail, or any custom site multiple times.
- **Single-Instance Lock:** Re-launching Trelli focuses your existing window instead of spawning duplicates.
- **Essential WebView Polish:** External links & `target="_blank"` popups open in your default Windows browser (keeping OAuth/SSO flows in-app), native HTML5 drag-and-drop uploads, clipboard image paste, mic/camera support, and downloads.
- **Keyboard Shortcuts:** `Ctrl+1..9` switch services, `Ctrl+R` reload active service, `Ctrl+N` add service, `Esc` close overlays.

---

## Install

Download the latest release from [**GitHub Releases**](https://github.com/theblaydrunner/trelli/releases):
- **Installer (Recommended):** `Trelli_0.1.0_x64-setup.exe` (~1.13 MiB) — sets up Start Menu & Desktop shortcuts automatically.
- **Portable:** `Trelli_0.1.0_x64-portable.zip` — contains only `trelli.exe` and `README.md`. Extract and double-click.

---

## Roadmap

- **`v0.1.0`** *(Current)* — Core Rust/Tauri v2 multi-webview MVP, persistent multi-account profiles, single-instance lock, external link routing, NSIS installer & portable build.
- **`v0.2.0`** — Full 30+ service catalog (Personal, Work, AI Assistants, Selling, Custom), emoji account tags & color swatches, drag-and-drop sidebar reordering, custom frameless titlebar.
- **`v0.3.0`** — Moddable layout engine (Vertical Left/Right, Horizontal Top, Compact) & Theme Engine (OLED, Classic, Ocean, Forest, Lavender, Sakura, Paper, Apple Glass + custom accents) + per-service zoom.
- **`v0.4.0`** — System tray, minimize-to-tray, live unread count badges, tray/taskbar red dot, per-service mute & Quiet Hours schedule.
- **`v0.5.0`** — RAM-saving manual & idle auto-sleep timers, `Ctrl+K` Quick Switcher, full multi-app RAM benchmarks.
- **`v0.6.0`** — Launch with Windows, start minimized to tray, global summon hotkey, config export/import.
- **`v1.0.0`** — Public release, automated GitHub Actions release pipeline, full screenshots & showcase.

---

## Development

**Prerequisites:** [Rust](https://rustup.rs/), [Node.js](https://nodejs.org/), and [pnpm](https://pnpm.io/) on Windows 10/11 (WebView2 is built into Windows 11).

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
Found a bug or want a service/theme added? Open an issue in [**Issues**](https://github.com/theblaydrunner/trelli/issues) using the Bug Report or Feature Request template.

## License
[MIT](LICENSE)
