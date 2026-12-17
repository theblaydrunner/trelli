<div align="center">
  <img src="assets/trelli-banner.jpg" alt="Trelli — Ultra-Lightweight Local Messenger Hub for Windows" width="100%" />

  <br />
  <br />

  <h1>Trelli</h1>
  <p><strong>Ultra-lightweight, 100% local, open-source Windows desktop messenger &amp; web-app hub — built with Rust, Tauri v2 &amp; native WebView2 (zero Electron).</strong></p>

  <p>
    <a href="https://github.com/theblaydrunner/trelli/releases/latest">
      <img src="https://img.shields.io/github/v/release/theblaydrunner/trelli?style=flat-square&color=38bdf8&label=Latest%20Release" alt="Latest Release" />
    </a>
    <a href="https://github.com/theblaydrunner/trelli/blob/main/LICENSE">
      <img src="https://img.shields.io/badge/License-MIT-22c55e?style=flat-square" alt="MIT License" />
    </a>
    <img src="https://img.shields.io/badge/Platform-Windows%2010%20%2F%2011%20(x64)-0ea5e9?style=flat-square" alt="Windows 10/11" />
    <a href="https://github.com/theblaydrunner/trelli/actions/workflows/ci.yml">
      <img src="https://img.shields.io/github/actions/workflow/status/theblaydrunner/trelli/ci.yml?style=flat-square&label=Windows%20CI" alt="Windows CI" />
    </a>
    <img src="https://img.shields.io/badge/Installer-1.39%20MiB-a78bfa?style=flat-square" alt="1.39 MiB Installer" />
    <img src="https://img.shields.io/badge/Engine-Rust%20%2B%20Tauri%20v2%20%2B%20WebView2-f97316?style=flat-square" alt="Rust + Tauri v2 + WebView2" />
  </p>

  <p>
    <a href="https://github.com/theblaydrunner/trelli/releases/latest"><strong>⬇ Download Windows Installer (.exe)</strong></a>
    &nbsp;·&nbsp;
    <a href="#installation-windows-10--11-x64">Install &amp; Quick Start</a>
    &nbsp;·&nbsp;
    <a href="docs/GUIDE.md">User Guide</a>
    &nbsp;·&nbsp;
    <a href="docs/ARCHITECTURE.md">Architecture</a>
    &nbsp;·&nbsp;
    <a href="docs/TROUBLESHOOTING.md">FAQ</a>
    &nbsp;·&nbsp;
    <a href="https://github.com/theblaydrunner/trelli/issues">Report a Bug</a>
  </p>
</div>

---

## Live Preview

<div align="center">
  <img src="assets/trelli-demo.gif" alt="Trelli Animated Showcase" width="90%" />
  <br />
  <sub><em>31-service catalog · Draggable Split-View &amp; Pop-Out Windows · Ctrl+K Quick Switcher · Live Per-Tab RAM Monitor · 1.39 MiB Installer</em></sub>
</div>

---

## Why Trelli? (Measured vs. Electron Hubs)

Electron-based hubs (Rambox, Ferdium, Wavebox, Franz) bundle a full copy of Chromium + Node.js, routinely consume **1.5 – 2.5 GB+ RAM** and **100+ MB** of installer bloat, or lock workspaces behind monthly subscriptions. **Trelli** uses Windows' native **WebView2** with a pure-Rust multi-tier memory governor:

| Metric *(Windows 11 x64, Task Manager Private Working Set)* | Trelli `v1.4.2` | Electron Hubs *(Rambox / Ferdium)* |
| :--- | :--- | :--- |
| **Installer Size** | **`1.39 MiB`** (NSIS) / **`3.57 MiB`** (Portable) | `85 – 190 MiB` |
| **Rust Shell Footprint** | **`~2 – 6 MiB`** Private Working Set | `180 – 350 MiB` (Node + Electron) |
| **Active Multi-App RAM** *(4–5 live apps)* | **`~560 – 750 MiB`** active / **`~157 MiB`** idle | `1,500 – 2,600 MiB` (`35+` procs) |
| **Sleeping / Background Tabs** | **`~15 – 80 MiB`** (`LOW` target) / **`0 MiB`** (Deep Sleep) | `150 – 400 MiB` per tab |
| **Accounts, Telemetry & Paywalls** | **None — 100% Local & MIT Open Source** | Accounts / Pro tiers / Telemetry |

---

## Feature Highlights

### ⚡ Ultra-Low RAM Engine
- **Unified Single WebView2 Engine:** Main shell and unique services share one Chromium Browser + GPU + Network stack (`profiles/shared`), while duplicate accounts automatically get isolated local profiles (`profiles/<id>`).
- **Live Per-Tab RAM Monitor (Task Manager Parity):** Click the top-right `● MB` pill to view exact Windows `PrivateWorkingSetSize` broken down into **Total Private RAM**, **Shared Engine**, **Rust Shell**, and **per-service MiB** (via WebView2 `GetProcessExtendedInfos`) — with 1-click **Sleep**, **Wake**, or **Dock**.
- **Memory-Saver Presets & Adaptive Pressure Policy:** Pick *Balanced*, *Load on Demand*, or *Adaptive* (automatically sleeps least-recently-used tabs when Windows RAM hits ≥ 82%, stands down ≤ 72%), with per-service **Keep active for live notifications** protection.
- **Fast Sleep (`TrySuspend`) vs. Deep Sleep (`0 MiB`):** Middle-click any icon to hibernate instantly, set seconds-accurate per-service auto-sleep timers, or auto-sleep selected apps when minimized to tray.
- **Audio Call Guardrail (`IsDocumentPlayingAudio`):** Never sleeps or interrupts an active voice/video call or voice note.
- **Eco / Ultra-Low RAM Mode:** Optional `--disable-gpu` mode for laptops (~200–250 MiB lower RAM).

### 🧩 Multitasking & Productivity
- **31-Service Catalog + Unlimited Custom URLs:** WhatsApp, Telegram, Instagram DMs, Messenger, TikTok DMs, WeChat, Discord, X DMs, Google Messages, Gmail, Outlook, Slack, Teams, Google Chat, LinkedIn, Proton Mail, iCloud Mail, ChatGPT, Claude, Gemini, Perplexity, Copilot, DeepSeek, Grok, WhatsApp Business, Meta Business Suite, Shopee, TikTok Shop, Lazada, Temu, Carousell, plus any custom website.
- **Draggable Split-View:** Right-click any app → **Open side-by-side (Split-View)** and drag the center gutter smoothly (`20% – 80%`, double-click to reset `50/50`).
- **Pop-Out / Multi-Window Support:** Right-click any app → **Pop out into separate window ↗** to move a chat or call onto a second monitor using the exact same local login (closes the embedded child so zero duplicate renderer RAM is used; closing the window docks it right back).
- **Named Workspace Presets & Profiles:** Save and switch named presets capturing your group filter, active tab, split view, and DND state — plus Firefox-style draggable folders and separators on the rail.
- **Keyboard-First Navigation:** Global summon hotkey (**`Ctrl + Alt + T`**), Command Palette (**`Ctrl + K`**), jump to next unread (**`Ctrl + U`**), and instant tab switching (**`Ctrl + 1..9`**).

### 🔒 Privacy, Ad-Blocking & Power Controls
- **Native Rust EasyList / ABP Ad & Tracker Engine:** 140+ curated EasyList & EasyPrivacy rules with O(1) domain lookup, `$third-party` matching, `@@||` exceptions, and a **Custom Ad-Blocker Rules** editor — natively at the WebView2 network layer with zero browser extension RAM.
- **Per-Service Privacy & Permissions Panel:** Granular *Allow / Ask / Deny* controls for Microphone, Camera, Clipboard Read, and Native Notifications per service & origin, with **immediate live mic/camera stream revocation**.
- **Per-Service Custom User-Agent & Proxy Server:** Built-in User-Agent presets (*Chrome*, *Edge*, *Firefox*, *Safari*, or custom) and isolated per-service `http://`, `https://`, `socks4://`, or `socks5://` proxy support.
- **100% Local Storage & Safe Cache Cleaner:** Clear gigabytes of Chromium media caches in 1 click (*Settings → Storage & Backup*) while keeping **100% of cookies & logins intact**, plus validated JSON config backup/restore and custom download folder + link routing rules.

### 🎨 Moddable UI, Themes & Audio/Video
- **5 Layouts:** *Left Rail*, *Right Rail*, *Top Bar*, *Bottom Dock*, and **True Transparent Floating Dynamic Notch** (mixed-DPI multi-monitor aware, `0 MiB` when unused).
- **8 Themes + 5 Icon Packs + Custom Fonts:** *Liquid Glass*, *Swiss Minimal*, *Neo-Brutalist*, *Soft Clay*, *Cyber OLED*, *Ocean*, *Forest*, and *Sakura* — with 1-click **Dark / Light Mode**, *OG Brand HQ* / *Glass Prism* / *Neon Glow* / *Solid Vivid* / *Minimal Mono* icons, and draggable sidebar with auto-snap **Mini Mode**.
- **Per-Site Themes & Custom CSS:** Choose *System*, *Native Light*, *Native Dark*, *Force Light*, or *Force Dark* per app, plus per-service **Custom CSS**.
- **Dedicated `Audio & Video` Tab & Smart Notifications:** Select Microphone, Camera, and Speaker with live hardware testers, pick from 5 built-in Web Audio notification chimes, control per-app Windows toasts, permanently hide noisy `99+` badges, and configure Quiet Hours or 1-hour DND pause.

---

## Screenshots

<table>
  <tr>
    <td align="center" width="50%">
      <img src="assets/screenshot-catalog.png" alt="Trelli 31-Service Catalog" />
      <br /><strong>31-Service Catalog &amp; Multi-Account Support</strong>
    </td>
    <td align="center" width="50%">
      <img src="assets/screenshot-settings.png" alt="Trelli Subdivided Settings" />
      <br /><strong>Subdivided Simple / Advanced Settings</strong>
    </td>
  </tr>
  <tr>
    <td align="center" colspan="2">
      <img src="assets/screenshot-switcher.png" alt="Trelli Ctrl+K Quick Switcher" width="75%" />
      <br /><strong><code>Ctrl + K</code> Command Palette &amp; Quick Switcher</strong>
    </td>
  </tr>
</table>

---

## Installation (Windows 10 / 11 x64)

1. Head to the **[Latest GitHub Release](https://github.com/theblaydrunner/trelli/releases/latest)**.
2. Download your preferred build:
   - **Recommended — Windows Installer (`Trelli_1.4.2_x64-setup.exe`, `1.39 MiB`):** Per-user install (no admin UAC required) with Start Menu & Desktop shortcuts, clean uninstall, and **1-click in-app updates** (*Settings → About*).
   - **Portable ZIP (`Trelli-v1.4.2-portable-x64.zip`):** Extract anywhere and run `trelli.exe` directly. *(Your logins and config are stored locally in `%LOCALAPPDATA%\app.trelli.desktop`.)*
3. **Windows SmartScreen Note (Unsigned Open-Source Build):** Because Trelli is independent, free open-source software without a paid Authenticode certificate, Windows SmartScreen may show *"Windows protected your PC — Unknown publisher"* on first run. Click **More info → Run anyway** — or verify the file hash against `SHA256SUMS.txt` on the Release page (or build directly from source below).

### Quick Start (30 Seconds)
1. **Add your apps:** Click **`+`** (or press `Ctrl + N`) to add WhatsApp, Messenger, Gmail, Discord, ChatGPT, or any custom URL. Add the same app twice for separate isolated accounts.
2. **Organize your rail:** Drag icons to reorder, drag the sidebar edge to resize (drag all the way down for Mini Mode), or right-click the rail to **Add separator** / **Add folder**.
3. **Save RAM effortlessly:** Middle-click any icon to put it to sleep immediately, click the top-right **`● MB`** pill to see per-app RAM, or set a **Memory-Saver Preset** in *Settings → General*.
4. **Multitask:** Right-click any app → **Open side-by-side (Split-View)** (drag the center bar to resize) or **Pop out into separate window ↗** for a second monitor.
5. **Corporate / Custom SSO:** Common SSO providers (Google, Microsoft Entra, Apple/iCloud, Okta, OneLogin, PingIdentity, Auth0, Duo) stay inside Trelli automatically. If a custom work SSO domain opens in your browser, add it once under **Settings → General → Custom Link Routing Rules → Keep In-App**.

---

## Documentation & Guides

- **[User Guide (`docs/GUIDE.md`)](docs/GUIDE.md)** — Walkthrough of multi-account setup, RAM tuning, Split-View, Workspace Presets, Audio/Video testing, and shortcuts.
- **[Architecture (`docs/ARCHITECTURE.md`)](docs/ARCHITECTURE.md)** — Single-window multi-webview design, `profiles/shared` engine, Win32/COM hooks, and measured 1/5/10/20-service RAM benchmarks.
- **[Troubleshooting & FAQ (`docs/TROUBLESHOOTING.md`)](docs/TROUBLESHOOTING.md)** — SmartScreen, Passkeys, cache cleaning, 8 GB laptop tuning, and mic/camera tips.
- **[Changelog (`CHANGELOG.md`)](CHANGELOG.md)** — Full version history from `v0.1.0` to `v1.4.2`.

---

## Building from Source

**Prerequisites:** [Rust (stable)](https://rustup.rs/), [Node.js 22+](https://nodejs.org/), [pnpm 12+](https://pnpm.io/), and Windows 10/11.

```powershell
git clone https://github.com/theblaydrunner/trelli.git
cd trelli
pnpm install

# Run in development mode
pnpm tauri dev

# Run Rust unit tests & strict Clippy check
cargo test --manifest-path src-tauri/Cargo.toml
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings

# Build release executable + NSIS installer
pnpm tauri build
```

---

## Contributing, License & Support

Issues, bug reports, and pull requests are always welcome! Please use the [GitHub Issue Templates](https://github.com/theblaydrunner/trelli/issues/new/choose).

Trelli is released under the **[MIT License](LICENSE)** — 100% open source, zero telemetry, forever free.

<div align="center">
  <br />
  <p>If Trelli saved your RAM or replaced a paid subscription and you'd like to support development:</p>
  <a href="https://ko-fi.com/theblaydrunner">
    <img src="https://img.shields.io/badge/Support%20on%20Ko--fi-FF5E5B?style=for-the-badge&logo=ko-fi&logoColor=white" alt="Support on Ko-fi" />
  </a>
</div>
