/// <reference path="./zaun-bot-types.d.ts" />
declare module 'zaun:bot/presence@0.1.0' {
  /**
   * Sets the bot's status and activity (`signal.presence`). The host shows changes at most
   * every 3 s: a later call within that time replaces an earlier one that has not gone out.
   * The bot is `online` without an activity when it starts.
   */
  export function set(status: Status, activity: Activity | undefined): void;
  /**
   * Sets the custom status text and emoji (`member.status.set`), kept until `expires-at`
   * (or changed); `none` for both clears it.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function setStatusText(text: string | undefined, emoji: string | undefined, expiresAt: Timestamp | undefined): void;
  export type HostError = import('zaun:bot/types@0.1.0').HostError;
  export type Timestamp = import('zaun:bot/types@0.1.0').Timestamp;
  export type Activity = import('zaun:bot/types@0.1.0').Activity;
  /**
   * `invisible` looks offline to everyone.
   * # Variants
   * 
   * ## `"online"`
   * 
   * ## `"idle"`
   * 
   * ## `"dnd"`
   * 
   * ## `"invisible"`
   */
  export type Status = "online" | "idle" | "dnd" | "invisible";
}
