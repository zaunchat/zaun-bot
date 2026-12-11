/**
 * What the bot knows of each member, to tell people from bots, read names and check roles with
 * no host call: `members.isBot(id)`, `displayName(id)`, `hasRole(id, roleId)`, `permissionsOf(id)`.
 *
 * Filled from the members a newer host hands over with each event (a message's author, a
 * reaction's member; zaun:bot 1.2), member events, interactions and fetches. A miss asks the host
 * once (`community.getMember`, capability `members` for a member the bot has not seen); a refusal
 * is remembered until it expires, so a bot without `members` does not ask on every message.
 * Bounded by `ClientOptions.cache.members`, trusted for `ClientOptions.cache.memberTtl` ms.
 */

import type * as wit from 'zaun:bot/types@1.2.0';
import type { MemberSummary } from 'zaun:bot/event-members@1.2.0';
import { Permissions } from '../../permissions.js';
import * as w from '../../wit.js';
import { LimitedCollection } from '../limited.js';
import type { Client } from '../client.js';
import type { GuildMember } from '../structures/member.js';
import type { User } from '../structures/user.js';

export type { MemberSummary };

/** A member, its user, or its id. */
export type UserResolvable = GuildMember | User | string;

/** The member id of `u`. */
export function userId(u: UserResolvable): string {
  return typeof u === 'string' ? u : u.id;
}

interface Known { summary: MemberSummary | null; at: number }

/** The summary of a whole record. */
export function summaryOf(m: wit.Member): MemberSummary {
  return { memberId: m.memberId, botId: m.botId, displayName: m.displayName, roleIds: m.roleIds };
}

/** The questions `community.members` answers from what the bot has seen. */
export class MemberLookups {
  /** @internal */
  readonly _known: LimitedCollection<string, Known>;

  constructor(readonly client: Client, maxSize: number, readonly ttl: number) {
    this._known = new LimitedCollection(maxSize);
  }

  /** @internal Keeps what is known of a member (`null`: the host refused to say). */
  _remember(id: string, summary: MemberSummary | null): void {
    this._known.set(id, { summary, at: this.client.now() });
  }

  /** @internal Changes a known member's roles in place. */
  _patchRoles(id: string, change: (ids: string[]) => string[]): void {
    const k = this._known.get(id);
    if (k?.summary) k.summary = { ...k.summary, roleIds: change(k.summary.roleIds) };
  }

  /** What is known of a member (bot id, name, roles), whatever its age. No host call. */
  summary(u: UserResolvable): MemberSummary | undefined {
    return this._known.get(userId(u))?.summary ?? undefined;
  }

  /** @internal Whether the entry for `id` is still trusted. */
  _fresh(id: string): boolean {
    const k = this._known.get(id);
    return k !== undefined && this.client.now() - k.at < this.ttl;
  }

  /** What is known while trusted; a miss asks the host once (a refusal is `null`, remembered). */
  private known(id: string): MemberSummary | null {
    if (this._fresh(id)) return this._known.get(id)?.summary ?? null;
    try {
      return summaryOf(this.client.community.members._add(w.community.getMember(id)).raw);
    } catch {
      this._remember(id, null);
      return null;
    }
  }

  /** Whether the member is a bot: no call once seen (at any age; it never changes). Unknown is a person. */
  isBot(u: UserResolvable): boolean {
    const seen = this.summary(u);
    if (seen) return seen.botId !== undefined;
    return this.known(userId(u))?.botId !== undefined;
  }

  /** The member's display name; `null` when the host would not say. */
  displayName(u: UserResolvable): string | null {
    return this.known(userId(u))?.displayName ?? null;
  }

  /** Whether the member holds `roleId`; `false` when the host would not say. */
  hasRole(u: UserResolvable, roleId: string): boolean {
    return this.known(userId(u))?.roleIds.includes(roleId) ?? false;
  }

  /** Forgets what is known of a member: the next question asks the host. */
  forget(u: UserResolvable): void {
    this._known.delete(userId(u));
  }

  /**
   * What the member's roles grant community-wide: an estimate (`Permissions.fromRoles`, no owner,
   * no channel overrides) from the cached roles, read once when there are none.
   */
  permissionsOf(u: UserResolvable): Permissions | null {
    const known = this.known(userId(u));
    if (!known) return null;
    const roles = this.client.community.roles;
    if (roles.cache.size === 0) {
      try {
        for (const r of w.community.listRoles()) roles._add(r);
      } catch {
        return null;
      }
    }
    return Permissions.fromRoles(known.roleIds, roles.cache.map((r) => r.raw));
  }
}
