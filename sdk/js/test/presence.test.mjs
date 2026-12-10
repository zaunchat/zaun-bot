import assert from 'node:assert/strict';
import { beforeEach, test } from 'node:test';
import { Activity, Client, ZaunError } from '../dist/index.js';
import { host } from './mocks/host.mjs';

beforeEach(() => host.reset());

test('presence.set sends the status and the built activity', () => {
  const bot = new Client();
  bot.presence.set('dnd', Activity.listening('lofi radio').setDetails('Track').setState('Artist').setStartedAt(5));
  assert.deepEqual(host.last('presence.set').args, [
    'dnd',
    { kind: 'listening', name: 'lofi radio', details: 'Track', state: 'Artist', startedAt: 5n },
  ]);
  bot.presence.set('online');
  assert.deepEqual(host.last('presence.set').args, ['online', undefined]);
});

test('activity builders cover every kind and never mutate', () => {
  const base = Activity.custom('brb');
  const withEmoji = base.setEmoji('☕');
  assert.equal(base.data.emoji, undefined);
  assert.equal(withEmoji.data.emoji, '☕');
  assert.deepEqual(Activity.streaming('live', 'https://example.org').data, { kind: 'streaming', name: 'live', url: 'https://example.org' });
  for (const [b, kind] of [[Activity.playing, 'playing'], [Activity.watching, 'watching'], [Activity.competing, 'competing']]) {
    assert.equal(b('x').data.kind, kind);
  }
});

test('status text: set, set with emoji and expiry, clear; refusals throw ZaunError', () => {
  const bot = new Client();
  bot.presence.setStatusText('Type /help');
  assert.deepEqual(host.last('presence.setStatusText').args, ['Type /help', undefined, undefined]);
  bot.presence.setStatus('Away', '🌙', 1000);
  assert.deepEqual(host.last('presence.setStatusText').args, ['Away', '🌙', 1000n]);
  bot.presence.clearStatus();
  assert.deepEqual(host.last('presence.setStatusText').args, [undefined, undefined, undefined]);
  host.answer('presence.setStatusText', { error: { code: 'RATE_LIMITED', detail: undefined } });
  assert.throws(() => bot.presence.setStatusText('x'), ZaunError);
});

test('client.presence from an event listener, and presenceUpdate carries the activity', () => {
  const bot = new Client();
  const seen = [];
  bot.on('presenceUpdate', (_old, p) => {
    seen.push(p.status, p.activities[0]?.name);
    bot.presence.set('online', Activity.watching('the members'));
  });
  bot.exports().onEvent({ tag: 'presence-updated', val: { memberId: 'M1', status: 'online', activity: { kind: 'playing', name: 'chess' } } });
  assert.deepEqual(seen, ['online', 'chess']);
  assert.deepEqual(host.last('presence.set').args, ['online', { kind: 'watching', name: 'the members' }]);
});
