/// <reference path="./zaun-bot-types.d.ts" />
declare module 'zaun:bot/voice@0.2.0' {
  /**
   * Joins voice channel `channel` (leaving another one first). Returns once media can
   * flow (at most about 10 s). `FORBIDDEN` without `voice`, `CONNECT` or `SPEAK`.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function join(channel: Id): void;
  /**
   * Leaves; playback stops and the queue is cleared.
   */
  export function leave(): void;
  /**
   * Plays `track` now, replacing the current one; the queue stays.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function play(track: Track): void;
  /**
   * Adds `track` to the queue (≤ 100); returns the queue's length.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function enqueue(track: Track): number;
  /**
   * Ends the current track; the next one starts.
   */
  export function skip(): void;
  /**
   * Ends the current track and clears the queue.
   */
  export function stop(): void;
  export function pause(): void;
  export function resume(): void;
  /**
   * Opus packets (2.5 to 120 ms each, ≤ 1000 bytes) for the current `pushed` track.
   * Returns the audio buffered, in ms; `BUSY` past 3 s, so push about as fast as it plays.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function push(packets: Array<Uint8Array>): number;
  /**
   * The `pushed` track ends once its buffered packets have played.
   */
  export function endStream(): void;
  /**
   * Where the bot is and what it plays.
   */
  export function state(): VoiceState;
  export type Id = import('zaun:bot/types@0.2.0').Id;
  export type HostError = import('zaun:bot/types@0.2.0').HostError;
  /**
   * Where a track's audio comes from.
   */
  export type Source = SourceUrl | SourceOgg | SourcePushed;
  /**
   * An `https://` Ogg Opus file or stream, fetched by the host under the bot's
   * `network` grant (the server learns the host's address) and played as it arrives.
   * `http://` and `https://` URLs to a `local_network` address are fetched the same
   * way, without leaving the host's machine or network.
   */
  export interface SourceUrl {
    tag: 'url',
    val: string,
  }
  /**
   * Ogg Opus bytes the bot already holds (≤ 16 MiB).
   */
  export interface SourceOgg {
    tag: 'ogg',
    val: Uint8Array,
  }
  /**
   * Opus packets the bot pushes with `push`, until `end-stream`.
   */
  export interface SourcePushed {
    tag: 'pushed',
  }
  /**
   * Something to play.
   */
  export interface Track {
    source: Source,
    /**
     * Shown in events and `state`.
     */
    title?: string,
  }
  /**
   * # Variants
   * 
   * ## `"idle"`
   * 
   * ## `"playing"`
   * 
   * ## `"paused"`
   * 
   * ## `"auto-paused"`
   */
  export type PlayerStatus = "idle" | "playing" | "paused" | "auto-paused";
  export interface VoiceState {
    /**
     * The voice channel the bot is in.
     */
    channel?: Id,
    status: PlayerStatus,
    /**
     * The current track's title.
     */
    current?: string,
    /**
     * The queued tracks' titles, in order.
     */
    queued: Array<string | undefined>,
    /**
     * The members in the bot's voice channel, the bot itself left out (empty when it is in
     * none). Empty means the bot is alone.
     */
    participants: Array<Id>,
  }
  /**
   * What happened, for `on-voice-event`.
   */
  export type VoiceEvent = VoiceEventTrackStart | VoiceEventTrackEnd | VoiceEventTrackError | VoiceEventMemberJoined | VoiceEventMemberLeft | VoiceEventEnded;
  /**
   * A track started (its title).
   */
  export interface VoiceEventTrackStart {
    tag: 'track-start',
    val: string | undefined,
  }
  /**
   * A track ended: played out, skipped, stopped or failed.
   */
  export interface VoiceEventTrackEnd {
    tag: 'track-end',
    val: string | undefined,
  }
  /**
   * A track could not be read (the text names no URL).
   */
  export interface VoiceEventTrackError {
    tag: 'track-error',
    val: string,
  }
  /**
   * A member joined the bot's voice channel.
   */
  export interface VoiceEventMemberJoined {
    tag: 'member-joined',
    val: Id,
  }
  /**
   * A member left it.
   */
  export interface VoiceEventMemberLeft {
    tag: 'member-left',
    val: Id,
  }
  /**
   * The bot's stay ended (left, moved, disconnected, the host or relay went away).
   */
  export interface VoiceEventEnded {
    tag: 'ended',
    val: string | undefined,
  }
}
