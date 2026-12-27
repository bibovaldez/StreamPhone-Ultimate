//! Wire format between the agent and the phone UI (JSON over WebSocket).
//! Keep in sync with `ui/src/lib/types.ts`.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::config::Config;

#[derive(Debug, Deserialize)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum ClientMsg {
    Sub { topics: Vec<String> },
    Unsub { topics: Vec<String> },
    /// A built-in action sent directly by a widget (media, volume…).
    Action { id: u64, action: Action },
    /// A deck button press; the action is looked up in the agent's config.
    Press { id: u64, widget: String, button: usize },
    /// Save dashboard layout/theme/profile changes from the on-device visual editor.
    UpdateConfig { id: u64, config: Value },
    /// Request discovered Windows Start Menu applications for the app launcher picker.
    ListApps { id: u64 },
}

#[derive(Debug, Serialize)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum ServerMsg<'a> {
    Welcome {
        version: &'a str,
        config: &'a Config,
        #[serde(skip_serializing_if = "Option::is_none")]
        tls_fingerprint: Option<&'a str>,
    },
    Result {
        id: u64,
        ok: bool,
        #[serde(skip_serializing_if = "Option::is_none")]
        error: Option<String>,
    },
    Apps {
        id: u64,
        apps: Vec<DiscoveredApp>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DiscoveredApp {
    pub name: String,
    pub target: String,
    pub category: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "do")]
pub enum Action {
    #[serde(rename = "launch")]
    Launch {
        target: String,
        #[serde(default)]
        args: Option<String>,
    },
    #[serde(rename = "app.close")]
    AppClose { target: String },
    #[serde(rename = "app.switch")]
    AppSwitch { target: String },
    #[serde(rename = "keys")]
    Keys { combo: String },
    #[serde(rename = "macro")]
    Macro {
        steps: Vec<Action>,
        #[serde(default)]
        delay_ms: Option<u64>,
    },
    #[serde(rename = "media.play_pause")]
    MediaPlayPause,
    #[serde(rename = "media.next")]
    MediaNext,
    #[serde(rename = "media.prev")]
    MediaPrev,
    #[serde(rename = "media.select_session")]
    MediaSelectSession { app: String },
    #[serde(rename = "media.seek")]
    MediaSeek { position_ms: u64 },
    #[serde(rename = "audio.mute_toggle")]
    MuteToggle,
    #[serde(rename = "audio.mic_mute_toggle")]
    MicMuteToggle,
    #[serde(rename = "audio.set_volume")]
    SetVolume { level: f32 },
    #[serde(rename = "audio.volume_up")]
    VolumeUp {
        #[serde(default)]
        step: Option<f32>,
    },
    #[serde(rename = "audio.volume_down")]
    VolumeDown {
        #[serde(default)]
        step: Option<f32>,
    },
    #[serde(rename = "system.lock")]
    Lock,
    #[serde(rename = "system.sleep")]
    Sleep,
    #[serde(rename = "system.restart")]
    Restart,
    #[serde(rename = "system.shutdown")]
    Shutdown,
    #[serde(rename = "system.screenshot")]
    Screenshot,
    #[serde(rename = "system.desktop_next")]
    DesktopNext,
    #[serde(rename = "system.desktop_prev")]
    DesktopPrev,
    #[serde(rename = "display.off")]
    DisplayOff,
    #[serde(rename = "display.set_brightness")]
    SetBrightness { level: u8 },
    #[serde(rename = "system.wifi_toggle")]
    WifiToggle,
    #[serde(rename = "system.wifi_set")]
    WifiSet { enabled: bool },
    #[serde(rename = "system.bluetooth_toggle")]
    BluetoothToggle,
    #[serde(rename = "system.bluetooth_set")]
    BluetoothSet { enabled: bool },
    #[serde(rename = "system.dnd_toggle")]
    DndToggle,
    #[serde(rename = "system.dnd_set")]
    DndSet { enabled: bool },
    #[serde(rename = "notify.dismiss")]
    NotifyDismiss { id: String },
    #[serde(rename = "notify.mark_read")]
    NotifyMarkRead {
        #[serde(default)]
        id: Option<String>,
    },
    #[serde(rename = "notify.clear")]
    NotifyClear,
    /// Starts or pauses the focus timer; lengths are in minutes.
    #[serde(rename = "timer.toggle")]
    TimerToggle {
        #[serde(default)]
        focus: Option<u32>,
        #[serde(default)]
        rest: Option<u32>,
    },
    #[serde(rename = "timer.reset")]
    TimerReset,
    #[serde(rename = "timer.skip")]
    TimerSkip,
    #[serde(rename = "todo.add")]
    TodoAdd { text: String },
    #[serde(rename = "todo.toggle")]
    TodoToggle { id: u64 },
    #[serde(rename = "todo.remove")]
    TodoRemove { id: u64 },
    #[serde(rename = "todo.clear_done")]
    TodoClearDone,
    /// Ends every process of that name, if the process list showed it.
    #[serde(rename = "process.kill")]
    ProcessKill { name: String },
    /// Brings a listed running application's window to the foreground.
    #[serde(rename = "process.switch")]
    ProcessSwitch { name: String },
    /// Focuses, restores, or minimizes a running Windows taskbar window by HWND.
    #[serde(rename = "window.focus")]
    WindowFocus { hwnd: u64 },
    /// Gracefully closes a running Windows taskbar window by HWND (`WM_CLOSE`).
    #[serde(rename = "window.close")]
    WindowClose { hwnd: u64 },
    /// Answers a Claude Code permission question shown on the phone.
    #[serde(rename = "ai.decide")]
    AiDecide { request: u64, allow: bool },
    /// Focuses the IDE / terminal window associated with an AI session.
    #[serde(rename = "ai.focus")]
    AiFocus { id: String },
    /// Dismisses a finished or stale AI session from the session list.
    #[serde(rename = "ai.dismiss")]
    AiDismiss { id: String },
    /// Plays a local soundboard audio file or built-in synthesized preset on PC speakers.
    #[serde(rename = "sound.play")]
    SoundPlay {
        #[serde(default)]
        file: Option<String>,
        #[serde(default)]
        preset: Option<String>,
        #[serde(default)]
        volume: Option<f32>,
    },
    /// Stops all currently playing soundboard clips on PC speakers.
    #[serde(rename = "sound.stop")]
    SoundStop,
    /// Toggles the manual ON AIR sign state.
    #[serde(rename = "onair.toggle")]
    OnAirToggle,
    /// Sets the manual ON AIR sign state and optional custom label.
    #[serde(rename = "onair.set")]
    OnAirSet {
        active: bool,
        #[serde(default)]
        label: Option<String>,
    },
}

impl Action {
    /// Actions that run something chosen by their parameters or perform
    /// destructive power operations. The phone may not send these directly as
    /// ad-hoc `Action` messages: they must come from the saved deck config.
    pub fn config_only(&self) -> bool {
        matches!(
            self,
            Action::Launch { .. }
                | Action::AppClose { .. }
                | Action::AppSwitch { .. }
                | Action::Keys { .. }
                | Action::Macro { .. }
                | Action::Restart
                | Action::Shutdown
        )
    }
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct GpuStats {
    pub name: String,
    pub usage_pct: Option<f32>,
    pub temp_c: Option<f32>,
    pub power_w: Option<f32>,
    pub mem_used_mb: Option<u64>,
    pub mem_total_mb: Option<u64>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DiskStats {
    pub name: String,
    pub mount: String,
    pub used: u64,
    pub total: u64,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BatteryStats {
    pub percent: u8,
    pub charging: bool,
    pub ac_connected: bool,
    pub remaining_secs: Option<u32>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AudioSpectrum {
    /// 24 logarithmic frequency bands normalized 0.0..=1.0.
    pub bars: Vec<f32>,
    /// 32-point real-time waveform snapshot (-1.0..=1.0).
    pub wave: Vec<f32>,
    pub peak: f32,
    pub active: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RunningWindow {
    pub hwnd: u64,
    pub title: String,
    pub exe: String,
    pub app_name: String,
    pub active: bool,
    pub minimized: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FanReading {
    pub name: String,
    pub rpm: Option<u32>,
    pub pct: Option<u8>,
    pub source: String,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LatencyStats {
    pub host: String,
    pub ping_ms: Option<f32>,
    pub min_ms: Option<f32>,
    pub avg_ms: Option<f32>,
    pub jitter_ms: Option<f32>,
    pub loss_pct: f32,
    pub quality: String,
    pub online: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct WifiStats {
    pub connected: bool,
    pub adapter: Option<String>,
    pub ssid: Option<String>,
    pub signal_pct: Option<u8>,
    pub rx_mbps: Option<f32>,
    pub tx_mbps: Option<f32>,
    pub radio: Option<String>,
    pub channel: Option<String>,
    pub state: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PhoneNotification {
    pub id: u64,
    pub title: String,
    pub body: String,
    pub level: String,
    #[serde(default)]
    pub sound: Option<String>,
    pub ts: u64,
}

#[derive(Debug, Clone, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TelemetryHistory {
    pub cpu: Vec<f32>,
    pub gpu: Vec<f32>,
    pub ram: Vec<f32>,
    pub net_rx: Vec<f32>,
    pub net_tx: Vec<f32>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SystemStats {
    pub hostname: Option<String>,
    pub cpu: f32,
    pub cpu_temp_c: Option<f32>,
    pub mem_used: u64,
    pub mem_total: u64,
    pub mem_available: u64,
    /// Bytes per second.
    pub net_rx: u64,
    pub net_tx: u64,
    pub net_connected: bool,
    pub net_name: Option<String>,
    pub net_latency_ms: Option<f32>,
    pub gpu: Option<GpuStats>,
    pub disks: Vec<DiskStats>,
    pub battery: Option<BatteryStats>,
    pub uptime_secs: u64,
    pub history: TelemetryHistory,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct HourlyForecast {
    pub time: String,
    pub temp_c: f32,
    pub icon: String,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct WeatherStats {
    pub available: bool,
    pub temp_c: Option<f32>,
    pub feels_like_c: Option<f32>,
    pub high_c: Option<f32>,
    pub low_c: Option<f32>,
    pub condition: String,
    pub icon: String,
    pub city: String,
    #[serde(default)]
    pub hourly: Vec<HourlyForecast>,
    pub updated_at: u64,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct OnAirState {
    pub active: bool,
    pub manual: bool,
    pub mic_in_use: bool,
    pub cam_in_use: bool,
    pub label: String,
    pub updated_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DesktopNotification {
    pub id: String,
    pub app: String,
    pub app_id: String,
    pub category: String,
    pub title: String,
    pub body: String,
    pub ts: u64,
    pub read: bool,
    pub source: String,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct NotificationFeed {
    pub items: Vec<DesktopNotification>,
    pub unread_count: usize,
    pub listener_status: String,
    pub latest_seq: u64,
    pub dnd_active: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SystemControlsState {
    pub wifi_enabled: Option<bool>,
    pub wifi_available: bool,
    pub bluetooth_enabled: Option<bool>,
    pub bluetooth_available: bool,
    pub dnd_enabled: Option<bool>,
    pub brightness_pct: Option<u8>,
    pub audio_muted: Option<bool>,
    pub audio_volume_pct: Option<u8>,
    pub mic_muted: Option<bool>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MediaSessionInfo {
    pub app: String,
    pub name: String,
    pub title: String,
    pub playing: bool,
    pub active: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MediaNow {
    pub title: String,
    pub artist: String,
    pub album: String,
    pub app: String,
    pub app_name: String,
    pub status: String,
    pub playing: bool,
    pub position_ms: u64,
    pub duration_ms: u64,
    /// Id of the cover image, served at `/art/{id}`.
    pub art: Option<String>,
    pub sessions: Vec<MediaSessionInfo>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LyricLine {
    pub time_ms: u64,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MediaLyrics {
    pub track_key: String,
    pub title: String,
    pub artist: String,
    pub synced: bool,
    pub lines: Vec<LyricLine>,
    pub plain: Option<String>,
    pub available: bool,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Volume {
    pub level: f32,
    pub muted: bool,
    pub mic_muted: Option<bool>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn action_roundtrip_and_config_only_boundary() {
        let safe_cases = [
            r#"{"do":"system.wifi_toggle"}"#,
            r#"{"do":"system.wifi_set","enabled":true}"#,
            r#"{"do":"system.bluetooth_toggle"}"#,
            r#"{"do":"system.bluetooth_set","enabled":false}"#,
            r#"{"do":"system.dnd_toggle"}"#,
            r#"{"do":"system.dnd_set","enabled":true}"#,
            r#"{"do":"display.set_brightness","level":75}"#,
            r#"{"do":"notify.dismiss","id":"win:42"}"#,
            r#"{"do":"notify.mark_read","id":"win:42"}"#,
            r#"{"do":"notify.mark_read"}"#,
            r#"{"do":"notify.clear"}"#,
            r#"{"do":"onair.toggle"}"#,
            r#"{"do":"onair.set","active":true,"label":"RECORDING"}"#,
        ];

        for raw in safe_cases {
            let parsed: Action = serde_json::from_str(raw).expect("valid safe action JSON");
            assert!(!parsed.config_only(), "safe action should not be config_only: {raw}");
            let serialized = serde_json::to_string(&parsed).expect("serialize action");
            let reparsed: Action = serde_json::from_str(&serialized).expect("reparse action");
            assert!(!reparsed.config_only());
        }

        let restricted_cases = [
            r#"{"do":"launch","target":"cmd.exe"}"#,
            r#"{"do":"app.close","target":"notepad.exe"}"#,
            r#"{"do":"app.switch","target":"notepad"}"#,
            r#"{"do":"keys","combo":"ctrl+c"}"#,
            r#"{"do":"macro","steps":[]}"#,
            r#"{"do":"system.restart"}"#,
            r#"{"do":"system.shutdown"}"#,
        ];

        for raw in restricted_cases {
            let parsed: Action = serde_json::from_str(raw).expect("valid restricted action JSON");
            assert!(parsed.config_only(), "restricted action must remain config_only: {raw}");
        }
    }
}
