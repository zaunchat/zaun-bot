/**
 * Streamed HTTP responses (zaun:bot 1.1): server-sent events, long polls and bodies larger
 * than `http.fetch` takes. The same grants, address rules and redirects as `fetch`; at most 4
 * streams open at once, each closed by the host when not read for 60 s.
 */

import { httpCall } from '../http-error.js';
import * as w from '../wit.js';

/** A stream's status and headers (names lower-cased); read the body with `http.readStream`. */
export interface HttpStreamHead {
  streamId: number;
  status: number;
  headers: Record<string, string>;
}

/** Request options, as `http.fetch` takes them. */
export interface HttpInit {
  method?: string;
  headers?: Record<string, string>;
  body?: string | Uint8Array;
  timeoutMs?: number;
}

const utf8 = new TextEncoder();

/** `fetch`, without waiting for the body. */
export function fetchStream(url: string, init: HttpInit = {}): HttpStreamHead {
  const body = typeof init.body === 'string' ? utf8.encode(init.body) : init.body;
  const r = httpCall(() => w.http.fetchStream({
    method: init.method ?? 'GET', url, headers: Object.entries(init.headers ?? {}), body, timeoutMs: init.timeoutMs,
  }));
  return { streamId: r.streamId, status: r.status, headers: Object.fromEntries(r.headers.map(([k, v]) => [k.toLowerCase(), v])) };
}

/**
 * Up to `maxBytes` (1 B–1 MiB, default 64 KiB) of the body, waiting at most `waitMs` (up to
 * 10 000, default 10 000). An empty array: nothing arrived in that time. `null`: the body
 * ended and the stream is closed.
 */
export function readStream(streamId: number, options: { maxBytes?: number; waitMs?: number } = {}): Uint8Array | null {
  return httpCall(() => w.http.readStream(streamId, options.maxBytes ?? 65_536, options.waitMs ?? 10_000)) ?? null;
}

/** Closes a stream before its end; closing a closed one does nothing. */
export function closeStream(streamId: number): void {
  w.http.closeStream(streamId);
}
