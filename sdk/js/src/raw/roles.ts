/**
 * Roles (zaun:bot 1.1): `MANAGE_ROLES`, and only roles below the bot's top role. A role's
 * permissions may hold only bits the bot holds itself, never `MANAGE_BOTS`.
 */

import type * as wit from 'zaun:bot/types@1.2.0';
import { call } from '../errors.js';
import * as w from '../wit.js';
import { clearable } from './edit.js';

/** A role to create; `hoist`, `mentionable` and `permissions` default to off. */
export interface NewRole {
  /** 1–100 characters. */
  name: string;
  /** `0x000000`–`0xFFFFFF`. */
  color?: number;
  hoist?: boolean;
  mentionable?: boolean;
  permissions?: bigint;
}

/** What `roles.edit` changes; `undefined` keeps a field, `color: null` clears it. */
export interface RoleEdit {
  name?: string;
  color?: number | null;
  hoist?: boolean;
  mentionable?: boolean;
  permissions?: bigint;
}

/** `role.create`, `role.update`, `role.delete` and `role.reorder`. */
export const roles = {
  /** `role.create`: the new role, just above `@everyone`. */
  create(role: NewRole): wit.Role {
    return call(() => w.roles.create({
      name: role.name, color: role.color, hoist: role.hoist ?? false,
      mentionable: role.mentionable ?? false, permissions: role.permissions ?? 0n,
    }));
  },
  /** `role.update`; the role as it is now. `@everyone` takes only `permissions`. */
  edit(roleId: string, edit: RoleEdit): wit.Role {
    return call(() => w.roles.edit(roleId, { ...edit, color: clearable(edit.color) }));
  },
  /** `role.delete`: taken from every member holding it. */
  delete(roleId: string): void {
    call(() => w.roles.delete(roleId));
  },
  /** `role.reorder`: new positions (1 and up) for roles below the bot's top role. */
  reorder(positions: { roleId: string; position: number }[]): void {
    call(() => w.roles.reorder(positions));
  },
};
