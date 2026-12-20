# StreamPhone Ultimate

> A premium, ultra-lightweight (**19.0 MB RAM & 0.6% CPU when running in the background only**), fully customizable **Android Stream Deck & Wireless Control Center for Windows 10/11**.
>
> Built on top of [`opdev-271/StreamPhone`](https://github.com/opdev-271/StreamPhone) (MIT License preserved), enhanced with PhoneBox-inspired sparkline charts, real-time WASAPI audio visualization, automatic Windows messaging notifications, quick system toggles, a Running Apps Taskbar, on-device drag-and-drop editing, and authenticated TLS over Wi-Fi.

![StreamPhone Ultimate — Main Dashboard on Android](image/Screenshot_20261220-153241.png)

---

## Screenshots

### Real Android Phone Views

| Media & Live WASAPI Audio Visualizer | Coding & Dev Control Deck |
|---|---|
| ![Media and Live WASAPI Audio Visualizer](image/Screenshot_20261220-153248.png) | ![Coding Deck with AI Sessions and Processes](image/Screenshot_20261220-153252.png) |
| Real-time Windows WASAPI loopback spectrum bars + smooth waveform (`BOTH` / `BARS` / `WAVE` / `GLOW`) | Terminal, VS Code, AI Sessions, live CPU/GPU/RAM/Network sparklines, and Processes (`streamphone` at just **28 MB RAM**) |

### Windows Desktop Editor & Themes

| Visual Layout Editor & Widget Library | Midnight AMOLED Theme |
|---|---|
| ![Windows Layout Editor](image/editor-layout.jpg) | ![Midnight Theme](image/theme-midnight.jpg) |
| Drag-and-drop layout editor with live phone preview and 20+ widgets | Clean AMOLED dark dashboard with live weather, media, and sparkline charts |

| Cyberpunk | CRT Terminal | City Pop |
|---|---|---|
| ![Cyberpunk Theme](image/theme-cyberpunk.jpg) | ![CRT Theme](image/theme-crt.jpg) | ![City Pop Theme](image/theme-citypop.jpg) |

---

## Key Features

### PhoneBox-Style Telemetry & Sparkline Charts
- **CPU · GPU · RAM · Network (`metrics`)**: Live rolling 60-sample SVG area sparkline charts with CPU usage & temperature, NVIDIA GPU usage / temperature / VRAM / board power (watts), RAM used/total, and Network down/up speed & latency.
- **Top CPU & Top RAM Apps (`top-cpu`, `top-ram`)**: Real-time resource-ranked Windows apps with one-tap **Switch** or **Close**.
- **Dedicated System Widgets**: **Battery Monitor** (charge %, AC/charging, estimated remaining time), **PC Uptime**, **Fan Speed Monitor** (NVIDIA / LibreHardwareMonitor / WMI), **Internet Latency Monitor** (live ping, jitter, packet loss, quality), **Wi-Fi Signal Monitor** (SSID, signal %, Rx/Tx Mbps, channel), and **Weather** (Open-Meteo).
- **Zero Fabricated Data**: Gracefully displays `N/A` or unavailable states when hardware sensors aren't exposed by drivers.

### Real-Time Audio Visualizer & Advanced Media Center
- **WASAPI Loopback Audio Visualizer (`visualizer`)**: Captures live Windows audio output (`AUDCLNT_STREAMFLAGS_LOOPBACK`) only while visible (0% CPU idle), supporting 4 visual modes (`BOTH`, `BARS`, `WAVE`, `GLOW`) and adjustable gain.
- **Music Player (`media`)**: Album artwork with blurred backdrop, song title, artist, album, seekable progress bar, volume slider, speaker & microphone mute, integrated live spectrum strip, and **Windows SMTC session switching** (Spotify, YouTube Music, Chrome, Edge, VLC, etc.).

### Running Apps Taskbar & Quick System Controls
- **Running Apps Taskbar (`taskbar`)**: Shows live visible Windows taskbar apps with matched crisp brand icons — tap any app to **open, focus, swap, or minimize** (exact Windows Taskbar behavior), or close gracefully.
- **Quick Controls (`controls`)**: Live-state toggle buttons for **Wi-Fi**, **Bluetooth**, **Do Not Disturb**, **Display Brightness**, Speaker/Mic Mute, Lock, and Sleep (with confirmation).
- **Prebuilt Quick-Add Buttons**: One-tap presets for **Play/Pause**, **Next**, **Previous**, **Chrome**, **Claude**, **Antigravity**, **Gemini**, **ChatGPT**, **VS Code**, **Edge**, **Discord**, **Spotify**, **YouTube Music**, **Slack**, **Teams**, **WhatsApp**, **Steam**, **OBS**, **Wi-Fi**, **Bluetooth**, and more.

### Automatic Messaging Notifications & Phone Sound Notificator
- **Notifications Hub (`notifications`)**: Automatically captures live Windows desktop notifications from messaging & mail apps (**Microsoft Teams, Slack, Discord, Messenger, WhatsApp, Telegram, Signal, Zoom, Outlook**, etc.) with unread counts, `All`/`Messaging` filters, mark-read, and dismiss.
- **Phone Sound Notificator (`notificator`)**: Offline Web Audio API synthesized chimes (**Chime, Cyber, Bell, Alert, Alarm**) + haptic vibration when system thresholds cross (CPU/RAM/GPU temp/ping/battery) or when PC notifications arrive (`POST http://127.0.0.1:47801/api/notify`).

### On-Device Android Editor, Page Planner & Profiles
- **Android Drag-and-Drop Visual Editor**: Long-press anywhere on the dashboard (or tap the bottom-right edit pencil) to drag, resize (Snap Grid or Freeform), add/duplicate/delete widgets, customize themes, pick icons from a **visual SVG icon grid**, and auto-sync changes to Windows.
- **Page-Creation Planner & Reset Pages**: Browse 20+ pre-built templates with proportional previews, rescale grids (`12×6`, `18×9`, `24×12`), or click **Reset Pages** anytime.
- **Dashboard Profiles**: 8 built-in profiles (**PhoneBox**, **General PC**, **Gaming**, **Music**, **Streaming**, **Productivity**, **Video Editing**, **Coding**) + unlimited custom profiles + JSON import/export.

### Lightweight & Secure by Design
- **Ultra-Low Background RAM (19.0 MB when running in the background only)**: Closing the Windows editor window destroys Edge WebView2 processes instead of keeping them hidden in RAM, unifies the Tokio runtime, trims working set memory, and includes **"Open Editor in Browser (Low RAM)"** in the system tray menu.

![Task Manager — StreamPhone running in the background only at 19.0 MB RAM and 0.6% CPU](image/ram-background-19mb.png)

- **Authenticated Wireless TLS**: LAN Wi-Fi connections use persistent self-signed TLS (`https://` / `wss://`) with SHA-256 certificate fingerprint pinning in QR codes & Android WebView, plus HMAC nonce replay protection.

---

## Setup & Pairing

### 1. Windows PC (Windows 10/11)
1. Run the Windows installer (`StreamPhone_1.5.1_x64-setup.exe`) — or run `cargo run -p streamphone-agent`.
2. Allow the Windows Firewall prompt so your phone can reach your PC on the local network.
3. Open the **Connection** tab and ensure **Allow Wi-Fi** is **ON**.

### 2. Android Phone (Android 8+)
1. Install `app-release.apk` on your Android phone.
2. Connect both devices to the **same Wi-Fi router** (or connect via USB cable with USB Debugging + `adb`).
3. Open **StreamPhone** on Android and tap **Scan QR code** (scans the PC's QR code with pinned TLS fingerprint) — or tap your PC's name under auto-discovery and click **Yes** on Windows.

---

## Building From Source

### Prerequisites
- **Node.js 22+**
- **Rust stable** + **Visual Studio C++ Build Tools**
- **JDK 11+ & Android SDK (API 37)** *(for Android APK)*

```powershell
# 1. Type-check, test, and build the Svelte 5 UI
cd ui
npm ci
npm run check
npm test
npm run build
cd ..

# 2. Run Rust unit tests and build the Windows agent
cargo test -p streamphone-agent
cargo build --release -p streamphone-agent

# 3. Build the Windows desktop app & NSIS installer
New-Item -ItemType Directory -Force crates/app/bin | Out-Null
Copy-Item target/release/streamphone-agent.exe crates/app/bin/streamphone-agent-x86_64-pc-windows-msvc.exe -Force
cd crates/app
npx --yes @tauri-apps/cli@2 build
cd ..\..

# 4. Build the Android release APK
cd android
.\gradlew.bat assembleRelease
```

---

## Attribution & License

StreamPhone Ultimate is built upon [`opdev-271/StreamPhone`](https://github.com/opdev-271/StreamPhone) and preserves the original [MIT License](LICENSE). Dashboard chart & layout design drew inspiration from [`ersinkoc/phonebox`](https://github.com/ersinkoc/phonebox).
