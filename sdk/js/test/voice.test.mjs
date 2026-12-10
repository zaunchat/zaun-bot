import assert from 'node:assert/strict';
import { beforeEach, test } from 'node:test';
import { Client, ZaunError } from '../dist/index.js';
import { host } from './mocks/host.mjs';

beforeEach(() => host.reset());

const unsupported = { error: { code: 'UNSUPPORTED', detail: undefined, retryAfterMs: undefined } };

test('queue control maps to the WIT calls', () => {
  const bot = new Client();
  host.answer('voice.remove', 'Song B');
  assert.equal(bot.voice.remove(1), 'Song B');
  assert.deepEqual(host.last('voice.remove').args, [1]);
  bot.voice.moveTrack(3, 0);
  assert.deepEqual(host.last('voice.move').args, [3, 0]);
  bot.voice.shuffle();
  bot.voice.clearQueue();
  bot.voice.setLoop('queue');
  assert.deepEqual(host.last('voice.setLoop').args, ['queue']);
  assert.deepEqual(host.calls.map((c) => c.fn), ['voice.remove', 'voice.move', 'voice.shuffle', 'voice.clearQueue', 'voice.setLoop']);
});

test('an older host answers UNSUPPORTED, which the SDK reports without trapping', () => {
  const bot = new Client();
  host.answer('voice.shuffle', unsupported);
  assert.throws(() => bot.voice.shuffle(), (e) => e instanceof ZaunError && e.isUnsupported());
  host.answer('voice.remove', { error: { code: 'NOT_FOUND', detail: undefined, retryAfterMs: undefined } });
  assert.throws(() => bot.voice.remove(9), (e) => e instanceof ZaunError && !e.isUnsupported());
});

test('queue-ended is emitted as queueEnd', () => {
  const bot = new Client();
  const seen = [];
  bot.on('queueEnd', () => seen.push('end')).on('voiceEvent', (e) => seen.push(e.tag));
  bot.exports().onVoiceEvent({ tag: 'queue-ended' });
  assert.deepEqual(seen, ['queue-ended', 'end']);
});

test('position and length are numbers; seek sends a u64 and live streams refuse it', () => {
  const bot = new Client();
  host.answer('voice.state', { channel: 'V1', status: 'playing', current: 'Song', queued: [], loopMode: 'off',
    participants: ['M1'], positionMs: 83_000n, durationMs: 215_000n });
  const s = bot.voice.state();
  assert.equal(s.positionMs, 83_000);
  assert.equal(s.durationMs, 215_000);
  assert.equal(s.loopMode, 'off');
  bot.voice.seek(90_500.7);
  assert.deepEqual(host.last('voice.seek').args, [90_500n]);
  host.answer('voice.seek', unsupported);
  assert.throws(() => bot.voice.seek(0), (e) => e instanceof ZaunError && e.isUnsupported());
  host.answer('voice.state', { channel: undefined, status: 'idle', current: undefined, queued: [], loopMode: 'off',
    participants: [], positionMs: 0n, durationMs: undefined });
  assert.equal(bot.voice.state().durationMs, undefined);
});

test('volume: 0-200 checked before the call; hosts without an encoder say UNSUPPORTED', () => {
  const bot = new Client();
  bot.voice.setVolume(150);
  assert.deepEqual(host.last('voice.setVolume').args, [150]);
  for (const bad of [201, -1, 12.5]) {
    assert.throws(() => bot.voice.setVolume(bad), (e) => e instanceof ZaunError && e.code === 'BAD_REQUEST' && e.detail === 'percent');
  }
  assert.equal(host.calls.length, 1);
  host.answer('voice.setVolume', unsupported);
  assert.throws(() => bot.voice.setVolume(50), (e) => e instanceof ZaunError && e.isUnsupported());
});
