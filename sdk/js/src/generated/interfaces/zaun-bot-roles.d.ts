/// <reference path="./zaun-bot-types.d.ts" />
declare module 'zaun:bot/roles@1.2.0' {
  /**
   * `role.create`: the new role, placed just above `@everyone`.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function create(role: NewRole): Role;
  /**
   * `role.update`; the role as it is now.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function edit(roleId: Id, edit: RoleEdit): Role;
  export { _delete as delete };
  /**
   * `role.delete`: taken from every member holding it.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  function _delete(roleId: Id): void;
  /**
   * `role.reorder`: only roles below the bot's top role move, and only to positions below
   * it (`FORBIDDEN`, detail `hierarchy`, otherwise).
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function reorder(positions: Array<RolePosition>): void;
  export type Id = import('zaun:bot/types@1.2.0').Id;
  export type HostError = import('zaun:bot/types@1.2.0').HostError;
  export type Role = import('zaun:bot/types@1.2.0').Role;
  export type Permissions = import('zaun:bot/types@1.2.0').Permissions;
  /**
   * A role to create (`role.create`).
   */
  export interface NewRole {
    /**
     * 1-100 characters.
     */
    name: string,
    /**
     * `0x000000`-`0xFFFFFF`.
     */
    color?: number,
    /**
     * Shown separately in the member list.
     */
    hoist: boolean,
    /**
     * Anyone may mention it.
     */
    mentionable: boolean,
    permissions: Permissions,
  }
  /**
   * What `role.update` changes; `none` leaves a field as it is. `@everyone` takes only
   * `permissions`.
   */
  export interface RoleEdit {
    name?: string,
    /**
     * `some(none)` clears it.
     */
    color: Option<number | undefined>,
    hoist?: boolean,
    mentionable?: boolean,
    permissions?: Permissions,
  }
  /**
   * A role's new position (1 and up; 0 is `@everyone`'s).
   */
  export interface RolePosition {
    roleId: Id,
    position: number,
  }
  export type Option<T> = { tag: 'none' } | { tag: 'some', val: T };
}
