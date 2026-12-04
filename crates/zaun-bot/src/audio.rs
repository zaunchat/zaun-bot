//! Low-level audio output (capability `voice`): the bot writes the audio itself instead of
//! naming tracks for [`Voice`](crate::Voice)'s player. For synthesisers, text to speech,
//! mixers, and formats the bot decodes on its own. Output only: bots never receive members'
//! audio.
//!
//! One stream at a time, in the bot's voice channel; opening it pauses the player and closing it
//! resumes the player. When the buffer runs low the bot gets
//! [`VoiceEvent::AudioLow`](crate::voice::VoiceEvent::AudioLow), its cue to write more.
//!
//! ```no_run
//! use zaun_bot::Audio;
//! # fn demo(samples: &[i16]) -> Result<(), zaun_bot::types::HostError> {
//! Audio::open_pcm(48_000, 1, Some("Beep"))?;   // UNSUPPORTED on hosts without an encoder
//! Audio::write_pcm(samples)?;                   // returns the ms buffered; BUSY past 3 s
//! Audio::close(true);                           // after the buffer has played
//! # Ok(()) }
//! ```

use crate::bindings::zaun::bot::audio as wit;
pub use wit::{AudioFormat, PcmFormat, StreamOptions};

use crate::types::HostError;

/// The bot's audio output stream.
#[derive(Debug, Clone, Copy, Default)]
pub struct Audio;

impl Audio {
    /// Opens the stream with every option.
    ///
    /// # Errors
    /// `CONFLICT` when the bot is in no voice channel or a stream is open; `UNSUPPORTED` for a
    /// format the host cannot take; `BAD_REQUEST` for values out of range.
    pub fn open(options: &StreamOptions) -> Result<(), HostError> {
        wit::open(options)
    }

    /// Opens a stream of Opus packets the bot encodes ([`Audio::write_opus`]).
    ///
    /// # Errors
    /// As [`Audio::open`].
    pub fn open_opus(title: Option<&str>) -> Result<(), HostError> {
        Self::open(&StreamOptions {
            format: AudioFormat::Opus,
            low_water_ms: None,
            title: title.map(str::to_owned),
        })
    }

    /// Opens a stream of 16-bit PCM ([`Audio::write_pcm`]) at `sample_rate` (8000, 12000,
    /// 16000, 24000 or 48000) with 1 or 2 interleaved channels; the host encodes it.
    ///
    /// # Errors
    /// As [`Audio::open`]; `UNSUPPORTED` on hosts without an Opus encoder.
    pub fn open_pcm(sample_rate: u32, channels: u8, title: Option<&str>) -> Result<(), HostError> {
        Self::open(&StreamOptions {
            format: AudioFormat::Pcm(PcmFormat {
                sample_rate,
                channels,
            }),
            low_water_ms: None,
            title: title.map(str::to_owned),
        })
    }

    /// Writes Opus packets (2.5–120 ms each, ≤ 1000 bytes); returns the ms buffered.
    ///
    /// # Errors
    /// `BUSY` past 3 s buffered (write again on `AudioLow`); `CONFLICT` without an `opus`
    /// stream.
    pub fn write_opus(packets: &[Vec<u8>]) -> Result<u32, HostError> {
        wit::write_opus(packets)
    }

    /// Writes interleaved samples, any count; returns the ms buffered.
    ///
    /// # Errors
    /// `BUSY` past 3 s buffered (write again on `AudioLow`); `CONFLICT` without a `pcm`
    /// stream.
    pub fn write_pcm(samples: &[i16]) -> Result<u32, HostError> {
        wit::write_pcm(samples)
    }

    /// The audio written and not yet played, in ms (0 without a stream).
    #[must_use]
    pub fn buffered_ms() -> u32 {
        wit::buffered_ms()
    }

    /// Drops everything buffered at once; the stream stays open.
    ///
    /// # Errors
    /// `CONFLICT` without a stream.
    pub fn clear() -> Result<(), HostError> {
        wit::clear()
    }

    /// Closes the stream, after the buffer has played (`drain`) or at once; the player
    /// resumes. [`VoiceEvent::AudioClosed`](crate::voice::VoiceEvent::AudioClosed) follows.
    pub fn close(drain: bool) {
        wit::close(drain);
    }
}
