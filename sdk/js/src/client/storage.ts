/**
 * `client.storage` and `client.http`: the typed wrappers, plus helpers for atomic updates,
 * expiring values and streamed responses (zaun:bot 1.1). Like the wrappers they are synchronous:
 * storage and HTTP calls return their answer (or throw) at once.
 */

import { http, storage } from '../api.js';
import { ZaunError } from '../errors.js';
import { closeStream, fetchStream, readStream, type HttpInit } from '../raw/http-stream.js';

const utf8 = new TextEncoder();
const fromUtf8 = new TextDecoder();
const same = (a: Uint8Array | null, b: Uint8Array | null): boolean =>
  a === b || (a !== null && b !== null && a.length === b.length && a.every((x, i) => x === b[i]));

/** The bot's storage, with `increment`, `compareAndSet` and `setExpiring` and the helpers below. */
export const clientStorage = {
  ...storage,

  /**
   * Replaces a value atomically: reads it, computes `fn(current)` (`null` deletes), and writes it
   * only if nobody changed it meanwhile, trying again up to `tries` times. Throws `CONFLICT`
   * when every try lost. Returns what was written.
   */
  update(key: string, fn: (current: Uint8Array | null) => Uint8Array | null, tries = 8): Uint8Array | null {
    for (let i = 0; i < tries; i++) {
      const current = storage.get(key);
      const next = fn(current);
      if (same(current, next) || storage.compareAndSet(key, current, next)) return next;
    }
    throw new ZaunError('CONFLICT', 'compare_and_set');
  },

  /** `update` of a JSON value. */
  updateJSON<T>(key: string, fn: (current: T | null) => T | null, tries = 8): T | null {
    const out = clientStorage.update(key, (cur) => {
      const next = fn(cur === null ? null : (JSON.parse(fromUtf8.decode(cur)) as T));
      return next === null ? null : utf8.encode(JSON.stringify(next));
    }, tries);
    return out === null ? null : (JSON.parse(fromUtf8.decode(out)) as T);
  },

  /** A JSON value the host deletes after `ttlMs`. */
  setJSONExpiring(key: string, value: unknown, ttlMs: number): void {
    storage.setExpiring(key, utf8.encode(JSON.stringify(value)), ttlMs);
  },
};

/** A streamed response: read it piece by piece, or `for await` over its chunks. */
export interface HttpStream extends AsyncIterable<Uint8Array> {
  readonly streamId: number;
  readonly status: number;
  /** Header names lower-cased. */
  readonly headers: Record<string, string>;
  /** The next bytes (an empty array when none came in `waitMs`); `null` at the end. */
  read(options?: { maxBytes?: number; waitMs?: number }): Uint8Array | null;
  /** The rest of the body as text. */
  text(): string;
  /** The body line by line (`\n`, `\r\n`), as it arrives: server-sent events, NDJSON. */
  lines(): AsyncIterable<string>;
  /** Closes it before its end (the host also closes one left unread for 60 s). */
  close(): void;
}

/** `a` then `b`, in a new array (lines split on bytes, so UTF-8 is never cut). */
function join(a: Uint8Array, b: Uint8Array): Uint8Array {
  const out = new Uint8Array(a.length + b.length);
  out.set(a);
  out.set(b, a.length);
  return out;
}

function stream(url: string, init: HttpInit = {}): HttpStream {
  const head = fetchStream(url, init);
  const read = (o?: { maxBytes?: number; waitMs?: number }) => readStream(head.streamId, o);
  async function* chunks(): AsyncGenerator<Uint8Array> {
    for (let c = read(); c !== null; c = read()) if (c.length) yield c;
  }
  return {
    ...head,
    read,
    [Symbol.asyncIterator]: chunks,
    text() {
      let all: Uint8Array = new Uint8Array(0);
      for (let c = read(); c !== null; c = read()) all = join(all, c);
      return fromUtf8.decode(all);
    },
    async *lines() {
      let rest: Uint8Array = new Uint8Array(0);
      for await (const c of chunks()) {
        rest = join(rest, c);
        for (let nl = rest.indexOf(10); nl >= 0; nl = rest.indexOf(10)) {
          yield fromUtf8.decode(rest.subarray(0, nl)).replace(/\r$/, '');
          rest = rest.subarray(nl + 1);
        }
      }
      if (rest.length) yield fromUtf8.decode(rest);
    },
    close: () => closeStream(head.streamId),
  };
}

/** HTTPS to the bot's `network` grant: `fetch`, and `stream` for bodies read as they arrive. */
export const clientHttp = { ...http, stream };
