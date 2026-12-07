/// <reference path="./zaun-bot-types.d.ts" />
declare module 'zaun:bot/dms@0.4.0' {
  /**
   * `dm.open`: the DM with `member-id`, created when there is none.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function open(memberId: Id): Channel;
  /**
   * `dm.close`: hides it from the bot's list.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function close(channelId: Id): void;
  /**
   * `dm.list`: the DMs the bot has open.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function listOpen(): Array<Channel>;
  export type Id = import('zaun:bot/types@0.4.0').Id;
  export type HostError = import('zaun:bot/types@0.4.0').HostError;
  export type Channel = import('zaun:bot/types@0.4.0').Channel;
}
