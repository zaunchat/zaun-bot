//! What members see: the control buttons, private notes and the queue.

use zaun_bot::prelude::*;
use zaun_bot::voice::PlayerStatus;

/// The buttons under the now-playing message.
pub fn controls() -> ActionRow {
    ActionRow::buttons([
        Button::secondary("music:pause", "Pause").emoji("⏸️"),
        Button::secondary("music:resume", "Resume").emoji("▶️"),
        Button::primary("music:skip", "Skip").emoji("⏭️"),
        Button::danger("music:stop", "Stop").emoji("⏹️"),
    ])
}

/// A short reply only the invoker sees.
pub fn note(ctx: &Context, text: impl Into<String>) {
    let _ = ctx.reply(Reply::new().content(text).ephemeral());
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
    for (i, title) in state.queued.iter().enumerate() {
        let title = title.as_deref().unwrap_or("untitled");
        text.push_str(&format!("\n{}. {title}", i + 1));
    }
    text
}
