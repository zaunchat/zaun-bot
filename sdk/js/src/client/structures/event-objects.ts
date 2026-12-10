/** Small objects events carry: bans, invites, presences, typing. */

import type * as wit from 'zaun:bot/types@1.0.0';
import type { Client } from '../client.js';
import type { Channel } from './channels.js';
import type { GuildMember } from './member.js';
import type { User } from './user.js';

/** A ban, from `guildBanAdd` / `guildBanRemove`. */
export class GuildBan {
  constructor(readonly client: Client, readonly raw: wit.MemberBan | wit.MemberUnban) {}
  get user(): User { return this.client.users._add(this.raw.memberId); }
  /** Who banned or unbanned them; `null` when the host did. */
  get executor(): User | null { return this.raw.by === undefined ? null : this.client.users._add(this.raw.by); }
  get reason(): string | null { return this.raw.reason ?? null; }
  get guild() { return this.client.community; }
}

/** An invitation, never with its link. */
export class Invite {
  constructor(readonly client: Client, readonly raw: wit.Invite | { inviteId: string }) {}
  get id(): string { return this.raw.inviteId; }
  get channelId(): string | null { return ('channelId' in this.raw && this.raw.channelId) || null; }
  get inviter(): User | null { return 'by' in this.raw && this.raw.by ? this.client.users._add(this.raw.by) : null; }
  /** `null` for unlimited. */
  get maxUses(): number | null { return ('maxUses' in this.raw && this.raw.maxUses) || null; }
  get expiresTimestamp(): number | null {
    return 'expiresAt' in this.raw && this.raw.expiresAt !== undefined ? Number(this.raw.expiresAt) : null;
  }
}

/** What a member is doing, as its presence says. */
export interface PresenceActivity {
  type: number;
  name: string;
  details: string | null;
  state: string | null;
  url: string | null;
  emoji: string | null;
  createdTimestamp: number | null;
}

const ACTIVITY: Record<wit.ActivityType, number> = { playing: 0, streaming: 1, listening: 2, watching: 3, custom: 4, competing: 5 };

/** A member's presence, from `presenceUpdate` (capability `presence`). */
export class Presence {
  constructor(readonly client: Client, readonly raw: wit.Presence) {}
  get userId(): string { return this.raw.memberId; }
  get user(): User { return this.client.users._add(this.raw.memberId); }
  get member(): GuildMember | undefined { return this.client.community.members.cache.get(this.raw.memberId); }
  /** `online`, `idle`, `dnd` or `offline`. */
  get status(): string { return this.raw.status; }
  /** The activity, as a list of zero or one (Zaun shows one). */
  get activities(): PresenceActivity[] {
    const a = this.raw.activity;
    if (!a) return [];
    return [{
      type: ACTIVITY[a.kind], name: a.name, details: a.details ?? null, state: a.state ?? null, url: a.url ?? null,
      emoji: a.emoji ?? null, createdTimestamp: a.startedAt === undefined ? null : Number(a.startedAt),
    }];
  }
}

/** Someone typing: one per member in the host's list. */
export class Typing {
  readonly startedTimestamp = Date.now();
  constructor(readonly client: Client, readonly channelId: string, readonly userId: string) {}
  get user(): User { return this.client.users._add(this.userId); }
  get member(): GuildMember | undefined { return this.client.community.members.cache.get(this.userId); }
  get channel(): Channel { return this.client.channels.cache.get(this.channelId) ?? this.client.channels._partial(this.channelId, 'text'); }
}
