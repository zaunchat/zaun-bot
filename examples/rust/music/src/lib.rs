//! A music bot: `/play` a song by name (through the media server beside the host) or an Ogg
//! Opus URL, joining the caller's voice channel when the bot is in none; `/join`, `/queue`,
//! `/skip`, `/pause`, `/resume`, `/stop`, `/leave`, queue control (`/remove`, `/move`,
//! `/shuffle`, `/clear`, `/loop`), `/nowplaying` with a progress bar, `/seek`, `/volume`, `/tone` (the low-level audio API), and buttons on the now-playing message. It leaves when
//! everyone else has left.
//!
//! The host fetches and plays the audio in real time; the bot only says what to play. The
//! media server's address is the `media_server` setting (`[config]` in `zaun-bot.toml`); without
//! one, or when the host refuses `local_network`, `/play` takes direct URLs only.

mod media;
mod player;
mod queue;
mod tone;
mod ui;

use ui::{controls, note, queue_text};
use zaun_bot::prelude::*;
use zaun_bot::types::OptionKind;
use zaun_bot::voice::{PlayerStatus, VoiceEvent};

#[derive(Default)]
struct Music {
    /// The `media_server` setting.
    media: Option<String>,
    /// A `/tone` still being written.
    tone: Option<tone::Tone>,
}

impl Music {
    /// A URL as is, or a search through the media server: (url, title).
    fn find(&self, song: &str, title: Option<&str>) -> Result<(String, String), String> {
        if song.starts_with("https://") || song.starts_with("http://") {
            return Ok((song.to_owned(), title.unwrap_or(song).to_owned()));
        }
        let Some(server) = &self.media else {
            return Err("no media server is set up: give an Ogg Opus URL instead".to_owned());
        };
        let found = media::resolve(server, song)?;
        Ok((found.url, title.map_or(found.title, str::to_owned)))
    }

    fn play(&self, ctx: &Context, command: &CommandData) {
        let Some(song) = command.str("song") else {
            return;
        };
        if let Err(why) = join_caller(ctx) {
            return note(ctx, why);
        }
        let (url, title) = match self.find(song, command.str("title")) {
            Ok(found) => found,
            Err(why) => return note(ctx, format!("Could not play: {why}.")),
        };
        let done = if Voice::state().status == PlayerStatus::Idle {
            Voice::play_url(&url, Some(&title)).map(|()| format!("Playing **{title}**"))
        } else {
            Voice::enqueue_url(&url, Some(&title)).map(|n| format!("Queued **{title}** (#{n})"))
        };
        match done {
            Ok(text) => {
                let _ = ctx.reply(Reply::new().content(text).row(controls()));
            }
            Err(e) => note(ctx, format!("Could not play: {}", e.code)),
        }
    }
}

/// Joins the caller's voice channel when the bot is in none. Hosts before WIT 0.2.0 do not
/// say where the caller is: then the bot asks for `/join`, as it always did.
fn join_caller(ctx: &Context) -> Result<(), String> {
    if Voice::state().channel.is_some() {
        return Ok(());
    }
    let Some(channel) = &ctx.member.voice_channel else {
        return Err("Join a voice channel first (or use /join).".to_owned());
    };
    Voice::join(channel).map_err(|e| format!("Could not join your channel: {}", e.code))
}

impl Bot for Music {
    fn on_start(&mut self, config: &Config) {
        self.media = config.get("media_server").map(str::to_owned);
    }

    fn on_config(&mut self, config: &Config) {
        self.on_start(config);
    }

    fn commands(&mut self, _: &Config) -> Vec<ApplicationCommand> {
        let channel =
            CommandOptionBuilder::new(OptionKind::Channel, "channel", "A voice channel").required();
        let song = CommandOptionBuilder::string("song", "A song to search for, or an audio URL")
            .required()
            .length(1, 500);
        let title = CommandOptionBuilder::string("title", "What to call it").length(1, 80);
        vec![
            SlashCommand::new("join", "Join a voice channel")
                .option(channel)
                .build(),
            SlashCommand::new("play", "Play now, or queue if something is playing")
                .option(song)
                .option(title)
                .build(),
            SlashCommand::new("queue", "What is playing and what comes next").build(),
            SlashCommand::new("skip", "Skip the current track").build(),
            SlashCommand::new("pause", "Pause").build(),
            SlashCommand::new("resume", "Resume").build(),
            SlashCommand::new("stop", "Stop and clear the queue").build(),
            SlashCommand::new("leave", "Leave the voice channel").build(),
        ]
        .into_iter()
        .chain(queue::commands())
        .chain(player::commands())
        .chain([tone::command()])
        .collect()
    }

    fn on_command(&mut self, ctx: Context, command: CommandData) {
        if queue::handle(&ctx, &command) || player::handle(&ctx, &command) {
            return;
        }
        match command.name.as_str() {
            "join" => match command.str("channel").map(Voice::join) {
                Some(Ok(())) => {
                    let _ = ctx.reply(Reply::new().content("Joined. 🎶").row(controls()));
                }
                Some(Err(e)) => note(&ctx, format!("Could not join: {}", e.code)),
                None => note(&ctx, "Pick a voice channel."),
            },
            "play" => self.play(&ctx, &command),
            "tone" => match join_caller(&ctx) {
                Ok(()) => self.tone = tone::start(&ctx, &command),
                Err(why) => note(&ctx, why),
            },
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
        use zaun_bot::presence::{Activity, Status, set};
        match event {
            // Members see "Listening to <track>" next to the bot while it plays.
            VoiceEvent::TrackStart(title) => set(
                Status::Online,
                Activity::listening(title.unwrap_or_else(|| "music".into())),
            ),
            VoiceEvent::TrackEnd(_) => set(Status::Online, None),
            VoiceEvent::TrackError(e) => log_info!("track failed: {e}"),
            // The low-level stream wants more audio, or it closed.
            VoiceEvent::AudioLow(_) => {
                if let Some(tone) = &mut self.tone {
                    tone.feed();
                }
            }
            VoiceEvent::AudioClosed => self.tone = None,
            // Everyone else left: stop playing to an empty room.
            VoiceEvent::MemberLeft(_) if Voice::state().participants.is_empty() => Voice::leave(),
            VoiceEvent::Ended(why) => {
                set(Status::Online, None);
                log_info!("left voice: {}", why.unwrap_or_default());
            }
            _ => {}
        }
    }
}

export_bot!(Music);
