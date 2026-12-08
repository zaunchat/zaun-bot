/// <reference path="./zaun-bot-types.d.ts" />
declare module 'zaun:bot/messages@0.5.0' {
  /**
   * `message.send`. Returns the new message id.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function send(channelId: Id, body: MessageBody, replyTo: Id | undefined): Id;
  /**
   * `message.edit` of one of the bot's messages.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function edit(channelId: Id, messageId: Id, body: MessageBody): void;
  export { _delete as delete };
  /**
   * `message.delete`.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  function _delete(channelId: Id, messageId: Id): void;
  /**
   * `reaction.add`.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function react(channelId: Id, messageId: Id, emoji: string): void;
  /**
   * `reaction.remove` of the bot's own reaction.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function unreact(channelId: Id, messageId: Id, emoji: string): void;
  /**
   * `message.history`: up to `limit` (1-100) messages before `before`.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function history(channelId: Id, before: bigint | undefined, limit: number): Array<Message>;
  /**
   * `message.bulk_delete`: up to 100 messages of `channel-id` at once (`MANAGE_MESSAGES`,
   * and above each author in the hierarchy; one `messages-bulk-deleted` event). Ids that
   * name no live message of the channel are skipped. Returns the ids deleted.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function bulkDelete(channelId: Id, messageIds: Array<Id>): Array<Id>;
  /**
   * Uploads a file for the bot's next message (capability `attachments`). Returns the
   * attachment id to put in `message-body.attachments`.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function upload(channelId: Id, name: string, mime: string, bytes: Uint8Array): Id;
  /**
   * A direct message to member `member-id` (capability `dms`): opens the DM when needed,
   * then sends. Returns the DM's channel id and the message id.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function dm(memberId: Id, body: MessageBody): [Id, Id];
  export type Id = import('zaun:bot/types@0.5.0').Id;
  export type HostError = import('zaun:bot/types@0.5.0').HostError;
  export type Message = import('zaun:bot/types@0.5.0').Message;
  export type MessageBody = import('zaun:bot/types@0.5.0').MessageBody;
}
