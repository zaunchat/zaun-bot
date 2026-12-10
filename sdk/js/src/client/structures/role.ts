/** `Role`: a community role. */

import type * as wit from 'zaun:bot/types@1.1.0';
import type { Collection } from '../../collection.js';
import { roles as rawRoles, type RoleEdit } from '../../raw/roles.js';
import { request } from '../request.js';
import { roleMention } from '../../mention.js';
import { EVERYONE_ROLE_ID, Permissions, type PermissionsResolvable } from '../../permissions.js';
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

  /**
   * Changes it (`MANAGE_ROLES`, a role below the bot's top role; zaun:bot 1.1). Leave a field
   * out to keep it; `color: null` clears it. `@everyone` takes only `permissions`.
   */
  edit(data: Omit<RoleEdit, 'permissions'> & { permissions?: PermissionsResolvable }): Promise<this> {
    const permissions = data.permissions === undefined ? undefined : Permissions.resolve(data.permissions);
    return request('roles.edit', () => this._patch(rawRoles.edit(this.id, { ...data, permissions })));
  }

  setName(name: string): Promise<this> { return this.edit({ name }); }
  /** A colour `0x000000`–`0xFFFFFF`; `null` clears it. */
  setColor(color: number | null): Promise<this> { return this.edit({ color }); }
  setPermissions(permissions: PermissionsResolvable): Promise<this> { return this.edit({ permissions }); }
  setHoist(hoist = true): Promise<this> { return this.edit({ hoist }); }
  setMentionable(mentionable = true): Promise<this> { return this.edit({ mentionable }); }

  /** Moves it to `position` (1 and up, below the bot's top role). */
  setPosition(position: number): Promise<this> {
    return request('roles.reorder', () => {
      rawRoles.reorder([{ roleId: this.id, position }]);
      this.raw = { ...this.raw, position };
      return this;
    });
  }

  /** Deletes it, taking it from every member holding it. */
  delete(): Promise<this> {
    return request('roles.delete', () => {
      rawRoles.delete(this.id);
      this.client.community.roles.cache.delete(this.id);
      return this;
    });
  }

  /** Every member holding it, asked of the host page by page (`members` reads the cache). */
  fetchMembers(options: { limit?: number } = {}): Promise<Collection<string, GuildMember>> {
    return this.client.community.members.fetchWithRole(this.id, options);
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
