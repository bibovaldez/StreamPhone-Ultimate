//! Placeholder for platforms that are not ported yet (Linux).

use anyhow::{bail, Result};

use super::MediaCmd;
use crate::protocol::{BatteryStats, DesktopNotification, DiscoveredApp, FanReading, GpuStats, MediaNow, RunningWindow, SystemControlsState, Volume, WifiStats};

pub fn media_now() -> Result<Option<MediaNow>> {
    Ok(None)
}

pub fn media_art() -> Result<Option<Vec<u8>>> {
    Ok(None)
}

pub fn media_command(_cmd: MediaCmd) -> Result<()> {
    bail!("media control is not supported on this platform yet")
}

pub fn media_select_session(_app: &str) -> Result<()> {
    bail!("media session switching is not supported on this platform yet")
}

pub fn media_seek(_position_ms: u64) -> Result<()> {
    bail!("media seeking is not supported on this platform yet")
}

pub fn volume() -> Result<Volume> {
    bail!("volume control is not supported on this platform yet")
}

pub fn set_volume(_level: f32) -> Result<()> {
    bail!("volume control is not supported on this platform yet")
}

pub fn adjust_volume(_delta: f32) -> Result<()> {
    bail!("volume control is not supported on this platform yet")
}

pub fn toggle_mute() -> Result<()> {
    bail!("volume control is not supported on this platform yet")
}

pub fn toggle_mic_mute() -> Result<()> {
    bail!("microphone mute is not supported on this platform yet")
}

pub fn battery_stats() -> Option<BatteryStats> {
    None
}

pub fn gpu_stats() -> Option<GpuStats> {
    None
}

pub fn fan_stats() -> Vec<FanReading> {
    Vec::new()
}

pub fn wifi_stats() -> WifiStats {
    WifiStats {
        connected: false,
        adapter: None,
        ssid: None,
        signal_pct: None,
        rx_mbps: None,
        tx_mbps: None,
        radio: None,
        channel: None,
        state: "unavailable".to_owned(),
    }
}

pub fn launch(_target: &str, _args: Option<&str>) -> Result<()> {
    bail!("launching apps is not supported on this platform yet")
}

pub fn app_close(_target: &str) -> Result<()> {
    bail!("closing apps is not supported on this platform yet")
}

pub fn app_switch(_target: &str) -> Result<()> {
    bail!("switching apps is not supported on this platform yet")
}

pub fn running_windows() -> Vec<RunningWindow> {
    Vec::new()
}

pub fn window_focus(_hwnd: u64) -> Result<()> {
    bail!("window switching is not supported on this platform yet")
}

pub fn window_close(_hwnd: u64) -> Result<()> {
    bail!("closing windows is not supported on this platform yet")
}

pub fn discover_apps() -> Vec<DiscoveredApp> {
    Vec::new()
}

pub fn send_keys(_combo: &str) -> Result<()> {
    bail!("sending keys is not supported on this platform yet")
}

pub fn lock() -> Result<()> {
    bail!("locking is not supported on this platform yet")
}

pub fn sleep_system() -> Result<()> {
    bail!("sleep is not supported on this platform yet")
}

pub fn restart() -> Result<()> {
    bail!("restart is not supported on this platform yet")
}

pub fn shutdown() -> Result<()> {
    bail!("shutdown is not supported on this platform yet")
}

pub fn screenshot() -> Result<()> {
    bail!("screenshot is not supported on this platform yet")
}

pub fn desktop_next() -> Result<()> {
    bail!("virtual desktops are not supported on this platform yet")
}

pub fn desktop_prev() -> Result<()> {
    bail!("virtual desktops are not supported on this platform yet")
}

pub fn display_off() -> Result<()> {
    bail!("turning the display off is not supported on this platform yet")
}

/// Nobody can be asked here, so nobody is let in this way.
pub fn confirm(_title: &str, _text: &str) -> bool {
    false
}

/// The firewall is only handled on Windows.
pub fn firewall_open(_port: u16) -> Option<bool> {
    None
}

pub fn open_firewall(_port: u16) -> Result<()> {
    Err(anyhow::anyhow!("not supported on this system"))
}

pub fn poll_notifications() -> (Vec<DesktopNotification>, &'static str) {
    (Vec::new(), "unavailable")
}

pub fn dismiss_notification(_id: &str) -> Result<()> {
    Ok(())
}

pub fn controls_state() -> SystemControlsState {
    SystemControlsState {
        wifi_enabled: None,
        wifi_available: false,
        bluetooth_enabled: None,
        bluetooth_available: false,
        dnd_enabled: None,
        brightness_pct: None,
        audio_muted: None,
        audio_volume_pct: None,
        mic_muted: None,
    }
}

pub fn set_wifi(_enabled: bool) -> Result<()> {
    bail!("Wi-Fi toggle is not supported on this platform yet")
}

pub fn toggle_wifi() -> Result<()> {
    bail!("Wi-Fi toggle is not supported on this platform yet")
}

pub fn set_bluetooth(_enabled: bool) -> Result<()> {
    bail!("Bluetooth toggle is not supported on this platform yet")
}

pub fn toggle_bluetooth() -> Result<()> {
    bail!("Bluetooth toggle is not supported on this platform yet")
}

pub fn dnd_enabled() -> Option<bool> {
    None
}

pub fn set_dnd(_enabled: bool) -> Result<()> {
    bail!("Do Not Disturb toggle is not supported on this platform yet")
}

pub fn toggle_dnd() -> Result<()> {
    bail!("Do Not Disturb toggle is not supported on this platform yet")
}

pub fn set_brightness(_level: u8) -> Result<()> {
    bail!("display brightness is not supported on this platform yet")
}
