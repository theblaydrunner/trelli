# Trelli Architecture

Trelli is built with **Rust + Tauri v2 + native Windows WebView2** and a zero-framework **Vanilla TypeScript + Vite** shell.

## Core Design Principles
1. **Single-Window Multi-WebView Architecture:**
   - One lightweight shell webview renders the sidebar, titlebar, and modals (`~44 kB` gzipped total).
   - Each added service runs as an isolated child **WebView2** (`src-tauri/src/webviews.rs`) positioned beside the sidebar — or side-by-side (`50/50`) in **Split-View**.
   - Switching tabs simply hides/shows native WebView2 controllers (instant, zero reload).
2. **Unified Shared WebView2 Engine (`profiles/shared`):**
   - On startup (`src-tauri/src/main.rs`), `WEBVIEW2_USER_DATA_FOLDER` is pinned to `%LOCALAPPDATA%\app.trelli.desktop\profiles\shared`.
   - The main shell and all unique services share **one single** Chromium Browser + GPU + Network + Storage process tree — cutting ~180–220 MiB vs. dual environments while preserving 100% of logins across upgrades.
   - Duplicate accounts of the same service automatically receive dedicated `profiles/<service-id>` directories for full cookie/session isolation.
3. **Multi-Tier Windows WebView2 Memory Governor:**
   - **Active Tab:** `ICoreWebView2_19::SetMemoryUsageTargetLevel(NORMAL)`.
   - **Background Tabs & Tray-Hidden:** `SetMemoryUsageTargetLevel(LOW)` (measured examples on a Windows 11 test system ranged from `~15–80 MiB` per idle tab depending on the web app; not a fixed guarantee).
   - **Adaptive Memory-Saver:** Optional Windows memory-pressure monitor (`GlobalMemoryStatusEx::dwMemoryLoad`) with hysteresis (engages ≥ 82%, stands down ≤ 72%), always excluding active, split-view, call-playing, and `keepActiveForNotifications` services.
   - **Fast Sleep:** `ICoreWebView2_3::TrySuspend` / `Resume` (instant zero-reload wake).
   - **Deep Sleep:** `webview.close()` (`0 MiB` renderer) + Win32 `K32EmptyWorkingSet` working-set trim.
   - **Audio Guardrail:** `ICoreWebView2_8::IsDocumentPlayingAudio` prevents auto-sleep during active calls or media playback.
4. **Native Windows COM Hooks (Zero Browser Extensions):**
   - **Ad & Tracker Domain Blocker (`src-tauri/src/adblock.rs`):** Native `WebResourceRequested` network-layer domain filter backed by a curated static list of ~50 common ad/tracker domains (0 MB extension overhead; not a full EasyList or cosmetic filter engine).
   - **Unread Badges (`src-tauri/src/notifications.rs`):** Event-driven `DocumentTitleChanged` parser (0% polling) updating sidebar pills, dynamic RGBA tray icons, tray hover tooltips, and Windows taskbar overlay badges.
   - **Calls, Downloads & URLs:** `PermissionRequested` (Mic/Camera/Notifications/Clipboard), `DownloadStarting` (custom folder routing), `SetIsMuted` (per-tab audio mute), `SourceChanged` (live Address Bar sync).
   - **Global Hotkey & Storage (`src-tauri/src/stats.rs`):** Native Win32 `RegisterHotKey`, `IFileOpenDialog` (`FOS_PICKFOLDERS`), and `CreateToolhelp32Snapshot` + `K32GetProcessMemoryInfo` live RAM telemetry.
5. **True Transparent Dynamic Notch Overlay (`src/island.ts`):**
   - In *Notch Island* mode, Trelli spawns a transparent, borderless `WebviewWindow` owned by the main window (`SetWindowLongPtrW(..., GWLP_HWNDPARENT, main_hwnd)`) so it floats strictly above full-bleed webpages while staying behind other Windows apps when unfocused — and closes (`0 MiB`) in all other layouts.

## Measured Multi-Service Startup Benchmarks (Example)
Measured on Windows 11 x64 (`v1.2.13`, 9s post-launch, logged-in WhatsApp Web as active tab + real web apps, shared profile; figures are measured examples and vary by web app, session state, and OS memory pressure):

| Configured Services | Startup Mode | Procs (Renderers) | Private WS (Task Manager) | Private Commit |
|---:|---|---:|---:|---:|
| 1 | Normal / Lazy | 9 (3) / 9 (3) | 756 MiB / 757 MiB | 1,108 MiB / 1,100 MiB |
| 5 | Normal / Lazy | 17 (10) / 9 (3) | 1,625 MiB / 722 MiB (**-55.5%**) | 2,080 MiB / 1,054 MiB |
| 10 | Normal / Lazy | 21 (14) / 9 (3) | 2,986 MiB / 746 MiB (**-75.0%**) | 3,581 MiB / 1,099 MiB |
| 20 | Normal / Lazy | 33 (26) / 9 (3) | 4,084 MiB / 768 MiB (**-81.2%**) | 4,772 MiB / 1,120 MiB |

## Repository Layout
```text
trelli/
├── src/                      # Vanilla TypeScript + CSS frontend shell
│   ├── main.ts               # Core shell UI, sidebar, modals & shortcuts
│   ├── media.ts              # Mic/Camera/Speaker pickers & live hardware tests
│   ├── island.ts             # Transparent Floating Dynamic Notch overlay logic
│   ├── sounds.ts             # Zero-asset Web Audio notification chime synthesizer
│   ├── services.ts           # 31-service catalog & transparent vector icon packs
│   ├── types.ts              # Shared TypeScript interfaces
│   └── style.css             # 5 Design-System themes, Light/Dark & layouts
├── src-tauri/src/            # Native Rust backend
│   ├── main.rs               # Unified WebView2 env & Eco Mode flags
│   ├── lib.rs                # Tauri commands, tray, window state & idle reaper
│   ├── config.rs             # Upgrade-safe JSON config & Windows startup registry
│   ├── webviews.rs           # Multi-webview layout, Split-View & COM hooks
│   ├── adblock.rs            # Native network-layer Ad & Tracker Blocker
│   ├── notifications.rs      # Unread title parser, Quiet Hours & dynamic tray icons
│   └── stats.rs              # Win32 RAM monitor, safe cache cleaner, hotkey & picker
├── docs/                     # User Guide, Architecture, Design & Troubleshooting
└── assets/                   # Logo, Hero Banner, Screenshots & Demo Video/GIF
```
