# StreamPhone Ultimate — Documentation & Setup Guide

Built on top of [`opdev-271/StreamPhone`](https://github.com/opdev-271/StreamPhone) (MIT License preserved).

## 1. Key Upgrades in StreamPhone Ultimate

- **Premium AMOLED & Glassmorphism Dashboard UI**:
  - New built-in themes: `ultimate` (default AMOLED + frosted glass + luminous cyan/violet rim), `amoled`, `windows-dark`, `rgb-gaming`, and `minimal` — alongside all 30 original StreamPhone themes (`cyberpunk`, `neon`, `glass`, `midnight`, `sakura`, etc.).
  - Default layout: Large Digital Clock (top-left), Advanced Media Center (top-center), Compact System Monitor (top-right), Customizable App Launcher Deck (bottom).
- **Real-Time Windows Monitoring (`System.svelte` + `providers.rs` + `platform/windows.rs`)**:
  - CPU usage & real CPU temperature (when exposed by hardware sensors), RAM used/available/total, GPU usage/temperature/VRAM (via NVIDIA `nvidia-smi`; gracefully reports N/A when unavailable — never fabricates data), Download/Upload speeds, Network adapter status, Disk usage bars, Battery % & charging status (`GetSystemPowerStatus`), System Uptime.
  - Tap the System card to open the **Detailed Monitoring Modal** with configurable refresh intervals (`500ms`, `1s`, `2s`, `5s`).
- **Advanced Media Center (`Media.svelte` + Windows SMTC)**:
  - Lists all active Windows SMTC media sessions (Spotify, Chrome, Edge, YouTube Music, VLC, etc.) with tappable session selector pills.
  - Interactive seek bar, album artwork with blurred backdrop, title/artist/album/status, volume slider, speaker mute, and **microphone mute** toggle.
- **Advanced Application Launcher & Windows Controls**:
  - Built-in Windows Start Menu & installed app discovery (`ListApps` / `GET /api/apps`) — pick apps from a searchable list without typing `.exe` paths.
  - Actions: Launch app/URL/folder, Close running app (protected system processes blocked), Switch to running app window, Keyboard shortcuts, Multi-action macros, Volume Up/Down, Speaker Mute, Mic Mute, Screenshot, Virtual Desktop Prev/Next, Task Manager, Settings, Lock, Sleep, Restart, Shutdown.
  - Mandatory confirmation dialog on dangerous actions (`system.shutdown`, `system.restart`, or any button with `confirm: true`), plus nested button folders.
- **On-Device Android Drag-and-Drop Visual Editor (`TouchEditor.svelte`)**:
  - **Long-press** (650ms) anywhere on the dashboard (or tap the subtle edit pencil in the bottom-right) to enter Edit Mode.
  - Drag & resize widgets with live preview in either **Snap Grid** or **Freeform** positioning.
  - Widget Library, Widget Inspector (opacity, border radius, border, accent), Deck Button Editor + Windows App Discovery picker, Page Manager (add/rename/delete/categories), Theme Studio, and automatic sync to Windows.
- **Independent Dashboard Profiles (`profiles.ts`)**:
  - 7 built-in profiles: **General PC**, **Gaming**, **Music**, **Streaming**, **Productivity**, **Video Editing**, **Coding** + unlimited custom profiles + JSON Export/Import.
- **Authenticated Wireless TLS & Security (`tls.rs`, `pairing.rs`, `MainActivity.java`)**:
  - LAN Wi-Fi connections now use persistent self-signed TLS (`https://` / `wss://`) with SHA-256 certificate fingerprint pinning in QR codes (`#pair=CODE&fp=SHA256`) and UDP discovery.
  - Nonce replay protection and device `lastSeen` / `lastIp` tracking.
  - Local editor (`:47801`) and AI hook endpoints remain bound strictly to `127.0.0.1` / `[::1]`.

## 2. Pairing & Setup Instructions

### Windows Companion
1. Build and run the Windows companion (`StreamPhone_x.y.z_x64-setup.exe` or `cargo run -p streamphone-agent`).
2. Open the **Connection** tab in the desktop window and ensure **Allow Wi-Fi** is enabled.
3. If prompted by Windows Firewall, click **Allow in the firewall**.

### Android App
1. Install the Android APK (`StreamPhone-ultimate.apk`) on Android 8+.
2. **QR Pairing (Recommended)**: Tap **Scan QR code** in the Android app and scan the QR code shown on Windows. The app pins the PC's TLS SHA-256 fingerprint and pairs securely over HTTPS/WSS.
3. **Auto-Discovery**: Ensure both devices are on the same LAN/Wi-Fi. Tap your PC's name (marked with 🔒 when TLS is active) and click **Yes** on the Windows confirmation prompt.
4. **USB Mode**: Enable USB Debugging on Android, connect via USB cable with `adb` present, and StreamPhone connects automatically over `localhost:47800`.

## 3. Building From Source

### Prerequisites
- **Node.js 22+** (already installed)
- **Rust stable + MSVC Build Tools** (for `streamphone-agent.exe` and Tauri Windows installer)
- **JDK 11+ & Android SDK (API 37)** (for Android `.apk`)

### Build Commands
```powershell
# 1. Build the embedded Svelte 5 UI
cd ui
npm ci
npm run check
npm run build
cd ..

# 2. Test & build the Windows Rust agent
cargo test -p streamphone-agent
cargo build --release -p streamphone-agent

# 3. Build the Windows Tauri desktop app & NSIS installer
New-Item -ItemType Directory -Force crates/app/bin | Out-Null
Copy-Item target/release/streamphone-agent.exe crates/app/bin/streamphone-agent-x86_64-pc-windows-msvc.exe
cd crates/app
npx --yes @tauri-apps/cli@2 build
cd ..\..

# 4. Build the signed Android release APK
cd android
./gradlew assembleRelease
```
