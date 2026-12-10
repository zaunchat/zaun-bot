/** `channel.permissionOverwrites`. */

import type * as wit from 'zaun:bot/types@1.1.0';
import { Collection } from '../../collection.js';
import { EVERYONE_ROLE_ID, PermissionFlagsBits, Permissions, type PermissionName, type PermissionsResolvable } from '../../permissions.js';
import * as w from '../../wit.js';
import { request } from '../request.js';
import type { Client } from '../client.js';
import type { GuildChannel } from '../structures/channel-base.js';

/** Whom an override is for. */
export const OverwriteType = { Role: 0, Member: 1 } as const;
type OverwriteTypeValue = (typeof OverwriteType)[keyof typeof OverwriteType];

/** Whom an override is for: a role, a member or user, or an id (`type` says which, else it is looked up). */
export type OverwriteTarget = string | { id: string; raw?: unknown } | { roleId: string } | { memberId: string };

/** Bits by name: `true` allows, `false` denies, `null` follows the roles. */
export type PermissionOverwriteOptions = Partial<Record<PermissionName, boolean | null>>;

/** One override to set. */
export interface OverwriteData {
  id: OverwriteTarget;
  type?: OverwriteTypeValue;
  allow?: PermissionsResolvable;
  deny?: PermissionsResolvable;
}

/** `allow` and `deny` after `options` (pure: what `edit` sends). */
export function applyOverwriteOptions(allow: bigint, deny: bigint, options: PermissionOverwriteOptions): { allow: bigint; deny: bigint } {
  for (const [name, v] of Object.entries(options) as [PermissionName, boolean | null | undefined][]) {
    const bit = PermissionFlagsBits[name];
    if (v === undefined || bit === undefined) continue;
    allow &= ~bit;
    deny &= ~bit;
    if (v === true) allow |= bit;
    if (v === false) deny |= bit;
  }
  return { allow, deny };
}

/** The WIT target of `t`: a `Role` or `GuildMember` says what it is; an id is a role when the host knows one by it. */
export function resolveTarget(client: Client, t: OverwriteTarget, type?: OverwriteTypeValue): wit.OverrideTarget {
  if (typeof t === 'object') {
    const raw = ('raw' in t && typeof t.raw === 'object' && t.raw) || t;
    if ('roleId' in raw && typeof raw.roleId === 'string') return { tag: 'role', val: raw.roleId };
    if ('memberId' in raw && typeof raw.memberId === 'string') return { tag: 'member', val: raw.memberId };
  }
  const id = typeof t === 'string' ? t : (t as { id: string }).id;
  // A `User` (an object without a record) is a member; an id is a role when the bot knows one.
  const isRole = type !== undefined ? type === OverwriteType.Role
    : typeof t === 'string' && (id === EVERYONE_ROLE_ID || client.community.roles.cache.has(id) || knownRole(id));
  return { tag: isRole ? 'role' : 'member', val: id };
}

function knownRole(id: string): boolean {
  try {
    w.community.getRole(id);
    return true;
  } catch {
    return false;
  }
}

/** The WIT overrides of `data`. */
export function overwritesToWit(client: Client, data: readonly OverwriteData[]): wit.PermissionOverride[] {
  return data.map((o) => ({
    target: resolveTarget(client, o.id, o.type),
    allow: Permissions.resolve(o.allow ?? 0n),
    deny: Permissions.resolve(o.deny ?? 0n),
  }));
}

/** One stored override. */
export class PermissionOverwrites {
  constructor(readonly channel: GuildChannel, readonly raw: wit.PermissionOverride) {}
  get id(): string { return this.raw.target.val; }
  get type(): OverwriteTypeValue { return this.raw.target.tag === 'role' ? OverwriteType.Role : OverwriteType.Member; }
  get allow(): Permissions { return new Permissions(this.raw.allow); }
  get deny(): Permissions { return new Permissions(this.raw.deny); }
  /** Merges `options` into it. */
  edit(options: PermissionOverwriteOptions): Promise<GuildChannel> {
    return this.channel.permissionOverwrites.edit(this.raw.target.tag === 'role' ? { roleId: this.id } : { memberId: this.id }, options);
  }
  /** Removes it. */
  delete(): Promise<GuildChannel> {
    return this.channel.permissionOverwrites.delete(this.raw.target.tag === 'role' ? { roleId: this.id } : { memberId: this.id });
  }
}

/** A channel's own overrides (`MANAGE_ROLES` in the channel, and only bits the bot holds). */
export class PermissionOverwriteManager {
  /** The overrides as last fetched or set. */
  readonly cache = new Collection<string, PermissionOverwrites>();

  constructor(readonly channel: GuildChannel) {}

  private store(all: wit.PermissionOverride[]): Collection<string, PermissionOverwrites> {
    this.cache.clear();
    for (const o of all) this.cache.set(o.target.val, new PermissionOverwrites(this.channel, o));
    return this.cache.clone();
  }

  /** Asks the host for the channel's own overrides (none when it follows its category). */
  fetch(): Promise<Collection<string, PermissionOverwrites>> {
    return request('channels.overrides', () => this.store(w.channels.overrides(this.channel.id)));
  }

  /** Makes `overwrites` the channel's overrides, removing the others. */
  set(overwrites: readonly OverwriteData[]): Promise<GuildChannel> {
    return request('channels.setOverrides', () => {
      const next = overwritesToWit(this.channel.client, overwrites);
      const keep = new Set(next.map((o) => `${o.target.tag}:${o.target.val}`));
      const old = w.channels.overrides(this.channel.id).map((o) => o.target).filter((t) => !keep.has(`${t.tag}:${t.val}`));
      w.channels.setOverrides(this.channel.id, next, old);
      this.store(next);
      return this.channel;
    });
  }

  /** Replaces `target`'s override with exactly `options`. */
  create(target: OverwriteTarget, options: PermissionOverwriteOptions, extra: { type?: OverwriteTypeValue } = {}): Promise<GuildChannel> {
    return this.write(target, options, extra.type, false);
  }

  /** Merges `options` into `target`'s override. */
  edit(target: OverwriteTarget, options: PermissionOverwriteOptions, extra: { type?: OverwriteTypeValue } = {}): Promise<GuildChannel> {
    return this.write(target, options, extra.type, true);
  }

  /** Removes `target`'s override. */
  delete(target: OverwriteTarget, extra: { type?: OverwriteTypeValue } = {}): Promise<GuildChannel> {
    return request('channels.setOverrides', () => {
      const t = resolveTarget(this.channel.client, target, extra.type);
      w.channels.setOverrides(this.channel.id, [], [t]);
      this.cache.delete(t.val);
      return this.channel;
    });
  }

  private write(target: OverwriteTarget, options: PermissionOverwriteOptions, type: OverwriteTypeValue | undefined, merge: boolean): Promise<GuildChannel> {
    return request('channels.setOverrides', () => {
      const t = resolveTarget(this.channel.client, target, type);
      const now = merge ? w.channels.overrides(this.channel.id).find((o) => o.target.tag === t.tag && o.target.val === t.val) : undefined;
      const bits = applyOverwriteOptions(now?.allow ?? 0n, now?.deny ?? 0n, options);
      const o: wit.PermissionOverride = { target: t, ...bits };
      w.channels.setOverrides(this.channel.id, [o], []);
      this.cache.set(t.val, new PermissionOverwrites(this.channel, o));
      return this.channel;
    });
  }
}
