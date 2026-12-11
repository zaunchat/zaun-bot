/// <reference path="./zaun-bot-types.d.ts" />
declare module 'zaun:bot/expressions@1.2.0' {
  /**
   * The community's emoji and stickers.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function list(): Array<Expression>;
  /**
   * `expression.upload` of the image, then `expression.create`.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function create(expression: NewExpression): Expression;
  /**
   * `expression.update`.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function edit(expressionId: Id, edit: ExpressionEdit): Expression;
  export { _delete as delete };
  /**
   * `expression.delete`.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  function _delete(expressionId: Id): void;
  export type Id = import('zaun:bot/types@1.2.0').Id;
  export type HostError = import('zaun:bot/types@1.2.0').HostError;
  export type Timestamp = import('zaun:bot/types@1.2.0').Timestamp;
  /**
   * # Variants
   * 
   * ## `"emoji"`
   * 
   * ## `"sticker"`
   */
  export type ExpressionKind = "emoji" | "sticker";
  export interface Expression {
    expressionId: Id,
    kind: ExpressionKind,
    /**
     * An emoji's `[a-z0-9_]` name, or a sticker's.
     */
    name: string,
    animated: boolean,
    /**
     * `image/png`, `image/gif` or `image/webp`.
     */
    mime: string,
    size: bigint,
    width: number,
    height: number,
    /**
     * Stickers only.
     */
    description?: string,
    /**
     * Stickers only: a related Unicode emoji.
     */
    tag?: string,
    createdAt: Timestamp,
  }
  export interface NewExpression {
    kind: ExpressionKind,
    /**
     * An emoji: `[a-z0-9_]`, 2-32. A sticker: 2-32 characters.
     */
    name: string,
    /**
     * `image/png` (APNG included), `image/gif` or `image/webp`; the bytes must be that.
     */
    mime: string,
    /**
     * The image, within the host's size cap for the kind.
     */
    image: Uint8Array,
    /**
     * Stickers only: 1-100 characters.
     */
    description?: string,
    /**
     * Stickers only: one Unicode emoji.
     */
    tag?: string,
  }
  /**
   * What `expression.update` changes; `none` leaves a field as it is.
   */
  export interface ExpressionEdit {
    name?: string,
    /**
     * A sticker's; `some(none)` removes it.
     */
    description: Option<string | undefined>,
    /**
     * A sticker's; `some(none)` removes it.
     */
    tag: Option<string | undefined>,
  }
  export type Option<T> = { tag: 'none' } | { tag: 'some', val: T };
}
