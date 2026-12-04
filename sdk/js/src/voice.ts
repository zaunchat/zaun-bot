/** Voice channels and music (capability `voice`; the host plays the audio). */

import { ZaunError, call } from './errors.js';
import * as w from './wit.js';

/**
 * Something to play: an Ogg Opus or WebM Opus URL (WebM where the host demuxes it), `https://` on
 * a `network` host or `http://`/`https://` on a `local_network` address (the host checks it);
 * Ogg Opus bytes; or pushed Opus packets.
 */
export type TrackOptions =
  | { url: string; title?: string }
  | { ogg: Uint8Array; title?: string }
  | { pushed: true; title?: string };

/**
 * Where the bot is and what it plays. `positionMs` and `durationMs` are numbers here (the WIT
 * `u64`s, converted); `durationMs` is `undefined` for live streams and pushed audio.
 */
export type VoiceState = Omit<w.voiceTypes.VoiceState, 'positionMs' | 'durationMs'> & {
  positionMs: number;
  durationMs: number | undefined;
};
/** What happens when a track ends: `'off'`, `'track'` (repeat it) or `'queue'` (requeue it). */
export type LoopMode = w.voiceTypes.LoopMode;

function track(t: TrackOptions | string): w.voiceTypes.Track {
  if (typeof t === 'string') return { source: { tag: 'url', val: t }, title: undefined };
  if ('url' in t) return { source: { tag: 'url', val: t.url }, title: t.title };
  if ('ogg' in t) return { source: { tag: 'ogg', val: t.ogg }, title: t.title };
  return { source: { tag: 'pushed' }, title: t.title };
}

/** The bot's voice stay and player. Errors throw `ZaunError` (`FORBIDDEN` without grants). */
export const voice = {
  /** Joins a voice channel (leaving another first); returns once audio can flow. */
  join(channelId: string): void {
    call(() => w.voice.join(channelId));
  },
  /** Leaves; playback stops and the queue clears. */
  leave(): void {
    w.voice.leave();
  },
  /** Plays now, replacing the current track (a string is a URL). */
  play(t: TrackOptions | string): void {
    call(() => w.voice.play(track(t)));
  },
  /** Adds to the queue (≤ 100); returns its length. */
  enqueue(t: TrackOptions | string): number {
    return call(() => w.voice.enqueue(track(t)));
  },
  skip(): void {
    w.voice.skip();
  },
  /** Ends the current track and clears the queue. */
  stop(): void {
    w.voice.stop();
  },
  /**
   * Removes the queued track at `index` (0 plays next); returns its title. Throws `NOT_FOUND`
   * past the end. Like every queue call, `UNSUPPORTED` on hosts without queue control.
   */
  remove(index: number): string | undefined {
    return call(() => w.voice.remove(index));
  },
  /** Moves the queued track at `from` to `to` (both 0-based); the tracks between shift. */
  moveTrack(from: number, to: number): void {
    call(() => w.voice.move(from, to));
  },
  /** Puts the queue in a random order; the current track keeps playing. */
  shuffle(): void {
    call(() => w.voice.shuffle());
  },
  /** Empties the queue; unlike `stop`, the current track keeps playing. */
  clearQueue(): void {
    call(() => w.voice.clearQueue());
  },
  /** Sets what happens when a track ends. */
  setLoop(mode: LoopMode): void {
    call(() => w.voice.setLoop(mode));
  },
  pause(): void {
    w.voice.pause();
  },
  resume(): void {
    w.voice.resume();
  },
  /** Opus packets for the current `pushed` track; returns ms buffered (`BUSY` past 3 s). */
  push(packets: Uint8Array[]): number {
    return call(() => w.voice.push(packets));
  },
  /** The `pushed` track ends once its buffer has played. */
  endStream(): void {
    w.voice.endStream();
  },
  state(): VoiceState {
    const s = w.voice.state();
    return { ...s, positionMs: Number(s.positionMs), durationMs: s.durationMs === undefined ? undefined : Number(s.durationMs) };
  },
  /**
   * Jumps to `ms` into the current track; past the end, the track ends. Throws `UNSUPPORTED` for
   * live streams and pushed audio, and on hosts that cannot seek; `CONFLICT` when nothing plays.
   */
  seek(ms: number): void {
    call(() => w.voice.seek(BigInt(Math.max(0, Math.floor(ms)))));
  },
  /**
   * Sets the playback volume, 0–200 % (100 when the bot joins). Throws `ZaunError` `BAD_REQUEST`
   * (detail `percent`) outside 0–200, checked before the call, and `UNSUPPORTED` on hosts without
   * an Opus encoder, which is most of them for now: tell the member and go on.
   */
  setVolume(percent: number): void {
    if (!Number.isInteger(percent) || percent < 0 || percent > 200) throw new ZaunError('BAD_REQUEST', 'percent');
    call(() => w.voice.setVolume(percent));
  },
};
