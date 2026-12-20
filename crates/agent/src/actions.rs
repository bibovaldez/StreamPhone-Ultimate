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
        // Timer, to-do and process actions are handled by `tools`.
        other => anyhow::bail!("not a system action: {other:?}"),
    }
}
