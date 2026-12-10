/** The error `http` calls throw, from the WIT's `http-error`. */

import { ZaunError } from './errors.js';
import type * as w from './wit.js';

/** Why an `http` call failed (`not-granted`, `refused-address`, `invalid-url`, `timeout`, …). */
export class HttpError extends ZaunError {
  constructor(readonly kind: string, detail?: string) {
    super(`HTTP_${kind.toUpperCase().replace(/-/g, '_')}`, detail);
    this.name = 'HttpError';
  }
}

/** Runs an `http` import and turns the thrown `{ payload: http-error }` into an {@link HttpError}. */
export function httpCall<T>(f: () => T): T {
  try {
    return f();
  } catch (e) {
    const p = (e as { payload?: w.httpTypes.HttpError }).payload;
    if (p && typeof p === 'object' && 'tag' in p) throw new HttpError(p.tag, 'val' in p ? String(p.val) : undefined);
    throw e;
  }
}
