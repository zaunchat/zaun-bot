import assert from 'node:assert/strict';
import { beforeEach, test } from 'node:test';
import { Bot, ZaunError } from '../dist/index.js';
import { host } from './mocks/host.mjs';

beforeEach(() => host.reset());

const unsupported = { error: { code: 'UNSUPPORTED', detail: undefined, retryAfterMs: undefined } };

test('queue control maps to the WIT calls', () => {
  const bot = new Bot();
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
  const bot = new Bot();
  host.answer('voice.shuffle', unsupported);
  assert.throws(() => bot.voice.shuffle(), (e) => e instanceof ZaunError && e.isUnsupported());
  host.answer('voice.remove', { error: { code: 'NOT_FOUND', detail: undefined, retryAfterMs: undefined } });
  assert.throws(() => bot.voice.remove(9), (e) => e instanceof ZaunError && !e.isUnsupported());
});

test('queue-ended is emitted as queueEnd', () => {
  const bot = new Bot();
  const seen = [];
  bot.on('queueEnd', () => seen.push('end')).on('voiceEvent', (e) => seen.push(e.tag));
  bot.exports().onVoiceEvent({ tag: 'queue-ended' });
  assert.deepEqual(seen, ['queue-ended', 'end']);
});
