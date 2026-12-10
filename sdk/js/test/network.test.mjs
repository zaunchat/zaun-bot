import assert from 'node:assert/strict';
import { beforeEach, test } from 'node:test';
import { Client, HttpError } from '../dist/index.js';
import { host } from './mocks/host.mjs';

beforeEach(() => host.reset());

// The SDK leaves URL rules to the host: `local_network` addresses (plain http included) reach it.
test('http.fetch passes local_network URLs, http:// included, to the host', () => {
  const bot = new Client();
  host.answer('http.fetch', { status: 200, headers: [['Content-Type', 'application/json']], body: new TextEncoder().encode('{"ok":true}') });
  const res = bot.http.fetch('http://127.0.0.1:8787/resolve?q=song');
  assert.equal(host.last('http.fetch').args[0].url, 'http://127.0.0.1:8787/resolve?q=song');
  assert.deepEqual(res.json(), { ok: true });
  assert.equal(res.headers['content-type'], 'application/json');
});

test('a host refusal of a local address surfaces as HttpError', () => {
  const bot = new Client();
  host.answer('http.fetch', { error: { tag: 'not-granted', val: '127.0.0.1:9999' } });
  assert.throws(() => bot.http.fetch('http://127.0.0.1:9999/'), (e) => e instanceof HttpError && e.kind === 'not-granted');
});

test('voice.play takes a local_network http:// URL as is', () => {
  const bot = new Client();
  bot.voice.play({ url: 'http://127.0.0.1:8787/stream/abc.webm', title: 'Song' });
  assert.deepEqual(host.last('voice.play').args[0], { source: { tag: 'url', val: 'http://127.0.0.1:8787/stream/abc.webm' }, title: 'Song' });
});
