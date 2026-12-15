# Troubleshooting & FAQ

## Windows SmartScreen says "Windows protected your PC"
Trelli is a free, open-source app without a paid commercial code-signing certificate yet.
1. Click **More info**.
2. Click **Run anyway**.
You can inspect every line of source code and the automated GitHub Actions build workflow in `.github/workflows/release.yml`.

## Will updating Trelli log me out of WhatsApp, Gmail, or Messenger?
**No.** All sessions live in `%LOCALAPPDATA%\app.trelli.desktop\profiles\`, which is completely separate from the `.exe` binary and preserved across every update.

## My disk usage in `%LOCALAPPDATA%` grew over time
Web apps like WhatsApp, Slack, and Gmail cache media locally inside Chromium.
Open **Settings → Storage & Backup** and click **Clear Cache (Keep Logins)** — this deletes only cache directories (`Cache`, `Code Cache`, `GPUCache`, `CacheStorage`) while leaving your cookies and logins 100% untouched.

## Google Passkey login opened my external browser once
Google Passkey redirects back to `mail.google.com/?...` after phone confirmation. Trelli automatically keeps same-domain Google callbacks inside the webview (`v0.6.0+`). If a login tab ever stalls after passkey approval, press **`Ctrl + R`** once to complete the redirect.

## How do I get the lowest possible RAM on an 8 GB laptop?
1. Open **Settings → General → Performance & RAM Engine**.
2. Enable **Eco / Ultra-Low RAM Mode** (restarts without the ~250 MiB Chromium GPU process).
3. Enable **Lazy Startup (Wake on Click)**.
4. Set **Glass blur intensity → Off** in *Settings → Appearance*.

## Microphone / Camera not detected during calls
1. Ensure **Allow Microphone, Camera & Call Notifications** is enabled in *Settings → General*.
2. Open **Settings → Audio & Video**, click **Refresh Devices**, pick your headset/mic/webcam, and verify with **Test Mic** and **Test Camera**.
3. Check Windows *Settings → Privacy & security → Microphone / Camera* to ensure desktop apps are allowed.

## Found a Bug or Want a Feature?
Open an issue on GitHub: https://github.com/theblaydrunner/trelli/issues
