/// <reference path="./zaun-bot-types.d.ts" />
declare module 'zaun:bot/timers@0.1.0' {
  /**
   * Fires once after `ms`.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function after(ms: bigint, tag: string): bigint;
  /**
   * Fires every `ms` (≥ 1000).
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function every(ms: bigint, tag: string): bigint;
  export function cancel(id: bigint): void;
  export type HostError = import('zaun:bot/types@0.1.0').HostError;
}
