/**
 * Members as objects you can act on, like discord.js's `GuildMember`:
 * `interaction.member.send(...)`, `member.roles.add(...)`. A `Member` keeps every field of the
 * WIT record, so it can be passed wherever a record is expected.
 */

import type * as wit from 'zaun:bot/types@0.5.0';
import { call } from './errors.js';
import { userMention } from './mention.js';
import { toBody, type MessagePayload } from './message.js';
import { ban as banMember, type BanOptions } from './moderation.js';
import * as w from './wit.js';

/** A member's roles and the calls that change them (the bot needs `MANAGE_ROLES`). */
export class MemberRoles {
  constructor(private readonly member: Member) {}

  /** The member's role ids, as the bot last saw them. */
  get ids(): readonly string[] {
    return this.member.roleIds;
  }

  has(roleId: string): boolean {
    return this.member.roleIds.includes(roleId);
  }

  /** Gives the member a role below the bot's own. */
  add(roleId: string): void {
    call(() => w.community.addRole(this.member.memberId, roleId));
  }

  /** Takes a role away. */
  remove(roleId: string): void {
    call(() => w.community.removeRole(this.member.memberId, roleId));
  }
}

/** A community member (discord.js's `GuildMember`). */
export class Member implements wit.Member {
  readonly memberId: string;
  readonly displayName: string;
  readonly roleIds: string[];
  readonly joinedAt: bigint;
  /** Set only for bots. */
  readonly botId: string | undefined;
  /** The voice channel the member is in, if any (and if the bot can see it). */
  readonly voiceChannel: string | undefined;
  /** The member's custom status text, until it expires. */
  readonly statusText: string | undefined;
  /** The custom status emoji. */
  readonly statusEmoji: string | undefined;
  /** Role ids and `add` / `remove` / `has`. */
  readonly roles: MemberRoles;

  constructor(raw: wit.Member) {
    this.memberId = raw.memberId;
    this.displayName = raw.displayName;
    this.roleIds = raw.roleIds;
    this.joinedAt = raw.joinedAt;
    this.botId = raw.botId;
    this.voiceChannel = raw.voiceChannel;
    this.statusText = raw.statusText;
    this.statusEmoji = raw.statusEmoji;
    this.roles = new MemberRoles(this);
  }

  /** The member id (discord.js: `member.id`). */
  get id(): string {
    return this.memberId;
  }

  /**
   * The voice channel the member is in (discord.js: `member.voice.channelId`), if any and if the
   * bot can see it. Always filled for an interaction's invoker, so `/play` can join them.
   */
  get voiceChannelId(): string | undefined {
    return this.voiceChannel;
  }

  /** The text that shows a mention of the member, `<@id>` (it notifies only if the message's
   * `mentions` names the member too). */
  mention(): string {
    return userMention(this.memberId);
  }

  /** `<@id>`, as discord.js's `${member}`. */
  toString(): string {
    return this.mention();
  }

  /** Whether the member is a bot (discord.js: `user.bot`). */
  get bot(): boolean {
    return this.botId !== undefined;
  }

  /** When the member joined, ms since the epoch. */
  get joinedTimestamp(): number {
    return Number(this.joinedAt);
  }

  /**
   * Sends the member a direct message (capability `dms`), opening the DM when needed. Throws
   * `ZaunError` `FORBIDDEN` with detail `dms_closed` when they do not take DMs from bots.
   */
  send(payload: MessagePayload): { channelId: string; messageId: string } {
    const [channelId, messageId] = call(() => w.messages.dm(this.memberId, toBody(payload)));
    return { channelId, messageId };
  }

  /** Removes the member from the community (`KICK_MEMBERS`). */
  kick(reason?: string): void {
    call(() => w.community.kick(this.memberId, reason));
  }

  /** Renames the member (discord.js: `setNickname`; `MANAGE_NICKNAMES`): 1–32 characters. */
  setDisplayName(displayName: string): void {
    call(() => w.community.setDisplayName(this.memberId, displayName));
  }

  /** Bans the member (`BAN_MEMBERS`), deleting their last `deleteMessageSeconds` of messages. */
  ban(options: BanOptions = {}): void {
    banMember(this.memberId, options);
  }

  /** Times the member out until `until` (ms since the epoch); `null` clears it (`TIMEOUT_MEMBERS`). */
  timeout(until: number | null, reason?: string): void {
    call(() => w.community.timeout(this.memberId, until === null ? undefined : BigInt(until), reason));
  }
}

/** Wraps a WIT member; `undefined` stays `undefined`. */
export function member(raw: wit.Member): Member;
export function member(raw: wit.Member | undefined): Member | undefined;
export function member(raw: wit.Member | undefined): Member | undefined {
  return raw === undefined ? undefined : raw instanceof Member ? raw : new Member(raw);
}
