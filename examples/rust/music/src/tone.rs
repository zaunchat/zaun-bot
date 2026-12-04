//! `/tone`: a sine wave written sample by sample through the low-level [`Audio`] stream, paced
//! by `AudioLow` events instead of timers. Hosts without an Opus encoder cannot take PCM and
//! answer `UNSUPPORTED`; the bot says so, and `/play` keeps working.

use std::f64::consts::TAU;

use zaun_bot::prelude::*;

use crate::ui::done;

const RATE: u32 = 48_000;
/// Samples written per `AudioLow`: 0.5 s.
const CHUNK: u64 = 24_000;

/// The command this module answers.
pub fn command() -> ApplicationCommand {
    SlashCommand::new("tone", "Play a test tone (the low-level audio API)")
        .option(
            CommandOptionBuilder::integer("hz", "Pitch, 50 to 2000 (default 440)")
                .range(50.0, 2000.0),
        )
        .option(
            CommandOptionBuilder::integer("seconds", "Length, 1 to 10 (default 2)")
                .range(1.0, 10.0),
        )
        .build()
}

/// A tone being written.
pub struct Tone {
    hz: f64,
    next: u64,
    total: u64,
}

impl Tone {
    /// The next `n` samples (fewer at the end), faded in and out over 10 ms against clicks.
    fn samples(&mut self, n: u64) -> Vec<i16> {
        let end = (self.next + n).min(self.total);
        let fade = u64::from(RATE / 100);
        let out = (self.next..end)
            .map(|i| {
                let edge = i.min(self.total - 1 - i).min(fade) as f64 / fade as f64;
                let t = i as f64 / f64::from(RATE);
                ((TAU * self.hz * t).sin() * edge * 0.3 * f64::from(i16::MAX)) as i16
            })
            .collect();
        self.next = end;
        out
    }

    /// Writes the next chunk; closes the stream (after it plays) once everything is written.
    pub fn feed(&mut self) {
        if self.next < self.total {
            let _ = Audio::write_pcm(&self.samples(CHUNK));
        }
        if self.next >= self.total {
            Audio::close(true);
        }
    }
}

/// Answers `/tone`: opens a 48 kHz mono PCM stream and writes the first second.
pub fn start(ctx: &Context, command: &CommandData) -> Option<Tone> {
    let hz = command.int("hz").unwrap_or(440).clamp(50, 2000);
    let seconds = command.int("seconds").unwrap_or(2).clamp(1, 10);
    let opened = Audio::open_pcm(RATE, 1, Some("Test tone"));
    let ok = opened.is_ok();
    done(
        ctx,
        "encode audio yet (PCM needs an Opus encoder); /play still works",
        opened.map(|()| format!("Playing {hz} Hz for {seconds} s. 🎵")),
    );
    if !ok {
        return None;
    }
    let mut tone = Tone {
        hz: hz as f64,
        next: 0,
        total: u64::try_from(seconds).unwrap_or(2) * u64::from(RATE),
    };
    tone.feed();
    tone.feed();
    Some(tone)
}
