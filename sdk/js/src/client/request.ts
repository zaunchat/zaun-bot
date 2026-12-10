/**
 * How the object layer calls the host: every method returns a `Promise`, and the host call has
 * already happened when it returns.
 *
 * A bot's host calls are synchronous (the component model gives StarlingMonkey no async imports),
 * so `await message.reply('pong')` finishes inside the same export call, and so does every
 * `.then` chained on it. The promise is honest about the result, not about timing: it is
 * settled, fulfilled with the answer or rejected with a {@link ZaunAPIError}, by the time the
 * method returns. `await` it (or `.catch` it), or a refusal goes unhandled.
 */

import { ZaunError, ZaunValidationError } from '../errors.js';

/**
 * The host refused a call: `FORBIDDEN`, `NOT_FOUND`,
 * `RATE_LIMITED`, `NOT_GRANTED` (a capability the bot lacks), `UNSUPPORTED` (an older host), …
 * It is a {@link ZaunError}, so `errorSentence` and `instanceof ZaunError` keep working.
 *
 * ```ts
 * try {
 *   await member.send('Welcome!');
 * } catch (e) {
 *   if (e instanceof ZaunAPIError && e.detail === 'dms_closed') return; // they turned DMs off
 *   throw e;
 * }
 * ```
 */
export class ZaunAPIError extends ZaunError {
  /** The host function that refused, `interface.function` (`messages.send`, `community.kick`). */
  readonly method: string;

  constructor(method: string, code: string, detail?: string, retryAfterMs?: number) {
    super(code, detail, retryAfterMs);
    this.name = 'ZaunAPIError';
    this.method = method;
    this.message = `${method}: ${this.message}`;
  }
}

function payloadOf(e: unknown): unknown {
  return (e as { payload?: unknown } | null)?.payload ?? e;
}

/** The error a failed call becomes: a {@link ZaunAPIError} for a host refusal, else as thrown. */
export function apiError(method: string, e: unknown): unknown {
  if (e instanceof ZaunAPIError || e instanceof ZaunValidationError) return e;
  if (e instanceof ZaunError) return new ZaunAPIError(method, e.code, e.detail, e.retryAfterMs);
  const p = payloadOf(e) as { code?: unknown; detail?: string; retryAfterMs?: bigint } | null;
  if (p && typeof p === 'object' && typeof p.code === 'string') {
    const retry = p.retryAfterMs === undefined ? undefined : Number(p.retryAfterMs);
    return new ZaunAPIError(method, p.code, p.detail, retry);
  }
  return e;
}

/** Runs the host call `f` now; its answer, or its refusal as a rejected {@link ZaunAPIError}. */
export function request<T>(method: string, f: () => T): Promise<T> {
  try {
    return Promise.resolve(f());
  } catch (e) {
    return Promise.reject(apiError(method, e));
  }
}

/** The same call, synchronously: throws a {@link ZaunAPIError} (for getters and caches). */
export function requestSync<T>(method: string, f: () => T): T {
  try {
    return f();
  } catch (e) {
    throw apiError(method, e);
  }
}
