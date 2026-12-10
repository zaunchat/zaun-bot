/** `community.roles`. */

import type * as wit from 'zaun:bot/types@1.1.0';
import { Collection } from '../../collection.js';
import * as w from '../../wit.js';
import { request } from '../request.js';
import { roles as rawRoles } from '../../raw/roles.js';
import { EVERYONE_ROLE_ID, Permissions, type PermissionsResolvable } from '../../permissions.js';
import type { Client } from '../client.js';
import { Role } from '../structures/role.js';
import { roleId, type RoleResolvable } from '../structures/member-roles.js';

/**
 * The community's roles. The client fills `cache` at `ready` (unless `prefetch` is off) and keeps
 * it from the `roles` events; `fetch` always asks the host.
 */
export class RoleManager {
  readonly cache = new Collection<string, Role>();

  constructor(readonly client: Client) {}

  /** @internal The role object for `data`: the cached one updated, or a new cached one. */
  _add(data: wit.Role): Role {
    const hit = this.cache.get(data.roleId);
    if (hit) return hit._patch(data);
    const r = new Role(this.client, data);
    this.cache.set(r.id, r);
    return r;
  }

  /** `@everyone` (partial until fetched). */
  get everyone(): Role {
    return this.cache.get(EVERYONE_ROLE_ID) ?? new Role(this.client, { roleId: EVERYONE_ROLE_ID });
  }

  /** The highest cached role. */
  get highest(): Role | undefined {
    return this.cache.reduce<Role | undefined>((top, r) => (!top || r.position > top.position ? r : top), undefined);
  }

  /** The cached role for `r`. */
  resolve(r: RoleResolvable): Role | undefined {
    return r instanceof Role ? r : this.cache.get(roleId(r));
  }

  /** Asks the host for one role. */
  fetch(role: RoleResolvable, options?: { force?: boolean }): Promise<Role>;
  /** Every role; the cache becomes exactly these. */
  fetch(): Promise<Collection<string, Role>>;
  fetch(role?: RoleResolvable, _options?: { force?: boolean }): Promise<Role | Collection<string, Role>> {
    if (role !== undefined) return request('community.getRole', () => this._add(w.community.getRole(roleId(role))));
    return request('community.listRoles', () => {
      const all = w.community.listRoles();
      const keep = new Set(all.map((r) => r.roleId));
      this.cache.sweep((_, id) => !keep.has(id));
      return new Collection(all.map((r) => [r.roleId, this._add(r)] as const));
    });
  }

  /**
   * Creates a role (`MANAGE_ROLES`; zaun:bot 1.1), just above `@everyone`. Its permissions may
   * hold only bits the bot holds.
   */
  create(options: { name: string; color?: number; hoist?: boolean; mentionable?: boolean; permissions?: PermissionsResolvable }): Promise<Role> {
    const permissions = options.permissions === undefined ? undefined : Permissions.resolve(options.permissions);
    return request('roles.create', () => this._add(rawRoles.create({ ...options, permissions })));
  }

  /** Changes a role; see `Role.edit`. */
  edit(role: RoleResolvable, data: Parameters<Role['edit']>[0]): Promise<Role> {
    return (this.resolve(role) ?? new Role(this.client, { roleId: roleId(role) })).edit(data);
  }

  /** Deletes a role. */
  delete(role: RoleResolvable): Promise<string> {
    const id = roleId(role);
    return request('roles.delete', () => (rawRoles.delete(id), this.cache.delete(id), id));
  }

  /** New positions for roles below the bot's top role, in one call. */
  setPositions(positions: readonly { role: RoleResolvable; position: number }[]): Promise<void> {
    return request('roles.reorder', () => {
      rawRoles.reorder(positions.map((p) => ({ roleId: roleId(p.role), position: p.position })));
      for (const p of positions) {
        const r = this.resolve(p.role);
        if (r) r.raw = { ...r.raw, position: p.position };
      }
    });
  }

  /** Positive when `a` is above `b`. */
  comparePositions(a: RoleResolvable, b: RoleResolvable): number {
    return (this.resolve(a)?.position ?? 0) - (this.resolve(b)?.position ?? 0);
  }
}
