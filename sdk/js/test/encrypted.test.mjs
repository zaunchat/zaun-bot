// End-to-end encrypted channels (zaun:bot 1.3): asking whether a channel is encrypted, creating
// one, and telling the host's refusal of a post there.
import assert from 'node:assert/strict';
import { beforeEach, test } from 'node:test';
import { Message, ZaunAPIError, ZaunError } from '../dist/index.js';
import { channels } from '../dist/raw.js';
import { host } from './mocks/host.mjs';
import { channel, message, readyClient } from './client-fixtures.mjs';

beforeEach(() => host.reset());

const sealed = { error: { code: 'BAD_REQUEST', detail: 'sealed', retryAfterMs: undefined } };

test('raw: encrypted and createEncrypted call the host', () => {
  host.answer('channels.encrypted', true);
  assert.equal(channels.encrypted('C1'), true);
  assert.deepEqual(host.last('channels.encrypted').args, ['C1']);
  host.answer('channels.createEncrypted', channel('C9'));
  assert.equal(channels.createEncrypted({ kind: 'text', name: 'private' }).channelId, 'C9');
  assert.equal(host.last('channels.createEncrypted').args[0].name, 'private');
  host.answer('channels.encrypted', { error: { code: 'NOT_FOUND', detail: undefined, retryAfterMs: undefined } });
  assert.throws(() => channels.encrypted('C2'), (e) => e instanceof ZaunError && e.code === 'NOT_FOUND');
});

test('a channel asks once whether it is encrypted', () => {
  const { client } = readyClient();
  const text = client.channels._add(channel('C1'));
  host.answer('channels.encrypted', true);
  assert.equal(text.isEncrypted(), true);
  assert.equal(text.isEncrypted(), true);
  assert.equal(host.calls.filter((c) => c.fn === 'channels.encrypted').length, 1);
  host.answer('channels.encrypted', false);
  assert.equal(new Message(client, message('M1', { channelId: 'C2', content: '' })).channel.isEncrypted(), false);
  assert.deepEqual(host.last('channels.encrypted').args, ['C2']);
  host.answer('channels.encrypted', { error: { code: 'NOT_FOUND', detail: undefined, retryAfterMs: undefined } });
  assert.throws(() => client.channels._add(channel('C3')).isEncrypted(), (e) => e instanceof ZaunAPIError && e.method === 'channels.encrypted');
});

test('channels.create with encrypted uses createEncrypted and knows the answer', async () => {
  const { client } = readyClient();
  host.answer('channels.createEncrypted', channel('C9', 'announcement'));
  const made = await client.channels.create({ name: 'news', type: 'announcement', topic: 'members only', encrypted: true });
  assert.equal(made.id, 'C9');
  assert.ok(client.channels.cache.has('C9'));
  const [body] = host.last('channels.createEncrypted').args;
  assert.equal(body.kind, 'announcement');
  assert.equal(body.topic, 'members only');
  assert.equal(host.last('channels.create'), undefined);
  assert.equal(made.isEncrypted(), true);
  assert.equal(host.last('channels.encrypted'), undefined, 'no host call: it was created encrypted');
  host.answer('channels.create', channel('C10'));
  await client.channels.create({ name: 'plain' });
  assert.equal(host.last('channels.create').args[0].name, 'plain');
});

test('a refused post in an encrypted channel is recognised', async () => {
  const { client } = readyClient();
  const text = client.channels._add(channel('C1'));
  host.answer('messages.send', sealed);
  const err = await text.send('hello').then(() => null, (e) => e);
  assert.ok(err instanceof ZaunAPIError);
  assert.ok(err.isEncryptedChannel());
  assert.ok(!new ZaunError('BAD_REQUEST', 'content').isEncryptedChannel());
  assert.ok(!new ZaunError('FORBIDDEN', 'sealed').isEncryptedChannel());
});
