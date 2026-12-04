/**
 * Low-level audio output (capability `voice`): the bot writes the audio itself instead of naming
 * tracks for the player. For synthesisers, text to speech, mixers, and formats the bot decodes on
 * its own. Output only: bots never receive members' audio.
 *
 * One stream at a time, in the bot's voice channel; opening it pauses the player and closing it
 * resumes the player. When the buffer runs low the bot gets `audioLow`, its cue to write more.
 */

import { call } from './errors.js';
import * as w from './wit.js';

/** `'opus'` packets the bot encodes, or 16-bit PCM the host encodes (needs an Opus encoder). */
export type AudioFormat = 'opus' | { pcm: { sampleRate: 8000 | 12000 | 16000 | 24000 | 48000; channels: 1 | 2 } };

export interface AudioStreamOptions {
  format: AudioFormat;
  /** `audioLow` fires when less than this is buffered, in ms (20–2000; default 200). */
  lowWaterMs?: number;
  /** Shown as the current title while the stream plays. */
  title?: string;
}

function format(f: AudioFormat): w.audioTypes.AudioFormat {
  return f === 'opus' ? { tag: 'opus' } : { tag: 'pcm', val: { sampleRate: f.pcm.sampleRate, channels: f.pcm.channels } };
}

/** The bot's audio output stream. Errors throw `ZaunError`. */
export const audio = {
  /**
   * Opens the stream, pausing the player. `CONFLICT` when the bot is in no voice channel or a
   * stream is open; `UNSUPPORTED` for a format the host cannot take (PCM without an encoder).
   */
  open(options: AudioStreamOptions): void {
    call(() => w.audio.open({ format: format(options.format), lowWaterMs: options.lowWaterMs, title: options.title }));
  },
  /** Opus packets (2.5–120 ms each, ≤ 1000 bytes); returns the ms buffered (`BUSY` past 3 s). */
  writeOpus(packets: Uint8Array[]): number {
    return call(() => w.audio.writeOpus(packets));
  },
  /** Interleaved samples, any count; returns the ms buffered (`BUSY` past 3 s). */
  writePcm(samples: Int16Array): number {
    return call(() => w.audio.writePcm(samples));
  },
  /** The audio written and not yet played, in ms (0 without a stream). */
  bufferedMs(): number {
    return w.audio.bufferedMs();
  },
  /** Drops everything buffered at once; the stream stays open. */
  clear(): void {
    call(() => w.audio.clear());
  },
  /** Closes the stream, after the buffer has played (`drain`, the default) or at once. */
  close(drain = true): void {
    w.audio.close(drain);
  },
};
