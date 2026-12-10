/** `GuildMember`: a community member you can act on. */

import type * as wit from 'zaun:bot/types@1.1.0';
import type { BanOptions } from '../../moderation.js';
import { userMention } from '../../mention.js';
import { Permissions } from '../../permissions.js';
import * as w from '../../wit.js';
import { request, requestSync } from '../request.js';
import type { MessageCreateOptions } from '../payload.js';
import type { Client } from '../client.js';
import type { Community } from './community.js';
import type { Message } from './message.js';
import type { BaseChannel, DMChannel } from './channels.js';
import type { Presence } from './event-objects.js';
import { GuildMemberRoleManager } from './member-roles.js';
import type { User } from './user.js';
import { VoiceState } from './voice-state.js';

export type { BanOptions };

/**
 * A member as the bot last saw it. Getters read that copy; every method asks the host, which
 * checks the bot's permissions as for any member, and resolves once it agreed.
 *
 * ```ts
 * client.on('guildMemberAdd', async (member) => {
 *   await member.roles.add(newcomerRoleId);
 *   await member.send(`Welcome, ${member.displayName}!`).catch(() => {}); // DMs may be off
 * });
 * ```
 */
export class GuildMember {
  /** The WIT record. */
  raw: wit.Member;
  /** Whether only the id is known (a member the bot has not seen, e.g. one that left). */
  partial: boolean;
  /** When the member's timeout ends, ms; `null` when the bot saw none. */
  communicationDisabledUntilTimestamp: number | null = null;
  /** The member's roles. */
  readonly roles: GuildMemberRoleManager;

  constructor(readonly client: Client, data: wit.Member | { memberId: string }) {
    this.partial = !('displayName' in data);
    this.raw = 'displayName' in data ? data : {
      memberId: data.memberId, displayName: '', roleIds: [], joinedAt: 0n,
      botId: undefined, voiceChannel: undefined, statusText: undefined, statusEmoji: undefined,
    };
    this.roles = new GuildMemberRoleManager(this);
  }

  /** @internal Replaces the data with a newer record. */
  _patch(data: wit.Member): this {
    this.raw = data;
    this.partial = false;
    return this;
  }

  get id(): string {
    return this.raw.memberId;
  }

  /** The member's identity. */
  get user(): User {
    return this.client.users._add(this.id);
  }

  /** The name others see (Zaun has one name per member, no separate nickname). */
  get displayName(): string {
    return this.raw.displayName;
  }

  /** The same as {@link displayName}. */
  get nickname(): string {
    return this.raw.displayName;
  }

  get joinedTimestamp(): number {
    return Number(this.raw.joinedAt);
  }

  get joinedAt(): Date {
    return new Date(this.joinedTimestamp);
  }

  get community(): Community {
    return this.client.community;
  }

  /** The same as {@link community}. */
  get guild(): Community {
    return this.client.community;
  }

  /** Its voice state: the channel it is in, and mutes, as the bot last saw them. */
  get voice(): VoiceState {
    return this.client.community.voiceStates.get(this.id)
      ?? new VoiceState(this.client, { memberId: this.id, channelId: this.raw.voiceChannel });
  }

  /**
   * Its community-wide permissions, as the host's permission engine computes them (the owner,
   * timeouts and lockdowns included; zaun:bot 1.1). A host call; throws `ZaunAPIError`.
   */
  get permissions(): Permissions {
    return new Permissions(requestSync('access.permissionsOf', () => w.access.permissionsOf(this.id, undefined)));
  }

  /** Its permissions in `channel`, overrides included, as the host computes them. */
  permissionsIn(channel: BaseChannel | string): Permissions {
    const id = typeof channel === 'string' ? channel : channel.id;
    return new Permissions(requestSync('access.permissionsOf', () => w.access.permissionsOf(this.id, id)));
  }

  /** What its cached roles grant at community level: an estimate without a host call. */
  get rolePermissions(): Permissions {
    return Permissions.fromRoles(this.raw.roleIds, this.client.community.roles.cache.map((r) => r.raw));
  }

  /** Its presence, from `presenceUpdate` or a fetch (`community.presences.fetch(id)`). */
  get presence(): Presence | null {
    return this.client.community.presences.cache.get(this.id) ?? null;
  }

  /** Its custom status, until it expires. */
  get customStatus(): { text: string | undefined; emoji: string | undefined } {
    return { text: this.raw.statusText, emoji: this.raw.statusEmoji };
  }

  /** Whether it is timed out now (as far as the bot saw). */
  isCommunicationDisabled(): boolean {
    return this.communicationDisabledUntilTimestamp !== null && this.communicationDisabledUntilTimestamp > Date.now();
  }

  /** `<@id>`. */
  toString(): string {
    return userMention(this.id);
  }

  /** Sends a direct message (capability `dms`); see `User.send`. */
  send(payload: MessageCreateOptions): Promise<Message> {
    return this.user.send(payload);
  }

  /** The DM channel with the member (capability `dms`). */
  createDM(): Promise<DMChannel> {
    return this.user.createDM();
  }

  /** Removes it from the community (`KICK_MEMBERS`, and above it). */
  kick(reason?: string): Promise<GuildMember> {
    return request('community.kick', () => (w.community.kick(this.id, reason), this));
  }

  /** Bans it (`BAN_MEMBERS`, and above it). */
  ban(options: BanOptions = {}): Promise<GuildMember> {
    return request('community.ban', () => (w.community.ban(this.id, options.reason, options.deleteMessageSeconds), this));
  }

  /** Times it out for `ms` from now; `null` lifts it (`TIMEOUT_MEMBERS`). */
  timeout(ms: number | null, reason?: string): Promise<GuildMember> {
    return this.disableCommunicationUntil(ms === null ? null : Date.now() + ms, reason);
  }

  /** Times it out until `until` (ms or a `Date`); `null` lifts it. */
  disableCommunicationUntil(until: number | Date | null, reason?: string): Promise<GuildMember> {
    const t = until === null ? null : typeof until === 'number' ? until : until.getTime();
    return request('community.timeout', () => {
      w.community.timeout(this.id, t === null ? undefined : BigInt(Math.round(t)), reason);
      this.communicationDisabledUntilTimestamp = t;
      return this;
    });
  }

  /**
   * Renames it (`MANAGE_NICKNAMES`, and above it): 1–32 characters. Zaun has no separate
   * nickname, so this changes the name everyone sees, and `null` is refused. `reason` is not
   * recorded (the host's rename takes none).
   */
  setNickname(name: string, _reason?: string): Promise<GuildMember> {
    return request('community.setDisplayName', () => {
      w.community.setDisplayName(this.id, name);
      this.raw = { ...this.raw, displayName: name };
      return this;
    });
  }

  /** Asks the host for the member again. */
  fetch(): Promise<GuildMember> {
    return this.client.community.members.fetch(this.id, { force: true }) as Promise<GuildMember>;
  }
}
