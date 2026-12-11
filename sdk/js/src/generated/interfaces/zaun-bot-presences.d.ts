/// <reference path="./zaun-bot-types.d.ts" />
declare module 'zaun:bot/presences@1.2.0' {
  /**
   * Member `member-id`'s presence (`offline` when the host has none).
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function get(memberId: Id): Presence;
  /**
   * Every member's presence the host has, offline members left out.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function list(): Array<Presence>;
  export type Id = import('zaun:bot/types@1.2.0').Id;
  export type HostError = import('zaun:bot/types@1.2.0').HostError;
  export type Presence = import('zaun:bot/types@1.2.0').Presence;
}
