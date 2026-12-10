//! What members see: the control buttons, private notes and the queue.

use zaun_bot::prelude::*;
use zaun_bot::voice::{LoopMode, PlayerStatus};

/// The buttons under the now-playing message.
pub fn controls() -> CreateActionRow {
    CreateActionRow::buttons([
        CreateButton::secondary("music:pause", "Pause").emoji("⏸️"),
        CreateButton::secondary("music:resume", "Resume").emoji("▶️"),
        CreateButton::primary("music:skip", "Skip").emoji("⏭️"),
        CreateButton::danger("music:stop", "Stop").emoji("⏹️"),
    ])
}

/// A short reply only the invoker sees.
pub fn note(cmd: &CommandInteraction, text: impl Into<String>) {
    let _ = cmd.reply(CreateMessage::new().content(text).ephemeral(true));
}

/// Answers privately with `result`'s text, or why `what` failed. `UNSUPPORTED` is a host
/// that predates the call: say so plainly, nothing else is wrong.
pub fn done(cmd: &CommandInteraction, what: &str, result: Result<String, HostError>) {
    match result {
        Ok(text) => note(cmd, text),
        Err(e) if e.is_unsupported() => note(cmd, format!("This host can't {what}.")),
        Err(e) => note(cmd, format!("Could not {what}: {e}")),
    }
}

/// What is playing and what comes next.
pub fn queue_text() -> String {
    let state = Voice::state();
    let now = state.current.unwrap_or_else(|| "nothing".to_owned());
    let status = match state.status {
        PlayerStatus::Playing => "playing",
        PlayerStatus::Paused => "paused",
        PlayerStatus::AutoPaused => "waiting for listeners",
        PlayerStatus::Idle => "idle",
    };
    let mut text = format!("Now {status}: **{now}**");
    match state.loop_mode {
        LoopMode::Track => text.push_str(" 🔂"),
        LoopMode::Queue => text.push_str(" 🔁"),
        LoopMode::Off => {}
    }
    for (i, title) in state.queued.iter().enumerate() {
        let title = title.as_deref().unwrap_or("untitled");
        text.push_str(&format!("\n{}. {title}", i + 1));
    }
    text
}
