/**
 * Mentions: the text that shows them (`<@id>`, `<@&id>`, `@everyone`) and what a message names
 * in its `mentions`. Zaun names mentions explicitly: the host never reads them from the text,
 * so a message notifies only who its `mentions` list.
 */

import type * as wit from 'zaun:bot/types@0.2.0';

/** The text that shows `@everyone`. */
export const everyoneMention = '@everyone';
/** Most members, and roles, one message may mention (spec §12). */
export const MentionLimits = { members: 50, roles: 20 } as const;

/** The text that shows a member mention: `<@id>` (discord.js `userMention`). */
export function userMention(memberId: string): string {
  return `<@${memberId}>`;
}

/** Same as `userMention`: Zaun calls users members. */
export const memberMention = userMention;

/** The text that shows a role mention: `<@&id>` (discord.js `roleMention`). */
export function roleMention(roleId: string): string {
  return `<@&${roleId}>`;
}

const ID = /^[A-Za-z0-9_-]{21}[AQgw]$/;
const TAG = /<@([!&]?)([^<>\s]*)>/g;

/** Whether `id` is a well-formed Zaun id: 16 bytes in unpadded base64url. */
export function isId(id: string): boolean {
  return ID.test(id);
}

function pushUnique(list: string[], id: string, max: number): void {
  if (list.length < max && !list.includes(id)) list.push(id);
}

/**
 * The mentions `content` shows: `<@id>` (and Discord's `<@!id>`) for members, `<@&id>` for
 * roles, `@everyone`. Each id once, in order, at most 50 members and 20 roles; malformed ids are
 * skipped. Use it only on text the bot wrote: on text from members it would mention whoever
 * they named.
 */
export function parseMentions(content: string): wit.Mentions {
  const out: wit.Mentions = { everyone: content.includes(everyoneMention), members: [], roles: [] };
  for (const [, kind = '', id = ''] of content.matchAll(TAG)) {
    if (!isId(id)) continue;
    if (kind === '&') pushUnique(out.roles, id, MentionLimits.roles);
    else pushUnique(out.members, id, MentionLimits.members);
  }
  return out;
}

/** `a` and `b` together: `everyone` if either has it, each member and role once. */
export function mergeMentions(a: wit.Mentions, b: Partial<wit.Mentions>): wit.Mentions {
  const out: wit.Mentions = { everyone: a.everyone || (b.everyone ?? false), members: [], roles: [] };
  for (const m of [...a.members, ...(b.members ?? [])]) pushUnique(out.members, m, Infinity);
  for (const r of [...a.roles, ...(b.roles ?? [])]) pushUnique(out.roles, r, Infinity);
  return out;
}

/** Who a message mentions (discord.js's `MessageMentions`), as the host honoured them. */
export class MessageMentions implements wit.Mentions {
  readonly everyone: boolean;
  readonly members: string[];
  readonly roles: string[];

  constructor(raw: wit.Mentions) {
    this.everyone = raw.everyone;
    this.members = raw.members;
    this.roles = raw.roles;
  }

  /** Whether member `id` is named. */
  hasMember(id: string): boolean {
    return this.members.includes(id);
  }

  /** Whether role `id` is named. */
  hasRole(id: string): boolean {
    return this.roles.includes(id);
  }

  /**
   * Whether a member with `memberId` and `roleIds` is mentioned: by id, by one of its roles, or
   * by `@everyone` (discord.js's `mentions.has(member)`).
   */
  includes(memberId: string, roleIds: readonly string[] = []): boolean {
    return this.everyone || this.hasMember(memberId) || roleIds.some((r) => this.hasRole(r));
  }

  /** Whether nobody is mentioned. */
  isEmpty(): boolean {
    return !this.everyone && this.members.length === 0 && this.roles.length === 0;
  }
}
