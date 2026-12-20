# StreamPhone Ultimate — Build & Testing Report

**Branch:** `streamphone-ultimate` (original `main` untouched)
**Base Commit:** `93cb7d2` (`opdev-271/StreamPhone` v1.5.1)

## 1. Automated Verification Completed Locally

| Check | Command | Result |
|---|---|---|
| Baseline UI dependencies & build | `cd ui; npm ci; npm run check; npm run build` | **PASS** (0 errors, 0 warnings) |
| Upgraded UI TypeScript & Svelte 5 check | `cd ui; npm run check` | **PASS** (`svelte-check found 0 errors and 0 warnings`) |
| Upgraded UI Production Bundle | `cd ui; npm run build` | **PASS** (`vite build` succeeded; `ui/dist` ready for `rust-embed`) |
| Default Config JSON validity | `crates/agent/default-config.json` | **PASS** (valid JSON; original backed up at `crates/agent/default-config.original.backup.json`) |

## 2. Environment Toolchain Limitations (Not Installed on Host Machine)

The following native build toolchains were checked and are **not installed** on this Windows host, so native binary compilation and on-device runtime tests could not be executed locally:

| Artifact | Required Toolchain | Host Status |
|---|---|---|
| `streamphone-agent.exe` & `cargo test` | Rust (`rustc`, `cargo`) + MSVC C++ Build Tools | Not installed |
| Windows NSIS Installer (`*-setup.exe`) | Rust + Tauri CLI + NSIS | Not installed |
| Android Release APK (`app-release.apk`) | JDK 11+ (`java`) + Android SDK (compileSdk 37) | Not installed |
| Live USB / Wi-Fi / Hardware Integration Tests | Physical Windows agent + Android device/emulator | Pending native build |

> **Important:** Per project accuracy standards, runtime integrations (live NVIDIA/AMD/Intel sensors, SMTC session switching, TLS handshake on Android WebView, Discord, Claude Code, Codex, Ollama, LM Studio) have been implemented against documented Win32/Android/WebSocket APIs, and **must be runtime-tested** once Rust and Android SDK are installed or built via GitHub Actions (`.github/workflows/build.yml`).
