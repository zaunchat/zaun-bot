/// <reference path="./zaun-bot-types.d.ts" />
declare module 'zaun:bot/channels@1.3.0' {
  /**
   * `channel.create`; the new channel.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function create(channel: NewChannel): Channel;
  /**
   * `channel.update`; the channel as it is now.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function edit(channelId: Id, edit: ChannelEdit): Channel;
  export { _delete as delete };
  /**
   * `channel.delete`, with its messages.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  function _delete(channelId: Id): void;
  /**
   * The channel's own overrides, as stored. A channel that follows its category has
   * none of its own: the category's apply.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function overrides(channelId: Id): Array<PermissionOverride>;
  /**
   * `channel.permissions.update`: sets each of `set` (replacing its target's override) and
   * removes the overrides of `remove`; up to 100 each, no target twice. A channel that
   * followed its category stops following it.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function setOverrides(channelId: Id, set: Array<PermissionOverride>, remove: Array<OverrideTarget>): void;
  /**
   * Whether the channel is end-to-end encrypted (`Channel.encrypted`, specification §8.18),
   * from `sync.snapshot`; `NOT_FOUND` for a channel the bot cannot see. Fixed when the
   * channel is created. A bot the host runs never holds an encrypted channel's keys: its
   * messages there arrive with empty `content` and no embeds or components (the metadata
   * stays: author, mentions, reply, attachment ids, reactions, pins), and the host refuses
   * its posts there (`BAD_REQUEST`, detail `sealed`).
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function encrypted(channelId: Id): boolean;
  /**
   * `channel.create` with `encrypted: true`: an end-to-end encrypted `text` or
   * `announcement` channel (`BAD_REQUEST`, detail `encrypted`, for another kind), otherwise
   * as `create`. The bot can manage it but never read or post in it.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function createEncrypted(channel: NewChannel): Channel;
  export type Id = import('zaun:bot/types@1.3.0').Id;
  export type HostError = import('zaun:bot/types@1.3.0').HostError;
  export type Channel = import('zaun:bot/types@1.3.0').Channel;
  export type PermissionOverride = import('zaun:bot/types@1.3.0').PermissionOverride;
  export type OverrideTarget = import('zaun:bot/types@1.3.0').OverrideTarget;
  export type NewChannel = import('zaun:bot/types@1.3.0').NewChannel;
  export type ChannelEdit = import('zaun:bot/types@1.3.0').ChannelEdit;
}
