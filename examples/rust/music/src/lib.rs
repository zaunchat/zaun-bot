//! A music bot: `/join` a voice channel, `/play` an `https://` Ogg Opus file or stream,
//! `/queue`, `/skip`, `/pause`, `/resume`, `/stop`, `/leave`, and buttons on the
//! now-playing message.
//!
//! The host fetches and plays the audio in real time; the bot only says what to play. URLs
//! must be in the bot's `network` grant, and the audio must already be Opus (`.opus`, or
//! `.ogg` holding Opus): nothing is transcoded.

use zaun_bot::prelude::*;
use zaun_bot::types::OptionKind;
use zaun_bot::voice::{PlayerStatus, VoiceEvent};

#[derive(Default)]
struct Music;

fn controls() -> ActionRow {
    ActionRow::buttons([
        Button::secondary("music:pause", "Pause").emoji("⏸️"),
        Button::secondary("music:resume", "Resume").emoji("▶️"),
        Button::primary("music:skip", "Skip").emoji("⏭️"),
        Button::danger("music:stop", "Stop").emoji("⏹️"),
    ])
}

/// A short reply only the invoker sees.
fn note(ctx: &Context, text: impl Into<String>) {
    let _ = ctx.reply(Reply::new().content(text).ephemeral());
}

fn queue_text() -> String {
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

impl Bot for Music {
    fn commands(&mut self, _: &Config) -> Vec<ApplicationCommand> {
        let channel =
            CommandOptionBuilder::new(OptionKind::Channel, "channel", "A voice channel").required();
        let url = CommandOptionBuilder::string("url", "An https:// Ogg Opus file or stream")
            .required()
            .length(9, 500);
        let title = CommandOptionBuilder::string("title", "What to call it").length(1, 80);
        vec![
            SlashCommand::new("join", "Join a voice channel")
                .option(channel)
                .build(),
            SlashCommand::new("play", "Play now, or queue if something is playing")
                .option(url)
                .option(title)
                .build(),
            SlashCommand::new("queue", "What is playing and what comes next").build(),
            SlashCommand::new("skip", "Skip the current track").build(),
            SlashCommand::new("pause", "Pause").build(),
            SlashCommand::new("resume", "Resume").build(),
            SlashCommand::new("stop", "Stop and clear the queue").build(),
            SlashCommand::new("leave", "Leave the voice channel").build(),
        ]
    }

    fn on_command(&mut self, ctx: Context, command: CommandData) {
        match command.name.as_str() {
            "join" => match command.str("channel").map(Voice::join) {
                Some(Ok(())) => {
                    let _ = ctx.reply(Reply::new().content("Joined. 🎶").row(controls()));
                }
                Some(Err(e)) => note(&ctx, format!("Could not join: {}", e.code)),
                None => note(&ctx, "Pick a voice channel."),
            },
            "play" => {
                let (Some(url), title) = (command.str("url"), command.str("title")) else {
                    return;
                };
                let title = title.unwrap_or(url);
                let idle = Voice::state().status == PlayerStatus::Idle;
                let done = if idle {
                    Voice::play_url(url, Some(title)).map(|()| format!("Playing **{title}**"))
                } else {
                    Voice::enqueue_url(url, Some(title))
                        .map(|n| format!("Queued **{title}** (#{n})"))
                };
                match done {
                    Ok(text) => {
                        let _ = ctx.reply(Reply::new().content(text).row(controls()));
                    }
                    Err(e) if e.code == "CONFLICT" => note(&ctx, "Use /join first."),
                    Err(e) => note(&ctx, format!("Could not play: {}", e.code)),
                }
            }
            "queue" => note(&ctx, queue_text()),
            "skip" => {
                Voice::skip();
                note(&ctx, "Skipped.");
            }
            "pause" => {
                Voice::pause();
                note(&ctx, "Paused.");
            }
            "resume" => {
                Voice::resume();
                note(&ctx, "Resumed.");
            }
            "stop" => {
                Voice::stop();
                note(&ctx, "Stopped, queue cleared.");
            }
            "leave" => {
                Voice::leave();
                note(&ctx, "Bye. 👋");
            }
            _ => {}
        }
    }

    fn on_component(&mut self, ctx: Context, component: ComponentData) {
        match component.custom_id.as_str() {
            "music:pause" => Voice::pause(),
            "music:resume" => Voice::resume(),
            "music:skip" => Voice::skip(),
            "music:stop" => Voice::stop(),
            _ => return,
        }
        let _ = ctx.update_message(Reply::new().content(queue_text()).row(controls()));
    }

    fn on_voice_event(&mut self, event: VoiceEvent) {
        match event {
            // Members see "Listening to <track>" next to the bot while it plays.
            VoiceEvent::TrackStart(title) => zaun_bot::presence::set(
                zaun_bot::presence::Status::Online,
                zaun_bot::presence::Activity::listening(title.unwrap_or_else(|| "music".into())),
            ),
            VoiceEvent::TrackEnd(_) => {
                zaun_bot::presence::set(zaun_bot::presence::Status::Online, None);
            }
            VoiceEvent::TrackError(e) => log_info!("track failed: {e}"),
            VoiceEvent::Ended(why) => {
                zaun_bot::presence::set(zaun_bot::presence::Status::Online, None);
                log_info!("left voice: {}", why.unwrap_or_default());
            }
            _ => {}
        }
    }
}

export_bot!(Music);
