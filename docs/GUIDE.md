# Trelli User Guide

Everything you need to master **Trelli** — from multi-account messaging and RAM tuning to Split-View, Workspace Profiles, and custom themes.

---

## 1. Adding Services & Multiple Accounts
1. Click **`+`** in the sidebar (or press **`Ctrl + N`**) to open the **31-Service Catalog**.
2. Pick any app across **Personal**, **Work & Business**, **AI Assistants**, or **Selling / Business**, or add **any custom URL** at the bottom.
3. **Multi-Account Support:** Add the same service a 2nd, 3rd, or 4th time (e.g. *Personal WhatsApp* + *Work WhatsApp*). Trelli automatically gives duplicate accounts an **isolated local WebView2 profile** so you stay logged in to every account simultaneously.
4. **Tell Accounts Apart:** Right-click any icon → **Customize name, tag & color…** to assign an **emoji tag** (`🏠`, `💼`, `🛒`), custom accent tint, group, or divider.

---

## 2. Keeping RAM Ultra-Low
Trelli is engineered to use a fraction of Electron hubs (Rambox, Ferdium, Wavebox):
- **Automatic Background Low-Memory Target & Adaptive Memory-Saver:** Inactive tabs automatically use WebView2's `LOW` memory target (measured examples on a Windows 11 test system ranged from `~15–80 MiB` per idle tab depending on the app; actual usage varies). Note: uncreated or deeply sleeping services cannot deliver live background notifications — mark essential chat apps **Keep active for live notifications** in their Customize menu.
- **Manual Sleep:** **Middle-click** any icon (or right-click → **Put to sleep**) to hibernate it immediately.
- **Fast Sleep vs. Deep Sleep (*Settings → General → Performance & RAM Engine*):**
  - **Deep Sleep (`0 MiB`):** Closes the child WebView2 completely; reloads cleanly on click.
  - **Fast Sleep (`TrySuspend`):** Freezes JavaScript & timers to minimal RAM and resumes *instantaneously* with zero reload.
- **Auto-Sleep Idle Timers:** Set per-service idle timers (`15m`, `30m`, `1h`, `2h`) in *Customize…*. Trelli checks `IsDocumentPlayingAudio` automatically so **active calls and voice notes are never interrupted**.
- **Lazy Startup (Wake on Click):** Enable in *Settings → General* to launch only your last-active service on startup while keeping others asleep until clicked.
- **Eco / Ultra-Low RAM Mode:** Disables the Chromium GPU compositor on next launch (~200–250 MiB lower RAM via software compositing — ideal for 8 GB laptops).
- **Live Memory Monitor:** Click the top-right **`● MB`** pill to view live RAM usage and **Sleep / Wake** tabs in the background without leaving your current chat.

---

## 3. Split-View & Workspace Profiles
- **Split-View (2 Apps Side-by-Side):** Right-click any service → **Open side-by-side (Split-View)** to pin a second web app beside your active service (`50/50` split). Click the **`◫ Split`** pill in the titlebar anytime to return to single view.
- **Workspace Profiles (`All` / `Personal` / `Work` / Custom Groups):**
  1. Assign groups to your services in *Customize…* (e.g. `Personal`, `Work`, `AI`).
  2. A compact **Workspace Switcher** appears automatically at the top of the sidebar.
  3. Enable **Auto-sleep hidden workspace groups** (*Settings → General*) so switching to `Personal` at 5 PM automatically hides and sleeps your `Work` apps!

---

## 4. Customization, Themes & Moddable Layouts
Open **Settings → Appearance** (switch between **Simple** and **Advanced** mode in the top-right header):
- **5 Workspace Layouts:** *Left Rail*, *Right Rail*, *Top Bar*, *Bottom Dock*, and **True Transparent Floating Dynamic Notch** (drags freely over full-bleed webpages).
- **Draggable Sidebar & Mini Mode:** Drag the sidebar edge to stretch or shrink live; dragging all the way down automatically snaps into **Mini Mode**, or enable **Detailed Sidebar** to show service names.
- **5 Design-System Themes + Classic Palettes:** *Liquid Glass*, *Swiss Minimal*, *Neo-Brutalist*, *Soft Clay*, *Cyber OLED*, *Ocean*, *Forest*, and *Sakura* — every theme works in both **Dark** and **Light** UI modes (flip with 1 click via the sidebar sun/moon button).
- **5 Icon Packs:** *OG Brand HQ* (transparent official-style vectors), *Glass Prism*, *Neon Glow*, *Solid Vivid*, and *Minimal Mono*.
- **Per-Site Dark Mode & Custom CSS:** Choose *System*, *Native Dark*, or *Force Dark CSS* per service, or inject your own **Custom CSS** inside *Customize…* to hide clutter.

---

## 5. Calls, Audio/Video & Notifications
Open **Settings → Audio & Video**:
- **Notification Chimes:** Choose from 5 built-in zero-bloat chimes (*Glass Drop*, *Soft Ping*, *Double Chime*, *Subtle Pop*, *Retro Bell*, or *None*) and click **Test** to preview.
- **Microphone, Camera & Speaker Pickers:** Select your preferred devices and verify them live with the **Mic Volume Meter**, **Live Camera Preview**, and **Speaker Test Chime**.
- **Notifications & Focus:**
  - **Per-Service Mute** & **Quiet Hours** (*Settings → General* + *Customize…*).
  - **Per-Tab Audio Mute:** Right-click any icon → **Mute tab audio** (`🔇` badge).
  - **Do Not Disturb** & **Pause 1h** from the sidebar bell or System Tray right-click menu.
  - **Rich Tray Hover:** Hover the tray icon to see exact per-app unread counts (`Trelli — WhatsApp (2), Gmail (1)`).

---

## 6. Storage, Backups & Safe Cache Cleaning
All data lives **100% locally** in `%LOCALAPPDATA%\app.trelli.desktop\`:
- **Clear Cache (Keep Logins):** Open *Settings → Storage & Backup* to inspect your exact disk footprint and wipe Chromium caches (`Cache`, `Code Cache`, `GPUCache`, `CacheStorage`) with 1 click — **cookies and logins are never touched**.
- **Backup & Restore (Configuration Only):** Export your app configuration (services, groups, workspace presets, themes, layouts, link rules, and preferences) to a validated local `.json` file (max 2 MiB). **Cookies, logins, and WebView profiles are not included** in the JSON backup, and restoring a backup never deletes unrelated local login profiles.

---

## 7. Keyboard Shortcuts
| Shortcut | Action |
| :--- | :--- |
| `Ctrl + Alt + T` | Global Summon / Hide Trelli from anywhere in Windows |
| `Ctrl + K` | Quick Switcher (Command Palette) |
| `Ctrl + U` | Jump to Next Unread Service |
| `Ctrl + 1..9` | Switch directly to service 1–9 |
| `Middle-Click` | Put service to sleep / wake |
| `Ctrl + +` / `-` / `0` | Per-service Zoom In / Out / Reset |
| `Ctrl + R` | Reload active service |
| `Ctrl + N` | Add a new service |
| `Ctrl + ,` | Open Settings |
| `Esc` | Close active modal or menu |
