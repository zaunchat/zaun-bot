// The object layer over the recording host: what each method sends, and what it resolves with.
import assert from 'node:assert/strict';
import { beforeEach, test } from 'node:test';
import { Collection, GuildMember, Message, TextChannel, ZaunAPIError, ZaunError, applyOverwriteOptions } from '../dist/index.js';
import { host } from './mocks/host.mjs';
import { channel, member, message, readyClient, role } from './client-fixtures.mjs';

beforeEach(() => host.reset());

test('message.reply sends in its channel as a reply and resolves with a partial message', async () => {
  const { client } = readyClient();
  const m = new Message(client, message('MSG1'));
  host.answer('messages.send', 'MSG2');
  const reply = await m.reply('pong');
  assert.deepEqual(host.last('messages.send').args.slice(0, 1), ['C1']);
  assert.equal(host.last('messages.send').args[1].content, 'pong');
  assert.equal(host.last('messages.send').args[2], 'MSG1');
  assert.ok(reply instanceof Message);
  assert.equal(reply.id, 'MSG2');
  assert.equal(reply.partial, true);
  assert.equal(reply.author.id, 'ME');
  assert.equal(reply.reference.messageId, 'MSG1');
});

test('a host refusal rejects with ZaunAPIError naming the call', async () => {
  const { client } = readyClient();
  host.answer('messages.react', { error: { code: 'FORBIDDEN', detail: undefined, retryAfterMs: 5n } });
  const err = await new Message(client, message('MSG1')).react('👍').then(() => null, (e) => e);
  assert.ok(err instanceof ZaunAPIError);
  assert.ok(err instanceof ZaunError);
  assert.equal(err.code, 'FORBIDDEN');
  assert.equal(err.method, 'messages.react');
  assert.equal(err.retryAfterMs, 5);
});

test('the host call has happened when the method returns', () => {
  const { client } = readyClient();
  void new Message(client, message('MSG1')).pin();
  assert.deepEqual(host.last('messages.pin').args, ['C1', 'MSG1']);
});

test('members: roles, timeout from now, ban, nickname, DM', async () => {
  const { client } = readyClient();
  client.community.roles._add(role('R1', 5));
  client.community.roles._add(role('R2', 9));
  const m = client.community.members._add(member('M1', { roleIds: ['R1'] }));
  await m.roles.add(['R1', 'R2']);
  assert.deepEqual(host.calls.filter((c) => c.fn === 'community.addRole').map((c) => c.args), [['M1', 'R2']]);
  assert.equal(m.roles.highest.id, 'R2');
  assert.ok(m.roles.cache instanceof Collection);
  await m.roles.remove('R1');
  assert.deepEqual(m.roles.ids, ['R2']);
  const before = Date.now();
  await m.timeout(60_000, 'spam');
  const until = Number(host.last('community.timeout').args[1]);
  assert.ok(until >= before + 60_000 && until <= Date.now() + 60_000);
  assert.ok(m.isCommunicationDisabled());
  await m.ban({ reason: 'r', deleteMessageSeconds: 60 });
  assert.deepEqual(host.last('community.ban').args, ['M1', 'r', 60]);
  await m.setNickname('Ada');
  assert.equal(m.displayName, 'Ada');
  host.answer('messages.dm', ['D1', 'MSG9']);
  const dm = await m.send({ content: 'hi' });
  assert.equal(dm.channelId, 'D1');
  assert.equal(`${m}`, '<@M1>');
});

test('member rolePermissions estimate from the cached roles, @everyone included', () => {
  const { client } = readyClient();
  client.community.roles._add(role('AAAAAAAAAAAAAAAAAAAAAA', 0, 1n << 16n));
  client.community.roles._add(role('R1', 1, 1n << 7n));
  const m = client.community.members._add(member('M1', { roleIds: ['R1'] }));
  assert.ok(m.rolePermissions.has('KickMembers'));
  assert.ok(m.rolePermissions.has('SendMessages'));
  assert.ok(!m.rolePermissions.has('BanMembers'));
});

test('members.fetch pages through every member', async () => {
  const { client } = readyClient();
  const page = (from, n) => Array.from({ length: n }, (_, i) => member(`M${from + i}`));
  host.answer('community.listMembers', (after) => (after === undefined ? page(0, 100) : page(100, 3)));
  const all = await client.community.members.fetch();
  assert.equal(all.size, 103);
  assert.equal(host.calls.filter((c) => c.fn === 'community.listMembers').length, 2);
  host.answer('community.getMember', member('M7'));
  assert.ok((await client.community.members.fetch('M7')) instanceof GuildMember);
});

test('channels: send, edit, overrides merge, bulk delete', async () => {
  const { client } = readyClient();
  host.answer('community.listChannels', [channel('C1'), channel('V1', 'voice'), channel('K1', 'category')]);
  const all = await client.channels.fetch();
  const text = all.get('C1');
  assert.ok(text instanceof TextChannel);
  assert.equal(client.channels.cache.get('K1').type, 4);
  host.answer('messages.send', 'MSG3');
  assert.equal((await text.send({ content: 'x', flags: ['SuppressNotifications'] })).id, 'MSG3');
  assert.equal(host.last('messages.send').args[1].flags.suppressNotifications, true);
  host.answer('channels.edit', channel('C1', 'text', { topic: 'new' }));
  await text.setTopic('new');
  assert.deepEqual(host.last('channels.edit').args[1].topic, { tag: 'some', val: 'new' });
  assert.deepEqual(host.last('channels.edit').args[1].parentId, { tag: 'none' });
  assert.equal(text.topic, 'new');
  host.answer('channels.overrides', [{ target: { tag: 'role', val: 'R1' }, allow: 1n << 21n, deny: 0n }]);
  await text.permissionOverwrites.edit({ roleId: 'R1' }, { SendMessages: false });
  const set = host.last('channels.setOverrides').args[1][0];
  assert.deepEqual(set, { target: { tag: 'role', val: 'R1' }, allow: 1n << 21n, deny: 1n << 16n });
  host.answer('messages.bulkDelete', (_, ids) => ids);
  const deleted = await text.bulkDelete(['A', 'B']);
  assert.deepEqual([...deleted.keys()], ['A', 'B']);
});

test('applyOverwriteOptions: true allows, false denies, null clears', () => {
  const r = applyOverwriteOptions(1n, 2n, { ViewChannel: null, ManageChannels: true, ManageRoles: false });
  assert.deepEqual(r, { allow: 2n, deny: 4n });
});

test('messages.fetch reads history newest first; before needs a sequence', async () => {
  const { client } = readyClient();
  const text = client.channels._add(channel('C1'));
  host.answer('messages.history', [message('A', { sequence: 1n }), message('B', { sequence: 2n })]);
  const page = await text.messages.fetch({ limit: 2 });
  assert.deepEqual([...page.keys()], ['B', 'A']);
  await text.messages.fetch({ before: page.get('A') });
  assert.equal(host.last('messages.history').args[1], 1n);
  const err = await text.messages.fetch({ before: 'unknown' }).catch((e) => e);
  assert.equal(err.field, 'before');
});
