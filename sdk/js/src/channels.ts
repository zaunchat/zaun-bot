/**
 * Creating, editing and deleting channels, and their permission overrides (zaun:bot 1.0). Each
 * call is an ordinary command on the bot's member: `MANAGE_CHANNELS`, and `MANAGE_ROLES` for
 * overrides; an override may change only bits the bot holds, for roles below its own and
 * members below it (or itself).
 */

import type * as wit from 'zaun:bot/types@1.3.0';
import { call } from './errors.js';
import * as w from './wit.js';

/** An override for a role (`EVERYONE_ROLE_ID` for every member). */
export function roleOverride(roleId: string, allow: bigint, deny = 0n): wit.PermissionOverride {
  return { target: { tag: 'role', val: roleId }, allow, deny };
}

/** An override for one member. */
export function memberOverride(memberId: string, allow: bigint, deny = 0n): wit.PermissionOverride {
  return { target: { tag: 'member', val: memberId }, allow, deny };
}

/** Channels (`MANAGE_CHANNELS`) and their overrides (`MANAGE_ROLES`). */
export const channels = {
  /** `channel.create`; the new channel. */
  create(channel: wit.NewChannel): wit.Channel {
    return call(() => w.channels.create(channel));
  },
  /** `channel.update`; leave a field `undefined` to keep it. */
  edit(channelId: string, edit: wit.ChannelEdit): wit.Channel {
    return call(() => w.channels.edit(channelId, edit));
  },
  /** `channel.delete`, with its messages. */
  delete(channelId: string): void {
    call(() => w.channels.delete(channelId));
  },
  /** The channel's own overrides, as stored. */
  overrides(channelId: string): wit.PermissionOverride[] {
    return call(() => w.channels.overrides(channelId));
  },
  /** Sets each of `set` and removes the overrides of `remove`. */
  setOverrides(channelId: string, set: wit.PermissionOverride[], remove: wit.OverrideTarget[] = []): void {
    call(() => w.channels.setOverrides(channelId, set, remove));
  },
  /**
   * Whether the channel is end-to-end encrypted (zaun:bot 1.3); fixed when it was created. A
   * bot never holds an encrypted channel's keys: its messages arrive with empty content, and
   * the host refuses the bot's posts there (`BAD_REQUEST`, detail `sealed`).
   */
  encrypted(channelId: string): boolean {
    return call(() => w.channels.encrypted(channelId));
  },
  /** `channel.create` end-to-end encrypted (zaun:bot 1.3): a `text` or `announcement` channel. */
  createEncrypted(channel: wit.NewChannel): wit.Channel {
    return call(() => w.channels.createEncrypted(channel));
  },
};
