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
    <img src="https://img.shields.io/badge/Installer-~1.4%20MiB-a78bfa?style=flat-square" alt="1.4 MiB Installer" />
    <img src="https://img.shields.io/badge/Engine-Rust%20%2B%20Tauri%20v2%20%2B%20WebView2-f97316?style=flat-square" alt="Rust + Tauri v2 + WebView2" />
  </p>

  <p>
    <a href="https://github.com/theblaydrunner/trelli/releases/latest"><strong>⬇ Download Windows Installer (.exe)</strong></a>
    &nbsp;·&nbsp;
    <a href="docs/GUIDE.md">User Guide</a>
    &nbsp;·&nbsp;
    <a href="docs/ARCHITECTURE.md">Architecture</a>
    &nbsp;·&nbsp;
    <a href="docs/TROUBLESHOOTING.md">FAQ &amp; Troubleshooting</a>
    &nbsp;·&nbsp;
    <a href="https://github.com/theblaydrunner/trelli/issues">Report a Bug</a>
  </p>
</div>

---

## Live Preview

<div align="center">
  <img src="assets/trelli-demo.gif" alt="Trelli v1.2.0 Animated Showcase" width="90%" />
  <br />
  <sub><em>31-service catalog · Subdivided Simple/Advanced Settings · Ctrl+K Quick Switcher · Live RAM Monitor · 1.29 MiB Installer</em></sub>
</div>

---

## Why Trelli? (Verified Benchmark vs. Electron Hubs)

Electron-based hubs (Rambox, Ferdium, Wavebox, Franz) bundle a full copy of Chromium + Node.js and routinely consume **1.5 – 2.5 GB+ RAM** and **100+ MB** of installer bloat — or lock workspaces behind monthly subscriptions. **Trelli** uses native Windows **WebView2** with a pure-Rust multi-tier memory governor:

| Metric (4 Live Apps: WhatsApp, Messenger, Google Messages, Gmail) | Trelli `v1.4.0` | Electron Hubs *(Rambox / Ferdium)* |
| :--- | :--- | :--- |
| **Installer Size** | **`~1.4 MiB`** (NSIS) / **`~3.5 MiB`** (Portable) | `85 – 190 MiB` |
| **Rust Shell Footprint** | **`~6 – 10 MiB`** Private Working Set | `180 – 350 MiB` (Node + Electron) |
| **4 Active Services RAM** | **`~680 – 750 MiB`** Private WS *(measured example)* | `1,500 – 2,600 MiB` (`35+` procs) |
| **Background Tab RAM** | **`~15 – 80 MiB`** (`LOW` target) / **`0 MiB`** (Deep Sleep) | `150 – 400 MiB` per tab |
| **Accounts, Telemetry & Paywalls** | **None — 100% Local & MIT Open Source** | Accounts / Pro tiers / Telemetry |

---

## Feature Highlights

### ⚡ Next-Gen Low-RAM Engine
- **Unified Single WebView2 Engine:** Main shell and unique services share one Chromium Browser + GPU + Network + Storage stack (`profiles/shared`), while duplicate accounts automatically get isolated local profiles (`profiles/<id>`).
- **Automatic Background Low-Memory Target (`ICoreWebView2_19`) & Adaptive Memory-Saver:** Inactive tabs automatically drop to WebView2's `LOW` memory target (measured examples on a Windows 11 test system ranged from `~15–80 MiB` per idle tab depending on the web app; not a fixed guarantee). Optional **Adaptive Memory-Saver** monitors Windows RAM pressure with hysteresis (82% / 72%) while always excluding active, split-view, call-playing, and "Keep active for live notifications" services.
- **Fast Sleep (`TrySuspend`) vs. Deep Sleep (`0 MiB`):** Middle-click any icon to hibernate immediately — pick instant zero-reload *Fast Sleep* or `0 MiB` *Deep Sleep*, plus per-service idle auto-sleep timers.
- **Audio Call Guardrail (`IsDocumentPlayingAudio`):** Never auto-sleeps or interrupts a tab during an active voice/video call or voice note.
- **Eco / Ultra-Low RAM Mode & Lazy Startup:** Optional `--disable-gpu` Eco Mode (~250 MiB lower RAM) and *Wake on Click* startup mode.
- **Live Per-Tab RAM Monitor (Task Manager Parity):** Click the top-right `● MB` pill to inspect exact Windows `PrivateWorkingSetSize` RAM — broken down into **Total Private RAM**, **Shared Engine**, **Rust Shell**, and **per-service MiB** via WebView2's `GetProcessExtendedInfos` — plus 1-click Sleep, Wake, or Dock.

### 🧩 Multitasking & Productivity
- **31-Service Catalog + Custom URLs:** WhatsApp, Telegram, Instagram DMs, Messenger, TikTok DMs, WeChat, Discord, X DMs, Google Messages, Gmail, Outlook, Slack, Teams, Google Chat, LinkedIn, Proton Mail, iCloud Mail, ChatGPT, Claude, Gemini, Perplexity, Copilot, DeepSeek, Grok, WhatsApp Business, Meta Business Suite, Shopee, TikTok Shop, Lazada, Temu, Carousell, and any custom web app.
- **Draggable Split-View (2 Apps Side-by-Side):** Right-click any service → **Open side-by-side (Split-View)** and drag the center divider smoothly (`20% – 80%`, double-click to reset `50/50`).
- **Pop-Out / Multi-Window Support:** Right-click any service → **Pop out into separate window ↗** to detach WhatsApp, Teams, or ChatGPT onto a second monitor while sharing the exact same local login (closes the embedded child so zero duplicate renderer RAM is used; closing the window docks it right back).
- **Named Workspace Presets & Profiles (`All` / `Personal` / `Work`):** Save and switch named presets capturing your group filter, active tab, split view, and DND state, with optional **Auto-sleep hidden workspace groups**.
- **Global Summon Hotkey (`Ctrl + Alt + T`) & `Ctrl + K` Quick Switcher:** Summon or hide Trelli from anywhere in Windows, jump to any service with `Ctrl + 1..9`, or jump straight to the next unread app with **`Ctrl + U`**.
- **Native Rust EasyList / ABP Ad & Tracker Engine:** 140+ curated EasyList & EasyPrivacy rules with O(1) domain lookup, `$third-party` matching, `@@||` exceptions, and custom user ABP rules — natively at the WebView2 network layer with zero browser extension RAM.
- **Per-Service Privacy, Custom User-Agent & Proxy:** Fine-grained Microphone, Camera, Clipboard, and Notification permissions per service & origin (with live stream revocation), plus per-service **Custom User-Agent** presets and isolated **HTTP / SOCKS5 Proxy** support.
- **1-Click In-App Updater & Automated CI/CD:** Check GitHub Releases in *Settings → About* and install verified updates in 1 click while keeping 100% of your local logins intact.

### 🎨 Moddable UI, Themes & Layouts
- **5 Layouts:** *Left Rail*, *Right Rail*, *Top Bar*, *Bottom Dock*, and **True Transparent Floating Dynamic Notch** (drags freely over full-bleed webpages, `0 MiB` when unused).
- **5 Design-System Themes + Classic Palettes:** *Liquid Glass*, *Swiss Minimal*, *Neo-Brutalist*, *Soft Clay*, *Cyber OLED*, *Ocean*, *Forest*, and *Sakura* — with a **1-Click Dark / Light Mode** toggle and **Custom UI Font Picker**.
- **5 Icon Packs:** *OG Brand HQ* (transparent vector brand logos), *Glass Prism*, *Neon Glow*, *Solid Vivid*, and *Minimal Mono*.
- **Draggable Sidebar, Mini Mode & Detailed Sidebar:** Stretch smoothly by dragging the edge (auto-snaps into Mini Mode at minimum width) or expand to show service names.
- **Per-Site Dark Mode & Custom CSS:** Choose *System*, *Native Dark*, or *Force Dark CSS* per site, plus a per-service **Custom CSS** box in *Customize…*.

### 📞 Calls, Audio/Video & Smart Notifications
- **Dedicated `Audio & Video` Settings Tab:** Pick your preferred **Microphone**, **Camera**, and **Audio Output (Speaker / Headset)** with a **Live Mic Volume Meter**, **Live Camera Preview**, and **Speaker Test**.
- **Custom Notification Chimes:** 5 built-in zero-bloat Web Audio chimes (*Glass Drop*, *Soft Ping*, *Double Chime*, *Subtle Pop*, *Retro Bell*, or *None*) with a **Test** button.
- **Event-Driven Unread Badges & Rich Tray Hover:** Live sidebar unread pills, dynamic red tray dot (4 customizable tray icon styles), Windows taskbar badge, and hover tooltips listing exact per-app unreads (`Trelli — WhatsApp (2), Gmail (1)`).
- **Focus Controls:** Global Do Not Disturb, Pause 1h, Quiet Hours schedule, Per-Service Mute, and **Per-Tab Audio Mute** (`ICoreWebView2_8::SetIsMuted`).

### 🔒 100% Local, Private & Clean Storage
- **Disk Cache Size Meter & Safe Cache Cleaner:** Clear gigabytes of Chromium media caches in 1 click inside *Settings → Storage & Backup* while keeping **100% of cookies & logins intact**.
- **Custom Download Directory** (native Windows Explorer **Browse…** picker) & **Custom Link Routing Rules** (route domains like `zoom.us` or `github.com` to Firefox/Chrome/In-App).
- **1-Click Configuration Backup & Restore (`.json`, max 2 MiB)** — exports services, workspace presets, themes, layouts, and link rules (does **not** include browser cookies, logins, or WebView profiles; existing logins are preserved on restore).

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
      <br /><strong><code>Ctrl + K</code> Command Palette &amp; Quick Switcher (144 MB Live RAM)</strong>
    </td>
  </tr>
</table>

---

## Installation (Windows 10 / 11 x64)

1. Go to the **[Latest GitHub Release](https://github.com/theblaydrunner/trelli/releases/latest)**.
2. Choose your preferred format:
   - **Recommended — Windows Installer (`Trelli_1.4.1_x64-setup.exe`, `~1.4 MiB`):** Installs cleanly per-user (no admin UAC required) with Start Menu & Desktop shortcuts, clean uninstall, and 1-click in-app updates.
   - **Portable ZIP (`Trelli-v1.4.1-portable-x64.zip`):** Extract anywhere and double-click `trelli.exe`. (Your logins and settings still live safely in `%LOCALAPPDATA%\app.trelli.desktop`.)
3. **Windows SmartScreen Note (Unsigned Open-Source Build):** Because Trelli is free, independent open-source software without a paid Authenticode certificate, Windows Defender SmartScreen may show *"Windows protected your PC — Unknown publisher"* on first run. Click **More info → Run anyway** — or verify the download against `SHA256SUMS.txt` on the Release page (or build directly from source below).
4. **Enterprise SSO / Custom Auth Domains:** Common SSO providers (Google, Microsoft Entra, Apple/iCloud, Okta, OneLogin, PingIdentity, Auth0, Duo) stay inside the app automatically. If a corporate login uses a custom SSO domain that bounces to your browser, add it once under **Settings → General → Custom Link Routing Rules → Keep In-App**.

---

## Documentation & Guides

- **[User Guide (`docs/GUIDE.md`)](docs/GUIDE.md)** — Full walkthrough of multi-account setup, RAM tuning, Split-View, Workspace Profiles, Audio/Video testing, and shortcuts.
- **[Architecture (`docs/ARCHITECTURE.md`)](docs/ARCHITECTURE.md)** — How Trelli's single-window multi-webview engine, unified `profiles/shared` environment, and Win32/COM hooks work.
- **[Troubleshooting & FAQ (`docs/TROUBLESHOOTING.md`)](docs/TROUBLESHOOTING.md)** — SmartScreen, Passkeys, cache cleaning, 8 GB laptop tuning, and mic/camera tips.
- **[Design System (`docs/DESIGN.md`)](docs/DESIGN.md)** — Visual craft principles and theme tokens.
- **[Changelog (`CHANGELOG.md`)](CHANGELOG.md)** — Full version history from `v0.1.0` to `v1.4.1`.

---

## Building from Source

**Prerequisites:** [Rust (stable)](https://rustup.rs/), [Node.js 20+](https://nodejs.org/), [pnpm](https://pnpm.io/), and Windows 10/11 (WebView2 Runtime is built into Windows 11 and auto-bootstrapped by the NSIS installer on Windows 10).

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

## Contributing & License

Issues, bug reports, and pull requests are warmly welcome! Please use the [GitHub Issue Templates](https://github.com/theblaydrunner/trelli/issues/new/choose).

Released under the **[MIT License](LICENSE)** — 100% open source, zero telemetry, forever free.
