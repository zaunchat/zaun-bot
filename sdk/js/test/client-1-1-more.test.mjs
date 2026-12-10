// AutoMod events, atomic storage and streamed HTTP in the object layer (zaun:bot 1.1).
import assert from 'node:assert/strict';
import { beforeEach, test } from 'node:test';
import { AutoModerationActionExecution, ZaunError } from '../dist/index.js';
import { host } from './mocks/host.mjs';
import { readyClient, record, settle } from './client-fixtures.mjs';

beforeEach(() => host.reset());

const rule = (id, name) => ({
  ruleId: id, name, enabled: true, trigger: { tag: 'mention-spam', val: 5 }, actions: [], exemptRoles: [], exemptChannels: [],
  creatorId: 'O1', createdAt: 1n, updatedAt: 1n,
});

test('an AutoMod alert becomes autoModerationActionExecution (raw still fires)', () => {
  const { client, ex } = readyClient();
  const seen = record(client, 'autoModerationActionExecution');
  const raw = record(client, 'raw');
  const json = JSON.stringify({ rule_id: 'A1', rule_name: 'spam', trigger: 'keyword', member_id: 'M1', source: 'message',
    source_channel_id: 'C1', message_id: 'MSG1', matched: 'bad', actions: ['block'] });
  ex.onEvent({ tag: 'other', val: { kind: 'automod.alert', json } });
  const e = seen[0][0];
  assert.ok(e instanceof AutoModerationActionExecution);
  assert.equal(e.ruleName, 'spam');
  assert.equal(e.user.id, 'M1');
  assert.equal(e.matchedContent, 'bad');
  assert.equal(raw.length, 1);
});

test('rule changes: create, update with the old copy, delete', async () => {
  const { client, ex } = readyClient();
  const created = record(client, 'autoModerationRuleCreate');
  const updated = record(client, 'autoModerationRuleUpdate');
  const deleted = record(client, 'autoModerationRuleDelete');
  host.answer('automod.list', [rule('A1', 'one')]);
  ex.onEvent({ tag: 'other', val: { kind: 'automod.rules_updated', json: '{"rule_id":"A1","rule":{}}' } });
  await settle();
  assert.equal(created[0][0].name, 'one');
  host.answer('automod.list', [rule('A1', 'two')]);
  ex.onEvent({ tag: 'other', val: { kind: 'automod.rules_updated', json: '{"rule_id":"A1","rule":{}}' } });
  await settle();
  assert.deepEqual([updated[0][0].name, updated[0][1].name], ['one', 'two']);
  ex.onEvent({ tag: 'other', val: { kind: 'automod.rules_updated', json: '{"rule_id":"A1"}' } });
  assert.equal(deleted[0][0].id, 'A1');
  assert.equal(client.community.autoModerationRules.cache.size, 0);
});

test('storage.updateJSON retries when another write wins, and gives up with CONFLICT', () => {
  const { client } = readyClient();
  const enc = (v) => new TextEncoder().encode(JSON.stringify(v));
  let stored = enc({ n: 1 });
  let lose = 1;
  host.answer('storage.get', () => stored);
  host.answer('storage.compareAndSet', (_, expected, next) => {
    if (lose-- > 0) { stored = enc({ n: 5 }); return false; }
    assert.deepEqual(expected, stored);
    stored = next;
    return true;
  });
  assert.deepEqual(client.storage.updateJSON('k', (v) => ({ n: v.n + 1 })), { n: 6 });
  host.answer('storage.compareAndSet', false);
  assert.throws(() => client.storage.updateJSON('k', (v) => ({ n: v.n + 1 }), 2), (e) => e instanceof ZaunError && e.code === 'CONFLICT');
  client.storage.increment('hits');
  assert.deepEqual(host.last('storage.increment').args, ['hits', 1n]);
});

test('http.stream reads lines as they arrive, across chunk edges', async () => {
  const { client } = readyClient();
  host.answer('http.fetchStream', { streamId: 3, status: 200, headers: [['Content-Type', 'text/event-stream']] });
  const chunks = ['data: a\r\nda', 'ta: b\n', '', 'tail'].map((t) => new TextEncoder().encode(t));
  host.answer('http.readStream', () => (chunks.length ? chunks.shift() : undefined));
  const s = client.http.stream('https://example.org/sse');
  assert.equal(s.headers['content-type'], 'text/event-stream');
  const lines = [];
  for await (const line of s.lines()) lines.push(line);
  assert.deepEqual(lines, ['data: a', 'data: b', 'tail']);
  s.close();
  assert.deepEqual(host.last('http.closeStream').args, [3]);
});
