//! `/nowplaying` with a progress bar, `/seek` and `/volume`. Hosts that cannot seek (or a live
//! stream) or change the volume (no Opus encoder yet) answer `UNSUPPORTED`; the bot says so.

use zaun_bot::prelude::*;
use zaun_bot::voice::PlayerStatus;

use crate::ui::{controls, done, note};

/// The commands this module answers.
pub fn commands() -> Vec<ApplicationCommand> {
    let to = CommandOptionBuilder::string("to", "Where to jump: 1:30, or seconds")
        .required()
        .length(1, 8);
    vec![
        SlashCommand::new("nowplaying", "What is playing, and how far along").build(),
        SlashCommand::new("seek", "Jump within the current track")
            .option(to)
            .build(),
        SlashCommand::new("volume", "Set the volume")
            .option(
                CommandOptionBuilder::integer("percent", "0 to 200; 100 is normal")
                    .required()
                    .range(0.0, 200.0),
            )
            .build(),
    ]
}

/// `m:ss`, or `h:mm:ss` from an hour on.
pub fn clock(ms: u64) -> String {
    let s = ms / 1000;
    if s >= 3600 {
        format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
    } else {
        format!("{}:{:02}", s / 60, s % 60)
    }
}

/// `1:30`, `90` or `1:02:03` as ms.
fn parse_clock(text: &str) -> Option<u64> {
    text.trim()
        .split(':')
        .try_fold(0_u64, |acc, part| {
            Some(acc * 60 + part.parse::<u64>().ok()?)
        })
        .map(|s| s * 1000)
}

/// `▬▬▬▬🔘▬▬▬▬▬▬ 1:23 / 3:45`, or `🔴 live · 1:23` without a length.
pub fn progress_bar(position_ms: u64, duration_ms: Option<u64>) -> String {
    const WIDTH: u64 = 14;
    match duration_ms {
        Some(total) if total > 0 => {
            let at = (position_ms.min(total) * WIDTH / total).min(WIDTH - 1);
            let bar: String = (0..WIDTH)
                .map(|i| if i == at { '🔘' } else { '▬' })
                .collect();
            format!("{bar} {} / {}", clock(position_ms), clock(total))
        }
        _ => format!("🔴 live · {}", clock(position_ms)),
    }
}

/// Answers `/nowplaying` and `/seek`; `false` for other commands.
pub fn handle(ctx: &Context, command: &CommandData) -> bool {
    match command.name.as_str() {
        "nowplaying" => {
            let state = Voice::state();
            let Some(title) = state.current.filter(|_| state.status != PlayerStatus::Idle) else {
                note(ctx, "Nothing is playing.");
                return true;
            };
            let paused = if state.status == PlayerStatus::Paused {
                " (paused)"
            } else {
                ""
            };
            let text = format!(
                "🎶 **{title}**{paused}\n{}",
                progress_bar(state.position_ms, state.duration_ms)
            );
            let _ = ctx.reply(Reply::new().content(text).row(controls()));
        }
        "seek" => {
            let Some(ms) = command.str("to").and_then(parse_clock) else {
                note(ctx, "Write the time as 1:30 or as seconds.");
                return true;
            };
            let sought = Voice::seek(ms).map(|()| format!("Jumped to {}.", clock(ms)));
            done(ctx, "seek in this track (live streams never can)", sought);
        }
        "volume" => {
            let percent = u16::try_from(command.int("percent").unwrap_or(100)).unwrap_or(100);
            let set = Voice::set_volume(percent).map(|()| format!("Volume {percent} %. 🔊"));
            done(ctx, "change the volume yet (it needs an Opus encoder)", set);
        }
        _ => return false,
    }
    true
}

#[cfg(test)]
mod tests {
    use super::{clock, parse_clock, progress_bar};

    #[test]
    fn clocks_and_bars() {
        assert_eq!(clock(83_000), "1:23");
        assert_eq!(clock(3_723_000), "1:02:03");
        assert_eq!(parse_clock("1:30"), Some(90_000));
        assert_eq!(parse_clock("90"), Some(90_000));
        assert_eq!(parse_clock("1:x"), None);
        assert_eq!(
            progress_bar(0, Some(100_000)),
            "🔘▬▬▬▬▬▬▬▬▬▬▬▬▬ 0:00 / 1:40"
        );
        assert!(progress_bar(100_000, Some(100_000)).starts_with("▬▬▬▬▬▬▬▬▬▬▬▬▬🔘"));
        assert_eq!(progress_bar(61_000, None), "🔴 live · 1:01");
    }
}
