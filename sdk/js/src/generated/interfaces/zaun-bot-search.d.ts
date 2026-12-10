/// <reference path="./zaun-bot-types.d.ts" />
declare module 'zaun:bot/search@1.1.0' {
  /**
   * `message.search`.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function messages(query: SearchQuery): SearchPage;
  export type Id = import('zaun:bot/types@1.1.0').Id;
  export type HostError = import('zaun:bot/types@1.1.0').HostError;
  export type Message = import('zaun:bot/types@1.1.0').Message;
  export type Timestamp = import('zaun:bot/types@1.1.0').Timestamp;
  export interface SearchQuery {
    /**
     * Up to 256 characters: words, `"phrases"` and `prefix*`.
     */
    content?: string,
    /**
     * Written by one of these members.
     */
    authorIds: Array<Id>,
    /**
     * Naming one of these members.
     */
    mentions: Array<Id>,
    /**
     * Carrying every one of: `link`, `embed`, `file`, `image`, `video`, `sound`,
     * `sticker`.
     */
    has: Array<string>,
    /**
     * In one of these channels; empty: every channel the bot may read.
     */
    channelIds: Array<Id>,
    /**
     * `member` (a person) or `bot`.
     */
    authorType?: string,
    /**
     * Sent before this time (exclusive).
     */
    before?: Timestamp,
    /**
     * Sent after this time (exclusive).
     */
    after?: Timestamp,
    /**
     * `newest` (the default), `oldest` or `relevance`.
     */
    sort?: string,
    /**
     * 1-25; `none`: 25.
     */
    limit?: number,
    /**
     * A previous page's `next`, with the same query.
     */
    cursor?: string,
  }
  export interface SearchPage {
    messages: Array<Message>,
    /**
     * Matches in all (counted up to the host's cap).
     */
    total: number,
    /**
     * `total` stopped at the cap.
     */
    totalCapped: boolean,
    /**
     * The cursor of the next page; `none` at the end.
     */
    next?: string,
  }
}
