/// <reference path="./zaun-bot-types.d.ts" />
declare module 'zaun:bot/automod@1.1.0' {
  /**
   * `automod.rules.list`.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function list(): Array<AutomodRule>;
  /**
   * `automod.rules.create`.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function create(rule: NewAutomodRule): AutomodRule;
  /**
   * `automod.rules.update`.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function edit(ruleId: Id, edit: AutomodRuleEdit): AutomodRule;
  export { _delete as delete };
  /**
   * `automod.rules.delete`.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  function _delete(ruleId: Id): void;
  export type Id = import('zaun:bot/types@1.1.0').Id;
  export type HostError = import('zaun:bot/types@1.1.0').HostError;
  export type Timestamp = import('zaun:bot/types@1.1.0').Timestamp;
  /**
   * Words in a text: `word`, `word*`, `*word`, `*word*` (Discord's wildcards); regular
   * expressions in the host's linear-time dialect; `allow` excuses a match.
   */
  export interface KeywordTrigger {
    keywords: Array<string>,
    regex: Array<string>,
    allow: Array<string>,
  }
  /**
   * Links: every link when `domains` is empty, else links to these domains and their
   * subdomains; never those to an `allow` domain. Lower-case names.
   */
  export interface LinksTrigger {
    domains: Array<string>,
    allow: Array<string>,
  }
  /**
   * What a rule looks for.
   */
  export type AutomodTrigger = AutomodTriggerKeyword | AutomodTriggerMentionSpam | AutomodTriggerLinks | AutomodTriggerMemberProfile;
  /**
   * Words in a message's text.
   */
  export interface AutomodTriggerKeyword {
    tag: 'keyword',
    val: KeywordTrigger,
  }
  /**
   * More than this many (1-50) unique members and roles mentioned in one message.
   */
  export interface AutomodTriggerMentionSpam {
    tag: 'mention-spam',
    val: number,
  }
  /**
   * Links in a message.
   */
  export interface AutomodTriggerLinks {
    tag: 'links',
    val: LinksTrigger,
  }
  /**
   * A member's display name or custom status text.
   */
  export interface AutomodTriggerMemberProfile {
    tag: 'member-profile',
    val: KeywordTrigger,
  }
  /**
   * What the host does on a match: 1-3, each kind at most once.
   */
  export type AutomodAction = AutomodActionBlock | AutomodActionAlert | AutomodActionTimeout;
  /**
   * Refuses the message (or the name or status change), telling the member this text
   * (at most 150 characters; `none`: a generic one).
   */
  export interface AutomodActionBlock {
    tag: 'block',
    val: string | undefined,
  }
  /**
   * Posts `automod.alert` in this text channel.
   */
  export interface AutomodActionAlert {
    tag: 'alert',
    val: Id,
  }
  /**
   * Times the member out for this many seconds (1 s to 28 days).
   */
  export interface AutomodActionTimeout {
    tag: 'timeout',
    val: bigint,
  }
  export interface AutomodRule {
    ruleId: Id,
    /**
     * 1-100 characters.
     */
    name: string,
    /**
     * A disabled rule is kept but never checked.
     */
    enabled: boolean,
    trigger: AutomodTrigger,
    actions: Array<AutomodAction>,
    /**
     * Members holding any of these roles are not checked.
     */
    exemptRoles: Array<Id>,
    /**
     * Messages in these channels, or channels of these categories, are not checked.
     */
    exemptChannels: Array<Id>,
    creatorId: Id,
    createdAt: Timestamp,
    updatedAt: Timestamp,
  }
  export interface NewAutomodRule {
    name: string,
    enabled: boolean,
    trigger: AutomodTrigger,
    actions: Array<AutomodAction>,
    exemptRoles: Array<Id>,
    exemptChannels: Array<Id>,
  }
  /**
   * What `automod.rules.update` changes; `none` leaves a field as it is. The trigger keeps
   * its kind.
   */
  export interface AutomodRuleEdit {
    name?: string,
    enabled?: boolean,
    trigger?: AutomodTrigger,
    actions?: Array<AutomodAction>,
    exemptRoles?: Array<Id>,
    exemptChannels?: Array<Id>,
  }
}
