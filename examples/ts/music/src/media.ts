// The media server: a helper the operator runs beside the host (yt-dlp behind a small HTTP API)
// that turns a search into an audio stream.
//
// `GET {media_server}/resolve?q=<query>` answers `200 {"url": "...", "title": "..."}`, or `404`
// when nothing matches. `url` is an Ogg Opus or WebM Opus stream on the same server, so the
// bot's `local_network` grant covers both requests.
import { HttpError } from '@zaun/bot';
import { client } from './bot.js';

export interface Found {
  url: string;
  title: string;
}

/** Asks the media server at `server` for `query`; throws an `Error` with a readable message. */
export function resolve(server: string, query: string): Found {
  let res;
  try {
    res = client.http.fetch(`${server.replace(/\/+$/, '')}/resolve?q=${encodeURIComponent(query)}`, {
      headers: { accept: 'application/json' },
      timeoutMs: 15_000,
    });
  } catch (e) {
    if (e instanceof HttpError && ['not-granted', 'refused-address', 'invalid-url'].includes(e.kind)) {
      throw new Error('this host does not let me reach my media server (local_network)');
    }
    if (e instanceof HttpError && e.kind === 'timeout') throw new Error('the media server took too long');
    throw new Error(`the media server failed (${e instanceof HttpError ? e.kind : String(e)})`);
  }
  if (res.status === 404) throw new Error(`nothing found for "${query}"`);
  if (res.status !== 200) throw new Error(`the media server answered ${res.status}`);
  const body = res.json<{ url?: string; title?: string }>();
  if (!body.url) throw new Error('the media server sent no url');
  return { url: body.url, title: body.title ?? query };
}
