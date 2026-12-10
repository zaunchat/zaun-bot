/// <reference path="./zaun-bot-types.d.ts" />
declare module 'zaun:bot/community-settings@1.1.0' {
  /**
   * `community.get`.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function get(): CommunityInfo;
  /**
   * `community.update` (`MANAGE_COMMUNITY`); the community as it is now.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function edit(edit: CommunityEdit): CommunityInfo;
  export type Id = import('zaun:bot/types@1.1.0').Id;
  export type HostError = import('zaun:bot/types@1.1.0').HostError;
  export interface CommunityInfo {
    communityId: Id,
    /**
     * From the community's signed descriptor.
     */
    name: string,
    description?: string,
    /**
     * The icon's SHA3-256 (base64url), when it has one.
     */
    icon?: string,
    languages: Array<string>,
    categories: Array<string>,
    rules: Array<string>,
    ownerId: Id,
    /**
     * Admitted members.
     */
    memberCount: number,
    systemChannelId?: Id,
    defaultSlowmodeS: number,
    /**
     * What happens to a post when a review bot fails: `open` (published) or `closed`
     * (refused).
     */
    reviewFailure: string,
  }
  /**
   * What `community.update` changes; `none` leaves a field as it is. The name,
   * description and icon are the owner's signed descriptor: no bot changes them.
   */
  export interface CommunityEdit {
    /**
     * `some(none)` clears it.
     */
    systemChannelId: Option<Id | undefined>,
    /**
     * 0-21 600.
     */
    defaultSlowmodeS?: number,
    /**
     * `open` or `closed`. Only the owner changes it: a bot's change is `FORBIDDEN`.
     */
    reviewFailure?: string,
  }
  export type Option<T> = { tag: 'none' } | { tag: 'some', val: T };
}
