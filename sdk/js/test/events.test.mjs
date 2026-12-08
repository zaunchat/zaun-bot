import assert from 'node:assert/strict';
import { beforeEach, test } from 'node:test';
import { Bot, ZaunError } from '../dist/index.js';
import { host } from './mocks/host.mjs';
import { member } from './fixtures.mjs';

beforeEach(() => host.reset());

const message = { messageId: 'MSG1', channelId: 'C1', sequence: 1n, authorId: 'M2', createdAt: 1n, editedAt: undefined,
  content: 'hi', embeds: [], components: [], flags: 0, replyTo: undefined,
  mentions: { everyone: false, members: [], roles: [] }, attachments: [], interaction: undefined };

test('ready sets bot.me and emits it; init fires at start', () => {
  const bot = new Bot();
  const seen = [];
  bot.on('init', () => seen.push('init')).on('ready', (me, ctx) => seen.push(me.memberId, ctx.isMe('BM')));
  const ex = bot.exports();
  ex.init([]);
  ex.onEvent({ tag: 'ready', val: { botId: 'B1', memberId: 'BM', communityId: 'CM' } });
  assert.deepEqual(seen, ['init', 'BM', true]);
  assert.equal(bot.me.communityId, 'CM');
});

test('messageCreate carries isDM and ctx.reply answers in the channel', () => {
  const bot = new Bot();
  host.answer('messages.send', 'MSG2');
  let isDM;
  bot.on('messageCreate', (m, ctx) => {
    isDM = m.isDM;
    if (m.content === 'hi') ctx.reply(m, 'hello');
  });
  bot.exports().onEvent({ tag: 'message-created', val: { message, isDm: true } });
  assert.equal(isDM, true);
  const call = host.last('messages.send');
  assert.equal(call.args[0], 'C1');
  assert.equal(call.args[1].content, 'hello');
  assert.equal(call.args[2], 'MSG1');
});

test('every typed WIT event reaches its listener', () => {
  const bot = new Bot();
  const got = [];
  const names = ['messageDelete', 'messageDeleteBulk', 'messageReactionAdd', 'memberAdd', 'memberRemove', 'removed',
    'memberRolesUpdate', 'memberTimeout', 'channelCreate', 'channelDelete', 'roleDelete', 'typingStart',
    'presenceUpdate', 'communityUpdate', 'commandsUpdate', 'dmCreate', 'dmDelete', 'memberBan', 'memberUnban',
    'voiceStateUpdate', 'inviteCreate', 'inviteUse', 'raw'];
  for (const n of names) bot.on(n, () => got.push(n));
  const ex = bot.exports();
  const channel = { channelId: 'D1', name: '', kind: 'dm', topic: undefined, parentId: undefined, position: 0, participants: ['BM', 'M1'], retention: undefined };
  for (const e of [
    { tag: 'message-deleted', val: { channelId: 'C1', messageId: 'X' } },
    { tag: 'messages-bulk-deleted', val: { channelId: 'C1', messageIds: ['X', 'Y'] } },
    { tag: 'reaction-added', val: { channelId: 'C1', messageId: 'X', emoji: '👍', memberId: 'M1' } },
    { tag: 'member-joined', val: member }, { tag: 'member-left', val: 'M1' }, { tag: 'member-removed', val: 'kicked' },
    { tag: 'member-roles-updated', val: { memberId: 'M1', roleIds: [] } }, { tag: 'member-timed-out', val: { memberId: 'M1', until: 5n } },
    { tag: 'channel-created', val: channel }, { tag: 'channel-deleted', val: 'C9' }, { tag: 'role-deleted', val: 'R1' },
    { tag: 'typing-started', val: { channelId: 'C1', memberIds: ['M1'] } }, { tag: 'presence-updated', val: { memberId: 'M1', status: 'online', activity: undefined } },
    { tag: 'community-updated', val: { systemChannelId: undefined, defaultSlowmodeS: 0 } }, { tag: 'command-updated', val: 'B2' },
    { tag: 'dm-created', val: channel }, { tag: 'dm-closed', val: 'D1' },
    { tag: 'member-banned', val: { memberId: 'M1', by: 'M2', reason: 'spam' } },
    { tag: 'member-unbanned', val: { memberId: 'M1', by: undefined, reason: undefined } },
    { tag: 'voice-state-updated', val: { memberId: 'M1', channelId: 'V1', selfMute: true, selfDeaf: false, serverMute: false, serverDeaf: false } },
    { tag: 'invite-created', val: { inviteId: 'I1', channelId: 'C1', by: 'M2', maxUses: 5, expiresAt: undefined } },
    { tag: 'invite-used', val: { inviteId: 'I1', memberId: 'M3' } },
    { tag: 'other', val: { kind: 'x.y', json: '{}' } },
  ]) ex.onEvent(e);
  assert.deepEqual(got, names);
});

test('messageUpdate carries the text before the edit, when the host gives it', () => {
  const bot = new Bot();
  const seen = [];
  bot.on('messageUpdate', (m) => seen.push([m.messageId, m.isDM, m.before, m.content]));
  const ex = bot.exports();
  ex.onEvent({ tag: 'message-updated', val: { message, isDm: false, before: 'helo' } });
  ex.onEvent({ tag: 'message-updated', val: { message, isDm: true, before: undefined } });
  assert.deepEqual(seen, [['MSG1', false, 'helo', 'hi'], ['MSG1', true, undefined, 'hi']]);
});

test("a channel carries its retention, from events and reads", () => {
  const bot = new Bot();
  const retention = { maxAgeS: 86_400n, maxCount: undefined };
  const channel = { channelId: 'C1', name: 'logs', kind: 'text', topic: undefined, parentId: undefined, position: 1, participants: [], retention };
  let seen;
  bot.on('channelUpdate', (c) => { seen = c.retention; });
  bot.exports().onEvent({ tag: 'channel-updated', val: channel });
  assert.deepEqual(seen, retention);
  host.answer('community.getChannel', channel);
  assert.equal(bot.community.getChannel('C1').retention.maxAgeS, 86_400n);
});

test('direct messages: messages.dm, ctx.dm and dms.*', () => {
  const bot = new Bot();
  host.answer('messages.dm', ['D1', 'MSG9']);
  assert.deepEqual(bot.messages.dm('M1', { content: 'welcome' }), { channelId: 'D1', messageId: 'MSG9' });
  assert.equal(host.last('messages.dm').args[1].content, 'welcome');
  host.answer('dms.listOpen', []);
  assert.deepEqual(bot.dms.listOpen(), []);
  host.answer('dms.open', { error: { code: 'FORBIDDEN', detail: 'dms_closed', retryAfterMs: undefined } });
  assert.throws(() => bot.dms.open('M1'), (e) => e instanceof ZaunError && e.detail === 'dms_closed');
});

test('voice: tracks map to WIT sources, and voice events are emitted', () => {
  const bot = new Bot();
  bot.voice.join('V1');
  bot.voice.play('https://music.example.org/a.ogg');
  assert.deepEqual(host.last('voice.play').args[0], { source: { tag: 'url', val: 'https://music.example.org/a.ogg' }, title: undefined });
  host.answer('voice.enqueue', 2);
  assert.equal(bot.voice.enqueue({ ogg: new Uint8Array([1]), title: 'Bytes' }), 2);
  assert.equal(host.last('voice.enqueue').args[0].source.tag, 'ogg');
  bot.voice.play({ pushed: true, title: 'Live' });
  assert.deepEqual(host.last('voice.play').args[0], { source: { tag: 'pushed' }, title: 'Live' });
  const seen = [];
  bot.on('voiceEvent', (e) => seen.push(e.tag)).on('trackStart', (t) => seen.push(`start:${t}`)).on('voiceEnd', () => seen.push('end'));
  const ex = bot.exports();
  ex.onVoiceEvent({ tag: 'track-start', val: 'Live' });
  ex.onVoiceEvent({ tag: 'ended', val: undefined });
  assert.deepEqual(seen, ['track-start', 'start:Live', 'ended', 'end']);
});

test('config: set at init, replaced and emitted on change', () => {
  const bot = new Bot();
  const seen = [];
  bot.on('init', (b) => seen.push(`init:${b.config.get('media_server')}`));
  bot.on('config', (config, b) => seen.push(`config:${config.get('media_server')}:${b.config === config}`));
  const ex = bot.exports();
  ex.init([['media_server', 'http://127.0.0.1:8787']]);
  ex.onConfigChange([['media_server', 'http://127.0.0.1:9000']]);
  assert.deepEqual(seen, ['init:http://127.0.0.1:8787', 'config:http://127.0.0.1:9000:true']);
  ex.onConfigChange([]);
  assert.equal(bot.config.size, 0);
});
