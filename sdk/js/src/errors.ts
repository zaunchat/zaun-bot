/** Errors the SDK throws. */

import type * as wit from 'zaun:bot/types@1.3.0';

/** The host refused a call (`FORBIDDEN`, `NOT_FOUND`, `RATE_LIMITED`, `NOT_GRANTED`, …). */
export class ZaunError extends Error {
  /** The protocol error code (specification §11), or a runtime code such as `NOT_GRANTED`. */
  readonly code: string;
  /** The `reason` or `field` the host gave. */
  readonly detail: string | undefined;
  /** For `RATE_LIMITED` and `BUSY`: when to try again, in ms. */
  readonly retryAfterMs: number | undefined;

  constructor(code: string, detail?: string, retryAfterMs?: number) {
    super(detail ? `${code}: ${detail}` : code);
    this.name = 'ZaunError';
    this.code = code;
    this.detail = detail;
    this.retryAfterMs = retryAfterMs;
  }

  /**
   * Whether the host does not implement this call (or this case of it) yet: an older host, or a
   * feature it lacks, such as volume without an Opus encoder. Fall back to what the bot did
   * before; trying again will not help.
   */
  isUnsupported(): boolean {
    return this.code === 'UNSUPPORTED';
  }

  /**
   * Whether the host refused a post, edit or public interaction response because the channel is
   * end-to-end encrypted (`BAD_REQUEST`, detail `sealed`; zaun:bot 1.3): a bot cannot write
   * there. Trying again will not help; answer ephemerally or elsewhere.
   */
  isEncryptedChannel(): boolean {
    return this.code === 'BAD_REQUEST' && this.detail === 'sealed';
  }

  /** From the WIT `host-error`. */
  static from(e: wit.HostError): ZaunError {
    const retry = e.retryAfterMs === undefined ? undefined : Number(e.retryAfterMs);
    return new ZaunError(e.code, e.detail, retry);
  }
}

/** A builder or message breaks a protocol limit; thrown before anything reaches the host. */
export class ZaunValidationError extends Error {
  /** The field at fault, dotted (`components.custom_id`). */
  readonly field: string;

  constructor(field: string, message: string) {
    super(`${field}: ${message}`);
    this.name = 'ZaunValidationError';
    this.field = field;
  }
}

function isHostError(v: unknown): v is wit.HostError {
  return typeof v === 'object' && v !== null && typeof (v as { code?: unknown }).code === 'string';
}

/**
 * Runs a host call and turns the thrown `{ payload: HostError }` jco uses for `result` errors
 * into a {@link ZaunError}.
 */
export function call<T>(f: () => T): T {
  try {
    return f();
  } catch (e) {
    const payload = (e as { payload?: unknown } | null)?.payload ?? e;
    if (isHostError(payload)) throw ZaunError.from(payload);
    throw e;
  }
}
