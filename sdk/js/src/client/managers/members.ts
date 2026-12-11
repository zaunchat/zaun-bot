/** `community.members` and `community.bans`. */

import type * as wit from 'zaun:bot/types@1.2.0';
import { Collection } from '../../collection.js';
import * as w from '../../wit.js';
import { LimitedCollection } from '../limited.js';
import { request } from '../request.js';
import type { Client } from '../client.js';
import { GuildMember, type BanOptions } from '../structures/member.js';
import { User } from '../structures/user.js';

import { MemberLookups, summaryOf, userId, type UserResolvable } from './member-cache.js';

export { userId, type UserResolvable };

/**
 * The community's members. `cache` holds the members the bot saw (events, interactions, fetches),
 * up to `ClientOptions.cache.members`; `fetch(id)` answers from it while the copy is trusted
 * (`ClientOptions.cache.memberTtl`), else asks the host (members the bot has not seen need
 * capability `members`). `isBot`, `displayName`, `hasRole` and `permissionsOf` answer from what the
 * bot has seen, asking the host once on a miss.
 */
export class GuildMemberManager extends MemberLookups {
  readonly cache: LimitedCollection<string, GuildMember>;

  constructor(client: Client, maxSize: number, ttl: number) {
    super(client, maxSize, ttl);
    this.cache = new LimitedCollection(maxSize);
  }

  /** The bot's own member, when cached. */
  get me(): GuildMember | null {
    const id = this.client.user?.id;
    return id === undefined ? null : this.cache.get(id) ?? null;
  }

  /** @internal The member object for `data`: the cached one updated, or a new one (cached when `cache`). */
  _add(data: wit.Member | { memberId: string }, cache = true): GuildMember {
    if ('displayName' in data) this._remember(data.memberId, summaryOf(data));
    const hit = this.cache.get(data.memberId);
    if (hit) {
      if ('displayName' in data) hit._patch(data);
      return hit;
    }
    const m = new GuildMember(this.client, data);
    if (cache && !m.partial) this.cache.set(m.id, m);
    return m;
  }

  /** The cached member for `u`. */
  resolve(u: UserResolvable): GuildMember | undefined {
    return u instanceof GuildMember ? u : this.cache.get(userId(u));
  }

  /** One member: the cached copy while trusted, else (or with `force`) the host's. */
  fetch(user: UserResolvable, options?: { force?: boolean; cache?: boolean }): Promise<GuildMember>;
  /** Every member, a page of 100 at a time (or the first `limit`). */
  fetch(options?: { limit?: number }): Promise<Collection<string, GuildMember>>;
  fetch(a?: UserResolvable | { limit?: number }, options: { force?: boolean; cache?: boolean } = {}): Promise<GuildMember | Collection<string, GuildMember>> {
    if (typeof a === 'string' || a instanceof GuildMember || a instanceof User) {
      const hit = this.cache.get(userId(a));
      if (hit && !hit.partial && !options.force && this._fresh(hit.id)) return Promise.resolve(hit);
      return request('community.getMember', () => this._add(w.community.getMember(userId(a)), options.cache ?? true));
    }
    const limit = a?.limit ?? Infinity;
    return request('community.listMembers', () => {
      const out = new Collection<string, GuildMember>();
      let after: string | undefined;
      while (out.size < limit) {
        const want = Math.min(100, limit - out.size);
        const page = w.community.listMembers(after, want);
        for (const m of page) out.set(m.memberId, this._add(m));
        if (page.length < want) break;
        after = page.at(-1)?.memberId;
      }
      return out;
    });
  }

  /** One page of members after `after` (a member id), at most `limit` (≤ 100). */
  list(options: { after?: string; limit?: number } = {}): Promise<Collection<string, GuildMember>> {
    return request('community.listMembers', () => new Collection(
      w.community.listMembers(options.after, options.limit ?? 100).map((m) => [m.memberId, this._add(m)] as const)));
  }

  /** Members whose name starts with `query` (case ignored), at most `limit` (1–100, default 25). */
  search(options: { query: string; limit?: number }): Promise<Collection<string, GuildMember>> {
    return request('community.searchMembers', () => new Collection(
      w.community.searchMembers(options.query, options.limit ?? 25).map((m) => [m.memberId, this._add(m)] as const)));
  }

  /** Every member holding `roleId`, a page of 100 at a time (or the first `limit`). */
  fetchWithRole(roleId: string, options: { limit?: number } = {}): Promise<Collection<string, GuildMember>> {
    const limit = options.limit ?? Infinity;
    return request('community.membersWithRole', () => {
      const out = new Collection<string, GuildMember>();
      let after: string | undefined;
      while (out.size < limit) {
        const want = Math.min(100, limit - out.size);
        const page = w.community.membersWithRole(roleId, after, want);
        for (const m of page) out.set(m.memberId, this._add(m));
        if (page.length < want) break;
        after = page.at(-1)?.memberId;
      }
      return out;
    });
  }

  /** Kicks a member (`KICK_MEMBERS`). */
  kick(user: UserResolvable, reason?: string): Promise<string> {
    return request('community.kick', () => (w.community.kick(userId(user), reason), userId(user)));
  }

  /** Bans a member (`BAN_MEMBERS`). */
  ban(user: UserResolvable, options: BanOptions = {}): Promise<string> {
    return this.client.community.bans.create(user, options);
  }

  /** Lifts a ban (a bot cannot lift its own). */
  unban(user: UserResolvable, reason?: string): Promise<string> {
    return this.client.community.bans.remove(user, reason);
  }
}

/** `community.bans`: ban and unban. */
export class GuildBanManager {
  constructor(readonly client: Client) {}

  /** Bans a member (`BAN_MEMBERS`, and above them); resolves with its id. */
  create(user: UserResolvable, options: BanOptions = {}): Promise<string> {
    const id = userId(user);
    return request('community.ban', () => (w.community.ban(id, options.reason, options.deleteMessageSeconds), id));
  }

  /** Lifts a ban (`BAN_MEMBERS`, and above whoever banned them); resolves with the id. */
  remove(user: UserResolvable, reason?: string): Promise<string> {
    const id = userId(user);
    return request('community.unban', () => (w.community.unban(id, reason), id));
  }
}

/** `client.users`: identities, by member id. */
export class UserManager {
  readonly cache: LimitedCollection<string, User>;

  constructor(readonly client: Client, maxSize: number) {
    this.cache = new LimitedCollection(maxSize);
  }

  /** @internal The user for `id`, cached. */
  _add(id: string): User {
    const hit = this.cache.get(id);
    if (hit) return hit;
    const u = this.client.user?.id === id ? this.client.user : new User(this.client, id);
    this.cache.set(id, u);
    return u;
  }

  /** Asks the host for the member, then returns its user. */
  async fetch(user: UserResolvable): Promise<User> {
    const m = await this.client.community.members.fetch(user);
    return m.user;
  }
}
