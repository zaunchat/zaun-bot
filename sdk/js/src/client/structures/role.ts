/** `Role`: a community role. */

import type * as wit from 'zaun:bot/types@1.0.0';
import type { Collection } from '../../collection.js';
import { roleMention } from '../../mention.js';
import { EVERYONE_ROLE_ID, Permissions } from '../../permissions.js';
import type { Client } from '../client.js';
import type { Community } from './community.js';
import type { GuildMember } from './member.js';

/**
 * A role as the bot last saw it (from `roles.fetch()`, the role events, or an interaction).
 *
 * ```ts
 * const mods = community.roles.cache.find((r) => r.name === 'Moderators');
 * if (mods && member.roles.highest && member.roles.highest.comparePositionTo(mods) >= 0) { … }
 * ```
 */
export class Role {
  /** The WIT record; `partial` roles have only `roleId` filled in. */
  raw: wit.Role;
  /** Whether only the id is known (a member holds a role the bot has not fetched). */
  partial: boolean;

  constructor(readonly client: Client, data: wit.Role | { roleId: string }) {
    this.partial = !('name' in data);
    this.raw = 'name' in data ? data
      : { roleId: data.roleId, name: '', color: undefined, position: 0, permissions: 0n, managedBy: undefined };
  }

  /** @internal Replaces the data with a newer record. */
  _patch(data: wit.Role): this {
    this.raw = data;
    this.partial = false;
    return this;
  }

  get id(): string {
    return this.raw.roleId;
  }

  get name(): string {
    return this.raw.name;
  }

  /** The colour as a number (`0` for none). */
  get color(): number {
    return this.raw.color ?? 0;
  }

  /** `#rrggbb` (`#000000` for none). */
  get hexColor(): string {
    return `#${this.color.toString(16).padStart(6, '0')}`;
  }

  /** Higher is above; `@everyone` is 0. */
  get position(): number {
    return this.raw.position;
  }

  /** What the role grants at community level. */
  get permissions(): Permissions {
    return new Permissions(this.raw.permissions);
  }

  /** Whether a bot's install manages it (it cannot be given or taken by hand). */
  get managed(): boolean {
    return this.raw.managedBy !== undefined;
  }

  /** The bot id that manages it, if any. */
  get managedBy(): string | undefined {
    return this.raw.managedBy;
  }

  /** Whether it is `@everyone`. */
  get isEveryone(): boolean {
    return this.id === EVERYONE_ROLE_ID;
  }

  get community(): Community {
    return this.client.community;
  }

  /** The same as {@link community}. */
  get guild(): Community {
    return this.client.community;
  }

  /** The cached members holding it. */
  get members(): Collection<string, GuildMember> {
    return this.client.community.members.cache.filter((m) => this.isEveryone || m.raw.roleIds.includes(this.id));
  }

  /** Positive when this role is above `other`, negative below, 0 level. */
  comparePositionTo(other: Role | wit.Role): number {
    const pos = other instanceof Role ? other.position : other.position;
    return this.position - pos;
  }

  /** Asks the host for the role again. */
  fetch(): Promise<Role> {
    return this.client.community.roles.fetch(this.id, { force: true }) as Promise<Role>;
  }

  /** `<@&id>`. */
  toString(): string {
    return this.isEveryone ? '@everyone' : roleMention(this.id);
  }
}
