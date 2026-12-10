/// <reference path="./zaun-bot-types.d.ts" />
declare module 'zaun:bot/attachments@1.1.0' {
  /**
   * The whole file, up to 16 MiB (`PAYLOAD_TOO_LARGE` beyond: use `read`).
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function download(channelId: Id, attachmentId: Id): Uint8Array;
  /**
   * `length` (1 to 4 MiB) bytes from `offset`; fewer at the end, none past it.
   *
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function read(channelId: Id, attachmentId: Id, offset: bigint, length: number): Uint8Array;
  export type Id = import('zaun:bot/types@1.1.0').Id;
  export type HostError = import('zaun:bot/types@1.1.0').HostError;
}
