/// <reference path="./zaun-bot-types.d.ts" />
declare module 'zaun:bot/audio@0.4.0' {
  /**
   * Opens the stream in the bot's voice channel, pausing the player. `CONFLICT` when the
   * bot is in no voice channel or a stream is open; `UNSUPPORTED` for a format the host
   * cannot take; `BAD_REQUEST` for a rate, channel count or low-water mark out of range.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function open(options: StreamOptions): void;
  /**
   * Opus packets, for an `opus` stream. Returns the audio buffered, in ms; `BUSY` past 3 s.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function writeOpus(packets: Array<Uint8Array>): number;
  /**
   * Interleaved samples, for a `pcm` stream; any count (the host frames them). Returns the
   * audio buffered, in ms; `BUSY` past 3 s.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function writePcm(samples: Int16Array): number;
  /**
   * The audio written and not yet played, in ms (0 without a stream).
   */
  export function bufferedMs(): number;
  /**
   * Drops everything buffered at once, keeping the stream open (to interrupt speech).
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function clear(): void;
  /**
   * Closes the stream: once the buffer has played (`drain`), or at once. The player
   * resumes. Nothing happens without a stream.
   */
  export function close(drain: boolean): void;
  export type HostError = import('zaun:bot/types@0.4.0').HostError;
  /**
   * PCM the host encodes to Opus.
   */
  export interface PcmFormat {
    /**
     * 8000, 12000, 16000, 24000 or 48000 Hz (Opus's own rates; nothing is resampled).
     */
    sampleRate: number,
    /**
     * 1 (mono) or 2 (stereo, interleaved left-right).
     */
    channels: number,
  }
  /**
   * How the bot's audio is encoded.
   */
  export type AudioFormat = AudioFormatOpus | AudioFormatPcm;
  /**
   * Opus packets (2.5-120 ms each, at most 1000 bytes), sent as they are.
   */
  export interface AudioFormatOpus {
    tag: 'opus',
  }
  /**
   * Signed 16-bit PCM, encoded to Opus by the host: `UNSUPPORTED` on hosts without an
   * Opus encoder.
   */
  export interface AudioFormatPcm {
    tag: 'pcm',
    val: PcmFormat,
  }
  export interface StreamOptions {
    format: AudioFormat,
    /**
     * Send `audio-low` when less than this is buffered, in ms (20-2000; default 200).
     */
    lowWaterMs?: number,
    /**
     * Shown as the current title in `voice-state` while the stream plays.
     */
    title?: string,
  }
}
