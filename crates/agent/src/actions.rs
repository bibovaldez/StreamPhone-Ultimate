use std::thread;
use std::time::Duration;

use anyhow::Result;

use crate::platform::{self, MediaCmd};
use crate::protocol::Action;

/// Runs an action. Blocking: call through `spawn_blocking`.
pub fn run(action: &Action) -> Result<()> {
    match action {
        Action::Launch { target, args } => platform::launch(target, args.as_deref()),
        Action::AppClose { target } => platform::app_close(target),
        Action::AppSwitch { target } => platform::app_switch(target),
        Action::WindowFocus { hwnd } => platform::window_focus(*hwnd),
        Action::WindowClose { hwnd } => platform::window_close(*hwnd),
        Action::Keys { combo } => platform::send_keys(combo),
        Action::Macro { steps, delay_ms } => {
            let delay = Duration::from_millis(delay_ms.unwrap_or(150).min(5000));
            for (i, step) in steps.iter().take(20).enumerate() {
                // Prevent recursive macro nesting loops.
                if matches!(step, Action::Macro { .. }) {
                    continue;
                }
                if i > 0 && !delay.is_zero() {
                    thread::sleep(delay);
                }
                run(step)?;
            }
            Ok(())
        }
        Action::MediaPlayPause => platform::media_command(MediaCmd::PlayPause),
        Action::MediaNext => platform::media_command(MediaCmd::Next),
        Action::MediaPrev => platform::media_command(MediaCmd::Prev),
        Action::MediaSelectSession { app } => platform::media_select_session(app),
        Action::MediaSeek { position_ms } => platform::media_seek(*position_ms),
        Action::MuteToggle => platform::toggle_mute(),
        Action::MicMuteToggle => platform::toggle_mic_mute(),
        Action::SetVolume { level } => platform::set_volume(*level),
        Action::VolumeUp { step } => platform::adjust_volume(step.unwrap_or(0.05).clamp(0.01, 0.5)),
        Action::VolumeDown { step } => platform::adjust_volume(-step.unwrap_or(0.05).clamp(0.01, 0.5)),
        Action::Lock => platform::lock(),
        Action::Sleep => platform::sleep_system(),
        Action::Restart => platform::restart(),
        Action::Shutdown => platform::shutdown(),
        Action::Screenshot => platform::screenshot(),
        Action::DesktopNext => platform::desktop_next(),
        Action::DesktopPrev => platform::desktop_prev(),
        Action::DisplayOff => platform::display_off(),
        Action::SetBrightness { level } => platform::set_brightness(clamp_brightness(*level)),
        Action::WifiToggle => platform::toggle_wifi(),
        Action::WifiSet { enabled } => platform::set_wifi(*enabled),
        Action::BluetoothToggle => platform::toggle_bluetooth(),
        Action::BluetoothSet { enabled } => platform::set_bluetooth(*enabled),
        Action::DndToggle => platform::toggle_dnd(),
        Action::DndSet { enabled } => platform::set_dnd(*enabled),
        // Timer, to-do, notifications and process actions are handled by `tools`/`notifications`.
        other => anyhow::bail!("not a system action: {other:?}"),
    }
}

pub fn clamp_brightness(level: u8) -> u8 {
    level.min(100)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn brightness_clamps_to_0_100() {
        assert_eq!(clamp_brightness(0), 0);
        assert_eq!(clamp_brightness(65), 65);
        assert_eq!(clamp_brightness(100), 100);
        assert_eq!(clamp_brightness(255), 100);
    }
}
