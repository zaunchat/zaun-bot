//! Queue commands: `/remove`, `/move`, `/shuffle`, `/clear`, `/loop`. Hosts without queue
//! control answer `UNSUPPORTED`; the bot says so, and the older commands keep working.

use zaun_bot::prelude::*;
use zaun_bot::voice::LoopMode;

use crate::ui::{done, note};

/// The commands this module answers.
pub fn commands() -> Vec<CreateCommand> {
    let position = |name: &str, what: &str| {
        CreateCommandOption::integer(name, what)
            .required()
            .range(1.0, 100.0)
    };
    let mode = CreateCommandOption::string("mode", "What happens when a track ends")
        .required()
        .choice("Off: go on to the next track", "off")
        .choice("Track: repeat the current track", "track")
        .choice("Queue: requeue each track at the end", "queue");
    vec![
        CreateCommand::new("remove", "Remove a track from the queue")
            .option(position("position", "Its number in /queue")),
        CreateCommand::new("move", "Move a track in the queue")
            .option(position("from", "Its number in /queue"))
            .option(position("to", "Its new number")),
        CreateCommand::new("shuffle", "Shuffle the queue"),
        CreateCommand::new("clear", "Empty the queue, keep the current track"),
        CreateCommand::new("loop", "Repeat the track or the queue").option(mode),
    ]
}

/// A 1-based position from the invoker as a 0-based queue index.
fn index(cmd: &CommandInteraction, name: &str) -> u32 {
    let n = cmd.get::<i64>(name).unwrap_or(1).clamp(1, 100);
    u32::try_from(n - 1).unwrap_or(0)
}

/// Answers a queue command; `false` when `command` is not one.
pub fn handle(cmd: &CommandInteraction) -> bool {
    match cmd.name() {
        "remove" => match Voice::remove(index(cmd, "position")) {
            Ok(title) => note(
                cmd,
                format!("Removed **{}**.", title.as_deref().unwrap_or("untitled")),
            ),
            Err(e) if e.code == "NOT_FOUND" => note(cmd, "There is no such track in /queue."),
            Err(e) => done(cmd, "edit the queue yet", Err(e)),
        },
        "move" => {
            let (from, to) = (index(cmd, "from"), index(cmd, "to"));
            let moved = Voice::move_track(from, to).map(|()| format!("Moved to #{}.", to + 1));
            done(cmd, "edit the queue yet", moved);
        }
        "shuffle" => done(
            cmd,
            "shuffle yet",
            Voice::shuffle().map(|()| "Shuffled. 🔀".into()),
        ),
        "clear" => done(
            cmd,
            "clear the queue yet (use /stop to stop everything)",
            Voice::clear_queue().map(|()| "Queue cleared; the current track plays on.".into()),
        ),
        "loop" => {
            let (mode, text) = match cmd.option("mode").string().ok() {
                Some("track") => (LoopMode::Track, "Repeating this track. 🔂"),
                Some("queue") => (LoopMode::Queue, "Repeating the queue. 🔁"),
                _ => (LoopMode::Off, "Loop off."),
            };
            done(cmd, "loop yet", Voice::set_loop(mode).map(|()| text.into()));
        }
        _ => return false,
    }
    true
}
