# Changelog

All notable changes to **Trelli** will be documented in this file.

## [1.4.7] - 2026-12-29
### Fixed
- **Messenger & Chat Video Call Grey Screen (`webviews.rs`):** Upgraded call/groupcall and `about:blank` popups from bare unmanaged WebView2 popups (`NewWindowResponse::Allow`) to managed Tauri `WebviewWindow` popups linked via `window_features(features)` (`NewWindowResponse::Create`), preserving `window.opener`, enforcing an opaque DirectComposition background, and attaching full camera & microphone `PermissionRequested` handling so Messenger, WhatsApp, and Teams video calls render and connect cleanly.

## [1.4.6] - 2026-12-21
### Fixed
- **Eliminated Repeating Notification Chime Loop (`lib.rs`, `config.rs`):** Fixed web apps that flash `document.title` (`(1) WhatsApp` ↔ `New message`) repeatedly triggering Trelli's Web Audio chime every 1–2 seconds. Added title-flash anti-bounce (6s window) + a 15-second per-service chime cooldown, and changed the default global chime to `None (Silent)` so apps use their own native sounds unless you opt into Trelli's chime.
- **Single-Click System Tray Restore (`lib.rs`):** Clicking the system tray icon when Trelli is visible *behind* another window now brings Trelli straight to the front on the very first click (instead of hiding it on click #1 and requiring click #2). Only hides to tray when Trelli is already in the foreground.

### Added
- **Consolidated Per-App Audio & Chime Controls (`index.html`, `main.ts`):** Added a **Per-App Audio & Chime Controls** panel inside *Settings → Audio & Video* (Mute tab audio & Mute alert chime per service) and added **Mute / Unmute alert chime** to each service's right-click **`<Service> settings ▸`** submenu.

## [1.4.5] - 2026-12-19
### Improved
- **Light-Mode Transparent App Icon (Zero Black Border):** Replaced the `.exe` / Start Menu / Windows Taskbar icon with a crisp light-mode frosted-glass Trelli icon on a 100% transparent background (multi-resolution lossless PNG-in-ICO `16..256px`), eliminating the dark outer border on Start Menu & Desktop shortcuts.
- **Live Taskbar & System Tray Icon Switcher:** *Settings → Appearance → Taskbar & system tray icon* now updates **both** the Windows Taskbar/Window icon and the System Tray icon live with 5 styles: **Light**, **Dark**, **Mono**, **Neon**, and **Ring**.

## [1.4.4] - 2026-12-19
### Fixed
- **Bulletproof External Link Opening in WhatsApp & Web Apps (`webviews.rs`):** Added an authenticated JS capture-phase `click` + `window.open` external-link bridge (`__trelli_open_ext__`) directly into service WebViews so `<a target="_blank" rel="noopener noreferrer">` links and rich preview cards (like Amazon/WhatsApp link cards) always open reliably in your default browser even when WebView2 suppresses `NewWindowRequested`, plus a shell-free Windows registry `UserChoice` default-browser fallback if `ShellExecuteW` ever fails.

## [1.4.3] - 2026-12-19
### Fixed
- **External Links in WhatsApp / Chat Apps Not Opening Default Browser (`webviews.rs`):** Fixed a regression where calling Win32 `ShellExecuteW` synchronously inside WebView2's input-synchronous `NewWindowRequested` COM callback silently failed on Windows (`RPC_E_CANTCALLOUT_ININPUTSYNCCALL`). External HTTP/HTTPS launches now run shell-free on a dedicated STA thread (`open_external_clean_async`) so clicking links in WhatsApp, Messenger, Gmail, etc. opens Firefox/your default browser immediately.
- **Meta Outbound Link-Shim Redirects (`l.facebook.com`, `l.messenger.com`, `l.instagram.com`):** Treated Meta's outbound link-wrapper domains as external so external links clicked in Messenger and Instagram also open directly in your default browser instead of navigating inside the chat tab.

## [1.4.2] - 2026-12-17
### Fixed
- **Blank / Transparent WebView2 After Cold Windows Restart (`webviews.rs`, `lib.rs`):** Fixed a DirectComposition cold-boot race where an active service (e.g. WhatsApp) loaded its DOM and showed hover tooltips while rendering as a blank/transparent surface over Trelli's background. Child service controllers now explicitly set an opaque `ICoreWebView2Controller2::SetDefaultBackgroundColor`, call `NotifyParentWindowPositionChanged` + `SetIsVisible(true)` on show/focus/resize, and run a lightweight post-boot compositor sync (350ms & 1400ms after startup).

## [1.4.1] - 2026-12-17
### Fixed & Hardened (Public Release Readiness)
- **GitHub Actions CI/CD (`ci.yml`, `release.yml`):** Updated `pnpm/action-setup` from v9 to v12 to match `pnpm-lock.yaml`, and added automatic `SHA256SUMS.txt` generation to every tagged release.
- **Mixed-DPI Multi-Monitor Dynamic Notch (`webviews.rs`):** Positioned the floating Dynamic Notch window before sizing using explicit `PhysicalSize` scaled by the main window's DPI factor so dragging across mixed-DPI monitors never mis-scales the dock.
- **Portable vs. Installed 1-Click Updater (`lib.rs`, `main.ts`):** Detects portable installs (absence of `uninstall.exe` beside `trelli.exe`) so *Settings → About* clearly directs portable users to the Portable ZIP instead of unexpectedly running the NSIS installer.
- **Enterprise SSO & Catalog Companion Domains (`webviews.rs`):** Added Okta (`okta.com`, `oktapreview.com`, `okta-emea.com`, `okta.eu`), OneLogin, PingIdentity/PingOne, JumpCloud, Apple/iCloud, WeChat (`qq.com`), Shopee, Lazada, and TikTok Shop companion auth domains with exact domain-boundary matching and unit tests.
- **Newcomer Docs (`README.md`):** Added Windows CI status badge, clear Windows SmartScreen + `SHA256SUMS.txt` verification guidance, and Enterprise SSO Custom Link Routing tip.

## [1.4.0] - 2026-12-16
### Added (v1.3 + v1.4 Combined Milestone)
- **Live Per-Tab RAM Attribution (`stats.rs`, `webviews.rs`):** The Live Memory Monitor (`#modal-ram`) now shows a 3-card summary (**Total Private RAM**, **Shared Engine**, **Rust Shell**) plus per-service Private Working Set MiB badges via non-blocking WebView2 `ICoreWebView2Environment13::GetProcessExtendedInfos` matching Windows Task Manager byte-for-byte.
- **Draggable Split-View Resize Gutter (`#split-resizer`):** Drag the 6px center handle between side-by-side apps smoothly (`20% – 80%`, persisted in `config.json`, double-click to reset `50/50`).
- **Pop-Out / Multi-Window Support:** Right-click any service → **Pop out into separate window ↗** to move a service onto a second monitor using the exact same local WebView2 profile (closes the embedded child so zero duplicate renderer RAM is used). Closing the floating window or clicking **Dock** cleanly returns it to Trelli.
- **Native Rust EasyList / ABP Ad & Tracker Engine (`adblock.rs`):** Upgraded to a fast O(1) EasyList/ABP network-layer filter engine with 140+ vetted EasyList & EasyPrivacy rules, `$third-party` matching, `@@||` exception rules, and a **Custom Ad-Blocker Rules** editor in Settings (zero browser extension RAM).
- **Per-Service Custom User-Agent & Proxy Server:** Configure User-Agent presets (*Chrome*, *Edge*, *Firefox*, *Safari*, or custom) via `ICoreWebView2Settings2::SetUserAgent`, and per-service `http://` / `https://` / `socks4://` / `socks5://` proxy servers (automatically isolated to their own WebView2 profile so the proxy never affects other apps).
- **1-Click In-App Update Installer:** *Settings → About → Check for Updates* now detects the official `Trelli_*_x64-setup.exe` release asset and offers a verified 1-click download & install button (strictly restricted to `https://github.com/theblaydrunner/trelli/releases/download/`).
- **GitHub Actions CI/CD (`.github/workflows/ci.yml`, `release.yml`):** Automated Windows build, `cargo fmt`, `cargo clippy -- -D warnings`, `cargo test`, and tagged NSIS + portable ZIP releases.

### Improved (Settings & Layout Audit)
- **Cleaner Settings Hierarchy & Spacing:** Moved *Auto-sleep hidden workspace groups* into **Performance & RAM Engine**, moved *Allow Microphone, Camera & Call Access* into **Audio & Video**, separated **Memory & Sleep** into its own dedicated section inside each service's *Customize* modal, aligned **Storage & Backup** headers, tightened Simple Mode to hide overlapping advanced memory toggles, and added clean hairline dividers between grouped controls.

## [1.2.14] - 2026-12-15
### Fixed
- **Replaced All Native `prompt()` / `confirm()` / `alert()` Dialogs With Glass Modal:** Fixed `+ Preset`, `Add folder…`, `Rename folder`, `Remove service`, and error dialogs rendering behind the active child WebView2 and locking the app. Every dialog now uses Trelli's native glass modal (`#modal-dialog`) with `setOverlayOpen(true)` so it is always centered, visible, and keyboard-accessible (`Enter` / `Esc`).
- **Iron-Clad Task Manager RAM Accuracy (`stats.rs`):** Explicitly initialized `PROCESS_MEMORY_COUNTERS_EX2.cb` before `K32GetProcessMemoryInfo` and verified byte-for-byte parity (`48.07 MiB == 48.07 MiB`) against Windows Task Manager's `WorkingSetPrivate` counter.

## [1.2.13] - 2026-12-15
### Security
- **Custom CSS Validation & Sanitization (`src-tauri/src/config.rs`):** Rejects `@import`, `javascript:`, `expression(`, `behavior:`, `-moz-binding`, and `</style` breakouts in per-service `customCss` on both editing and backup import (unit-tested).
- **Immediate Live Media-Stream Revocation (`src-tauri/src/webviews.rs`, `src-tauri/src/lib.rs`):** Tracks active `getUserMedia` audio/video tracks per WebView so switching Microphone or Camera to **Deny** in the Privacy & Permissions panel immediately stops active mic/camera tracks (`track.stop()`) without requiring a reload.
- **Eliminated Stored XSS in Shell UI (`src/sanitize.ts`, `src/main.ts`, `src/island.ts`, `src/services.ts`):** Escaped all persisted/user-controlled strings (`name`, `emojiTag`, `group`, `url`, `iconLabel`, folder names, link rules, menu labels, Quick Switcher rows) and validated all dynamic CSS hex colors before DOM interpolation.
- **Strict Backup Validation & Profile Path Containment (`src-tauri/src/config.rs`, `src-tauri/src/lib.rs`):** Validated the entire backup JSON (max 2 MiB, safe non-traversal service IDs, `http`/`https`-only URLs, hex colors, enum values, numeric ranges, link rules, workspace presets, and active/split references) before mutating state; added atomic Windows config replacement (`MoveFileExW`).
- **Removed Shell Command Injection in External URL Launching (`src-tauri/src/webviews.rs`):** Replaced `cmd /C start` with shell-free Win32 `ShellExecuteW` + strict `http://`/`https://` URL validation and error propagation.
- **Hostname-Only Link-Rule Matching (`src-tauri/src/webviews.rs`):** Fixed `match_link_rule` to match normalized hostnames (exact or bounded subdomain suffix) only, preventing query-string substring and lookalike-domain bypasses.
- **Origin-Scoped WebView Permissions & Restrictive Shell CSP (`src-tauri/tauri.conf.json`, `src-tauri/src/webviews.rs`):** Defined a restrictive shell Content Security Policy (`security.csp`) and enforced strict origin checks in `PermissionRequested` so unrelated third-party/companion origins are never silently auto-granted mic, camera, clipboard, or notification permissions.

### Added
- **Per-Service Privacy & Permissions Panel:** Configure Microphone, Camera, Clipboard Read, and Native Notifications (`Allow`, `Ask`, `Deny`) per service with least-privilege defaults, live requesting-origin visibility, and per-origin Allow/Deny/Revoke controls.
- **Workspace Presets:** Save and apply named workspace presets (group filter, active tab, optional split view, and DND state) directly from the workspace bar with graceful handling of removed services and call/notification safeguards.
- **Memory-Saver Presets, Adaptive Pressure Policy & Keep-Active Toggle:** Added **Balanced / Load on Demand / Adaptive** presets, Windows memory-pressure hysteresis (`>= 82%` engage, `<= 72%` stand down), and per-service **Keep active for live notifications**.

### Fixed
- **Update Checker Semver, Timeout & URL Validation:** Replaced string-equality comparison with semantic version comparison (`compareSemver`), added a 10-second `AbortController` timeout, and validated release URLs against `https://github.com/theblaydrunner/trelli/releases`.
- **Backup Restore Reconciliation:** Restoring a backup now safely closes stale WebViews for removed services (without deleting unrelated profiles/logins) and reconciles Windows startup, hotkey, media, and permission policies.
- **Accurate Product Claims:** Updated UI and documentation for the curated ~50-domain ad/tracker blocker, configuration-only JSON backups, and measured-example RAM figures.

## [1.2.12] - 2026-12-15
### Fixed (Adversarial Security, Stability & Accuracy Hardening)
- **Security — Strict Google Auth Domain Validation:** Fixed prefix-only `accounts.google.` check that could have matched lookalike domains like `accounts.google.attacker.com`; now strictly validated against `is_google_domain` with unit tests.
- **Security — Authenticated Notification Click Bridge:** Hardened the WebView2 notification-click focus bridge with a per-webview secret closure nonce so arbitrary page scripts cannot spoof window-focus/tab-switch events.
- **No More Cross-Service Theme Leakage:** Per-service `Native Light` / `Native Dark` themes now use per-webview CSS `color-scheme` + `matchMedia` shims instead of overwriting `ICoreWebView2Profile::SetPreferredColorScheme` on the shared profile (isolated profiles still set native profile scheme).
- **Smart "Force Light" Detection:** `Force Light` now inspects computed page luminance before inverting so already-light websites are never inverted into dark.
- **Live-Verified `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS` Fix:** Fixed env var typo (`_ARGS` → `_ARGUMENTS`) so Chromium lean flags (`--renderer-process-limit=10`, `--gpu-program-cache-size-kb=16384`, `SpareRendererForSitePerProcess`, `BackForwardCache`, and Eco Mode's `--disable-gpu`) now actually take effect in `msedgewebview2.exe` (verified live on running process: `-1` spare renderer, `-55 MB` Private WS, `-92 MB` commit on boot).
- **Removed Hard 512 MB V8 Heap Crash Cap:** Removed `--js-flags=--max-old-space-size=512` so heavy mailboxes/SPAs cannot hit an "Aw, Snap" OOM crash.
- **No WebView2 Env Leakage to External Apps:** Stripped `WEBVIEW2_USER_DATA_FOLDER` and `WEBVIEW2_ADDITIONAL_BROWSER_ARGS` when launching external browsers or custom link-rule apps so other WebView2 apps never inherit Trelli's profile.
- **Debounced Window Move/Resize Persistence:** Debounced `config.json` writes by 500ms after dragging stops instead of writing on every pixel move.
- **Removed Periodic 2-Minute Background Page-Out:** Stopped forcing `K32EmptyWorkingSet` every 2 minutes while minimized so live chat apps stay snappy when messages arrive.
- **Live Per-Service `PermissionRequested` Sync:** `PermissionRequested` now reads the live `desktop_notifications` policy map immediately without requiring a restart.
- **`Ctrl+U` & Teams Migration:** `Ctrl+U` (`jump_next_unread`) now skips hidden-badge and muted services, and Teams URL migration handles paths like `teams.microsoft.com/v2/`.

## [1.2.11] - 2026-12-15
### Fixed (Full Appearance & Layout Consistency Pass)
- **Unified "Show service names" Toggle Across All 4 Layouts:** Replaced the split `Detailed Sidebar` / `Show names in Top/Bottom bar` toggles with one unified **Show service names** switch that consistently controls labels across Left Rail, Right Rail, Top Bar, and Bottom Dock (and cleanly disables when Mini Mode is turned on, and properly expands folder pills in Top/Bottom bars).
- **Tile Shape (`Squircle`, `Rounded`, `Circle`, `Sharp`) Consistent Everywhere:** Unified `--tile-radius` so tile shapes now apply identically across Left, Right, Top, Bottom, Mini Mode, and Folders.
- **Icon Spacing Slider in Top/Bottom Bars:** Replaced hardcoded `8px` gap in horizontal layouts with `var(--icon-gap)`.
- **Action Button Scaling in Top/Bottom Bars:** Bottom action buttons (`+`, Reload, Theme, DND, Settings) now scale with `var(--icon-size)` in horizontal bars instead of being constrained by vertical `--sidebar-width`.
- **Active Tile Glow Toggle Fixed Across All Icon Packs:** Turning **Active tile glow** off now reliably disables glow shadows even with `OG Brand HQ`, `Neon Glow`, `Vivid`, and Light Mode.
- **Glass Blur Modes (`Off` / `Subtle` / `Full`):** Now apply consistently to context menus, modals, empty card, and the address bar as well as the sidebar and titlebar.

## [1.2.10] - 2026-12-15
### Fixed
- **Exact Windows Task Manager RAM Parity (`PrivateWorkingSetSize`):** Replaced total `WorkingSetSize` (which double-counted shared `msedge.dll` pages across every Chromium child process) with native Win32 `PROCESS_MEMORY_COUNTERS_EX2::PrivateWorkingSetSize` — zero external tools, works natively on every Windows 10/11 PC, and matches Task Manager's Memory column to the exact megabyte.
- **Clinical Color-Coding & System RAM Share:** Color-codes the RAM pill clinically using true Private Working Set + `% of total system RAM` via `GlobalMemoryStatusEx` (`ok` < 750 MiB & < 6%, `warn` 750–1,400 MiB or 6–12%, `high` >= 1,400 MiB or >= 12%), and displays the exact `% of system RAM` in the popover.

## [1.2.9] - 2026-12-15
### Added
- **Native Light & Force Light Website Themes:** Added `Native Light` (`COREWEBVIEW2_PREFERRED_COLOR_SCHEME_LIGHT`) and `Force Light` CSS options alongside `System`, `Native Dark`, and `Force Dark` in both **Settings → Appearance → Default website theme** and every service's **Customize** modal.

### Fixed
- **Accurate Physical RAM Indicator:** The top-right RAM pill now reports actual **Physical Working Set** (matching Windows Task Manager & Argus) instead of Virtual Private Commit (which included paged-out/reserved memory and made ~375–550 MB of live RAM look like 1,696 MB). Both Physical RAM and Virtual Commit are shown inside the RAM popover.

## [1.2.8] - 2026-12-15
### Fixed
- **Click Windows Notification → Open Service & Chat:** Clicking a native Windows toast notification (e.g. from WhatsApp, Messenger, or Google Messages) now automatically restores Trelli from the tray/background, brings the window to the front, switches to the exact service that fired the alert, and lets the web app open that conversation.

## [1.2.7] - 2026-12-15
### Improved (RAM & Process Optimization — Verified via Argus)
- **Renderer Process Consolidation (`--renderer-process-limit=10` + Disabled `SpareRendererForSitePerProcess` & `BackForwardCache`):** Stops Chromium from keeping idle spare renderers and navigated-away OAuth/login pages cached in memory, and consolidates cross-origin auth/captcha sub-frames (OOPIFs) instead of spawning 18+ renderer processes for 11 services.
- **V8 Heap Spike Cap (`--js-flags=--max-old-space-size=512`):** Triggers incremental V8 garbage collection before heavy SPAs (WhatsApp, Teams, Proton Mail) can balloon to ~1 GiB during initial sync.
- **Leaner GPU Shader Cache (`--gpu-program-cache-size-kb=16384`):** Reduces Chromium `gpu-process` virtual commit overhead across multi-service sessions.
- **Periodic Gentle Background Working-Set Trim:** Automatically trims physical Working Set every 2 minutes while Trelli is minimized or hidden to the system tray (0% CPU) so background syncs don't leave RAM elevated.

## [1.2.6] - 2026-12-15
### Fixed
- **Google Passkey Regional Redirect (`google.com.au`, `google.co.uk`, etc.):** Fixed Gmail & Google Messages bouncing post-Passkey `SetSID` cookie-sync redirects (`accounts.google.com.au`, `www.google.com.au`, `accounts.google.co.*`, `accounts.google.<cc>`) out to the external browser instead of completing sign-in seamlessly inside Trelli.
- **Microsoft Teams New URL (`teams.cloud.microsoft`):** Updated Microsoft Teams in the catalog and automatically migrated existing `teams.microsoft.com` entries to Microsoft's new `https://teams.cloud.microsoft` URL (preserving all logins).

### Added
- **Per-Service Native Windows Notifications:** Control which individual apps can fire native Windows toast / Action Center notifications via **Settings → General → Per-App Windows Notifications & Unread Badges**, the **Customize** modal, or right-click → **`<Service> settings ▸`** (applies live without reloading).
- **Permanently Hide Unread Badge (`99+`):** Per-service toggle to permanently hide noisy `99+` unread count pills, tray red dots, taskbar flashes, and alert chimes for apps you prefer to check manually (e.g. Gmail, Outlook, Proton Mail).

## [1.2.5] - 2026-12-15
### Fixed
- **Outlook Login Redirect & Infinite Loading Splash:** `outlook.live.com/mail/` (base domain `live.com`) now keeps the full Microsoft authentication & redirect ecosystem (`microsoft.com`, `outlook.office.com`, `outlook.cloud.microsoft`, `office.com`, `office365.com`, `microsoftonline.com`, `msauth.net`, `msftauth.net`, `msftidentity.com`, `login.live.com`, `login.microsoft.com`) inside the Outlook webview instead of bouncing the sign-in redirect to the external browser and freezing on the Outlook envelope loading screen.
- **Expanded Companion Auth Domains:** Added exact domain-boundary matching plus companion auth flows for **Microsoft / Teams / Outlook**, **ChatGPT / OpenAI** (`auth.openai.com`), **Claude / Anthropic**, and **Proton Mail** (`proton.me` ↔ `protonmail.com` ↔ `proton.ch`) while still opening unrelated external links in your default browser.

## [1.2.4] - 2026-12-15
### Added
- **Seconds-Accurate Per-Service Auto-Sleep:** Set idle hibernation in seconds or minutes (*15s, 20s, 30s, 1m, 5m, 15m, 30m, 1h*, or any custom second count) per service — plus a **Global Default Auto-Sleep** in *Settings → General*. The countdown starts the exact moment you leave a tab, checked every 5s with 0% CPU.
- **Sleep When Minimized / Closed to Tray:** Per-service toggle to automatically hibernate non-essential apps (e.g. ChatGPT, Claude, Gemini, Gmail, Outlook) 3 seconds after minimizing or closing Trelli to tray while keeping WhatsApp/Messenger awake for calls & messages.
- **Start Asleep on Launch (`0 MiB`):** Per-service toggle so less-frequent apps stay hibernated on boot until you actually click them.

### Improved
- **Cleaner Nested Right-Click Menu:** Moved per-service power options (*Customize & sleep rules…*, *Mark as read*, *Mute tab audio*, *Split-View*, *Move to folder*, *Open in browser*, *Copy URL*) into a nested **`<Service> settings ▸`** submenu so right-clicking an icon stays super compact.
- **Removed Red Mute Badge:** Removed the loud red `🔇` overlay badge from muted sidebar icons for a cleaner rail.

## [1.2.3] - 2026-12-15
### Improved
- **Visual Icon/Separator Drag Ghost & Glowing Drop Indicator:** Dragging a service, separator, or folder now clones the actual visual icon/separator line with a soft drop shadow (zero text pills), calculates exact before/after midpoint slots across every gap so separators drop smoothly between any two icons, and renders a glowing accent drop-slot bar with end-cap dots showing the exact landing spot.

## [1.2.2] - 2026-12-15
### Fixed
- **Sidebar Drag-and-Drop Fixed on Windows WebView2:** Disabled Tauri v2's default OLE file-drop interceptor (`dragDropEnabled: false`) on the main shell window and replaced HTML5 `draggable` with silky pointer-based drag-and-drop (5px threshold, live floating ghost pill, drop indicator bar, folder drop-target glow, and drop-to-end support for Services, Separators, and Folders).

## [1.2.1] - 2026-12-15
### Added
- **Firefox Bookmarks-Style Draggable Separators & Folders:** Right-click anywhere on the sidebar → **Add separator** or **Add folder…** to create first-class draggable separators and collapsible folders directly on the rail.
- **Drag & Drop Into / Out of Folders:** Drag any service icon onto a folder to tuck it inside, drag services out to top level, drag separators and folders anywhere along the rail, and see rolled-up unread counts on collapsed folders.
- **Folder Quick Actions:** Right-click any folder to **Expand / Collapse**, **Rename…**, **Sleep all in folder**, or **Ungroup & delete folder** (safely moves services back to top level without losing logins).

## [1.2.0] - 2026-12-15
### Added
- **Split-View (Side-by-Side 2 Apps):** Right-click any service → **Open side-by-side (Split-View)** to pin a second web app beside your active service (`50/50` split with a 1-click close pill in the titlebar).
- **Workspace Profiles (*All* / *Personal* / *Work* / Groups):** Automatic pill switcher at the top of the sidebar whenever groups are defined, with an optional **Auto-sleep hidden workspace groups** toggle.
- **Fast Sleep (`TrySuspend`) vs. Deep Sleep (`wv.close()`):** Choose between **Deep Sleep** (`0 MiB` renderer RAM, reloads on wake) or **Fast Sleep** (`ICoreWebView2_3::TrySuspend`, freezes JS/timers with instant zero-reload resume).
- **Audio Call Guardrail (`IsDocumentPlayingAudio`):** Idle auto-sleep, workspace auto-sleep, and *Sleep all inactive* now check `ICoreWebView2_8::IsDocumentPlayingAudio` so active voice/video calls or voice notes are NEVER interrupted.
- **Disk Cache Size Meter & Safe Cache Cleaner:** Inspect total profile & cache size in *Settings → Storage & Backup* and clear Chromium cache folders (`Cache`, `Code Cache`, `GPUCache`, `CacheStorage`) with 1 click while keeping **100% of cookies & logins intact**.
- **Global Summon Hotkey (`Ctrl + Alt + T`):** Native Win32 `RegisterHotKey` listener (zero extra crates) to summon or hide Trelli from anywhere in Windows (toggleable in *Settings → General*).
- **Per-Service Custom CSS:** Inject custom CSS per service inside *Customize…* (applied live + persisted across restarts) to hide site clutter or tweak layouts.
- **Rich Tray Hover Breakdown:** Hovering the Windows system tray icon now lists exact per-app unread counts (e.g. `Trelli — WhatsApp (2), Gmail (1)`).
- **Window Position, Size & Maximized State Persistence:** Remembers your exact monitor position, window dimensions, and maximized state across restarts.
- **Jump to Next Unread (`Ctrl + U`):** One keystroke jumps straight to the next service with unread messages.
- **WhatsApp & Messenger Call Pop-Out Support:** Improved `on_new_window` routing so call pop-out windows never open blank.

### Refactored & Optimized
- **Modular Frontend & Dead CSS Squash:** Extracted `src/media.ts` and `src/island.ts` out of `src/main.ts`, pruned dead legacy CSS from `src/style.css` and unused DOM nodes from `index.html`, and switched release builds to `opt-level = "z"`.
- **Fixed Backup Restore Media Sync:** Restoring a `.json` backup now immediately updates live microphone/camera/speaker and global hotkey policies without requiring a restart.

## [1.1.0] - 2026-12-15
### Performance & RAM Engine
- **Background Low-Memory Target (`ICoreWebView2_19::SetMemoryUsageTargetLevel`):** Inactive tabs (and all tabs when minimized to tray) automatically shift to WebView2's `LOW` memory target — trimming V8 heaps & image caches while keeping WebSockets, live chats, and notifications 100% alive — and instantly revert to `NORMAL` on click.
- **Eco / Ultra-Low RAM Mode:** Optional toggle in *Settings → General* (`--disable-gpu --disable-gpu-compositing` on startup) that eliminates the ~250 MiB Chromium GPU process via software compositing.
- **Lazy Startup (Wake on Click):** Optional startup mode that launches only your last-active service while keeping other services asleep (`0 MiB`) until clicked.

### Added
- **Audio & Video Settings Tab:** Dedicated tab with **Microphone**, **Camera**, and **Audio Output (Speaker / Headset)** device pickers, **Live Mic Volume Meter**, **Live Camera Preview**, **Speaker Test**, and automatic preferred-device routing across all service WebView2s.
- **Custom Notification Sounds:** 5 crisp built-in synthesized chimes (*Glass Drop*, *Soft Ping*, *Double Chime*, *Subtle Pop*, *Retro Bell*, plus *None*) routed to your chosen speaker, with an inline **Test** button.
- **Per-Tab Audio Mute (`ICoreWebView2_8::SetIsMuted`):** Right-click any service → **Mute / Unmute tab audio** (persisted with a `🔇` badge).
- **Live Address Bar URL Sync:** Hooked WebView2 `SourceChanged` so the optional Address Bar updates live as you navigate inside any service.
- **Auto-Create Download Directory:** Custom download folders are created automatically if they don't exist yet.

### Fixed
- **Background Wake Fix:** Clicking **Wake** in the Live Memory Monitor or context menu now wakes the service quietly in the background without force-switching tabs or leaving a blurred overlay over the sidebar.
- **Settings Cleanup:** Removed the redundant `Save` button next to Custom Download Directory (auto-saves on Browse / Enter / blur).

## [1.0.1] - 2026-12-15
### Performance & RAM Optimization
- **Unified Single WebView2 Engine:** Main shell and shared services now share one single WebView2 Browser + GPU + Network + Storage stack (`profiles/shared`) instead of spawning two separate Chromium environments — cutting ~180–220 MB RAM across both active and all-sleeping states with **100% session preservation**.
- **Lean Chromium Startup Flags:** Strips unused Edge/WebView2 background services (`msWebOOUI`, `msPdfOOUI`, SmartScreen, Translate, MediaRouter, background networking, GPU shader disk cache).
- **Active Working-Set Trimming:** Automatically trims unused physical pages (`K32EmptyWorkingSet`) across Trelli's process tree after sleeping services or minimizing to tray.

### Added & Improved
- **True Transparent Floating Dynamic Notch Overlay:** Upgraded *Notch Island* layout to a real transparent owned Win32 overlay window floating directly on top of the full-bleed webpage (`0px` wasted top strip), with smooth drag repositioning and 0 MB overhead when using other layouts.
- **Native Windows Explorer Folder Picker:** Added a native **Browse…** button (`IFileOpenDialog` / `FOS_PICKFOLDERS`) for *Custom Download Directory*.
- **Subdivided Settings & Clear Simple vs. Advanced Mode:** Grouped *General* and *Appearance* into elevated visual cards with section headers and dividers, tagged all power-user controls for *Simple Mode*, and added a clear *Simple Mode* indicator banner.
- **Contextual Workspace Right-Click Menu:** Replaced theme/titlebar shortcuts with contextual rail actions (*Add a service…*, *Add/Remove divider*, *Manage groups & services…*, *Sleep all inactive services*, *Settings…*).
- **Neon Splash Timing:** Extended the Neon Splash animation to ~1.15s and set it to play on first launch only (with a **Preview** button in *Settings → Appearance*).

### Fixed
- **Detailed Sidebar Bottom Icons Overflow:** Constrained bottom utility buttons to `31px` with `4px` gap so all 5 fit cleanly inside the `196px` expanded sidebar.
- **Light Mode & Icon Pack Contrast Audit:** Fixed white-on-white active tiles, sleep moon badges, toggle switches, address bar, danger buttons, and *Glass / Neon Glow / Minimal Mono / Cyber OLED* contrast in Light Mode.

## [1.0.0] - 2026-12-15
### Added
- **Custom Download Directory:** Native WebView2 `DownloadStarting` hook routing all service downloads directly to your chosen folder (*Settings → General*).
- **Spell Checker Toggle:** Live enable/disable spell checking across all web apps (*Settings → General*).
- **Custom Link Routing Rules:** Define per-domain rules (e.g. `zoom.us` → `chrome.exe`, `docs.google.com` → In-App) evaluated live at the WebView2 navigation & popup layer.
- **Custom UI Font Family Picker:** Choose between *Theme Default*, *Windows System*, *Geometric*, *Friendly Rounded*, *Monospace*, and *Editorial Serif* independently of your theme.
- **GitHub Actions CI & Automated Windows Release Pipeline** (`.github/workflows/release.yml`).

## [0.9.7] - 2026-12-15
### Added
- **Floating Dynamic Island / Notch Dock Mode:** New 5th layout mode featuring a sleek frosted pill dock with a drag grip so you can position it anywhere along the top edge with zero extra WebView2 RAM overhead.
- **Top-Right Live RAM Stats Bubble:** Native Win32 process-tree memory monitor pill in the titlebar (emerald / amber / red warning levels) opening a live popover with total RAM, shell RAM, process count, and 1-click **Sleep / Wake** buttons per service.
- **Simple vs. Advanced Settings & Detailed Sidebar:** Toggle between calm *Simple* and full *Advanced* Settings, and switch between compact icons-only or a **Detailed Sidebar** showing service names beside icons.
- **Toggleable Address Bar:** Optional slim Back / Forward / Reload / URL / Copy bar above the active web app.

## [0.9.3] - 2026-12-15
### Added
- **5 Distinct Design-System Themes (`uupm.cc` + `designer-skills`):** *Liquid Glass*, *Swiss Minimal*, *Neo-Brutalist*, *Soft Clay*, and *Cyber OLED* — each with distinct font stacks, borders, shadows, and surface geometry (plus classic palettes).
- **1-Click Light / Dark Mode Toggle:** Sidebar sun/moon toggle and *Appearance → Interface Mode* switch that adapts every design system cleanly between Dark and Light.
- **OG Brand HQ Icon Pack:** 5th Icon Pack with crisp, transparent-background official-style multi-tone vector brand logos (100% offline, zero pixelation at any scale).
- **Animated Neon Splash Screen & Quick Start Guide:** Quick (~0.65s) glowing Trelli logo startup animation (toggleable) and a 3-step interactive onboarding walkthrough with *"Don't show again"*.

## [0.9.0] - 2026-12-15
### Added
- **Mic, Camera & Call Notifications (`PermissionRequested`):** Native WebView2 permission handler automatically granting microphone, camera, notifications, and clipboard access for WhatsApp, Messenger, Discord & Teams voice/video calls (toggleable in *Settings → General*).
- **Mark as Read:** Clear unread badges and tray red dots for any service from the right-click menu, *Customize…* modal, or clickable unread pills in *Settings → Services*.
- **Always on Top, Flash Taskbar on New Message & Confirm Dialog on Quit:** New native window & safety controls in *Settings → General*.
- **Disk Hygiene:** Cleaned accumulated debug build cache (~16+ GB reclaimed).

## [0.8.1] - 2026-12-15
### Fixed
- **Smooth Live Sidebar Dragging & Proportional Icon Scaling:** Temporarily lifts the child webview overlay during edge-dragging so WebView2 never steals mouse events; sidebar width and icon sizes now stretch smoothly in real time.
- **Auto-Snap Mini Mode:** Dragging the sidebar to its smallest position (`≤ 48px` vertical / `≤ 28px` horizontal) automatically snaps into crisp **Mini Mode**; dragging wider smoothly exits Mini Mode and scales icons back up.

## [0.8.0] - 2026-12-15
### Added
- **Service Groups & Visual Dividers:** Assign services to groups (auto-adds hairline dividers between groups) or toggle manual *"Divider after"* in *Customize…* (works in both vertical and horizontal layouts).
- **Live Unread Counts & Group Pills in Settings → Services:** See unread notification counts, group tags, and sleeping status right inside the Services manager.
- **4 Customizable System Tray Icon Styles:** Switch live between *Glass*, *Mono White*, *Neon Cyan*, and *Minimal Ring* (all supporting the dynamic red unread dot).
- **Backup & Restore Settings (`.json`):** Export and restore all services, groups, themes, layouts, and preferences locally in *Settings → Storage & Backup*.
- **Dedicated `About` Tab + Live Update Checker:** Separated *About* from *Shortcuts* with a live GitHub Releases **"Check for Updates"** button and direct repo/issue links.
- **Expanded Appearance Controls:** *Tile Shape* (Squircle / Rounded / Circle / Sharp), *Glass Blur Intensity* (Off / Subtle / Full), *Icon Spacing* slider (`4–18px`), *Active Tile Glow* toggle, *Horizontal Bar Tab Labels* toggle, and *Titlebar Active Pill* toggle.

## [0.7.0] - 2026-12-15
### Added
- **Session-Persistence Upgrade Guarantee:** Locked deterministic `profiles/shared` vs `profiles/<id>` resolution with unit test verification so future Trelli updates never reset logins.
- **Crisp Mini / Small Icon Scaling:** Added `vector-effect: non-scaling-stroke`, `aspect-ratio: 1/1`, `flex-shrink: 0`, cleaner WhatsApp & Messenger vector silhouettes, and `28px`/`44px` Mini Mode proportions so small icons stay razor-sharp without squishing.

## [0.6.0] - 2026-12-14
### Added
- **Shared Low-RAM WebView2 Engine + Auto-Isolated Multi-Account Profiles:** Unique services now share a single WebView2 browser/GPU/network process group while 2nd+ accounts of the same service automatically receive isolated profiles — cutting 4-service process count in half (`36 → 18`) and private RAM by **~65%** (`2,855 MiB → 987 MiB`).
- **RAM-Saving Sleep Mode & Idle Auto-Sleep Timers:** Middle-click any icon or right-click → *Put to sleep (free RAM)* to unload inactive WebView2 tabs immediately, or configure per-service idle auto-sleep timers (*15m / 30m / 1h / 2h*) in *Customize…*.
- **Draggable Sidebar Resizer & Mini Mode:** Drag the inner edge of the sidebar/bar in any layout to resize live, or enable **Mini Mode** (`42px` rail / `26px` crisp icons) for maximum screen real estate.
- **`Ctrl+K` Quick Switcher:** Spotlight-style glass command palette to jump to services, wake sleeping apps, toggle Mini Mode / DND, or open Settings.
- **Launch with Windows & Start Minimized to Tray:** Native Windows Registry startup integration (`HKCU\...\Run`) in *Settings → General*.
- **1-Click "Test Badge" Button:** Simulate 3 unread messages for 6 seconds in *Settings → General* to verify sidebar pills, tray red dot, taskbar overlay, Per-Service Mute, and Quiet Hours.

### Fixed
- **Google Passkey Redirects:** Same-domain Google post-auth callbacks (e.g. `mail.google.com/?...`) now navigate in-place inside the service webview instead of opening in the external browser.
- **Dynamic Top Bar & Bottom Dock Height:** Horizontal bar height now scales dynamically with Icon Size (`iconSize + 18px`) in both CSS and Rust bounds, eliminating icon clipping into the titlebar.

## [0.5.0] - 2026-12-14
### Added
- System Tray, Minimize-to-Tray, event-driven live unread count badges (`DocumentTitleChanged`), dynamic Tray Red Dot + Windows Taskbar overlay badge, Per-Service Mute, DND / 1h Pause, and Quiet Hours.

## [0.4.0] - 2026-12-14
### Added
- Built-in native Rust Ad & Tracker Blocker (uBlock / EasyList rules), Per-Site Dark Mode (*System / Native Dark / Force Dark CSS*), continuous Sidebar Width & Icon Size sliders, and General-first Settings.

## [0.3.0] - 2026-12-14
### Added
- Moddable Layout Engine (*Left Rail, Right Rail, Top Bar, Bottom Dock*), 8 Themes + custom accents, transparent Neon Glow icons, and Per-Service Zoom (`Ctrl + +`/`-`/`0`).

## [0.2.0] - 2026-12-14
### Added
- Liquid Glass UI redesign, custom frosted glass logo, 4 Icon Packs, 31-service catalog, emoji tags, Settings menu, context-aware right-click menus, drag-and-drop reordering, native Win32 shortcuts, and Windows WebView2 STA deadlock fix.

## [0.1.0] - 2026-12-14
### Added
- Initial Rust + Tauri v2 multi-webview MVP with isolated `%LOCALAPPDATA%` profiles, single-instance lock, external link routing, and Windows NSIS installer.
