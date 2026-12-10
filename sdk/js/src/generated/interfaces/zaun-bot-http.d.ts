declare module 'zaun:bot/http@1.1.0' {
  /**
   * @throws {Error & { payload: HttpError }} The error of the result, as the `payload` of the thrown error.
   */
  export function fetch(req: Request): Response;
  /**
   * `fetch`, without waiting for the body: for server-sent events, long polls, and bodies
   * larger than `fetch` takes. The same grants, address rules and redirects as `fetch`.
   * At most 4 streams open at once (`transport("too many streams")` past that); a stream
   * not read for 60 s is closed by the host. Each stream may carry at most 256 MiB and
   * last at most an hour.
   *
   * @throws {Error & { payload: HttpError }} The error of the result, as the `payload` of the thrown error.
   */
  export function fetchStream(req: Request): ResponseHead;
  /**
   * Up to `max-bytes` (1 to 1 MiB) of the body of `stream-id`. Waits at most `wait-ms` (up to
   * 10 000) for bytes: an empty list means none arrived in that time; `none` means the
   * body ended (the stream is closed). `transport("unknown stream")` for a closed stream.
   *
   * @throws {Error & { payload: HttpError }} The error of the result, as the `payload` of the thrown error.
   */
  export function readStream(streamId: number, maxBytes: number, waitMs: number): Uint8Array | undefined;
  /**
   * Closes `stream-id` before its end. Closing a closed stream does nothing.
   */
  export function closeStream(streamId: number): void;
  export interface Request {
    method: string,
    url: string,
    headers: Array<[string, string]>,
    body?: Uint8Array,
    timeoutMs?: number,
  }
  export interface Response {
    status: number,
    headers: Array<[string, string]>,
    body: Uint8Array,
  }
  export type HttpError = HttpErrorNotGranted | HttpErrorRefusedAddress | HttpErrorInvalidUrl | HttpErrorTimeout | HttpErrorTooLarge | HttpErrorTransport;
  /**
   * The host (or `host:port`) is not in the bot's `network` or `local_network` grant,
   * or not in the operator's ceiling.
   */
  export interface HttpErrorNotGranted {
    tag: 'not-granted',
    val: string,
  }
  /**
   * The name resolved to a loopback, private, link-local or reserved address, and the
   * address is not a `local_network` grant.
   */
  export interface HttpErrorRefusedAddress {
    tag: 'refused-address',
  }
  /**
   * Malformed, or not `https://` (`http://` only for `local_network` addresses).
   */
  export interface HttpErrorInvalidUrl {
    tag: 'invalid-url',
  }
  export interface HttpErrorTimeout {
    tag: 'timeout',
  }
  export interface HttpErrorTooLarge {
    tag: 'too-large',
  }
  export interface HttpErrorTransport {
    tag: 'transport',
    val: string,
  }
  /**
   * A streamed response's status and headers; the body is read with `read-stream`.
   */
  export interface ResponseHead {
    streamId: number,
    status: number,
    headers: Array<[string, string]>,
  }
}
