/** `Community` (alias `Guild`): the one community a bot runs in. */

import type * as wit from 'zaun:bot/types@1.2.0';
import { Collection } from '../../collection.js';
import * as w from '../../wit.js';
import { request } from '../request.js';
import type { Client } from '../client.js';
import { GuildChannelManager } from '../managers/channels.js';
import { GuildBanManager, GuildMemberManager, userId, type UserResolvable } from '../managers/members.js';
import { RoleManager } from '../managers/roles.js';
import type { Channel } from './channels.js';
import { GuildAuditLogsEntry } from './audit-entry.js';
import { AutoModerationRuleManager } from './automod.js';
import { ExpressionManager, GuildEmoji, Sticker } from '../managers/expressions.js';
import { InviteManager } from '../managers/invites.js';
import { PresenceManager } from '../managers/presences.js';
import { Message } from './message.js';
import type { communitySettingsTypes as cs, searchTypes as st } from '../../wit.js';
import { clearable } from '../../raw/edit.js';
import type { VoiceState } from './voice-state.js';

export { GuildAuditLogsEntry } from './audit-entry.js';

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
  /** Members' presences (capability `presence`). */
  readonly presences: PresenceManager;
  /** Invitations (zaun:bot 1.1). */
  readonly invites: InviteManager;
  /** Custom emoji (zaun:bot 1.1). */
  readonly emojis: ExpressionManager<GuildEmoji>;
  /** Stickers (zaun:bot 1.1). */
  readonly stickers: ExpressionManager<Sticker>;
  /** AutoMod rules (zaun:bot 1.1, `MANAGE_COMMUNITY`). */
  readonly autoModerationRules: AutoModerationRuleManager;
  /** The settings and profile from `fetch()` (zaun:bot 1.1); `null` before one. */
  info: cs.CommunityInfo | null = null;
  /** The channel where the host posts join notices, from `guildUpdate`. */
  systemChannelId: string | null = null;
  /** The slowmode new channels get, seconds. */
  defaultRateLimitPerUser = 0;

  constructor(readonly client: Client, sizes: { members: number; memberTtl: number }) {
    this.members = new GuildMemberManager(client, sizes.members, sizes.memberTtl);
    this.channels = new GuildChannelManager(client);
    this.roles = new RoleManager(client);
    this.bans = new GuildBanManager(client);
    this.presences = new PresenceManager(client);
    this.invites = new InviteManager(client);
    this.emojis = new ExpressionManager(client, 'emoji', (c, r) => new GuildEmoji(c, r));
    this.stickers = new ExpressionManager(client, 'sticker', (c, r) => new Sticker(c, r));
    this.autoModerationRules = new AutoModerationRuleManager(client);
  }

  /** Its name, from `fetch()` (empty before one). */
  get name(): string { return this.info?.name ?? ''; }
  get description(): string | null { return this.info?.description ?? null; }
  get ownerId(): string | null { return this.info?.ownerId ?? null; }
  get memberCount(): number | null { return this.info?.memberCount ?? null; }
  /** The community's rules, as its settings list them. */
  get rules(): string[] { return this.info?.rules ?? []; }

  /** Reads the settings and profile (name, owner, member count, …; zaun:bot 1.1). */
  fetch(): Promise<this> {
    return request('communitySettings.get', () => this._patchInfo(w.communitySettings.get()));
  }

  /**
   * Changes the settings a bot may (`MANAGE_COMMUNITY`): the system channel (`null` clears it)
   * and new channels' slowmode. Name, description, icon and review policy are the owner's.
   */
  edit(data: { systemChannel?: Channel | string | null; defaultRateLimitPerUser?: number }): Promise<this> {
    const sys = data.systemChannel;
    const id = sys === undefined || sys === null ? sys : typeof sys === 'string' ? sys : sys.id;
    return request('communitySettings.edit', () =>
      this._patchInfo(w.communitySettings.edit({ systemChannelId: clearable(id), defaultSlowmodeS: data.defaultRateLimitPerUser })));
  }

  setSystemChannel(channel: Channel | string | null): Promise<this> { return this.edit({ systemChannel: channel }); }

  /** @internal */
  _patchInfo(info: cs.CommunityInfo): this {
    this.info = info;
    this.id = info.communityId;
    this.systemChannelId = info.systemChannelId ?? null;
    this.defaultRateLimitPerUser = info.defaultSlowmodeS;
    return this;
  }

  /**
   * Searches messages as a member would (capability `message_content`; zaun:bot 1.1). Pass
   * `next` back as `cursor`, with the same query, for the next page.
   */
  searchMessages(query: Partial<st.SearchQuery>): Promise<{ messages: Collection<string, Message>; total: number; next: string | null }> {
    return request('search.messages', () => {
      const page = w.search.messages({
        ...query, authorIds: query.authorIds ?? [], mentions: query.mentions ?? [], has: query.has ?? [], channelIds: query.channelIds ?? [],
      });
      const messages = new Collection(page.messages.map((m) => [m.messageId, new Message(this.client, m)] as const));
      return { messages, total: page.total, next: page.next ?? null };
    });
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
   * `user` who acted, `target` what was acted on (an id; zaun:bot 1.1), `before` an entry id,
   * `limit` 1–100.
   */
  fetchAuditLogs(options: { type?: string; user?: UserResolvable; target?: string; before?: string; limit?: number } = {}): Promise<{ entries: Collection<string, GuildAuditLogsEntry> }> {
    const actor = options.user === undefined ? undefined : userId(options.user);
    return request('audit.query', () => {
      const all = w.audit.query({ before: options.before, limit: options.limit ?? 50, action: options.type, actor, target: options.target });
      return { entries: new Collection(all.map((e) => [e.auditId, new GuildAuditLogsEntry(this.client, e)] as const)) };
    });
  }

  /** Its name once fetched, else its id. */
  toString(): string {
    return this.name || this.id;
  }
}

/** Another name for {@link Community}. */
export { Community as Guild };
