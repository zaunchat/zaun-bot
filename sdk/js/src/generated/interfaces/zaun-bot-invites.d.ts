/// <reference path="./zaun-bot-types.d.ts" />
declare module 'zaun:bot/invites@1.2.0' {
  /**
   * `invite.create`.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function create(invite: NewInvite): CreatedInvite;
  /**
   * `invite.list`: up to `limit` (1-100) after `after`, in id order (no links).
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function list(after: Id | undefined, limit: number): Array<InviteDetails>;
  /**
   * `invite.revoke`.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function revoke(inviteId: Id): void;
  /**
   * `invite.uses`: who joined through `invite-id`, up to `limit` (1-100) after `after`.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function uses(inviteId: Id, after: Id | undefined, limit: number): Array<InviteMember>;
  export type Id = import('zaun:bot/types@1.2.0').Id;
  export type HostError = import('zaun:bot/types@1.2.0').HostError;
  export type Timestamp = import('zaun:bot/types@1.2.0').Timestamp;
  export interface NewInvite {
    /**
     * The channel it opens on.
     */
    channelId?: Id,
    /**
     * `none`: unlimited.
     */
    maxUses?: number,
    /**
     * Seconds until it expires; `none`: never.
     */
    maxAgeS?: bigint,
  }
  /**
   * A new invitation. `link` is the credential that lets people join: post it only where
   * the bot means to, never in logs.
   */
  export interface CreatedInvite {
    inviteId: Id,
    link: string,
    maxUses?: number,
    expiresAt?: Timestamp,
  }
  export interface InviteDetails {
    inviteId: Id,
    creatorId: Id,
    /**
     * Redemptions so far (pending requests count).
     */
    uses: number,
    /**
     * `none`: unlimited.
     */
    maxUses?: number,
    expiresAt?: Timestamp,
    channelId?: Id,
    /**
     * Joins through it wait for approval.
     */
    requiresApproval: boolean,
  }
  /**
   * A member admitted through an invitation.
   */
  export interface InviteMember {
    memberId: Id,
    joinedAt: Timestamp,
    /**
     * `pending`, `active`, `suspended`, ...
     */
    state: string,
  }
}
