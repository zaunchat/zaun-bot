/// <reference path="./zaun-bot-types.d.ts" />
declare module 'zaun:bot/storage@0.1.0' {
  /**
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function get(key: string): Uint8Array | undefined;
  /**
   * `QUOTA_EXCEEDED` when the grant is used up.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function set(key: string, value: Uint8Array): void;
  export { _delete as delete };
  /**
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  function _delete(key: string): void;
  /**
   * Keys starting with `prefix`, in order, after `after`, at most `limit` (≤ 1000).
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function listKeys(prefix: string, after: string | undefined, limit: number): Array<string>;
  export type HostError = import('zaun:bot/types@0.1.0').HostError;
}
