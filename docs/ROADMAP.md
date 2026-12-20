# StreamPhone Ultimate — Architecture Audit & Development Roadmap

Based on `opdev-271/StreamPhone` v1.5.1 (MIT License preserved).
Development branch: `streamphone-ultimate` (`main` remains untouched).

## 1. Existing Architecture Audit

| Component | Path | Tech Stack | Role |
|---|---|---|---|
| Windows Agent | `crates/agent` | Rust, Axum 0.8, Tokio, `sysinfo`, `windows` 0.58 | Serves embedded UI (`:47800`), local-only Editor API (`:47801`), WebSocket hub, Win32 actions, SMTC media, pairing, UDP discovery, ADB reverse, Discord/AI/Ollama/LM Studio integrations. |
| Desktop App | `crates/app` | Tauri v2, NSIS | Wraps the agent in a desktop window, system tray icon, autostart, single-instance guard, and Windows installer. |
| Dashboard & Editor UI | `ui` | Svelte 5, TypeScript, Vite 8, Lucide, Simple Icons | Dual-entry SPA (`index.html` for phone dashboard, `editor.html` for PC editor). Embedded into `streamphone-agent` via `rust-embed`. |
| Android App | `android` | Java 11, Android WebView, ZXing | Fullscreen immersive WebView host with wake-lock, USB/Wi-Fi auto-discovery, QR pairing, volume-key paging, and update checker. |

## 2. Identified Limitations & Gaps

1. **System Monitoring (`providers.rs`, `System.svelte`)**: Only reports CPU %, RAM used/total, and net rx/tx. Missing CPU temperature, GPU usage/temp/VRAM, disk usage, battery/charging, network status, uptime, configurable refresh interval, and expandable detail view.
2. **Media Control (`platform/windows.rs`, `Media.svelte`)**: Only reads `GetCurrentSession()`. Cannot list or switch between multiple Windows SMTC media sessions (Spotify, Chrome, Edge, YouTube Music) or seek. No mic mute toggle.
3. **Application Launcher & Windows Controls (`actions.rs`, `platform/windows.rs`)**: No Windows Start Menu app discovery, no close/switch running app actions, no multi-action macros, no Sleep/Restart/Shutdown with confirmation, no virtual desktop switching, no per-button confirmation flag.
4. **No On-Device Visual Editor**: Editing is restricted to `http://localhost:47801/` on Windows. Android users cannot drag, resize, add/remove widgets, edit buttons, switch profiles, or customize themes directly on the touchscreen.
5. **No Independent Profiles**: Pages exist, but there is no profile system (General PC, Gaming, Music, Streaming, Productivity, Video Editing, Coding + unlimited custom + JSON import/export).
6. **Unencrypted Wi-Fi Transport (`server.rs`, `pairing.rs`, `MainActivity.java`)**: LAN connections use plain HTTP/WS. Needs authenticated TLS (HTTPS/WSS) with pinned certificate fingerprints, replay protection, and device management diagnostics.
7. **Default Dashboard & Themes**: Needs AMOLED Black, Futuristic Glassmorphism, Windows Dark, RGB Gaming, and Minimal presets while preserving all 30 existing themes.

## 3. Implementation Roadmap

- **Stage 1 (Backend Telemetry, Media & Controls)**: Expand `protocol.rs`, `providers.rs`, `platform/windows.rs`, `actions.rs`, and `editor.rs` with real hardware telemetry (CPU temp, NVIDIA/AMD/Intel GPU, disks, battery, uptime), multi-session SMTC media switching + seek, mic mute, power/desktop/app-switch/app-close/macro actions, and Windows Start Menu app discovery.
- **Stage 2 (Wireless TLS & Security)**: Add persistent self-signed TLS cert generation (`rcgen` + `tokio-rustls`) for LAN Wi-Fi listeners, SHA-256 fingerprint pinning in QR codes & Android `MainActivity.java`, replay protection in `pairing.rs`, and connection diagnostics.
- **Stage 3 (Premium UI, Themes & Widgets)**: Add AMOLED Black / Glassmorphism / Windows Dark / RGB Gaming / Minimal themes, upgrade Clock, Media (session picker + seek + mic mute), System (circular gauges + GPU + battery + disk + expandable detail modal), and Deck (confirmation prompts + folders + app icons).
- **Stage 4 (Android Drag-and-Drop Visual Editor & Profiles)**: Build touch-friendly on-device visual editor (`TouchEditor.svelte`) with long-press entry, drag/resize (grid + freeform), widget library, searchable Windows app picker, button/style editor, page manager, theme customizer, and 7 built-in + unlimited custom profiles with JSON import/export synced to Windows.
- **Stage 5 (Build, Verification & Deliverables)**: Run `svelte-check`, `vite build`, Rust tests/builds (where toolchain permits), and produce complete documentation, changelog, and testing report.
