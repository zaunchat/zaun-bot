/// <reference path="./zaun-bot-types.d.ts" />
declare module 'zaun:bot/voice@1.2.0' {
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
  /**
   * Removes the queued track at `index` (0 plays next); returns its title. `NOT_FOUND`
   * past the end.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function remove(index: number): string | undefined;
  /**
   * Moves the queued track at `from` to `to` (both 0-based); the tracks between shift.
   * `NOT_FOUND` past the end.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function move(from: number, to: number): void;
  /**
   * Puts the queue in a random order (the current track keeps playing).
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function shuffle(): void;
  /**
   * Empties the queue; the current track keeps playing.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function clearQueue(): void;
  /**
   * Sets what happens when a track ends (`off` when the bot joins).
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function setLoop(mode: LoopMode): void;
  /**
   * Jumps to `ms` into the current track (past the end: the track ends). `UNSUPPORTED`
   * for live streams and pushed audio, and on hosts that cannot seek; `CONFLICT` when
   * nothing plays.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function seek(ms: bigint): void;
  /**
   * Sets the playback volume, 0-200 % (100 when the bot joins; `BAD_REQUEST` above 200).
   * Changing it means decoding and re-encoding the Opus audio, so hosts without an Opus
   * encoder answer `UNSUPPORTED`: call it anyway and tell the member.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function setVolume(percent: number): void;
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
  export type Id = import('zaun:bot/types@1.2.0').Id;
  export type HostError = import('zaun:bot/types@1.2.0').HostError;
  /**
   * Where a track's audio comes from.
   */
  export type Source = SourceUrl | SourceOgg | SourcePushed;
  /**
   * An `https://` Ogg Opus or WebM Opus file or stream (WebM where the host demuxes it;
   * elsewhere a `track-error`), fetched by the host under the bot's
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
  /**
   * What happens when a track ends: go on (`off`), play it again (`track`), or put it at
   * the end of the queue (`queue`).
   * # Variants
   * 
   * ## `"off"`
   * 
   * ## `"track"`
   * 
   * ## `"queue"`
   */
  export type LoopMode = "off" | "track" | "queue";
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
     * The queued tracks' titles, in order (index 0 plays next).
     */
    queued: Array<string | undefined>,
    /**
     * What happens when a track ends.
     */
    loopMode: LoopMode,
    /**
     * How far into the current track playback is, in ms (0 when idle). Paused time does
     * not count.
     */
    positionMs: bigint,
    /**
     * The current track's length in ms, when known: `none` for live streams, pushed
     * audio, and files whose length the host cannot tell yet.
     */
    durationMs?: bigint,
    /**
     * The members in the bot's voice channel, the bot itself left out (empty when it is in
     * none). Empty means the bot is alone.
     */
    participants: Array<Id>,
  }
  /**
   * What happened, for `on-voice-event`.
   */
  export type VoiceEvent = VoiceEventTrackStart | VoiceEventTrackEnd | VoiceEventTrackError | VoiceEventMemberJoined | VoiceEventMemberLeft | VoiceEventEnded | VoiceEventQueueEnded | VoiceEventAudioLow | VoiceEventAudioClosed;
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
  /**
   * The last track played out with nothing queued (and no loop): the player is idle.
   * Not sent after `stop` or `leave`.
   */
  export interface VoiceEventQueueEnded {
    tag: 'queue-ended',
  }
  /**
   * The `audio` stream's buffer fell below its low-water mark: write more. The audio
   * still buffered, in ms. Sent again only after a write.
   */
  export interface VoiceEventAudioLow {
    tag: 'audio-low',
    val: number,
  }
  /**
   * The `audio` stream closed: drained after `close`, closed at once, or the stay ended.
   */
  export interface VoiceEventAudioClosed {
    tag: 'audio-closed',
  }
}
