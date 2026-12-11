/// <reference path="./zaun-bot-types.d.ts" />
declare module 'zaun:bot/audit@1.2.0' {
  /**
   * Up to `limit` (1-100) entries, newest first, older than `before`; only `action` (an
   * audit action such as `member.ban`) and only `actor` (a member id) when given.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function list(before: Id | undefined, limit: number, action: string | undefined, actor: Id | undefined): Array<AuditEntry>;
  /**
   * `audit.list` with every filter, `target_id` included.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function query(query: AuditQuery): Array<AuditEntry>;
  export type Id = import('zaun:bot/types@1.2.0').Id;
  export type HostError = import('zaun:bot/types@1.2.0').HostError;
  export type AuditEntry = import('zaun:bot/types@1.2.0').AuditEntry;
  /**
   * What `query` keeps; `none` leaves a filter out.
   */
  export interface AuditQuery {
    /**
     * Entries older than this one.
     */
    before?: Id,
    /**
     * 1-100.
     */
    limit: number,
    /**
     * One audit action, such as `role.update`.
     */
    action?: string,
    /**
     * One member who acted.
     */
    actor?: Id,
    /**
     * One target: its id as `audit-entry.target-id` gives it.
     */
    target?: string,
  }
}
