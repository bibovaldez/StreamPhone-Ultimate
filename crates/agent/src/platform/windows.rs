//! Windows 10+ implementation (media sessions need Windows 10 1809 or newer).

use std::collections::HashSet;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{anyhow, bail, Result};
use windows::core::{w, HSTRING, PCWSTR};
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession as Session,
    GlobalSystemMediaTransportControlsSessionManager as SessionManager,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus as PlaybackStatus,
};
use windows::Storage::Streams::DataReader;
use windows::Win32::Foundation::{BOOL, HWND, LPARAM, WPARAM};
use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::{eCapture, eCommunications, eMultimedia, eRender, IMMDeviceEnumerator, MMDeviceEnumerator};
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_MULTITHREADED};
use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
use windows::Win32::System::Shutdown::LockWorkStation;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYBD_EVENT_FLAGS, KEYEVENTF_KEYUP, VIRTUAL_KEY,
};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetWindowTextW, IsIconic, IsWindowVisible, MessageBoxW, PostMessageW, SetForegroundWindow, ShowWindow,
    HWND_BROADCAST, IDYES, MB_DEFBUTTON2, MB_ICONQUESTION, MB_SETFOREGROUND, MB_TOPMOST, MB_YESNO, SC_MONITORPOWER,
    SW_HIDE, SW_RESTORE, SW_SHOWNORMAL, WM_SYSCOMMAND,
};

use super::{expand_env, MediaCmd};
use crate::protocol::{BatteryStats, DiscoveredApp, FanReading, GpuStats, MediaNow, MediaSessionInfo, Volume, WifiStats};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// User-selected Windows media session AUMID (empty = follow system current session).
static SELECTED_MEDIA_APP: Mutex<Option<String>> = Mutex::new(None);

/// Protected processes that `app.close` must never terminate.
const PROTECTED_APPS: &[&str] = &[
    "system", "registry", "idle", "smss.exe", "csrss.exe", "wininit.exe", "winlogon.exe", "services.exe",
    "lsass.exe", "svchost.exe", "dwm.exe", "explorer.exe", "streamphone.exe", "streamphone-agent.exe",
];

/// Blocking-pool threads are reused, so this is called at the top of every
/// entry point; repeated calls on the same thread are harmless.
fn com_init() {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }
}

// ---------------------------------------------------------------- media

pub fn friendly_app_name(aumid: &str) -> String {
    let lower = aumid.to_ascii_lowercase();
    if lower.contains("spotify") {
        return "Spotify".to_owned();
    }
    if lower.contains("chrome") {
        return "Chrome".to_owned();
    }
    if lower.contains("msedge") || lower.contains("edge") {
        return "Edge".to_owned();
    }
    if lower.contains("firefox") {
        return "Firefox".to_owned();
    }
    if lower.contains("brave") {
        return "Brave".to_owned();
    }
    if lower.contains("opera") {
        return "Opera".to_owned();
    }
    if lower.contains("vlc") {
        return "VLC".to_owned();
    }
    if lower.contains("foobar") {
        return "foobar2000".to_owned();
    }
    if lower.contains("itunes") || lower.contains("applemusic") {
        return "Apple Music".to_owned();
    }
    if lower.contains("zunemusic") || lower.contains("mediaplayer") {
        return "Media Player".to_owned();
    }
    if lower.contains("ytmusic") || lower.contains("youtube") {
        return "YouTube Music".to_owned();
    }
    let trimmed = aumid.rsplit(['\\', '/', '!']).next().unwrap_or(aumid);
    trimmed.strip_suffix(".exe").or_else(|| trimmed.strip_suffix(".EXE")).unwrap_or(trimmed).to_owned()
}

pub fn media_select_session(app: &str) -> Result<()> {
    let mut guard = SELECTED_MEDIA_APP.lock().unwrap();
    if app.trim().is_empty() {
        *guard = None;
    } else {
        *guard = Some(app.trim().to_owned());
    }
    Ok(())
}

fn session_manager() -> Result<SessionManager> {
    com_init();
    Ok(SessionManager::RequestAsync()?.get()?)
}

fn active_session(manager: &SessionManager) -> Option<Session> {
    let wanted = SELECTED_MEDIA_APP.lock().unwrap().clone();
    if let Some(ref wanted_app) = wanted {
        if let Ok(list) = manager.GetSessions() {
            let count = list.Size().unwrap_or(0);
            for i in 0..count {
                if let Ok(s) = list.GetAt(i) {
                    if s.SourceAppUserModelId().map(|id| id.to_string()).unwrap_or_default() == *wanted_app {
                        return Some(s);
                    }
                }
            }
        }
    }
    manager.GetCurrentSession().ok()
}

/// 100 ns ticks since 1601-01-01, the unit of `DateTime::UniversalTime`.
fn now_ticks() -> i64 {
    const UNIX_EPOCH_TICKS: i64 = 116_444_736_000_000_000;
    let unix = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    UNIX_EPOCH_TICKS + (unix.as_nanos() / 100) as i64
}

pub fn media_now() -> Result<Option<MediaNow>> {
    let manager = session_manager()?;
    let Some(session) = active_session(&manager) else {
        return Ok(None);
    };
    let active_app = session.SourceAppUserModelId()?.to_string();

    // Collect all open Windows SMTC media sessions so the user can switch apps.
    let mut sessions = Vec::new();
    if let Ok(list) = manager.GetSessions() {
        let count = list.Size().unwrap_or(0);
        for i in 0..count {
            if let Ok(s) = list.GetAt(i) {
                let app_id = s.SourceAppUserModelId().map(|id| id.to_string()).unwrap_or_default();
                if app_id.is_empty() {
                    continue;
                }
                let s_playing = s
                    .GetPlaybackInfo()
                    .and_then(|p| p.PlaybackStatus())
                    .map(|st| st == PlaybackStatus::Playing)
                    .unwrap_or(false);
                let s_title = s
                    .TryGetMediaPropertiesAsync()
                    .ok()
                    .and_then(|op| op.get().ok())
                    .and_then(|p| p.Title().ok())
                    .map(|t| t.to_string())
                    .unwrap_or_default();
                sessions.push(MediaSessionInfo {
                    name: friendly_app_name(&app_id),
                    active: app_id == active_app,
                    app: app_id,
                    title: s_title,
                    playing: s_playing,
                });
            }
        }
    }

    let props = session.TryGetMediaPropertiesAsync()?.get()?;
    let playback_status = session.GetPlaybackInfo()?.PlaybackStatus()?;
    let playing = playback_status == PlaybackStatus::Playing;
    let status = if playing {
        "playing"
    } else if playback_status == PlaybackStatus::Paused {
        "paused"
    } else {
        "stopped"
    }
    .to_owned();

    let timeline = session.GetTimelineProperties()?;
    let duration = (timeline.EndTime()?.Duration - timeline.StartTime()?.Duration).max(0);
    let mut position = timeline.Position()?.Duration;
    // Apps report the position only now and then; extrapolate while playing.
    let updated = timeline.LastUpdatedTime()?.UniversalTime;
    if playing && updated > 0 {
        position += (now_ticks() - updated).max(0);
    }
    if duration > 0 {
        position = position.clamp(0, duration);
    }

    Ok(Some(MediaNow {
        title: props.Title()?.to_string(),
        artist: props.Artist()?.to_string(),
        album: props.AlbumTitle()?.to_string(),
        app_name: friendly_app_name(&active_app),
        app: active_app,
        status,
        playing,
        position_ms: (position.max(0) / 10_000) as u64,
        duration_ms: (duration / 10_000) as u64,
        art: None,
        sessions,
    }))
}

/// Cover image of the current track (JPEG or PNG bytes), if the app provides one.
pub fn media_art() -> Result<Option<Vec<u8>>> {
    let manager = session_manager()?;
    let Some(session) = active_session(&manager) else {
        return Ok(None);
    };
    let props = session.TryGetMediaPropertiesAsync()?.get()?;
    let Ok(thumbnail) = props.Thumbnail() else {
        return Ok(None);
    };
    let stream = thumbnail.OpenReadAsync()?.get()?;
    let size = stream.Size()? as u32;
    if size == 0 || size > 8 * 1024 * 1024 {
        return Ok(None);
    }
    let reader = DataReader::CreateDataReader(&stream)?;
    reader.LoadAsync(size)?.get()?;
    let mut bytes = vec![0u8; size as usize];
    reader.ReadBytes(&mut bytes)?;
    Ok(Some(bytes))
}

pub fn media_command(cmd: MediaCmd) -> Result<()> {
    if let Ok(manager) = session_manager() {
        if let Some(session) = active_session(&manager) {
            let accepted = match cmd {
                MediaCmd::PlayPause => session.TryTogglePlayPauseAsync()?.get()?,
                MediaCmd::Next => session.TrySkipNextAsync()?.get()?,
                MediaCmd::Prev => session.TrySkipPreviousAsync()?.get()?,
            };
            if accepted {
                return Ok(());
            }
        }
    }
    // No session, or the app refused: fall back to the keyboard media keys.
    send_keys(match cmd {
        MediaCmd::PlayPause => "mediaplay",
        MediaCmd::Next => "medianext",
        MediaCmd::Prev => "mediaprev",
    })
}

pub fn media_seek(position_ms: u64) -> Result<()> {
    let manager = session_manager()?;
    let Some(session) = active_session(&manager) else {
        bail!("no active media session");
    };
    let ticks = (position_ms as i64).saturating_mul(10_000);
    let _ = session.TryChangePlaybackPositionAsync(ticks)?.get()?;
    Ok(())
}

// ---------------------------------------------------------------- audio

fn endpoint() -> Result<IAudioEndpointVolume> {
    com_init();
    unsafe {
        let devices: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let device = devices.GetDefaultAudioEndpoint(eRender, eMultimedia)?;
        Ok(device.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None)?)
    }
}

fn mic_endpoint() -> Result<IAudioEndpointVolume> {
    com_init();
    unsafe {
        let devices: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let device = devices
            .GetDefaultAudioEndpoint(eCapture, eCommunications)
            .or_else(|_| devices.GetDefaultAudioEndpoint(eCapture, eMultimedia))?;
        Ok(device.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None)?)
    }
}

pub fn volume() -> Result<Volume> {
    let endpoint = endpoint()?;
    let mic_muted = mic_endpoint().ok().and_then(|mic| unsafe { mic.GetMute().ok().map(|b| b.as_bool()) });
    unsafe {
        Ok(Volume {
            level: (endpoint.GetMasterVolumeLevelScalar()? * 100.0).round() / 100.0,
            muted: endpoint.GetMute()?.as_bool(),
            mic_muted,
        })
    }
}

pub fn set_volume(level: f32) -> Result<()> {
    if !level.is_finite() {
        bail!("invalid volume level");
    }
    let endpoint = endpoint()?;
    unsafe {
        endpoint.SetMasterVolumeLevelScalar(level.clamp(0.0, 1.0), std::ptr::null())?;
        if level > 0.0 && endpoint.GetMute()?.as_bool() {
            endpoint.SetMute(BOOL::from(false), std::ptr::null())?;
        }
    }
    Ok(())
}

pub fn adjust_volume(delta: f32) -> Result<()> {
    let current = volume()?.level;
    set_volume((current + delta).clamp(0.0, 1.0))
}

pub fn toggle_mute() -> Result<()> {
    let endpoint = endpoint()?;
    unsafe {
        let muted = endpoint.GetMute()?.as_bool();
        endpoint.SetMute(BOOL::from(!muted), std::ptr::null())?;
    }
    Ok(())
}

pub fn toggle_mic_mute() -> Result<()> {
    let mic = mic_endpoint().map_err(|_| anyhow!("no microphone endpoint available"))?;
    unsafe {
        let muted = mic.GetMute()?.as_bool();
        mic.SetMute(BOOL::from(!muted), std::ptr::null())?;
    }
    Ok(())
}

// ---------------------------------------------------------------- hardware sensors

/// Real battery state via Win32 `GetSystemPowerStatus`. Returns `None` on desktops with no battery.
pub fn battery_stats() -> Option<BatteryStats> {
    let mut status = SYSTEM_POWER_STATUS::default();
    unsafe {
        GetSystemPowerStatus(&mut status).ok()?;
    }
    // 128 = no system battery, 255 = unknown status
    if (status.BatteryFlag & 128) != 0 || status.BatteryLifePercent > 100 {
        return None;
    }
    Some(BatteryStats {
        percent: status.BatteryLifePercent,
        charging: (status.BatteryFlag & 8) != 0,
        ac_connected: status.ACLineStatus == 1,
        remaining_secs: (status.BatteryLifeTime != u32::MAX && status.BatteryLifeTime > 0).then_some(status.BatteryLifeTime),
    })
}

/// Real fan speed sensors: NVIDIA GPU fan % via `nvidia-smi`, plus LibreHardwareMonitor / OpenHardwareMonitor / Win32_Fan if exposed.
/// Never fabricates RPM values.
pub fn fan_stats() -> Vec<FanReading> {
    let mut fans = Vec::new();
    if let Ok(out) = Command::new("nvidia-smi")
        .args(["--query-gpu=name,fan.speed", "--format=csv,noheader,nounits"])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
    {
        if out.status.success() {
            let text = String::from_utf8_lossy(&out.stdout);
            for line in text.lines() {
                let parts: Vec<&str> = line.split(',').map(|s| s.trim()).collect();
                if parts.len() >= 2 {
                    if let Ok(pct) = parts[1].parse::<u8>() {
                        fans.push(FanReading {
                            name: format!("{} Fan", parts[0]),
                            rpm: None,
                            pct: Some(pct.min(100)),
                            source: "NVIDIA".to_owned(),
                        });
                    }
                }
            }
        }
    }

    // Check LibreHardwareMonitor / OpenHardwareMonitor WMI namespaces (if installed) and Win32_Fan.
    let ps_script = concat!(
        "$out = @(); ",
        "foreach ($ns in @('root/LibreHardwareMonitor','root/OpenHardwareMonitor')) { ",
        "  try { ",
        "    Get-CimInstance -Namespace $ns -ClassName Sensor -Filter \"SensorType='Fan'\" -ErrorAction Stop | ForEach-Object { ",
        "      if ($_.Value -ne $null) { $out += \"$($_.Name)|$([int]$_.Value)|$ns\" } ",
        "    } ",
        "  } catch {} ",
        "}; ",
        "if ($out.Count -eq 0) { ",
        "  try { ",
        "    Get-CimInstance -ClassName Win32_Fan -ErrorAction Stop | ForEach-Object { ",
        "      if ($_.DesiredSpeed -gt 0) { $out += \"$($_.Name)|$($_.DesiredSpeed)|WMI\" } ",
        "    } ",
        "  } catch {} ",
        "}; ",
        "$out -join \"`n\""
    );
    if let Ok(out) = Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command", ps_script])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
    {
        if out.status.success() {
            let text = String::from_utf8_lossy(&out.stdout);
            for line in text.lines() {
                let parts: Vec<&str> = line.split('|').map(|s| s.trim()).collect();
                if parts.len() >= 3 {
                    if let Ok(rpm) = parts[1].parse::<u32>() {
                        let source = if parts[2].contains("Libre") {
                            "LibreHardwareMonitor"
                        } else if parts[2].contains("Open") {
                            "OpenHardwareMonitor"
                        } else {
                            "WMI"
                        };
                        fans.push(FanReading {
                            name: parts[0].to_owned(),
                            rpm: Some(rpm),
                            pct: None,
                            source: source.to_owned(),
                        });
                    }
                }
            }
        }
    }
    fans
}

/// Real Windows Wi-Fi interface stats parsed from `netsh wlan show interfaces`.
pub fn wifi_stats() -> WifiStats {
    let empty = WifiStats {
        connected: false,
        adapter: None,
        ssid: None,
        signal_pct: None,
        rx_mbps: None,
        tx_mbps: None,
        radio: None,
        channel: None,
        state: "disconnected".to_owned(),
    };
    let Ok(out) = Command::new("netsh")
        .args(["wlan", "show", "interfaces"])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
    else {
        return empty;
    };
    if !out.status.success() {
        return WifiStats { state: "unavailable".to_owned(), ..empty };
    }

    let text = String::from_utf8_lossy(&out.stdout);
    let mut stats = empty;
    for line in text.lines() {
        let Some((k, v)) = line.split_once(':') else { continue };
        let key = k.trim().to_ascii_lowercase();
        let val = v.trim();
        if val.is_empty() {
            continue;
        }
        if key == "name" && stats.adapter.is_none() {
            stats.adapter = Some(val.to_owned());
        } else if key == "state" {
            stats.state = val.to_ascii_lowercase();
            stats.connected = stats.state == "connected";
        } else if key == "ssid" && !key.contains("bssid") {
            stats.ssid = Some(val.to_owned());
        } else if key == "radio type" {
            stats.radio = Some(val.to_owned());
        } else if key == "channel" {
            stats.channel = Some(val.to_owned());
        } else if key.starts_with("receive rate") {
            stats.rx_mbps = val.split_whitespace().next().and_then(|n| n.parse::<f32>().ok());
        } else if key.starts_with("transmit rate") {
            stats.tx_mbps = val.split_whitespace().next().and_then(|n| n.parse::<f32>().ok());
        } else if key == "signal" {
            stats.signal_pct = val.trim_end_matches('%').trim().parse::<u8>().ok().map(|p| p.min(100));
        }
    }
    stats
}

/// Real GPU telemetry. Prefers `nvidia-smi` for NVIDIA GPUs (usage, temp, VRAM).
/// Never fabricates numbers; returns `None` for any unavailable sensor.
pub fn gpu_stats() -> Option<GpuStats> {
    if let Ok(out) = Command::new("nvidia-smi")
        .args([
            "--query-gpu=name,utilization.gpu,temperature.gpu,memory.used,memory.total",
            "--format=csv,noheader,nounits",
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
    {
        if out.status.success() {
            let text = String::from_utf8_lossy(&out.stdout);
            if let Some(line) = text.lines().next() {
                let parts: Vec<&str> = line.split(',').map(|s| s.trim()).collect();
                if parts.len() >= 5 {
                    return Some(GpuStats {
                        name: parts[0].to_owned(),
                        usage_pct: parts[1].parse::<f32>().ok(),
                        temp_c: parts[2].parse::<f32>().ok(),
                        mem_used_mb: parts[3].parse::<u64>().ok(),
                        mem_total_mb: parts[4].parse::<u64>().ok(),
                    });
                }
            }
        }
    }
    None
}

// ---------------------------------------------------------------- actions

/// Opens a program, document, URL or protocol link (`spotify:`, `ms-settings:`)
/// the same way the Run dialog would.
pub fn launch(target: &str, args: Option<&str>) -> Result<()> {
    let file = HSTRING::from(expand_env(target));
    let args = args.map(|a| HSTRING::from(expand_env(a)));
    let params = args.as_ref().map_or(PCWSTR::null(), |a| PCWSTR(a.as_ptr()));
    let result = unsafe { ShellExecuteW(HWND::default(), w!("open"), &file, params, PCWSTR::null(), SW_SHOWNORMAL) };
    // ShellExecute reports success as a value greater than 32.
    if result.0 as usize > 32 {
        Ok(())
    } else {
        Err(anyhow!("could not open \"{target}\" (code {})", result.0 as usize))
    }
}

/// Closes running processes matching `target` (executable or display name), protecting critical OS processes.
pub fn app_close(target: &str) -> Result<()> {
    let needle = target.trim().to_ascii_lowercase();
    if needle.is_empty() {
        bail!("empty target");
    }
    let exe_needle = if needle.ends_with(".exe") { needle.clone() } else { format!("{needle}.exe") };
    if PROTECTED_APPS.iter().any(|p| *p == needle || *p == exe_needle) {
        bail!("cannot close protected system process \"{target}\"");
    }
    let mut sys = sysinfo::System::new();
    sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
    let mut closed = 0usize;
    for process in sys.processes().values() {
        let name = process.name().to_string_lossy().to_ascii_lowercase();
        if name == needle || name == exe_needle {
            if process.kill() {
                closed += 1;
            }
        }
    }
    if closed == 0 {
        bail!("no running process matched \"{target}\"");
    }
    Ok(())
}

/// Brings a running application window whose title contains `target` to the foreground.
pub fn app_switch(target: &str) -> Result<()> {
    let needle = target.trim().to_ascii_lowercase();
    if needle.is_empty() {
        bail!("empty target");
    }
    struct Search {
        needle: String,
        found: Option<HWND>,
    }
    unsafe extern "system" fn callback(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let state = &mut *(lparam.0 as *mut Search);
        if !IsWindowVisible(hwnd).as_bool() {
            return BOOL::from(true);
        }
        let mut buf = [0u16; 256];
        let len = GetWindowTextW(hwnd, &mut buf);
        if len > 0 {
            let title = String::from_utf16_lossy(&buf[..len as usize]).to_ascii_lowercase();
            if title.contains(&state.needle) {
                state.found = Some(hwnd);
                return BOOL::from(false);
            }
        }
        BOOL::from(true)
    }

    let mut search = Search { needle, found: None };
    unsafe {
        let _ = EnumWindows(Some(callback), LPARAM(&mut search as *mut Search as isize));
        if let Some(hwnd) = search.found {
            if IsIconic(hwnd).as_bool() {
                let _ = ShowWindow(hwnd, SW_RESTORE);
            }
            let _ = SetForegroundWindow(hwnd);
            return Ok(());
        }
    }
    bail!("no open window matched \"{target}\"")
}

/// Scans Windows Start Menu folders for `.lnk` shortcuts and returns a deduplicated, sorted list.
pub fn discover_apps() -> Vec<DiscoveredApp> {
    let mut apps = Vec::new();
    let mut seen = HashSet::new();

    // Well-known quick targets so common apps are always easy to pick.
    for (name, target, category) in [
        ("File Explorer", "explorer.exe", "System"),
        ("Task Manager", "taskmgr.exe", "System"),
        ("Windows Settings", "ms-settings:", "System"),
        ("Windows Terminal", "wt.exe", "System"),
        ("Snipping Tool", "ms-screenclip:", "System"),
        ("Google Chrome", "chrome.exe", "Browser"),
        ("Microsoft Edge", "msedge.exe", "Browser"),
        ("Spotify", "spotify:", "Media"),
        ("Discord", "discord:", "Social"),
        ("Steam", "steam://open/main", "Gaming"),
        ("VS Code", "%LOCALAPPDATA%\\Programs\\Microsoft VS Code\\Code.exe", "Development"),
        ("OBS Studio", "obs64.exe", "Streaming"),
    ] {
        seen.insert(name.to_ascii_lowercase());
        apps.push(DiscoveredApp {
            name: name.to_owned(),
            target: target.to_owned(),
            category: category.to_owned(),
        });
    }

    let mut roots: Vec<PathBuf> = Vec::new();
    if let Ok(pd) = std::env::var("ProgramData") {
        roots.push(Path::new(&pd).join("Microsoft\\Windows\\Start Menu\\Programs"));
    }
    if let Ok(ad) = std::env::var("APPDATA") {
        roots.push(Path::new(&ad).join("Microsoft\\Windows\\Start Menu\\Programs"));
    }

    fn walk(dir: &Path, depth: usize, seen: &mut HashSet<String>, out: &mut Vec<DiscoveredApp>) {
        if depth > 3 || out.len() >= 250 {
            return;
        }
        let Ok(entries) = std::fs::read_dir(dir) else { return };
        for entry in entries.flatten() {
            if out.len() >= 250 {
                break;
            }
            let path = entry.path();
            if path.is_dir() {
                walk(&path, depth + 1, seen, out);
                continue;
            }
            let is_lnk = path.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("lnk"));
            if !is_lnk {
                continue;
            }
            let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else { continue };
            let lower = stem.to_ascii_lowercase();
            if lower.contains("uninstall") || lower.contains("readme") || lower.contains("help") {
                continue;
            }
            if seen.insert(lower) {
                out.push(DiscoveredApp {
                    name: stem.to_owned(),
                    target: path.to_string_lossy().into_owned(),
                    category: "Start Menu".to_owned(),
                });
            }
        }
    }

    for root in roots {
        walk(&root, 0, &mut seen, &mut apps);
    }
    apps.sort_by(|a, b| a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase()));
    apps
}

/// A yes/no question in front of everything else; "No" is the default, so a
/// stray Enter does not let anybody in. Blocks until it is answered.
pub fn confirm(title: &str, text: &str) -> bool {
    let (title, text) = (HSTRING::from(title), HSTRING::from(text));
    let style = MB_YESNO | MB_ICONQUESTION | MB_DEFBUTTON2 | MB_TOPMOST | MB_SETFOREGROUND;
    unsafe { MessageBoxW(HWND::default(), &text, &title, style) == IDYES }
}

/// The name of the firewall rule for the dashboard's port.
fn firewall_rule(port: u16) -> String {
    format!("StreamPhone {port}")
}

/// Whether our firewall rule for the port exists. Looking needs no rights.
pub fn firewall_open(port: u16) -> Option<bool> {
    let status = Command::new("netsh")
        .args(["advfirewall", "firewall", "show", "rule", &format!("name={}", firewall_rule(port))])
        .creation_flags(CREATE_NO_WINDOW)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .ok()?;
    Some(status.success())
}

/// Adds the rules: TCP (the dashboard) and UDP (phones looking for the PC) to
/// the dashboard's port, from private addresses only, on
/// every kind of network.
pub fn open_firewall(port: u16) -> Result<()> {
    let rule = |protocol: &str| {
        format!(
            "netsh advfirewall firewall add rule name=\"{}\" dir=in action=allow protocol={protocol} localport={port} remoteip=10.0.0.0/8,172.16.0.0/12,192.168.0.0/16 profile=any",
            firewall_rule(port)
        )
    };
    let args = HSTRING::from(format!("/c {} && {}", rule("TCP"), rule("UDP")));
    let result = unsafe { ShellExecuteW(HWND::default(), w!("runas"), w!("cmd.exe"), &args, PCWSTR::null(), SW_HIDE) };
    if result.0 as usize > 32 {
        Ok(())
    } else {
        Err(anyhow!("the firewall rule was not added (code {})", result.0 as usize))
    }
}

fn virtual_key(name: &str) -> Option<u16> {
    Some(match name {
        "ctrl" | "control" => 0x11,
        "shift" => 0x10,
        "alt" => 0x12,
        "win" | "super" | "meta" => 0x5B,
        "esc" | "escape" => 0x1B,
        "enter" | "return" => 0x0D,
        "tab" => 0x09,
        "space" => 0x20,
        "backspace" => 0x08,
        "delete" | "del" => 0x2E,
        "insert" => 0x2D,
        "home" => 0x24,
        "end" => 0x23,
        "pageup" => 0x21,
        "pagedown" => 0x22,
        "left" => 0x25,
        "up" => 0x26,
        "right" => 0x27,
        "down" => 0x28,
        "printscreen" => 0x2C,
        "mediaplay" => 0xB3,
        "medianext" => 0xB0,
        "mediaprev" => 0xB1,
        "mediastop" => 0xB2,
        "volumeup" => 0xAF,
        "volumedown" => 0xAE,
        "volumemute" => 0xAD,
        "=" | "plus" => 0xBB,
        "-" | "minus" => 0xBD,
        "," | "comma" => 0xBC,
        "." | "period" => 0xBE,
        "/" | "slash" => 0xBF,
        ";" => 0xBA,
        "'" => 0xDE,
        "[" => 0xDB,
        "]" => 0xDD,
        "\\" | "backslash" => 0xDC,
        "`" => 0xC0,
        _ => {
            if let Some(n) = name.strip_prefix('f').and_then(|n| n.parse::<u16>().ok()) {
                if (1..=24).contains(&n) {
                    return Some(0x70 + n - 1);
                }
            }
            if let Some(n) = name.strip_prefix("num").and_then(|n| n.parse::<u16>().ok()) {
                if n <= 9 {
                    return Some(0x60 + n);
                }
            }
            let mut chars = name.chars();
            match (chars.next(), chars.next()) {
                (Some(c), None) if c.is_ascii_alphanumeric() => c.to_ascii_uppercase() as u16,
                _ => return None,
            }
        }
    })
}

/// Presses a combination such as `ctrl+shift+esc`.
pub fn send_keys(combo: &str) -> Result<()> {
    let keys = combo
        .split('+')
        .map(|part| {
            let name = part.trim().to_ascii_lowercase();
            virtual_key(&name).ok_or_else(|| anyhow!("unknown key \"{part}\" in \"{combo}\""))
        })
        .collect::<Result<Vec<u16>>>()?;

    let input = |vk: u16, up: bool| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: VIRTUAL_KEY(vk),
                wScan: 0,
                dwFlags: if up { KEYEVENTF_KEYUP } else { KEYBD_EVENT_FLAGS(0) },
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };
    let mut inputs: Vec<INPUT> = keys.iter().map(|&vk| input(vk, false)).collect();
    inputs.extend(keys.iter().rev().map(|&vk| input(vk, true)));

    let sent = unsafe { SendInput(&inputs, std::mem::size_of::<INPUT>() as i32) };
    if sent as usize == inputs.len() {
        Ok(())
    } else {
        bail!("the system blocked the key press")
    }
}

pub fn lock() -> Result<()> {
    unsafe { LockWorkStation()? };
    Ok(())
}

pub fn sleep_system() -> Result<()> {
    let status = Command::new("rundll32.exe")
        .args(["powrprof.dll,SetSuspendState", "0,1,0"])
        .creation_flags(CREATE_NO_WINDOW)
        .status()?;
    if status.success() { Ok(()) } else { bail!("sleep failed") }
}

pub fn restart() -> Result<()> {
    let status = Command::new("shutdown.exe")
        .args(["/r", "/t", "0"])
        .creation_flags(CREATE_NO_WINDOW)
        .status()?;
    if status.success() { Ok(()) } else { bail!("restart failed") }
}

pub fn shutdown() -> Result<()> {
    let status = Command::new("shutdown.exe")
        .args(["/s", "/t", "0"])
        .creation_flags(CREATE_NO_WINDOW)
        .status()?;
    if status.success() { Ok(()) } else { bail!("shutdown failed") }
}

pub fn screenshot() -> Result<()> {
    launch("ms-screenclip:", None)
}

pub fn desktop_next() -> Result<()> {
    send_keys("ctrl+win+right")
}

pub fn desktop_prev() -> Result<()> {
    send_keys("ctrl+win+left")
}

pub fn display_off() -> Result<()> {
    const MONITOR_OFF: isize = 2;
    unsafe { PostMessageW(HWND_BROADCAST, WM_SYSCOMMAND, WPARAM(SC_MONITORPOWER as usize), LPARAM(MONITOR_OFF))? };
    Ok(())
}
