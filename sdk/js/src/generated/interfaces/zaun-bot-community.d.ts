/// <reference path="./zaun-bot-types.d.ts" />
declare module 'zaun:bot/community@1.1.0' {
  /**
   * Needs capability `members` for members the bot has not seen.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function getMember(memberId: Id): Member;
  /**
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function listMembers(after: Id | undefined, limit: number): Array<Member>;
  /**
   * Channels and roles come from `sync.snapshot` (the channels the bot can see).
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function getChannel(channelId: Id): Channel;
  /**
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function listChannels(): Array<Channel>;
  /**
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function getRole(roleId: Id): Role;
  /**
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function listRoles(): Array<Role>;
  /**
   * `member.roles.update`.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function addRole(memberId: Id, roleId: Id): void;
  /**
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function removeRole(memberId: Id, roleId: Id): void;
  /**
   * `member.timeout`; `none` clears.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function timeout(memberId: Id, until: Timestamp | undefined, reason: string | undefined): void;
  /**
   * `member.update` of another member's display name (`MANAGE_NICKNAMES`, and above the
   * member in the hierarchy): 1-32 characters.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function setDisplayName(memberId: Id, displayName: string): void;
  /**
   * `member.kick`.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function kick(memberId: Id, reason: string | undefined): void;
  /**
   * `member.ban` (`BAN_MEMBERS`, and above the member in the hierarchy). The member's
   * messages from the last `delete-message-seconds` (at most 604 800, seven days) are
   * deleted too; `none` deletes none.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function ban(memberId: Id, reason: string | undefined, deleteMessageSeconds: number | undefined): void;
  /**
   * `member.unban` of the member's ban (`BAN_MEMBERS`, and above whoever banned them: a
   * bot cannot lift a ban made at its own position, its own bans included).
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function unban(memberId: Id, reason: string | undefined): void;
  /**
   * `member.list` with `query`: members whose display name starts with `prefix` (1-32
   * characters, case-insensitive), up to `limit` (1-100), in id order. Capability
   * `members`.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function searchMembers(prefix: string, limit: number): Array<Member>;
  /**
   * `member.list` with `role_id`: members holding `role-id`, in id order after `after`, up
   * to `limit` (1-100). Capability `members`.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function membersWithRole(roleId: Id, after: Id | undefined, limit: number): Array<Member>;
  export type Id = import('zaun:bot/types@1.1.0').Id;
  export type HostError = import('zaun:bot/types@1.1.0').HostError;
  export type Member = import('zaun:bot/types@1.1.0').Member;
  export type Channel = import('zaun:bot/types@1.1.0').Channel;
  export type Role = import('zaun:bot/types@1.1.0').Role;
  export type Timestamp = import('zaun:bot/types@1.1.0').Timestamp;
}
