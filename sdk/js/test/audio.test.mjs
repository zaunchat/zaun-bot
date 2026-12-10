import assert from 'node:assert/strict';
import { beforeEach, test } from 'node:test';
import { Client, ZaunError } from '../dist/index.js';
import { host } from './mocks/host.mjs';

beforeEach(() => host.reset());

test('audio streams: open, write, buffered, clear, close', () => {
  const bot = new Client();
  bot.audio.open({ format: { pcm: { sampleRate: 48000, channels: 1 } }, lowWaterMs: 300, title: 'Tone' });
  assert.deepEqual(host.last('audio.open').args[0], { format: { tag: 'pcm', val: { sampleRate: 48000, channels: 1 } }, lowWaterMs: 300, title: 'Tone' });
  host.answer('audio.writePcm', 1000);
  const samples = new Int16Array(48000);
  assert.equal(bot.audio.writePcm(samples), 1000);
  assert.equal(host.last('audio.writePcm').args[0], samples);
  bot.audio.open({ format: 'opus' });
  assert.deepEqual(host.last('audio.open').args[0], { format: { tag: 'opus' }, lowWaterMs: undefined, title: undefined });
  host.answer('audio.writeOpus', 40);
  assert.equal(bot.audio.writeOpus([new Uint8Array([1, 2])]), 40);
  host.answer('audio.bufferedMs', 25);
  assert.equal(bot.audio.bufferedMs(), 25);
  bot.audio.clear();
  bot.audio.close();
  assert.deepEqual(host.last('audio.close').args, [true]);
  bot.audio.close(false);
  assert.deepEqual(host.last('audio.close').args, [false]);
});

test('PCM on a host without an encoder is UNSUPPORTED; BUSY carries retryAfterMs', () => {
  const bot = new Client();
  host.answer('audio.open', { error: { code: 'UNSUPPORTED', detail: undefined, retryAfterMs: undefined } });
  assert.throws(() => bot.audio.open({ format: { pcm: { sampleRate: 48000, channels: 2 } } }), (e) => e instanceof ZaunError && e.isUnsupported());
  host.answer('audio.writeOpus', { error: { code: 'BUSY', detail: undefined, retryAfterMs: 500n } });
  assert.throws(() => bot.audio.writeOpus([]), (e) => e instanceof ZaunError && e.code === 'BUSY' && e.retryAfterMs === 500);
});

test('audio-low and audio-closed become audioLow and audioClose', () => {
  const bot = new Client();
  const seen = [];
  bot.on('audioLow', (ms) => seen.push(`low:${ms}`)).on('audioClose', () => seen.push('closed'));
  const ex = bot.exports();
  ex.onVoiceEvent({ tag: 'audio-low', val: 150 });
  ex.onVoiceEvent({ tag: 'audio-closed' });
  assert.deepEqual(seen, ['low:150', 'closed']);
});
