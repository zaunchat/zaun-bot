// `/tone`: a sine wave written sample by sample through the low-level `bot.audio` stream, paced by
// `audioLow` events instead of timers. Hosts without an Opus encoder cannot take PCM and answer
// `UNSUPPORTED`; the bot says so, and `/play` keeps working.
import { SlashCommandBuilder } from '@zaun/bot';
import { act, bot } from './bot.js';

const RATE = 48_000;
/** Samples written per `audioLow`: 0.5 s. */
const CHUNK = 24_000;

/** The tone being written, if any. */
let tone: { hz: number; next: number; total: number } | undefined;

/** The next `n` samples (fewer at the end), faded in and out over 10 ms against clicks. */
function samples(n: number): Int16Array {
  if (!tone) return new Int16Array();
  const t = tone;
  const end = Math.min(t.next + n, t.total);
  const fade = RATE / 100;
  const out = new Int16Array(end - t.next);
  for (let i = t.next; i < end; i++) {
    const edge = Math.min(i, t.total - 1 - i, fade) / fade;
    out[i - t.next] = Math.round(Math.sin((2 * Math.PI * t.hz * i) / RATE) * edge * 0.3 * 32767);
  }
  t.next = end;
  return out;
}

/** Writes the next chunk; closes the stream (after it plays) once everything is written. */
function feed(): void {
  if (!tone) return;
  if (tone.next < tone.total) {
    try {
      bot.audio.writePcm(samples(CHUNK));
    } catch {
      // BUSY: the buffer is full; the next audioLow writes again.
    }
  }
  if (tone.next >= tone.total) bot.audio.close();
}

bot.command(
  new SlashCommandBuilder().setName('tone').setDescription('Play a test tone (the low-level audio API)')
    .addIntegerOption((o) => o.setName('hz').setDescription('Pitch, 50 to 2000 (default 440)').setMinValue(50).setMaxValue(2000))
    .addIntegerOption((o) => o.setName('seconds').setDescription('Length, 1 to 10 (default 2)').setMinValue(1).setMaxValue(10)),
  (i) => act(i, () => {
    if (!i.isChatInputCommand()) return '';
    if (!bot.voice.state().channel) {
      const channel = i.member.voiceChannelId;
      if (!channel) return 'Join a voice channel first (or use /join).';
      bot.voice.join(channel);
    }
    const hz = i.options.getInteger('hz') ?? 440;
    const seconds = i.options.getInteger('seconds') ?? 2;
    bot.audio.open({ format: { pcm: { sampleRate: RATE, channels: 1 } }, title: 'Test tone' });
    tone = { hz, next: 0, total: seconds * RATE };
    feed();
    feed();
    return `Playing ${hz} Hz for ${seconds} s. 🎵`;
  }, 'encode audio yet (PCM needs an Opus encoder); /play still works'),
);

// The low-level stream wants more audio, or it closed.
bot.on('audioLow', feed);
bot.on('audioClose', () => {
  tone = undefined;
});
