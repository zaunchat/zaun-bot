// The zaun:bot 1.1 wrappers: each reaches its import with the WIT's arguments, and refusals
// throw ZaunError (HttpError for http).
import assert from 'node:assert/strict';
import { beforeEach, test } from 'node:test';
import * as root from '../dist/index.js';
import { HttpError, ZaunError } from '../dist/index.js';
import {
  access, attachments, audit, automod, community, communitySettings, expressions,
  http, invites, messages, presences, reactions, roles, search, storage, voiceModeration,
} from '../dist/raw.js';
import { member } from './fixtures.mjs';
import { host } from './mocks/host.mjs';

beforeEach(() => host.reset());

test('the raw wrappers live only in @zaun/bot/raw', () => {
  for (const name of ['raw', 'messages', 'storage', 'timers', 'http', 'log', 'community', 'setCommands', 'dms', 'audit',
    'channels', 'presence', 'voice', 'audio', 'roles', 'voiceModeration', 'toBody', 'Bot', 'EventContext', 'BotMessage', 'Member']) {
    assert.equal(name in root, false, `${name} is not exported from the root`);
  }
  assert.equal(typeof roles.create, 'function');
  assert.equal(typeof voiceModeration.mute, 'function');
});

const forbidden = { error: { code: 'FORBIDDEN', detail: 'hierarchy', retryAfterMs: undefined } };
const isForbidden = (e) => e instanceof ZaunError && e.code === 'FORBIDDEN' && e.detail === 'hierarchy';

test('roles: defaults on create, null clears a colour, undefined keeps it', () => {
  roles.create({ name: 'Mods' });
  assert.deepEqual(host.last('roles.create').args[0], { name: 'Mods', color: undefined, hoist: false, mentionable: false, permissions: 0n });
  roles.edit('R1', { color: null });
  assert.deepEqual(host.last('roles.edit').args[1].color, { tag: 'some', val: undefined });
  roles.edit('R1', { name: 'Staff' });
  assert.deepEqual(host.last('roles.edit').args[1], { name: 'Staff', color: { tag: 'none' } });
  roles.edit('R1', { color: 0xff0000 });
  assert.deepEqual(host.last('roles.edit').args[1].color, { tag: 'some', val: 0xff0000 });
  roles.reorder([{ roleId: 'R1', position: 2 }]);
  host.answer('roles.delete', forbidden);
  assert.throws(() => roles.delete('R1'), isForbidden);
});

test('voice moderation and AutoMod pass their arguments through', () => {
  voiceModeration.mute('M1');
  assert.deepEqual(host.last('voiceModeration.mute').args, ['M1', true]);
  voiceModeration.deafen('M1', false);
  assert.deepEqual(host.last('voiceModeration.deafen').args, ['M1', false]);
  voiceModeration.move('M1', 'V2');
  voiceModeration.disconnect('M1');
  assert.equal(host.calls.length, 4);
  const rule = { name: 'links', enabled: true, trigger: { tag: 'links', val: { domains: [], allow: [] } },
    actions: [{ tag: 'block', val: undefined }], exemptRoles: [], exemptChannels: [] };
  automod.create(rule);
  assert.deepEqual(host.last('automod.create').args[0], rule);
  host.answer('automod.list', forbidden);
  assert.throws(() => automod.list(), isForbidden);
});

test('invites, reactions and attachments take their default limits', () => {
  invites.create();
  assert.deepEqual(host.last('invites.create').args, [{}]);
  invites.list();
  assert.deepEqual(host.last('invites.list').args, [undefined, 100]);
  invites.uses('I1', { after: 'M1', limit: 10 });
  assert.deepEqual(host.last('invites.uses').args, ['I1', 'M1', 10]);
  reactions.list('C1', 'X1', '👍');
  assert.deepEqual(host.last('reactions.list').args, ['C1', 'X1', '👍', undefined, 100]);
  reactions.clear('C1', 'X1');
  assert.deepEqual(host.last('reactions.clear').args, ['C1', 'X1', undefined]);
  attachments.read('C1', 'A1', 4096, 1024);
  assert.deepEqual(host.last('attachments.read').args, ['C1', 'A1', 4096n, 1024]);
  host.answer('attachments.download', { error: { code: 'UNSUPPORTED', detail: 'relay_only', retryAfterMs: undefined } });
  assert.throws(() => attachments.download('C1', 'A1'), (e) => e instanceof ZaunError && e.isUnsupported());
});

test('search fills the empty lists and returns the records', () => {
  const msg = { messageId: 'X1', channelId: 'C1', authorId: 'M1', content: 'hi', sequence: 1n, createdAt: 1n, editedAt: undefined,
    replyTo: undefined, mentions: { members: [], roles: [], everyone: false }, attachments: [], embeds: [], reactions: [] };
  host.answer('search.messages', { messages: [msg], total: 1, totalCapped: false, next: undefined });
  const page = search.messages({ content: 'hi' });
  assert.deepEqual(host.last('search.messages').args[0], { content: 'hi', authorIds: [], mentions: [], has: [], channelIds: [] });
  assert.equal(page.messages[0], msg);
  assert.equal(page.total, 1);
});

test('community settings, access, presences and expressions', () => {
  communitySettings.edit({ systemChannelId: null, defaultSlowmodeS: 5 });
  assert.deepEqual(host.last('communitySettings.edit').args[0], { systemChannelId: { tag: 'some', val: undefined }, defaultSlowmodeS: 5 });
  access.permissionsOf('M1');
  assert.deepEqual(host.last('access.permissionsOf').args, ['M1', undefined]);
  access.myPermissions('C1');
  presences.list();
  expressions.edit('E1', { tag: null });
  assert.deepEqual(host.last('expressions.edit').args[1], { name: undefined, description: { tag: 'none' }, tag: { tag: 'some', val: undefined } });
});

test('new functions of 1.0 interfaces: messages, community, audit', () => {
  host.answer('messages.get', { messageId: 'X1', channelId: 'C1', authorId: 'M1', content: '', sequence: 1n, createdAt: 1n,
    editedAt: undefined, replyTo: undefined, mentions: { members: [], roles: [], everyone: false }, attachments: [], embeds: [], reactions: [] });
  assert.equal(messages.get('C1', 'X1').messageId, 'X1');
  host.answer('community.searchMembers', [member]);
  assert.equal(community.searchMembers('ad')[0].memberId, 'M1');
  assert.deepEqual(host.last('community.searchMembers').args, ['ad', 25]);
  host.answer('community.membersWithRole', []);
  community.membersWithRole('R1');
  assert.deepEqual(host.last('community.membersWithRole').args, ['R1', undefined, 100]);
  audit.query({ target: 'R1', action: 'role.update' });
  assert.deepEqual(host.last('audit.query').args[0], { target: 'R1', action: 'role.update', limit: 50 });
});

test('storage: increment, compare-and-set and expiring keys', () => {
  host.answer('storage.increment', 3n);
  assert.equal(storage.increment('count'), 3n);
  assert.deepEqual(host.last('storage.increment').args, ['count', 1n]);
  host.answer('storage.compareAndSet', true);
  assert.equal(storage.compareAndSet('lock', null, new Uint8Array([1])), true);
  assert.deepEqual(host.last('storage.compareAndSet').args, ['lock', undefined, new Uint8Array([1])]);
  storage.setExpiring('k', new Uint8Array(), 60_000);
  assert.deepEqual(host.last('storage.setExpiring').args[2], 60_000n);
  host.answer('storage.increment', { error: { code: 'BAD_REQUEST', detail: undefined, retryAfterMs: undefined } });
  assert.throws(() => storage.increment('text'), (e) => e instanceof ZaunError && e.code === 'BAD_REQUEST');
});

test('http streams: head, reads until null, HttpError on refusal', () => {
  host.answer('http.fetchStream', { streamId: 7, status: 200, headers: [['Content-Type', 'text/event-stream']] });
  const head = http.fetchStream('https://example.com/events');
  assert.deepEqual(head, { streamId: 7, status: 200, headers: { 'content-type': 'text/event-stream' } });
  host.answer('http.readStream', undefined);
  assert.equal(http.readStream(7), null);
  assert.deepEqual(host.last('http.readStream').args, [7, 65_536, 10_000]);
  http.closeStream(7);
  host.answer('http.readStream', { error: { tag: 'transport', val: 'unknown stream' } });
  assert.throws(() => http.readStream(7), (e) => e instanceof HttpError && e.kind === 'transport' && e.detail === 'unknown stream');
});

test('reads return plain records; pins carry the pinned record', () => {
  const raw = { messageId: 'MSG1', channelId: 'C1', sequence: 1n, authorId: 'M2', createdAt: 5n, editedAt: undefined,
    content: 'hi', embeds: [], components: [], flags: 0, replyTo: undefined,
    mentions: { everyone: false, members: [], roles: [] }, attachments: [], interaction: undefined };
  host.answer('community.getMember', member);
  host.answer('messages.history', [raw]);
  assert.equal(community.getMember('M1'), member);
  assert.equal(messages.history('C1')[0], raw);
  messages.pin('C2', 'MSG2');
  assert.deepEqual(host.last('messages.pin').args, ['C2', 'MSG2']);
  host.answer('messages.pins', [{ pinnedAt: 7n, pinnedBy: 'M3', message: raw }]);
  const [p] = messages.pins('C1', { before: 9, limit: 10 });
  assert.deepEqual(host.last('messages.pins').args, ['C1', 9n, 10]);
  assert.deepEqual(p, { pinnedAt: 7, pinnedBy: 'M3', message: raw });
  messages.pins('C1');
  assert.deepEqual(host.last('messages.pins').args, ['C1', undefined, 50]);
});
