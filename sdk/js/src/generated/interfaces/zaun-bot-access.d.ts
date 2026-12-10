/// <reference path="./zaun-bot-types.d.ts" />
declare module 'zaun:bot/access@1.1.0' {
  /**
   * Member `member-id`'s permissions in channel `channel-id` (a channel the bot can see),
   * or community-wide with `none`. Capability `members` for members the bot has not seen.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function permissionsOf(memberId: Id, channelId: Id | undefined): Permissions;
  /**
   * The bot's own.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function myPermissions(channelId: Id | undefined): Permissions;
  export type Id = import('zaun:bot/types@1.1.0').Id;
  export type HostError = import('zaun:bot/types@1.1.0').HostError;
  export type Permissions = import('zaun:bot/types@1.1.0').Permissions;
}
