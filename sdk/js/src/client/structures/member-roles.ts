/** `member.roles`: a member's roles and the calls that change them. */

import { Collection } from '../../collection.js';
import { EVERYONE_ROLE_ID } from '../../permissions.js';
import * as w from '../../wit.js';
import { request } from '../request.js';
import type { GuildMember } from './member.js';
import { Role } from './role.js';

/** A role, or its id. */
export type RoleResolvable = Role | string | { roleId: string };

/** The id of `r`. */
export function roleId(r: RoleResolvable): string {
  return typeof r === 'string' ? r : r instanceof Role ? r.id : r.roleId;
}

function ids(r: RoleResolvable | readonly RoleResolvable[] | Collection<string, Role>): string[] {
  if (r instanceof Collection) return [...r.keys()];
  return (Array.isArray(r) ? r : [r as RoleResolvable]).map(roleId);
}

/** A member's roles. Giving or taking one needs `MANAGE_ROLES` and a role below the bot's own. */
export class GuildMemberRoleManager {
  constructor(readonly member: GuildMember) {}

  /** The roles, `@everyone` included, as `Role`s (partial when not cached). */
  get cache(): Collection<string, Role> {
    const roles = this.member.client.community.roles;
    const out = new Collection<string, Role>();
    const everyone = roles.cache.get(EVERYONE_ROLE_ID);
    if (everyone) out.set(everyone.id, everyone);
    for (const id of this.member.raw.roleIds) out.set(id, roles.cache.get(id) ?? new Role(this.member.client, { roleId: id }));
    return out;
  }

  /** The highest cached role. */
  get highest(): Role | undefined {
    return this.cache.reduce<Role | undefined>((top, r) => (!top || r.position > top.position ? r : top), undefined);
  }

  /** Whether it holds `role`. */
  has(role: RoleResolvable): boolean {
    const id = roleId(role);
    return id === EVERYONE_ROLE_ID || this.member.raw.roleIds.includes(id);
  }

  /** Gives one role or several, one host call each, in order; stops at the first refusal. */
  add(roles: RoleResolvable | readonly RoleResolvable[] | Collection<string, Role>, _reason?: string): Promise<GuildMember> {
    return request('community.addRole', () => {
      for (const id of ids(roles)) {
        if (this.member.raw.roleIds.includes(id)) continue;
        w.community.addRole(this.member.id, id);
        this.member.raw = { ...this.member.raw, roleIds: [...this.member.raw.roleIds, id] };
      }
      return this.member;
    });
  }

  /** Takes one role or several away. */
  remove(roles: RoleResolvable | readonly RoleResolvable[] | Collection<string, Role>, _reason?: string): Promise<GuildMember> {
    return request('community.removeRole', () => {
      for (const id of ids(roles)) {
        if (!this.member.raw.roleIds.includes(id)) continue;
        w.community.removeRole(this.member.id, id);
        this.member.raw = { ...this.member.raw, roleIds: this.member.raw.roleIds.filter((r) => r !== id) };
      }
      return this.member;
    });
  }

  /** Makes `roles` its roles: gives the missing ones, then takes the others away. */
  async set(roles: readonly RoleResolvable[] | Collection<string, Role>, reason?: string): Promise<GuildMember> {
    const want = new Set(ids(roles));
    await this.add([...want], reason);
    return this.remove(this.member.raw.roleIds.filter((r) => !want.has(r)), reason);
  }

  /** The role ids, as the bot last saw them. */
  get ids(): readonly string[] {
    return this.member.raw.roleIds;
  }
}
