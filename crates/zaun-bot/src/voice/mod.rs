//! Voice channels and music (capability `voice`, ADR-0020).
//!
//! The host joins as the bot, end-to-end encrypted like any member, and plays audio for it in
//! real time; the bot only says what to play. Audio is Opus: an `https://` Ogg Opus (or, on
//! hosts that demux it, WebM Opus) file or stream the host fetches (under the bot's `network` grant, or an `http://` server next to
//! the host under its `local_network` grant), Ogg Opus bytes the bot holds, or Opus packets
//! the bot pushes. Nothing is transcoded.
//!
//! ```no_run
//! use zaun_bot::Voice;
//! # fn demo(channel: &str) -> Result<(), zaun_bot::types::HostError> {
//! Voice::join(channel)?;
//! Voice::play_url("https://music.example.org/intro.opus", Some("Intro"))?;
//! Voice::enqueue_url("https://music.example.org/song.opus", Some("Song"))?;
//! # Ok(()) }
//! ```

mod position;
mod queue;

use crate::bindings::zaun::bot::voice as wit;
pub use wit::{LoopMode, PlayerStatus, VoiceEvent, VoiceState};

use crate::types::HostError;

/// The bot's voice: one stay at a time.
#[derive(Debug, Clone, Copy, Default)]
pub struct Voice;

fn track(source: wit::Source, title: Option<&str>) -> wit::Track {
    wit::Track {
        source,
        title: title.map(str::to_owned),
    }
}

impl Voice {
    /// Joins voice channel `channel` (leaving another one); returns once audio can flow.
    ///
    /// # Errors
    /// `NOT_GRANTED` without the `voice` capability; `FORBIDDEN` without `CONNECT`/`SPEAK`.
    pub fn join(channel: &str) -> Result<(), HostError> {
        wit::join(channel)
    }

    /// Leaves; playback stops and the queue is cleared.
    pub fn leave() {
        wit::leave();
    }

    /// Plays an Ogg Opus file or stream now, replacing the current track: an `https://` URL
    /// on a `network` host, or an `http://`/`https://` URL on a `local_network` address. The
    /// SDK passes the URL through; the host checks it.
    ///
    /// # Errors
    /// `CONFLICT` when not in a voice channel; an address outside the grants shows up as a
    /// `TrackError` event when the track starts.
    pub fn play_url(url: &str, title: Option<&str>) -> Result<(), HostError> {
        wit::play(&track(wit::Source::Url(url.to_owned()), title))
    }

    /// Queues an Ogg Opus file or stream (as [`Voice::play_url`]); returns the queue's length.
    ///
    /// # Errors
    /// As [`Voice::play_url`]; `CONFLICT` with `limit_reached` past 100 tracks.
    pub fn enqueue_url(url: &str, title: Option<&str>) -> Result<u32, HostError> {
        wit::enqueue(&track(wit::Source::Url(url.to_owned()), title))
    }

    /// Plays Ogg Opus bytes (≤ 16 MiB) now.
    ///
    /// # Errors
    /// As [`Voice::play_url`].
    pub fn play_ogg(bytes: Vec<u8>, title: Option<&str>) -> Result<(), HostError> {
        wit::play(&track(wit::Source::Ogg(bytes), title))
    }

    /// Starts a track the bot feeds with [`Voice::push_opus`] until [`Voice::end_stream`].
    ///
    /// # Errors
    /// As [`Voice::play_url`].
    pub fn start_stream(title: Option<&str>) -> Result<(), HostError> {
        wit::play(&track(wit::Source::Pushed, title))
    }

    /// Opus packets (2.5–120 ms each, ≤ 1000 bytes) for the current stream; returns the ms
    /// buffered. Push about as fast as it plays.
    ///
    /// # Errors
    /// `BUSY` past 3 s buffered (push again later); `CONFLICT` without a stream track.
    pub fn push_opus(packets: &[Vec<u8>]) -> Result<u32, HostError> {
        wit::push(packets)
    }

    /// Ends the stream track once its buffered packets have played.
    pub fn end_stream() {
        wit::end_stream();
    }

    /// Ends the current track; the next queued one starts.
    pub fn skip() {
        wit::skip();
    }

    /// Ends the current track and clears the queue.
    pub fn stop() {
        wit::stop();
    }

    /// Pauses.
    pub fn pause() {
        wit::pause();
    }

    /// Resumes.
    pub fn resume() {
        wit::resume();
    }

    /// Where the bot is and what it plays.
    #[must_use]
    pub fn state() -> VoiceState {
        wit::state()
    }
}
