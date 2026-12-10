/** `Community` (alias `Guild`): the one community a bot runs in. */

import type * as wit from 'zaun:bot/types@1.1.0';
import { Collection } from '../../collection.js';
import * as w from '../../wit.js';
import { request } from '../request.js';
import type { Client } from '../client.js';
import { GuildChannelManager } from '../managers/channels.js';
import { GuildBanManager, GuildMemberManager, userId, type UserResolvable } from '../managers/members.js';
import { RoleManager } from '../managers/roles.js';
import type { Channel } from './channels.js';
import type { User } from './user.js';
import type { VoiceState } from './voice-state.js';
import type { Presence } from './event-objects.js';

/** One audit-log entry. Never message content. */
export class GuildAuditLogsEntry {
  constructor(readonly client: Client, readonly raw: wit.AuditEntry) {}
  get id(): string { return this.raw.auditId; }
  /** `member.ban`, `message.delete`, `channel.update`, … (Zaun's action names, not numbers). */
  get action(): string { return this.raw.action; }
  get executorId(): string | null { return this.raw.actorId ?? null; }
  /** Who acted; `null` when the host did. */
  get executor(): User | null { return this.raw.actorId === undefined ? null : this.client.users._add(this.raw.actorId); }
  /** `member`, `channel`, `role`, `message`, `invite`, … */
  get targetType(): string { return this.raw.targetKind; }
  get targetId(): string | null { return this.raw.targetId ?? null; }
  get reason(): string | null { return this.raw.reason ?? null; }
  /** Changed fields; `old` and `new` are JSON text. */
  get changes(): { key: string; old: string; new: string }[] { return this.raw.changes.map((c) => ({ key: c.field, old: c.old, new: c.new })); }
  get createdTimestamp(): number { return Number(this.raw.at); }
  get createdAt(): Date { return new Date(this.createdTimestamp); }
}

/**
 * The community. A bot is installed in one, so `client.community` (or
 * `client.guild`) is the only one; its `id` is known from `ready` on.
 */
export class Community {
  /** Its id (empty before `ready`). */
  id = '';
  readonly members: GuildMemberManager;
  readonly channels: GuildChannelManager;
  readonly roles: RoleManager;
  readonly bans: GuildBanManager;
  /** Members' voice states, from the `voice` events, by member id. */
  readonly voiceStates = new Collection<string, VoiceState>();
  /** Members' presences, from `presenceUpdate` (capability `presence`), by member id. */
  readonly presences = new Collection<string, Presence>();
  /** The channel where the host posts join notices, from `guildUpdate`. */
  systemChannelId: string | null = null;
  /** The slowmode new channels get, seconds. */
  defaultRateLimitPerUser = 0;

  constructor(readonly client: Client, sizes: { members: number }) {
    this.members = new GuildMemberManager(client, sizes.members);
    this.channels = new GuildChannelManager(client);
    this.roles = new RoleManager(client);
    this.bans = new GuildBanManager(client);
  }

  /** Whether `ready` arrived. */
  get available(): boolean {
    return this.id !== '';
  }

  get systemChannel(): Channel | null {
    return this.systemChannelId === null ? null : this.channels.cache.get(this.systemChannelId) ?? null;
  }

  /** @internal From a `community-updated` event. */
  _patchProfile(p: wit.CommunityProfile): this {
    this.systemChannelId = p.systemChannelId ?? null;
    this.defaultRateLimitPerUser = p.defaultSlowmodeS;
    return this;
  }

  /**
   * Reads the audit log, newest first (`VIEW_AUDIT_LOG`): `type` an action such as `member.ban`,
   * `user` who acted, `before` an entry id, `limit` 1–100.
   */
  fetchAuditLogs(options: { type?: string; user?: UserResolvable; before?: string; limit?: number } = {}): Promise<{ entries: Collection<string, GuildAuditLogsEntry> }> {
    const actor = options.user === undefined ? undefined : userId(options.user);
    return request('audit.list', () => {
      const all = w.audit.list(options.before, options.limit ?? 50, options.type, actor);
      return { entries: new Collection(all.map((e) => [e.auditId, new GuildAuditLogsEntry(this.client, e)] as const)) };
    });
  }

  /** The id (Zaun gives bots no community name in zaun:bot 1.0). */
  toString(): string {
    return this.id;
  }
}

/** Another name for {@link Community}. */
export { Community as Guild };
