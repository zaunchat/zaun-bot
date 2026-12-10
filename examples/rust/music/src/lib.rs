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
use zaun_bot::voice::PlayerStatus;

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

    fn play(&self, cmd: &CommandInteraction) -> Result {
        let song = cmd.option("song").string()?;
        join_caller(cmd)?;
        let (url, title) = self
            .find(song, cmd.option("title").string().ok())
            .map_err(|why| Error::user(format!("Could not play: {why}.")))?;
        let done = if Voice::state().status == PlayerStatus::Idle {
            Voice::play_url(&url, Some(&title)).map(|()| format!("Playing **{title}**"))
        } else {
            Voice::enqueue_url(&url, Some(&title)).map(|n| format!("Queued **{title}** (#{n})"))
        };
        match done {
            Ok(text) => cmd.reply(CreateMessage::new().content(text).row(controls()))?,
            Err(e) => return Err(Error::user(format!("Could not play: {}", e.code))),
        };
        Ok(())
    }

    fn command(&mut self, cmd: &CommandInteraction) -> Result {
        if queue::handle(cmd) || player::handle(cmd) {
            return Ok(());
        }
        match cmd.name() {
            "join" => {
                let channel = cmd
                    .option("channel")
                    .id()
                    .map_err(|_| "Pick a voice channel.")?;
                Voice::join(channel)
                    .map_err(|e| Error::user(format!("Could not join: {}", e.code)))?;
                cmd.reply(CreateMessage::new().content("Joined. 🎶").row(controls()))?;
            }
            "play" => self.play(cmd)?,
            "tone" => {
                join_caller(cmd)?;
                self.tone = tone::start(cmd);
            }
            "queue" => note(cmd, queue_text()),
            "skip" => {
                Voice::skip();
                note(cmd, "Skipped.");
            }
            "pause" => {
                Voice::pause();
                note(cmd, "Paused.");
            }
            "resume" => {
                Voice::resume();
                note(cmd, "Resumed.");
            }
            "stop" => {
                Voice::stop();
                note(cmd, "Stopped, queue cleared.");
            }
            "leave" => {
                Voice::leave();
                note(cmd, "Bye. 👋");
            }
            _ => {}
        }
        Ok(())
    }
}

/// Joins the caller's voice channel when the bot is in none. Hosts before WIT 0.2.0 do not
/// say where the caller is: then the bot asks for `/join`, as it always did.
fn join_caller(cmd: &CommandInteraction) -> Result {
    if Voice::state().channel.is_some() {
        return Ok(());
    }
    let Some(channel) = cmd.member().voice().channel_id() else {
        return Err("Join a voice channel first (or use /join).".into());
    };
    Voice::join(channel)
        .map_err(|e| Error::user(format!("Could not join your channel: {}", e.code)))
}

impl EventHandler for Music {
    fn start(&mut self, _: &Context, config: &Config) -> Result {
        self.media = config.get("media_server").map(str::to_owned);
        Ok(())
    }

    fn config_update(&mut self, ctx: &Context, config: &Config) -> Result {
        self.start(ctx, config)
    }

    fn commands(&mut self, _: &Config) -> Vec<CreateCommand> {
        let channel =
            CreateCommandOption::new(OptionKind::Channel, "channel", "A voice channel").required();
        let song = CreateCommandOption::string("song", "A song to search for, or an audio URL")
            .required()
            .length(1, 500);
        let title = CreateCommandOption::string("title", "What to call it").length(1, 80);
        vec![
            CreateCommand::new("join", "Join a voice channel").option(channel),
            CreateCommand::new("play", "Play now, or queue if something is playing")
                .option(song)
                .option(title),
            CreateCommand::new("queue", "What is playing and what comes next"),
            CreateCommand::new("skip", "Skip the current track"),
            CreateCommand::new("pause", "Pause"),
            CreateCommand::new("resume", "Resume"),
            CreateCommand::new("stop", "Stop and clear the queue"),
            CreateCommand::new("leave", "Leave the voice channel"),
        ]
        .into_iter()
        .chain(queue::commands())
        .chain(player::commands())
        .chain([tone::command()])
        .collect()
    }

    fn interaction_create(&mut self, _: &Context, interaction: Interaction) -> Result {
        match interaction {
            Interaction::Command(cmd) => self.command(&cmd),
            Interaction::Button(click) => {
                match click.custom_id() {
                    "music:pause" => Voice::pause(),
                    "music:resume" => Voice::resume(),
                    "music:skip" => Voice::skip(),
                    "music:stop" => Voice::stop(),
                    _ => return Ok(()),
                }
                click.update(CreateMessage::new().content(queue_text()).row(controls()))?;
                Ok(())
            }
            _ => Ok(()),
        }
    }

    fn voice_event(&mut self, ctx: &Context, event: VoiceEvent) -> Result {
        use zaun_bot::presence::set;
        match event {
            // Members see "Listening to <track>" next to the bot while it plays.
            VoiceEvent::TrackStart(title) => set(
                Status::Online,
                Activity::listening(title.unwrap_or_else(|| "music".into())),
            ),
            VoiceEvent::TrackEnd(_) => set(Status::Online, None),
            VoiceEvent::TrackError(e) => ctx.log().warn(format!("track failed: {e}")),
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
                ctx.log()
                    .info(format!("left voice: {}", why.unwrap_or_default()));
            }
            _ => {}
        }
        Ok(())
    }
}

export_bot!(Music);
