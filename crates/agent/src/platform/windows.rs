//! Windows 10+ implementation (media sessions need Windows 10 1809 or newer).

use std::collections::HashSet;
use std::ffi::c_void;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{anyhow, bail, Result};
use windows::core::{w, BSTR, HSTRING, PCWSTR, VARIANT};
use windows::Devices::Radios::{Radio, RadioAccessStatus, RadioKind, RadioState};
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession as Session,
    GlobalSystemMediaTransportControlsSessionManager as SessionManager,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus as PlaybackStatus,
};
use windows::Storage::Streams::DataReader;
use windows::UI::Notifications::Management::{UserNotificationListener, UserNotificationListenerAccessStatus};
use windows::UI::Notifications::{KnownNotificationBindings, NotificationKinds};
use windows::Win32::Devices::Display::{
    DestroyPhysicalMonitors, GetMonitorBrightness, GetNumberOfPhysicalMonitorsFromHMONITOR,
    GetPhysicalMonitorsFromHMONITOR, SetMonitorBrightness, PHYSICAL_MONITOR,
};
use windows::Win32::Foundation::{BOOL, FreeLibrary, HMODULE, HWND, LPARAM, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{EnumDisplayMonitors, HDC, HMONITOR};
use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::{eCapture, eCommunications, eMultimedia, eRender, IMMDeviceEnumerator, MMDeviceEnumerator};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoSetProxyBlanket, CLSCTX_ALL, CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED,
    EOAC_NONE, RPC_C_AUTHN_LEVEL_CALL, RPC_C_IMP_LEVEL_IMPERSONATE,
};
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress, LoadLibraryW};
use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
use windows::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyW, RegGetValueW, RegSetValueExW, HKEY, HKEY_CURRENT_USER, REG_DWORD, RRF_RT_REG_DWORD,
};
use windows::Win32::System::Shutdown::LockWorkStation;
use windows::Win32::System::Wmi::{
    IWbemClassObject, IWbemLocator, IWbemServices, WbemLocator, WBEM_FLAG_FORWARD_ONLY, WBEM_FLAG_RETURN_IMMEDIATELY,
    WBEM_INFINITE,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYBD_EVENT_FLAGS, KEYEVENTF_KEYUP, VIRTUAL_KEY,
};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetForegroundWindow, GetWindow, GetWindowLongW, GetWindowTextW, GetWindowThreadProcessId, IsIconic,
    IsWindow, IsWindowVisible, MessageBoxW, PostMessageW, SetForegroundWindow, ShowWindow, GWL_EXSTYLE, GW_OWNER,
    HWND_BROADCAST, IDYES, MB_DEFBUTTON2, MB_ICONQUESTION, MB_SETFOREGROUND, MB_TOPMOST, MB_YESNO, SC_MONITORPOWER,
    SW_HIDE, SW_MINIMIZE, SW_RESTORE, SW_SHOW, SW_SHOWNORMAL, WM_CLOSE, WM_SYSCOMMAND, WS_EX_APPWINDOW,
    WS_EX_TOOLWINDOW,
};

use super::{expand_env, filetime_ticks_to_unix_ms, MediaCmd};
use crate::protocol::{
    BatteryStats, DesktopNotification, DiscoveredApp, FanReading, GpuStats, MediaNow, MediaSessionInfo, RunningWindow,
    SystemControlsState, Volume, WifiStats,
};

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

/// Real GPU telemetry. Prefers `nvidia-smi` for NVIDIA GPUs (usage, temp, VRAM, board power).
/// Never fabricates numbers; returns `None` for any unavailable sensor.
pub fn gpu_stats() -> Option<GpuStats> {
    if let Ok(out) = Command::new("nvidia-smi")
        .args([
            "--query-gpu=name,utilization.gpu,temperature.gpu,memory.used,memory.total,power.draw",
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
                    let power_w = parts
                        .get(5)
                        .and_then(|s| s.parse::<f32>().ok())
                        .filter(|v| v.is_finite())
                        .map(|v| (v * 10.0).round() / 10.0);
                    return Some(GpuStats {
                        name: parts[0].to_owned(),
                        usage_pct: parts[1].parse::<f32>().ok(),
                        temp_c: parts[2].parse::<f32>().ok(),
                        power_w,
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

/// Enumerates visible top-level Windows taskbar applications with active/minimized state.
pub fn running_windows() -> Vec<RunningWindow> {
    let mut sys = sysinfo::System::new();
    sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
    let mut pid_exe = std::collections::HashMap::<u32, String>::new();
    for (pid, proc_info) in sys.processes() {
        pid_exe.insert(pid.as_u32(), proc_info.name().to_string_lossy().into_owned());
    }

    struct Collector<'a> {
        foreground: isize,
        pid_exe: &'a std::collections::HashMap<u32, String>,
        out: Vec<RunningWindow>,
    }

    unsafe extern "system" fn callback(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let col = &mut *(lparam.0 as *mut Collector<'_>);
        if !IsWindowVisible(hwnd).as_bool() {
            return BOOL::from(true);
        }
        let ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
        if (ex_style & WS_EX_TOOLWINDOW.0) != 0 {
            return BOOL::from(true);
        }
        let has_owner = GetWindow(hwnd, GW_OWNER).map(|o| !o.0.is_null()).unwrap_or(false);
        if has_owner && (ex_style & WS_EX_APPWINDOW.0) == 0 {
            return BOOL::from(true);
        }

        let mut buf = [0u16; 256];
        let len = GetWindowTextW(hwnd, &mut buf);
        if len <= 0 {
            return BOOL::from(true);
        }
        let title = String::from_utf16_lossy(&buf[..len as usize]).trim().to_owned();
        if title.is_empty()
            || matches!(
                title.as_str(),
                "Program Manager" | "Windows Input Experience" | "Default IME" | "MSCTFIME UI"
            )
        {
            return BOOL::from(true);
        }

        let mut pid: u32 = 0;
        let _ = GetWindowThreadProcessId(hwnd, Some(&mut pid));
        let exe = col.pid_exe.get(&pid).cloned().unwrap_or_default();
        let lower_exe = exe.to_ascii_lowercase();
        if matches!(
            lower_exe.as_str(),
            "textinputhost.exe" | "shellexperiencehost.exe" | "startmenuexperiencehost.exe" | "searchhost.exe"
        ) {
            return BOOL::from(true);
        }

        let app_name = if exe.is_empty() {
            title.clone()
        } else {
            friendly_app_name(&exe)
        };
        let raw_hwnd = hwnd.0 as isize;
        let minimized = IsIconic(hwnd).as_bool();
        let active = raw_hwnd == col.foreground && !minimized;
        col.out.push(RunningWindow {
            hwnd: raw_hwnd as u64,
            title,
            exe,
            app_name,
            active,
            minimized,
        });
        BOOL::from(true)
    }

    let fg = unsafe { GetForegroundWindow().0 as isize };
    let mut col = Collector {
        foreground: fg,
        pid_exe: &pid_exe,
        out: Vec::new(),
    };
    unsafe {
        let _ = EnumWindows(Some(callback), LPARAM(&mut col as *mut Collector<'_> as isize));
    }
    // Keep taskbar button order stable across focus swaps by sorting by HWND.
    col.out.sort_by_key(|w| w.hwnd);
    col.out.truncate(24);
    col.out
}

/// Click-like Windows taskbar behavior: restores & focuses an inactive/minimized window,
/// or minimizes it if it is already the active foreground window.
pub fn window_focus(hwnd: u64) -> Result<()> {
    let target = HWND(hwnd as isize as *mut c_void);
    unsafe {
        if !IsWindow(target).as_bool() {
            bail!("window is no longer open");
        }
        let fg = GetForegroundWindow();
        let minimized = IsIconic(target).as_bool();
        if fg == target && !minimized {
            let _ = ShowWindow(target, SW_MINIMIZE);
            return Ok(());
        }
        if minimized {
            let _ = ShowWindow(target, SW_RESTORE);
        } else {
            let _ = ShowWindow(target, SW_SHOW);
        }
        let _ = SetForegroundWindow(target);
    }
    Ok(())
}

/// Gracefully closes a running window by posting `WM_CLOSE`.
pub fn window_close(hwnd: u64) -> Result<()> {
    let target = HWND(hwnd as isize as *mut c_void);
    unsafe {
        if !IsWindow(target).as_bool() {
            bail!("window is no longer open");
        }
        PostMessageW(target, WM_CLOSE, WPARAM(0), LPARAM(0))?;
    }
    Ok(())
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

// ---------------------------------------------------------------- notifications

static NOTIF_ACCESS_REQUESTED: OnceLock<()> = OnceLock::new();

fn poll_notifications_winrt() -> std::result::Result<(Vec<DesktopNotification>, &'static str), UserNotificationListenerAccessStatus> {
    com_init();
    let Ok(listener) = UserNotificationListener::Current() else {
        return Err(UserNotificationListenerAccessStatus::Unspecified);
    };
    let mut status = match listener.GetAccessStatus() {
        Ok(s) => s,
        Err(_) => return Err(UserNotificationListenerAccessStatus::Unspecified),
    };
    if status == UserNotificationListenerAccessStatus::Unspecified && NOTIF_ACCESS_REQUESTED.set(()).is_ok() {
        if let Ok(op) = listener.RequestAccessAsync() {
            if let Ok(asked) = op.get() {
                status = asked;
            }
        }
    }
    if status != UserNotificationListenerAccessStatus::Allowed {
        return Err(status);
    }

    let Ok(op) = listener.GetNotificationsAsync(NotificationKinds::Toast) else {
        return Err(UserNotificationListenerAccessStatus::Unspecified);
    };
    let Ok(list) = op.get() else {
        return Err(UserNotificationListenerAccessStatus::Unspecified);
    };

    let count = list.Size().unwrap_or(0);
    let mut items = Vec::with_capacity(count as usize);
    let toast_binding = KnownNotificationBindings::ToastGeneric().ok();

    for i in 0..count {
        let Ok(notif) = list.GetAt(i) else { continue };
        let Ok(win_id) = notif.Id() else { continue };
        let ts = notif
            .CreationTime()
            .map(|dt| filetime_ticks_to_unix_ms(dt.UniversalTime))
            .unwrap_or(0);
        let (app_id, display_name) = match notif.AppInfo() {
            Ok(info) => (
                info.AppUserModelId().map(|s| s.to_string()).unwrap_or_default(),
                info.DisplayInfo()
                    .and_then(|d| d.DisplayName())
                    .map(|s| s.to_string())
                    .unwrap_or_default(),
            ),
            Err(_) => (String::new(), String::new()),
        };

        let mut lines = Vec::new();
        if let (Some(ref binding_name), Ok(inner_notif)) = (&toast_binding, notif.Notification()) {
            if let Ok(visual) = inner_notif.Visual() {
                if let Ok(binding) = visual.GetBinding(binding_name) {
                    if let Ok(texts) = binding.GetTextElements() {
                        let t_count = texts.Size().unwrap_or(0);
                        for j in 0..t_count {
                            if let Ok(el) = texts.GetAt(j) {
                                if let Ok(txt) = el.Text() {
                                    let s = txt.to_string();
                                    let trimmed = s.trim();
                                    if !trimmed.is_empty() {
                                        lines.push(trimmed.to_owned());
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        if lines.is_empty() {
            continue;
        }
        let title = lines.remove(0);
        let body = lines.join("\n");
        let (category, app) = crate::notifications::classify_app(&app_id, &display_name);
        items.push(DesktopNotification {
            id: format!("win:{win_id}"),
            app,
            app_id,
            category: category.to_owned(),
            title,
            body,
            ts,
            read: false,
            source: "windows".to_owned(),
        });
    }

    Ok((items, "active"))
}

struct LibraryGuard(HMODULE);
impl Drop for LibraryGuard {
    fn drop(&mut self) {
        if !self.0.is_invalid() {
            unsafe {
                let _ = FreeLibrary(self.0);
            }
        }
    }
}

struct TempFilesGuard(Vec<PathBuf>);
impl Drop for TempFilesGuard {
    fn drop(&mut self) {
        for path in &self.0 {
            let _ = std::fs::remove_file(path);
        }
    }
}

fn poll_notifications_sqlite() -> Option<Vec<DesktopNotification>> {
    use std::ffi::CString;

    let local_app_data = std::env::var_os("LOCALAPPDATA")?;
    let wpn_dir = Path::new(&local_app_data).join("Microsoft\\Windows\\Notifications");
    let src_db = wpn_dir.join("wpndatabase.db");
    if !src_db.is_file() {
        return None;
    }

    let pid = std::process::id();
    let tmp_dir = std::env::temp_dir();
    let snap_db = tmp_dir.join(format!("streamphone-wpn-{pid}.db"));
    let snap_wal = tmp_dir.join(format!("streamphone-wpn-{pid}.db-wal"));
    let snap_shm = tmp_dir.join(format!("streamphone-wpn-{pid}.db-shm"));
    let _guard = TempFilesGuard(vec![snap_db.clone(), snap_wal.clone(), snap_shm]);

    if std::fs::copy(&src_db, &snap_db).is_err() {
        return None;
    }
    let src_wal = wpn_dir.join("wpndatabase.db-wal");
    if src_wal.is_file() {
        let _ = std::fs::copy(&src_wal, &snap_wal);
    }

    let hmod = unsafe { LoadLibraryW(w!("C:\\Windows\\System32\\winsqlite3.dll")).ok()? };
    let _lib = LibraryGuard(hmod);

    unsafe fn sym<T>(hmod: HMODULE, name: &[u8]) -> Option<T> {
        let proc = GetProcAddress(hmod, windows::core::PCSTR(name.as_ptr()))?;
        Some(std::mem::transmute_copy(&proc))
    }

    type OpenV2Fn = unsafe extern "C" fn(*const i8, *mut *mut c_void, i32, *const i8) -> i32;
    type CloseFn = unsafe extern "C" fn(*mut c_void) -> i32;
    type PrepareV2Fn = unsafe extern "C" fn(*mut c_void, *const i8, i32, *mut *mut c_void, *mut *const i8) -> i32;
    type StepFn = unsafe extern "C" fn(*mut c_void) -> i32;
    type FinalizeFn = unsafe extern "C" fn(*mut c_void) -> i32;
    type ColInt64Fn = unsafe extern "C" fn(*mut c_void, i32) -> i64;
    type ColTextFn = unsafe extern "C" fn(*mut c_void, i32) -> *const u8;
    type ColBlobFn = unsafe extern "C" fn(*mut c_void, i32) -> *const u8;
    type ColBytesFn = unsafe extern "C" fn(*mut c_void, i32) -> i32;

    let open_v2: OpenV2Fn = unsafe { sym(hmod, b"sqlite3_open_v2\0")? };
    let close: CloseFn = unsafe { sym(hmod, b"sqlite3_close\0")? };
    let prepare_v2: PrepareV2Fn = unsafe { sym(hmod, b"sqlite3_prepare_v2\0")? };
    let step: StepFn = unsafe { sym(hmod, b"sqlite3_step\0")? };
    let finalize: FinalizeFn = unsafe { sym(hmod, b"sqlite3_finalize\0")? };
    let col_int64: ColInt64Fn = unsafe { sym(hmod, b"sqlite3_column_int64\0")? };
    let col_text: ColTextFn = unsafe { sym(hmod, b"sqlite3_column_text\0")? };
    let col_blob: ColBlobFn = unsafe { sym(hmod, b"sqlite3_column_blob\0")? };
    let col_bytes: ColBytesFn = unsafe { sym(hmod, b"sqlite3_column_bytes\0")? };

    const SQLITE_OK: i32 = 0;
    const SQLITE_OPEN_READONLY: i32 = 0x0000_0001;
    const SQLITE_ROW: i32 = 100;

    let db_cstr = CString::new(snap_db.to_string_lossy().as_bytes()).ok()?;
    let mut db: *mut c_void = std::ptr::null_mut();
    let rc = unsafe { open_v2(db_cstr.as_ptr(), &mut db, SQLITE_OPEN_READONLY, std::ptr::null()) };
    if rc != SQLITE_OK || db.is_null() {
        if !db.is_null() {
            unsafe { close(db) };
        }
        return None;
    }

    struct DbGuard(*mut c_void, CloseFn);
    impl Drop for DbGuard {
        fn drop(&mut self) {
            unsafe {
                (self.1)(self.0);
            }
        }
    }
    let _db_guard = DbGuard(db, close);

    let sql = b"SELECT n.Id, COALESCE(h.PrimaryId, ''), COALESCE(n.ArrivalTime, 0), n.Payload \
                FROM Notification n \
                LEFT JOIN NotificationHandler h ON n.HandlerId = h.RecordId \
                WHERE lower(COALESCE(n.Type, '')) = 'toast' \
                ORDER BY COALESCE(n.ArrivalTime, 0) DESC \
                LIMIT 50\0";

    let mut stmt: *mut c_void = std::ptr::null_mut();
    let rc = unsafe { prepare_v2(db, sql.as_ptr() as *const i8, -1, &mut stmt, std::ptr::null_mut()) };
    if rc != SQLITE_OK || stmt.is_null() {
        return None;
    }

    struct StmtGuard(*mut c_void, FinalizeFn);
    impl Drop for StmtGuard {
        fn drop(&mut self) {
            unsafe {
                (self.1)(self.0);
            }
        }
    }
    let _stmt_guard = StmtGuard(stmt, finalize);

    let mut items = Vec::new();
    while unsafe { step(stmt) } == SQLITE_ROW {
        let id = unsafe { col_int64(stmt, 0) };
        let app_id_ptr = unsafe { col_text(stmt, 1) };
        let app_id = if app_id_ptr.is_null() {
            String::new()
        } else {
            unsafe { std::ffi::CStr::from_ptr(app_id_ptr as *const i8) }
                .to_string_lossy()
                .into_owned()
        };
        let arrival_ticks = unsafe { col_int64(stmt, 2) };
        let ts = filetime_ticks_to_unix_ms(arrival_ticks);

        let blob_ptr = unsafe { col_blob(stmt, 3) };
        let blob_len = unsafe { col_bytes(stmt, 3) };
        if blob_ptr.is_null() || blob_len <= 0 {
            continue;
        }
        let payload_bytes = unsafe { std::slice::from_raw_parts(blob_ptr, blob_len as usize) };
        let xml = String::from_utf8_lossy(payload_bytes);
        let Some((title, body)) = crate::notifications::parse_toast_xml(&xml) else {
            continue;
        };
        let (category, app) = crate::notifications::classify_app(&app_id, "");
        items.push(DesktopNotification {
            id: format!("win:{id}"),
            app,
            app_id,
            category: category.to_owned(),
            title,
            body,
            ts,
            read: false,
            source: "windows".to_owned(),
        });
    }

    Some(items)
}

pub fn poll_notifications() -> (Vec<DesktopNotification>, &'static str) {
    match poll_notifications_winrt() {
        Ok(res) => res,
        Err(status) => {
            if let Some(items) = poll_notifications_sqlite() {
                (items, "fallback")
            } else if status == UserNotificationListenerAccessStatus::Denied {
                (Vec::new(), "denied")
            } else {
                (Vec::new(), "unavailable")
            }
        }
    }
}

pub fn dismiss_notification(id: &str) -> Result<()> {
    let Some(raw) = id.strip_prefix("win:") else {
        return Ok(());
    };
    let Ok(win_id) = raw.parse::<u32>() else {
        return Ok(());
    };
    com_init();
    if let Ok(listener) = UserNotificationListener::Current() {
        if listener.GetAccessStatus() == Ok(UserNotificationListenerAccessStatus::Allowed) {
            let _ = listener.RemoveNotification(win_id);
        }
    }
    Ok(())
}

// ---------------------------------------------------------------- quick controls (Wi-Fi, BT, DND, Brightness)

fn parse_netsh_wifi_interfaces(text: &str) -> (bool, Option<bool>) {
    let lower = text.to_ascii_lowercase();
    if lower.contains("no wireless interface") {
        return (false, None);
    }
    if lower.contains("software off") || lower.contains("hardware off") {
        return (true, Some(false));
    }
    for line in text.lines() {
        if let Some((k, v)) = line.split_once(':') {
            let key = k.trim().to_ascii_lowercase();
            let val = v.trim().to_ascii_lowercase();
            if key == "state" && !val.is_empty() {
                return (true, Some(val == "connected"));
            }
        }
    }
    (false, None)
}

fn netsh_wifi_fallback() -> (bool, Option<bool>) {
    let Ok(out) = Command::new("netsh")
        .args(["wlan", "show", "interfaces"])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
    else {
        return (false, None);
    };
    if !out.status.success() {
        return (false, None);
    }
    let text = String::from_utf8_lossy(&out.stdout);
    parse_netsh_wifi_interfaces(&text)
}

fn radio_states() -> ((bool, Option<bool>), (bool, Option<bool>)) {
    com_init();
    let _ = Radio::RequestAccessAsync().and_then(|op| op.get());
    let mut wifi = (false, None);
    let mut bt = (false, None);

    if let Ok(op) = Radio::GetRadiosAsync() {
        if let Ok(list) = op.get() {
            let count = list.Size().unwrap_or(0);
            for i in 0..count {
                if let Ok(r) = list.GetAt(i) {
                    let Ok(kind) = r.Kind() else { continue };
                    let on = r.State().map(|s| s == RadioState::On).ok();
                    if kind == RadioKind::WiFi && !wifi.0 {
                        wifi = (true, on);
                    } else if kind == RadioKind::Bluetooth && !bt.0 {
                        bt = (true, on);
                    }
                }
            }
        }
    }

    if !wifi.0 {
        wifi = netsh_wifi_fallback();
    }
    (wifi, bt)
}

fn set_radio(kind: RadioKind, enabled: bool, label: &str) -> Result<()> {
    com_init();
    let access = Radio::RequestAccessAsync()?.get()?;
    if access != RadioAccessStatus::Allowed {
        bail!("{label} radio access denied by Windows ({access:?})");
    }
    let list = Radio::GetRadiosAsync()?.get()?;
    let count = list.Size().unwrap_or(0);
    let target = if enabled { RadioState::On } else { RadioState::Off };
    let mut found = false;
    for i in 0..count {
        if let Ok(r) = list.GetAt(i) {
            if r.Kind() == Ok(kind) {
                found = true;
                let res = r.SetStateAsync(target)?.get()?;
                if res != RadioAccessStatus::Allowed {
                    bail!("Windows denied changing {label} state ({res:?})");
                }
            }
        }
    }
    if !found {
        bail!("no {label} radio adapter found");
    }
    Ok(())
}

pub fn set_wifi(enabled: bool) -> Result<()> {
    set_radio(RadioKind::WiFi, enabled, "Wi-Fi")
}

pub fn toggle_wifi() -> Result<()> {
    let ((avail, state), _) = radio_states();
    if !avail {
        bail!("no Wi-Fi radio adapter found");
    }
    set_wifi(!state.unwrap_or(false))
}

pub fn set_bluetooth(enabled: bool) -> Result<()> {
    set_radio(RadioKind::Bluetooth, enabled, "Bluetooth")
}

pub fn toggle_bluetooth() -> Result<()> {
    let (_, (avail, state)) = radio_states();
    if !avail {
        bail!("no Bluetooth radio adapter found");
    }
    set_bluetooth(!state.unwrap_or(false))
}

const WNF_SHEL_QUIETHOURS_ACTIVE_PROFILE_CHANGED: [u32; 2] = [0xA3BF_1C75, 0x0D83_063E];

fn query_wnf_quiet_hours() -> Option<bool> {
    type NtQueryWnfFn = unsafe extern "system" fn(
        *const [u32; 2],
        *const c_void,
        *const c_void,
        *mut u32,
        *mut u8,
        *mut u32,
    ) -> i32;

    let ntdll = unsafe { GetModuleHandleW(w!("ntdll.dll")).ok()? };
    let proc = unsafe { GetProcAddress(ntdll, windows::core::PCSTR(b"NtQueryWnfStateData\0".as_ptr()))? };
    let query_fn: NtQueryWnfFn = unsafe { std::mem::transmute_copy(&proc) };

    let mut stamp = 0u32;
    let mut buf = [0u8; 64];
    let mut size = buf.len() as u32;
    let status = unsafe {
        query_fn(
            &WNF_SHEL_QUIETHOURS_ACTIVE_PROFILE_CHANGED,
            std::ptr::null(),
            std::ptr::null(),
            &mut stamp,
            buf.as_mut_ptr(),
            &mut size,
        )
    };
    if status < 0 {
        return None;
    }
    if size == 0 {
        return Some(false);
    }
    let val = if size >= 4 {
        u32::from_le_bytes([buf[0], buf[1], buf[2], buf[3]])
    } else {
        u32::from(buf[0])
    };
    Some(val != 0)
}

fn update_wnf_quiet_hours(enabled: bool) -> Result<()> {
    type NtUpdateWnfFn = unsafe extern "system" fn(
        *const [u32; 2],
        *const u8,
        u32,
        *const c_void,
        *const c_void,
        u32,
        u32,
    ) -> i32;

    let ntdll = unsafe { GetModuleHandleW(w!("ntdll.dll")) }
        .map_err(|_| anyhow!("ntdll.dll unavailable"))?;
    let proc = unsafe { GetProcAddress(ntdll, windows::core::PCSTR(b"NtUpdateWnfStateData\0".as_ptr())) }
        .ok_or_else(|| anyhow!("NtUpdateWnfStateData unavailable"))?;
    let update_fn: NtUpdateWnfFn = unsafe { std::mem::transmute_copy(&proc) };

    let val: u32 = if enabled { 2 } else { 0 };
    let bytes = val.to_le_bytes();
    let status = unsafe {
        update_fn(
            &WNF_SHEL_QUIETHOURS_ACTIVE_PROFILE_CHANGED,
            bytes.as_ptr(),
            bytes.len() as u32,
            std::ptr::null(),
            std::ptr::null(),
            0,
            0,
        )
    };
    if status < 0 {
        bail!("NtUpdateWnfStateData denied (0x{:08X})", status as u32);
    }
    Ok(())
}

fn query_reg_toasts_enabled() -> Option<bool> {
    let mut data = 0u32;
    let mut size = std::mem::size_of::<u32>() as u32;
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Notifications\\Settings"),
            w!("NOC_GLOBAL_SETTING_TOASTS_ENABLED"),
            RRF_RT_REG_DWORD,
            None,
            Some(&mut data as *mut u32 as *mut c_void),
            Some(&mut size),
        )
    };
    if status.is_ok() {
        Some(data != 0)
    } else {
        None
    }
}

fn write_reg_toasts_enabled(toasts_enabled: bool) -> Result<()> {
    let mut hkey = HKEY::default();
    let res = unsafe {
        RegCreateKeyW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Notifications\\Settings"),
            &mut hkey,
        )
    };
    res.ok().map_err(|e| anyhow!("registry open failed: {e}"))?;
    let val: u32 = if toasts_enabled { 1 } else { 0 };
    let bytes = val.to_le_bytes();
    let set_res = unsafe {
        RegSetValueExW(
            hkey,
            w!("NOC_GLOBAL_SETTING_TOASTS_ENABLED"),
            0,
            REG_DWORD,
            Some(&bytes),
        )
    };
    unsafe {
        let _ = RegCloseKey(hkey);
    }
    set_res.ok().map_err(|e| anyhow!("registry write failed: {e}"))?;
    Ok(())
}

pub fn dnd_enabled() -> Option<bool> {
    let wnf = query_wnf_quiet_hours();
    let reg_toasts = query_reg_toasts_enabled();
    match (reg_toasts, wnf) {
        (Some(false), _) | (_, Some(true)) => Some(true),
        (Some(true), _) | (_, Some(false)) => Some(false),
        (None, None) => None,
    }
}

pub fn set_dnd(enabled: bool) -> Result<()> {
    let wnf_res = update_wnf_quiet_hours(enabled);
    let reg_res = write_reg_toasts_enabled(!enabled);
    if wnf_res.is_ok() || reg_res.is_ok() {
        Ok(())
    } else {
        Err(anyhow!(
            "Windows denied changing Do Not Disturb: WNF={:?}, Registry={:?}",
            wnf_res.err(),
            reg_res.err()
        ))
    }
}

pub fn toggle_dnd() -> Result<()> {
    let current = dnd_enabled().unwrap_or(false);
    set_dnd(!current)
}

static BRIGHTNESS_UNAVAILABLE: AtomicBool = AtomicBool::new(false);

fn wmi_connect() -> Result<IWbemServices> {
    com_init();
    unsafe {
        let locator: IWbemLocator = CoCreateInstance(&WbemLocator, None, CLSCTX_INPROC_SERVER)?;
        let services = locator.ConnectServer(
            &BSTR::from("ROOT\\WMI"),
            &BSTR::new(),
            &BSTR::new(),
            &BSTR::new(),
            0,
            &BSTR::new(),
            None,
        )?;
        const RPC_C_AUTHN_WINNT: u32 = 10;
        const RPC_C_AUTHZ_NONE: u32 = 0;
        CoSetProxyBlanket(
            &services,
            RPC_C_AUTHN_WINNT,
            RPC_C_AUTHZ_NONE,
            None,
            RPC_C_AUTHN_LEVEL_CALL,
            RPC_C_IMP_LEVEL_IMPERSONATE,
            None,
            EOAC_NONE,
        )?;
        Ok(services)
    }
}

fn wmi_get_brightness() -> Option<u8> {
    let services = wmi_connect().ok()?;
    let enum_obj = unsafe {
        services
            .ExecQuery(
                &BSTR::from("WQL"),
                &BSTR::from("SELECT CurrentBrightness FROM WmiMonitorBrightness"),
                WBEM_FLAG_FORWARD_ONLY | WBEM_FLAG_RETURN_IMMEDIATELY,
                None,
            )
            .ok()?
    };
    let mut objs: [Option<IWbemClassObject>; 1] = [None];
    let mut returned = 0u32;
    let hr = unsafe { enum_obj.Next(WBEM_INFINITE, &mut objs, &mut returned) };
    if hr.is_err() || returned == 0 {
        return None;
    }
    let obj = objs[0].as_ref()?;
    let mut var = VARIANT::default();
    unsafe {
        obj.Get(w!("CurrentBrightness"), 0, &mut var, None, None).ok()?;
    }
    let val = u32::try_from(&var)
        .ok()
        .or_else(|| i32::try_from(&var).ok().map(|v| v.max(0) as u32))?;
    Some(val.min(100) as u8)
}

fn wmi_set_brightness(level: u8) -> Result<()> {
    let level = level.min(100);
    let services = wmi_connect()?;
    let enum_obj = unsafe {
        services.ExecQuery(
            &BSTR::from("WQL"),
            &BSTR::from("SELECT __RELPATH FROM WmiMonitorBrightnessMethods"),
            WBEM_FLAG_FORWARD_ONLY | WBEM_FLAG_RETURN_IMMEDIATELY,
            None,
        )?
    };
    let mut objs: [Option<IWbemClassObject>; 1] = [None];
    let mut returned = 0u32;
    unsafe { enum_obj.Next(WBEM_INFINITE, &mut objs, &mut returned).ok()? };
    let Some(instance) = objs[0].as_ref() else {
        bail!("no WMI brightness control instance");
    };
    let mut relpath_var = VARIANT::default();
    unsafe {
        instance.Get(w!("__RELPATH"), 0, &mut relpath_var, None, None)?;
    }
    let relpath = BSTR::try_from(&relpath_var)?;

    let mut class_obj: Option<IWbemClassObject> = None;
    unsafe {
        services.GetObject(
            &BSTR::from("WmiMonitorBrightnessMethods"),
            Default::default(),
            None,
            Some(&mut class_obj),
            None,
        )?;
    }
    let class_obj = class_obj.ok_or_else(|| anyhow!("WmiMonitorBrightnessMethods unavailable"))?;
    let mut in_sig: Option<IWbemClassObject> = None;
    unsafe {
        class_obj.GetMethod(w!("WmiSetBrightness"), 0, &mut in_sig, std::ptr::null_mut())?;
    }
    let in_params = unsafe { in_sig.ok_or_else(|| anyhow!("missing WmiSetBrightness signature"))?.SpawnInstance(0)? };

    // WMI CIM_UINT32 method arguments require VT_I4 (i32) in VARIANT.
    let timeout_var = VARIANT::from(1i32);
    let brightness_var = VARIANT::from(level);
    unsafe {
        in_params.Put(w!("Timeout"), 0, &timeout_var, 0)?;
        in_params.Put(w!("Brightness"), 0, &brightness_var, 0)?;
        services.ExecMethod(&relpath, &BSTR::from("WmiSetBrightness"), Default::default(), None, &in_params, None, None)?;
    }
    Ok(())
}

fn ddc_brightness_get() -> Option<u8> {
    unsafe extern "system" fn cb(hmon: HMONITOR, _hdc: HDC, _rc: *mut RECT, lparam: LPARAM) -> BOOL {
        let out = &mut *(lparam.0 as *mut Option<u8>);
        let mut count = 0u32;
        if GetNumberOfPhysicalMonitorsFromHMONITOR(hmon, &mut count).is_err() || count == 0 {
            return BOOL::from(true);
        }
        let mut mons = vec![PHYSICAL_MONITOR::default(); count as usize];
        if GetPhysicalMonitorsFromHMONITOR(hmon, &mut mons).is_err() {
            return BOOL::from(true);
        }
        for mon in &mons {
            let mut min = 0u32;
            let mut cur = 0u32;
            let mut max = 0u32;
            if GetMonitorBrightness(mon.hPhysicalMonitor, &mut min, &mut cur, &mut max) != 0 && max > min {
                let pct = (((cur.saturating_sub(min)) as f32 / (max - min) as f32) * 100.0).round() as u32;
                *out = Some(pct.min(100) as u8);
                break;
            }
        }
        let _ = DestroyPhysicalMonitors(&mons);
        BOOL::from(out.is_none())
    }

    let mut result: Option<u8> = None;
    unsafe {
        let _ = EnumDisplayMonitors(HDC::default(), None, Some(cb), LPARAM(&mut result as *mut _ as isize));
    }
    result
}

fn ddc_brightness_set(level: u8) -> Result<()> {
    struct DdcSet {
        level: u8,
        applied: bool,
    }
    unsafe extern "system" fn cb(hmon: HMONITOR, _hdc: HDC, _rc: *mut RECT, lparam: LPARAM) -> BOOL {
        let state = &mut *(lparam.0 as *mut DdcSet);
        let mut count = 0u32;
        if GetNumberOfPhysicalMonitorsFromHMONITOR(hmon, &mut count).is_err() || count == 0 {
            return BOOL::from(true);
        }
        let mut mons = vec![PHYSICAL_MONITOR::default(); count as usize];
        if GetPhysicalMonitorsFromHMONITOR(hmon, &mut mons).is_err() {
            return BOOL::from(true);
        }
        for mon in &mons {
            let mut min = 0u32;
            let mut cur = 0u32;
            let mut max = 0u32;
            if GetMonitorBrightness(mon.hPhysicalMonitor, &mut min, &mut cur, &mut max) != 0 && max > min {
                let target = min + (((max - min) as f32) * (f32::from(state.level) / 100.0)).round() as u32;
                if SetMonitorBrightness(mon.hPhysicalMonitor, target.clamp(min, max)) != 0 {
                    state.applied = true;
                }
            }
        }
        let _ = DestroyPhysicalMonitors(&mons);
        BOOL::from(true)
    }

    let mut state = DdcSet {
        level: level.min(100),
        applied: false,
    };
    unsafe {
        let _ = EnumDisplayMonitors(HDC::default(), None, Some(cb), LPARAM(&mut state as *mut _ as isize));
    }
    if state.applied {
        Ok(())
    } else {
        bail!("display does not support WMI or DDC/CI brightness control")
    }
}

fn brightness_pct() -> Option<u8> {
    if BRIGHTNESS_UNAVAILABLE.load(Ordering::Relaxed) {
        return None;
    }
    if let Some(pct) = wmi_get_brightness().or_else(ddc_brightness_get) {
        return Some(pct);
    }
    BRIGHTNESS_UNAVAILABLE.store(true, Ordering::Relaxed);
    None
}

pub fn set_brightness(level: u8) -> Result<()> {
    let clamped = level.min(100);
    if BRIGHTNESS_UNAVAILABLE.load(Ordering::Relaxed) {
        bail!("display does not support brightness control");
    }
    match wmi_set_brightness(clamped) {
        Ok(()) => Ok(()),
        Err(wmi_err) => ddc_brightness_set(clamped).map_err(|ddc_err| anyhow!("{wmi_err:#}; {ddc_err:#}")),
    }
}

pub fn controls_state() -> SystemControlsState {
    let ((wifi_available, wifi_enabled), (bluetooth_available, bluetooth_enabled)) = radio_states();
    let dnd_enabled = dnd_enabled();
    let brightness_pct = brightness_pct();
    let vol = volume().ok();
    SystemControlsState {
        wifi_enabled,
        wifi_available,
        bluetooth_enabled,
        bluetooth_available,
        dnd_enabled,
        brightness_pct,
        audio_muted: vol.map(|v| v.muted),
        audio_volume_pct: vol.map(|v| (v.level * 100.0).round() as u8),
        mic_muted: vol.and_then(|v| v.mic_muted),
    }
}

#[cfg(test)]
mod tests {
    use super::parse_netsh_wifi_interfaces;

    #[test]
    fn netsh_wifi_parser_handles_connected_disconnected_and_off_states() {
        let connected = "There is 1 interface on the system:\n\n    Name                   : Wi-Fi\n    State                  : connected\n    SSID                   : HomeNet\n";
        assert_eq!(parse_netsh_wifi_interfaces(connected), (true, Some(true)));

        let disconnected = "There is 1 interface on the system:\n\n    Name                   : Wi-Fi\n    State                  : disconnected\n";
        assert_eq!(parse_netsh_wifi_interfaces(disconnected), (true, Some(false)));

        let radio_off = "There is 1 interface on the system:\n\n    Name                   : Wi-Fi\n    State                  : disconnected\n    Radio status           : Software Off\n";
        assert_eq!(parse_netsh_wifi_interfaces(radio_off), (true, Some(false)));

        let none = "There is no wireless interface on the system.\n";
        assert_eq!(parse_netsh_wifi_interfaces(none), (false, None));
    }
}
