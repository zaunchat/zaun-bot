/// <reference path="./zaun-bot-types.d.ts" />
declare module 'zaun:bot/messages@1.3.0' {
  /**
   * `message.send`. Returns the new message id.
   * 
   * In an end-to-end encrypted channel (`channels.encrypted`) only members holding the
   * channel's keys can post, and a bot the host runs never holds them: the host refuses
   * with `BAD_REQUEST`, detail `sealed`. The same holds for `edit`.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function send(channelId: Id, body: MessageBody, replyTo: Id | undefined): Id;
  /**
   * `message.edit` of one of the bot's messages (`BAD_REQUEST`, detail `sealed`, in an
   * encrypted channel, as `send`).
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
   * `message.pin` (`VIEW_CHANNEL` + `PIN_MESSAGES` in the channel): pins a live message of
   * `channel-id` that the bot may read under the `message.history` rules (`NOT_FOUND`
   * otherwise). At most 250 pins per channel (`CONFLICT`, detail `limit_reached`); a system
   * message cannot be pinned (`CONFLICT`, detail `invalid_state`). Pinning a pinned message
   * changes nothing. The host posts the "pinned a message" notice for the bot.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function pin(channelId: Id, messageId: Id): void;
  /**
   * `message.unpin`, as `pin`. Unpinning a message that is not pinned changes nothing.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function unpin(channelId: Id, messageId: Id): void;
  /**
   * `channel.pins` (`VIEW_CHANNEL` + `READ_MESSAGE_HISTORY`): up to `limit` (1-50) pins of
   * `channel-id`, newest pin first, pinned before `before` (a `pinned-at`). The next page is
   * `before` the last one's `pinned-at`; an empty page is the end. Messages the bot may no
   * longer read are left out, and without `message_content` their content is empty as in
   * `history`.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function pins(channelId: Id, before: Timestamp | undefined, limit: number): Array<PinnedMessage>;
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
  /**
   * `message.get` (`VIEW_CHANNEL` + `READ_MESSAGE_HISTORY`): one live message of
   * `channel-id`, as `history` would return it (`NOT_FOUND` for a message the bot may not
   * read under the history rules, deleted, or in another channel). Without
   * `message_content` its content is empty unless it concerns the bot, as in `history`.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function get(channelId: Id, messageId: Id): Message;
  export type Id = import('zaun:bot/types@1.3.0').Id;
  export type HostError = import('zaun:bot/types@1.3.0').HostError;
  export type Message = import('zaun:bot/types@1.3.0').Message;
  export type MessageBody = import('zaun:bot/types@1.3.0').MessageBody;
  export type PinnedMessage = import('zaun:bot/types@1.3.0').PinnedMessage;
  export type Timestamp = import('zaun:bot/types@1.3.0').Timestamp;
}
