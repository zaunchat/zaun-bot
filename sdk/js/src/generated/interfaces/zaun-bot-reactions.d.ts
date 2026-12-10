/// <reference path="./zaun-bot-types.d.ts" />
declare module 'zaun:bot/reactions@1.1.0' {
  /**
   * `reaction.list` (`VIEW_CHANNEL` + `READ_MESSAGE_HISTORY`): the members who reacted with
   * `emoji`, in id order after `after`, up to `limit` (1-100).
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function list(channelId: Id, messageId: Id, emoji: string, after: Id | undefined, limit: number): Array<Id>;
  /**
   * `reaction.remove` of member `member-id`'s reaction (`MANAGE_MESSAGES`, never the
   * owner's).
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function remove(channelId: Id, messageId: Id, emoji: string, memberId: Id): void;
  /**
   * `reaction.clear` (`MANAGE_MESSAGES`): every reaction on the message, or every one with
   * `emoji`. Each goes as a `reaction-removed` event.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function clear(channelId: Id, messageId: Id, emoji: string | undefined): void;
  export type Id = import('zaun:bot/types@1.1.0').Id;
  export type HostError = import('zaun:bot/types@1.1.0').HostError;
}
