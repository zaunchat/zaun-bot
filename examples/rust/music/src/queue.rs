//! Queue commands: `/remove`, `/move`, `/shuffle`, `/clear`, `/loop`. Hosts without queue
//! control answer `UNSUPPORTED`; the bot says so, and the older commands keep working.

use zaun_bot::prelude::*;
use zaun_bot::voice::LoopMode;

use crate::ui::{done, note};

/// The commands this module answers.
pub fn commands() -> Vec<ApplicationCommand> {
    let position = |name: &str, what: &str| {
        CommandOptionBuilder::integer(name, what)
            .required()
            .range(1.0, 100.0)
    };
    let mode = CommandOptionBuilder::string("mode", "What happens when a track ends")
        .required()
        .choice("Off: go on to the next track", "off")
        .choice("Track: repeat the current track", "track")
        .choice("Queue: requeue each track at the end", "queue");
    vec![
        SlashCommand::new("remove", "Remove a track from the queue")
            .option(position("position", "Its number in /queue"))
            .build(),
        SlashCommand::new("move", "Move a track in the queue")
            .option(position("from", "Its number in /queue"))
            .option(position("to", "Its new number"))
            .build(),
        SlashCommand::new("shuffle", "Shuffle the queue").build(),
        SlashCommand::new("clear", "Empty the queue, keep the current track").build(),
        SlashCommand::new("loop", "Repeat the track or the queue")
            .option(mode)
            .build(),
    ]
}

/// A 1-based position from the invoker as a 0-based queue index.
fn index(command: &CommandData, name: &str) -> u32 {
    let n = command.int(name).unwrap_or(1).clamp(1, 100);
    u32::try_from(n - 1).unwrap_or(0)
}

/// Answers a queue command; `false` when `command` is not one.
pub fn handle(ctx: &Context, command: &CommandData) -> bool {
    match command.name.as_str() {
        "remove" => match Voice::remove(index(command, "position")) {
            Ok(title) => note(
                ctx,
                format!("Removed **{}**.", title.as_deref().unwrap_or("untitled")),
            ),
            Err(e) if e.code == "NOT_FOUND" => note(ctx, "There is no such track in /queue."),
            Err(e) => done(ctx, "edit the queue yet", Err(e)),
        },
        "move" => {
            let (from, to) = (index(command, "from"), index(command, "to"));
            let moved = Voice::move_track(from, to).map(|()| format!("Moved to #{}.", to + 1));
            done(ctx, "edit the queue yet", moved);
        }
        "shuffle" => done(
            ctx,
            "shuffle yet",
            Voice::shuffle().map(|()| "Shuffled. 🔀".into()),
        ),
        "clear" => done(
            ctx,
            "clear the queue yet (use /stop to stop everything)",
            Voice::clear_queue().map(|()| "Queue cleared; the current track plays on.".into()),
        ),
        "loop" => {
            let (mode, text) = match command.str("mode") {
                Some("track") => (LoopMode::Track, "Repeating this track. 🔂"),
                Some("queue") => (LoopMode::Queue, "Repeating the queue. 🔁"),
                _ => (LoopMode::Off, "Loop off."),
            };
            done(ctx, "loop yet", Voice::set_loop(mode).map(|()| text.into()));
        }
        _ => return false,
    }
    true
}
