declare module 'zaun:bot/http@1.0.0' {
  /**
   * @throws {Error & { payload: HttpError }} The error of the result, as the `payload` of the thrown error.
   */
  export function fetch(req: Request): Response;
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
}
