/** `community.roles`. */

import type * as wit from 'zaun:bot/types@1.1.0';
import { Collection } from '../../collection.js';
import { EVERYONE_ROLE_ID } from '../../permissions.js';
import * as w from '../../wit.js';
import { request } from '../request.js';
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

  /** Positive when `a` is above `b`. */
  comparePositions(a: RoleResolvable, b: RoleResolvable): number {
    return (this.resolve(a)?.position ?? 0) - (this.resolve(b)?.position ?? 0);
  }
}
