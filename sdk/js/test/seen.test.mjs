// A message's creation or deletion reaches the bot's handlers once, even when the host hands it
// over again (zaun-host 0.9.0 replayed the channels' history to bots on restart).
import assert from 'node:assert/strict';
import { beforeEach, test } from 'node:test';
import { Bot, Client, MemoryStorage, SEEN_KEPT, SEEN_KEY, Seen } from '../dist/index.js';
import { host } from './mocks/host.mjs';

beforeEach(() => host.reset());

const message = (id) => ({ messageId: id, channelId: 'C1', sequence: 1n, authorId: 'M2', createdAt: 1n,
  editedAt: undefined, content: '1', embeds: [], components: [], flags: 0, replyTo: undefined,
  mentions: { everyone: false, members: [], roles: [] }, attachments: [], interaction: undefined });
const created = (id) => ({ tag: 'message-created', val: { message: message(id), isDm: false } });
const deleted = (id) => ({ tag: 'message-deleted', val: { channelId: 'C1', messageId: id } });

test('Seen: a message event runs once; other events always pass', () => {
  const seen = new Seen(new MemoryStorage());
  assert.equal(seen.firstTime(created('m1')), true);
  assert.equal(seen.firstTime(created('m1')), false);
  assert.equal(seen.firstTime(deleted('m1')), true);
  assert.equal(seen.firstTime(deleted('m1')), false);
  const reaction = { tag: 'reaction-added', val: { channelId: 'C1', messageId: 'm1', emoji: '👍', memberId: 'A' } };
  assert.equal(seen.firstTime(reaction), true);
  assert.equal(seen.firstTime(reaction), true);
});

test('Seen: a restart remembers the latest events, in the Rust SDK\'s format', () => {
  const storage = new MemoryStorage();
  const before = new Seen(storage);
  for (let n = 0; n < 80; n++) assert.equal(before.firstTime(created(`m${n}`)), true);
  const after = new Seen(storage);
  for (let n = 80 - SEEN_KEPT; n < 80; n++) assert.equal(after.firstTime(created(`m${n}`)), false, `m${n}`);
  assert.equal(after.firstTime(created('m80')), true);
  const stored = storage.getString(SEEN_KEY);
  assert.ok(stored.startsWith(`cm${81 - SEEN_KEPT}\n`), stored.slice(0, 20));
  assert.ok(stored.length < 2000);
});

test('Seen: without storage it remembers in memory', () => {
  host.answer('storage.get', { error: { code: 'NOT_GRANTED', message: undefined } });
  const seen = new Seen();
  assert.equal(seen.firstTime(created('m1')), true);
  assert.equal(seen.firstTime(created('m1')), false);
  assert.equal(host.calls.filter((c) => c.fn === 'storage.set').length, 0);
});

test('the classic Bot emits a replayed messageCreate and messageDelete once', () => {
  const bot = new Bot();
  bot.seen = new Seen(new MemoryStorage());
  const got = [];
  bot.on('messageCreate', (m) => got.push(`c ${m.messageId ?? m.id}`));
  bot.on('messageDelete', (_c, id) => got.push(`d ${id}`));
  const ex = bot.exports();
  for (const e of [created('m1'), created('m1'), deleted('m1'), deleted('m1'), created('m2')]) ex.onEvent(e);
  assert.equal(got.length, 3, JSON.stringify(got));
});

test('the Client emits a replayed messageCreate and messageDelete once', () => {
  const client = new Client();
  client.seen = new Seen(new MemoryStorage());
  let creates = 0;
  let deletes = 0;
  client.on('messageCreate', () => creates++);
  client.on('messageDelete', () => deletes++);
  const ex = client.exports();
  for (const e of [created('m1'), created('m1'), deleted('m1'), deleted('m1'), created('m2')]) ex.onEvent(e);
  assert.equal(creates, 2);
  assert.equal(deletes, 1);
});
