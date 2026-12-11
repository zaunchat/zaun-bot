/// <reference path="./zaun-bot-types.d.ts" />
declare module 'zaun:bot/event-members@1.2.0' {
  /**
   * A subscribed event, as the world's `on-event`, with the members it names.
   */
  export function onEvent(event: Event, members: Array<MemberSummary>): void;
  export type Event = import('zaun:bot/types@1.2.0').Event;
  export type Id = import('zaun:bot/types@1.2.0').Id;
  /**
   * A member as an event names it.
   */
  export interface MemberSummary {
    memberId: Id,
    /**
     * Present only for bots.
     */
    botId?: Id,
    displayName: string,
    /**
     * The roles it holds (`@everyone` left out).
     */
    roleIds: Array<Id>,
  }
}
