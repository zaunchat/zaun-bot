/// <reference path="./zaun-bot-types.d.ts" />
declare module 'zaun:bot/community@0.3.0' {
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
   * `member.kick`.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function kick(memberId: Id, reason: string | undefined): void;
  export type Id = import('zaun:bot/types@0.3.0').Id;
  export type HostError = import('zaun:bot/types@0.3.0').HostError;
  export type Member = import('zaun:bot/types@0.3.0').Member;
  export type Channel = import('zaun:bot/types@0.3.0').Channel;
  export type Role = import('zaun:bot/types@0.3.0').Role;
  export type Timestamp = import('zaun:bot/types@0.3.0').Timestamp;
}
