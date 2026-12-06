/// <reference path="./zaun-bot-types.d.ts" />
declare module 'zaun:bot/interactions@0.3.0' {
  /**
   * The initial response, within 3 s (the runtime defers automatically at 2.5 s).
   * Returns the message id when the response created a channel message.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function respond(interactionId: Id, response: Response): Id | undefined;
  /**
   * A follow-up message, within 15 minutes; at most 10.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function followup(interactionId: Id, body: MessageBody): Id | undefined;
  /**
   * Edits the original response (ends a deferred "thinking" state).
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function editOriginal(interactionId: Id, body: MessageBody): void;
  /**
   * Deletes the original response.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function deleteOriginal(interactionId: Id): void;
  export type Id = import('zaun:bot/types@0.3.0').Id;
  export type HostError = import('zaun:bot/types@0.3.0').HostError;
  export type MessageBody = import('zaun:bot/types@0.3.0').MessageBody;
  export type Response = import('zaun:bot/types@0.3.0').Response;
}
