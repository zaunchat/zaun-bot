/// <reference path="./zaun-bot-types.d.ts" />
declare module 'zaun:bot/storage@1.2.0' {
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
  /**
   * Adds `by` to the signed 64-bit number stored at `key` (as decimal text, the way `get`
   * returns it; a missing or expired key counts as 0) and returns the sum, in one step.
   * `BAD_REQUEST` when the value is not such a number, or the sum overflows.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function increment(key: string, by: bigint): bigint;
  /**
   * Sets `key` to `new` (`none` deletes it) only when its value is `expected` now (`none`:
   * the key is absent or expired). Returns whether it was set. One step: no other call of
   * the bot runs between the read and the write.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function compareAndSet(key: string, expected: Uint8Array | undefined, new_: Uint8Array | undefined): boolean;
  /**
   * `set`, and the key expires `ttl-ms` (1 ms to 365 days) from now: `get` no longer sees it
   * and the host deletes it within a minute or so. A later `set` keeps it for good.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function setExpiring(key: string, value: Uint8Array, ttlMs: bigint): void;
  export type HostError = import('zaun:bot/types@1.2.0').HostError;
}
