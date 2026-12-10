// WIT events become client events, with the caches kept as the host reports changes.
import assert from 'node:assert/strict';
import { beforeEach, test } from 'node:test';
import { GuildMember, Message, MessageReaction, User, VoiceState } from '../dist/index.js';
import { host } from './mocks/host.mjs';
import { channel, member, message, readyClient, record, role, settle } from './client-fixtures.mjs';

beforeEach(() => host.reset());

test('ready sets client.user and the community, and prefetches channels and roles', () => {
  host.answer('community.listChannels', [channel('C1')]);
  host.answer('community.listRoles', [role('R1')]);
  const { client } = readyClient({});
  assert.equal(client.user.id, 'ME');
  assert.equal(client.user.botId, 'B1');
  assert.equal(client.guild.id, 'G1');
  assert.ok(client.isReady());
  assert.ok(client.channels.cache.has('C1'));
  assert.ok(client.community.roles.cache.has('R1'));
});

test('messageCreate, messageUpdate (old and new) and messageDelete (from the cache)', () => {
  const { client, ex } = readyClient();
  const created = record(client, 'messageCreate');
  const updated = record(client, 'messageUpdate');
  const deleted = record(client, 'messageDelete');
  ex.onEvent({ tag: 'message-created', val: { message: message('MSG1'), isDm: false } });
  assert.ok(created[0][0] instanceof Message);
  assert.ok(created[0][0].author instanceof User);
  ex.onEvent({ tag: 'message-updated', val: { message: message('MSG1', { content: 'new' }), isDm: false, before: 'hi' } });
  const [old, now] = updated[0];
  assert.equal(old.content, 'hi');
  assert.equal(now.content, 'new');
  ex.onEvent({ tag: 'message-deleted', val: { channelId: 'C1', messageId: 'MSG1' } });
  assert.equal(deleted[0][0].content, 'new');
  assert.equal(client._messages.size, 0);
  ex.onEvent({ tag: 'message-deleted', val: { channelId: 'C1', messageId: 'GONE' } });
  assert.equal(deleted[1][0].partial, true);
});

test('cache.messages 0 keeps no content', () => {
  const { client, ex } = readyClient({ prefetch: false, cache: { messages: 0 } });
  ex.onEvent({ tag: 'message-created', val: { message: message('MSG1'), isDm: false } });
  assert.equal(client._messages.size, 0);
});

test('reactions arrive as (reaction, user)', () => {
  const { client, ex } = readyClient();
  const seen = record(client, 'messageReactionAdd');
  ex.onEvent({ tag: 'reaction-added', val: { channelId: 'C1', messageId: 'MSG1', emoji: '🎉', memberId: 'M2' } });
  const [r, u] = seen[0];
  assert.ok(r instanceof MessageReaction);
  assert.equal(`${r.emoji}`, '🎉');
  assert.equal(u.id, 'M2');
});

test('member events: add, roles and timeout as updates with the old copy, remove from the cache', () => {
  const { client, ex } = readyClient();
  const added = record(client, 'guildMemberAdd');
  const updated = record(client, 'guildMemberUpdate');
  const removed = record(client, 'guildMemberRemove');
  ex.onEvent({ tag: 'member-joined', val: member('M1') });
  assert.ok(added[0][0] instanceof GuildMember);
  ex.onEvent({ tag: 'member-roles-updated', val: { memberId: 'M1', roleIds: ['R1'] } });
  assert.deepEqual(updated[0][0].roles.ids, []);
  assert.deepEqual(updated[0][1].roles.ids, ['R1']);
  assert.equal(updated[0][1], client.community.members.cache.get('M1'));
  ex.onEvent({ tag: 'member-timed-out', val: { memberId: 'M1', until: 9_999_999_999_999n } });
  assert.ok(updated[1][1].isCommunicationDisabled());
  ex.onEvent({ tag: 'member-left', val: 'M1' });
  assert.equal(removed[0][0].displayName, 'name-M1');
  assert.ok(!client.community.members.cache.has('M1'));
});

test('an update of a member the bot had not seen caches it, with a partial old copy', () => {
  const { client, ex } = readyClient();
  const updated = record(client, 'guildMemberUpdate');
  ex.onEvent({ tag: 'member-updated', val: member('M9') });
  assert.equal(updated[0][0].partial, true);
  assert.equal(updated[0][1].displayName, 'name-M9');
  assert.ok(client.community.members.cache.has('M9'));
});

test('channel and role updates carry the old copy; deletes drop them', () => {
  const { client, ex } = readyClient();
  const chan = record(client, 'channelUpdate');
  const roles = record(client, 'roleUpdate');
  ex.onEvent({ tag: 'channel-created', val: channel('C1') });
  ex.onEvent({ tag: 'channel-updated', val: channel('C1', 'text', { name: 'renamed' }) });
  assert.equal(chan[0][0].name, 'chan-C1');
  assert.equal(chan[0][1].name, 'renamed');
  ex.onEvent({ tag: 'channel-deleted', val: 'C1' });
  assert.ok(!client.channels.cache.has('C1'));
  ex.onEvent({ tag: 'role-created', val: role('R1') });
  ex.onEvent({ tag: 'role-updated', val: { ...role('R1'), name: 'mods' } });
  assert.equal(roles[0][0].name, 'role-R1');
  assert.equal(roles[0][1].name, 'mods');
});

test('voice states: old and new, and a voice channel lists who is in it', () => {
  const { client, ex } = readyClient();
  const seen = record(client, 'voiceStateUpdate');
  const voice = client.channels._add(channel('V1', 'voice'));
  client.community.members._add(member('M1'));
  const state = { memberId: 'M1', channelId: 'V1', selfMute: true, selfDeaf: false, serverMute: false, serverDeaf: false };
  ex.onEvent({ tag: 'voice-state-updated', val: state });
  assert.ok(seen[0][0] instanceof VoiceState);
  assert.equal(seen[0][0].channelId, null);
  assert.equal(seen[0][1].mute, true);
  assert.deepEqual([...voice.members.keys()], ['M1']);
  assert.equal(client.community.members.cache.get('M1').voice.channelId, 'V1');
  ex.onEvent({ tag: 'voice-state-updated', val: { ...state, channelId: undefined } });
  assert.equal(voice.members.size, 0);
});

test('a throwing listener reaches error listeners; once listeners run once', async () => {
  const { client, ex } = readyClient();
  const errors = record(client, 'error');
  let n = 0;
  client.once('commandsUpdate', () => { n += 1; });
  client.on('commandsUpdate', async () => { throw new Error('boom'); });
  ex.onEvent({ tag: 'command-updated', val: 'B2' });
  ex.onEvent({ tag: 'command-updated', val: 'B2' });
  await settle();
  assert.equal(n, 1);
  assert.equal(errors.length, 2);
  assert.equal(errors[0][0].message, 'boom');
});

test('raw events, bans and the bot\'s removal', () => {
  const { client, ex } = readyClient();
  const raw = record(client, 'raw');
  const bans = record(client, 'guildBanAdd');
  const gone = record(client, 'guildDelete');
  ex.onEvent({ tag: 'other', val: { kind: 'x.y', json: '{}' } });
  ex.onEvent({ tag: 'member-banned', val: { memberId: 'M1', by: 'M2', reason: 'spam' } });
  ex.onEvent({ tag: 'member-removed', val: 'kicked' });
  assert.equal(raw[0][0].kind, 'x.y');
  assert.equal(bans[0][0].user.id, 'M1');
  assert.equal(bans[0][0].executor.id, 'M2');
  assert.equal(gone[0][1], 'kicked');
});
