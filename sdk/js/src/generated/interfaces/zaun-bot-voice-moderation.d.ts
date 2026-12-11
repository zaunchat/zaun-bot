/// <reference path="./zaun-bot-types.d.ts" />
declare module 'zaun:bot/voice-moderation@1.2.0' {
  /**
   * Server-mutes (`true`) or unmutes the member (`MUTE_MEMBERS`).
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function mute(memberId: Id, muted: boolean): void;
  /**
   * Server-deafens (`true`) or undeafens the member (`DEAFEN_MEMBERS`).
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function deafen(memberId: Id, deafened: boolean): void;
  /**
   * Moves the member to voice channel `channel-id` (`MOVE_MEMBERS` in both channels; the
   * member needs `CONNECT` there).
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function move(memberId: Id, channelId: Id): void;
  /**
   * Disconnects the member from voice (`MOVE_MEMBERS`).
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function disconnect(memberId: Id): void;
  export type Id = import('zaun:bot/types@1.2.0').Id;
  export type HostError = import('zaun:bot/types@1.2.0').HostError;
}
