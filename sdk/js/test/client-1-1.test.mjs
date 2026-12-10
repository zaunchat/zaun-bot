// The object layer over zaun:bot 1.1: roles, voice moderation, messages by id, reactions,
// attachments, the community's settings, search, permissions, presence, invites, emoji.
import assert from 'node:assert/strict';
import { beforeEach, test } from 'node:test';
import { GuildEmoji, Message, Permissions, ZaunAPIError } from '../dist/index.js';
import { host } from './mocks/host.mjs';
import { channel, member, message, readyClient, role } from './client-fixtures.mjs';

beforeEach(() => host.reset());

test('roles: create, edit, position, delete', async () => {
  const { client } = readyClient();
  host.answer('roles.create', role('R9', 1));
  const r = await client.community.roles.create({ name: 'mods', permissions: ['KickMembers'] });
  assert.equal(host.last('roles.create').args[0].permissions, 1n << 7n);
  assert.ok(client.community.roles.cache.has('R9'));
  host.answer('roles.edit', { ...role('R9', 1), name: 'Mods' });
  await r.setColor(null);
  assert.deepEqual(host.last('roles.edit').args[1].color, { tag: 'some', val: undefined });
  assert.equal(r.name, 'Mods');
  await r.setPosition(4);
  assert.deepEqual(host.last('roles.reorder').args[0], [{ roleId: 'R9', position: 4 }]);
  assert.equal(r.position, 4);
  await r.delete();
  assert.ok(!client.community.roles.cache.has('R9'));
});

test('voice moderation from a member\'s voice state', async () => {
  const { client } = readyClient();
  const m = client.community.members._add(member('M1', { voiceChannel: 'V1' }));
  await m.voice.setMute();
  assert.deepEqual(host.last('voiceModeration.mute').args, ['M1', true]);
  await m.voice.setDeaf(false);
  assert.deepEqual(host.last('voiceModeration.deafen').args, ['M1', false]);
  await m.voice.setChannel('V2');
  assert.deepEqual(host.last('voiceModeration.move').args, ['M1', 'V2']);
  await m.voice.setChannel(null);
  assert.deepEqual(host.last('voiceModeration.disconnect').args, ['M1']);
});

test('messages by id, a reply\'s reference, and completing a partial message', async () => {
  const { client } = readyClient();
  const text = client.channels._add(channel('C1'));
  host.answer('messages.get', (_, id) => message(id, { replyTo: id === 'B' ? 'A' : undefined }));
  const b = await text.messages.fetch('B');
  assert.ok(b instanceof Message);
  assert.equal((await b.fetchReference()).id, 'A');
  host.answer('messages.send', 'NEW');
  const sent = await text.send('x');
  assert.equal(sent.partial, true);
  await sent.fetch();
  assert.equal(sent.partial, false);
});

test('reactions: users, removing one member\'s, the bot\'s own, an emoji\'s, all', async () => {
  const { client } = readyClient();
  const m = new Message(client, message('MSG1'));
  const thumbs = m.reactions.resolve('👍');
  host.answer('reactions.list', ['M1', 'M2']);
  assert.deepEqual([...(await thumbs.users.fetch({ limit: 2 })).keys()], ['M1', 'M2']);
  await thumbs.users.remove('M2');
  assert.deepEqual(host.last('reactions.remove').args, ['C1', 'MSG1', '👍', 'M2']);
  await thumbs.users.remove();
  assert.deepEqual(host.last('messages.unreact').args, ['C1', 'MSG1', '👍']);
  await thumbs.remove();
  assert.deepEqual(host.last('reactions.clear').args, ['C1', 'MSG1', '👍']);
  await m.reactions.removeAll();
  assert.deepEqual(host.last('reactions.clear').args, ['C1', 'MSG1', undefined]);
});

test('attachments download from their message\'s channel; relay-only files are refused', async () => {
  const { client } = readyClient();
  const file = { attachmentId: 'F1', name: 'a.txt', size: 2n, mime: 'text/plain', sha3256: 'x' };
  const a = new Message(client, message('MSG1', { attachments: [file] })).attachments.get('F1');
  host.answer('attachments.download', new TextEncoder().encode('hi'));
  assert.equal(await a.text(), 'hi');
  assert.deepEqual(host.last('attachments.download').args, ['C1', 'F1']);
  host.answer('attachments.download', { error: { code: 'UNSUPPORTED', detail: 'relay_only', retryAfterMs: undefined } });
  const err = await a.download().catch((e) => e);
  assert.ok(err instanceof ZaunAPIError);
  assert.equal(err.detail, 'relay_only');
});

const info = {
  communityId: 'G1', name: 'Zaun', description: undefined, icon: undefined, languages: [], categories: [], rules: ['be kind'],
  ownerId: 'O1', memberCount: 42, systemChannelId: 'C1', defaultSlowmodeS: 0, reviewFailure: 'open',
};

test('the community: settings, edit, search, audit by target', async () => {
  const { client } = readyClient();
  host.answer('communitySettings.get', info);
  await client.community.fetch();
  assert.equal(`${client.guild}`, 'Zaun');
  assert.equal(client.community.memberCount, 42);
  host.answer('communitySettings.edit', { ...info, systemChannelId: undefined });
  await client.community.setSystemChannel(null);
  assert.deepEqual(host.last('communitySettings.edit').args[0].systemChannelId, { tag: 'some', val: undefined });
  assert.equal(client.community.systemChannelId, null);
  host.answer('community.searchMembers', [member('M1')]);
  assert.equal((await client.community.members.search({ query: 'na' })).first().id, 'M1');
  host.answer('search.messages', { messages: [message('MSG1')], total: 1, totalCapped: false, next: undefined });
  const page = await client.community.searchMessages({ content: 'hi' });
  assert.equal(page.messages.first().content, 'hi');
  host.answer('audit.query', []);
  await client.community.fetchAuditLogs({ target: 'M1' });
  assert.equal(host.last('audit.query').args[0].target, 'M1');
});

test('role members page through the host', async () => {
  const { client } = readyClient();
  const r = client.community.roles._add(role('R1'));
  host.answer('community.membersWithRole', (_, after) => (after === undefined ? Array.from({ length: 100 }, (_, i) => member(`M${i}`)) : [member('LAST')]));
  assert.equal((await r.fetchMembers()).size, 101);
});

test('permissions come from the host\'s engine', () => {
  const { client } = readyClient();
  const m = client.community.members._add(member('M1'));
  const text = client.channels._add(channel('C1'));
  host.answer('access.permissionsOf', (_, ch) => (ch === undefined ? 1n << 7n : 1n << 16n));
  assert.ok(m.permissions.has('KickMembers'));
  assert.ok(m.permissionsIn(text).has('SendMessages'));
  host.answer('access.myPermissions', 1n << 18n);
  assert.ok(text.permissionsFor(client.user) instanceof Permissions);
  assert.ok(client.user.permissionsIn(text).has('ManageMessages'));
});

test('presences: one, all', async () => {
  const { client } = readyClient();
  host.answer('presences.get', { memberId: 'M1', status: 'idle', activity: undefined });
  assert.equal((await client.community.presences.fetch('M1')).status, 'idle');
  assert.equal(client.community.members._add(member('M1')).presence.status, 'idle');
  host.answer('presences.list', []);
  assert.equal((await client.community.presences.fetch()).size, 0);
});

test('invites: create carries the link; fetch, uses and revoke', async () => {
  const { client } = readyClient();
  host.answer('invites.create', { inviteId: 'I1', link: 'zaun://join/x', maxUses: 5, expiresAt: undefined });
  const inv = await client.community.invites.create({ channel: 'C1', maxUses: 5, maxAge: 60 });
  assert.equal(inv.url, 'zaun://join/x');
  assert.equal(host.last('invites.create').args[0].maxAgeS, 60n);
  host.answer('invites.list', [{ inviteId: 'I1', creatorId: 'ME', uses: 2, maxUses: 5, expiresAt: undefined, channelId: 'C1', requiresApproval: false }]);
  const listed = (await client.community.invites.fetch()).get('I1');
  assert.equal(listed.uses, 2);
  assert.equal(listed.url, null);
  host.answer('invites.uses', [{ memberId: 'M1', joinedAt: 3n, state: 'joined' }]);
  assert.equal((await listed.fetchUses()).get('M1').state, 'joined');
  await listed.delete();
  assert.deepEqual(host.last('invites.revoke').args, ['I1']);
});

test('emoji and stickers are one kind each', async () => {
  const { client } = readyClient();
  const ex = (id, kind) => ({ expressionId: id, kind, name: id, animated: false, mime: 'image/png', size: 1n, width: 1, height: 1, description: undefined, tag: undefined, createdAt: 1n });
  host.answer('expressions.list', [ex('E1', 'emoji'), ex('S1', 'sticker')]);
  const emojis = await client.community.emojis.fetch();
  assert.deepEqual([...emojis.keys()], ['E1']);
  assert.ok(emojis.get('E1') instanceof GuildEmoji);
  host.answer('expressions.create', ex('S2', 'sticker'));
  await client.community.stickers.create({ attachment: new Uint8Array([1]), name: 'wave', contentType: 'image/png', tags: '👋' });
  assert.equal(host.last('expressions.create').args[0].kind, 'sticker');
});
