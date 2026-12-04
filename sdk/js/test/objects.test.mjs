import assert from 'node:assert/strict';
import { beforeEach, test } from 'node:test';
import { Bot, Member, Message, ZaunError } from '../dist/index.js';
import { host } from './mocks/host.mjs';
import { member, slash } from './fixtures.mjs';

beforeEach(() => host.reset());

const raw = { messageId: 'MSG1', channelId: 'C1', sequence: 1n, authorId: 'M2', createdAt: 5n, editedAt: undefined,
  content: 'hi', embeds: [], components: [], flags: 0, replyTo: undefined,
  mentions: { everyone: false, members: [], roles: [] }, attachments: [], interaction: undefined };

test('interaction.member.send sends a DM to the invoker', () => {
  const bot = new Bot();
  host.answer('messages.dm', ['D1', 'MSG9']);
  let sent;
  bot.command({ data: { name: 'details', toWit: () => ({}) }, execute: (i) => { sent = i.member.send({ content: 'Here are your details' }); } });
  bot.exports().onInteraction(slash('details'));
  assert.deepEqual(sent, { channelId: 'D1', messageId: 'MSG9' });
  const call = host.last('messages.dm');
  assert.equal(call.args[0], 'M1');
  assert.equal(call.args[1].content, 'Here are your details');
});

test('members keep their fields and act on themselves', () => {
  const m = new Member({ ...member, roleIds: ['R1'], botId: 'B9' });
  assert.equal(m.id, 'M1');
  assert.equal(m.displayName, 'Ada');
  assert.equal(m.bot, true);
  assert.equal(m.joinedTimestamp, 1);
  assert.equal(m.roles.has('R1'), true);
  m.roles.add('R2');
  assert.deepEqual(host.last('community.addRole').args, ['M1', 'R2']);
  m.roles.remove('R1');
  assert.deepEqual(host.last('community.removeRole').args, ['M1', 'R1']);
  m.kick('spam');
  assert.deepEqual(host.last('community.kick').args, ['M1', 'spam']);
  m.timeout(60_000);
  assert.deepEqual(host.last('community.timeout').args, ['M1', 60_000n, undefined]);
  m.timeout(null);
  assert.deepEqual(host.last('community.timeout').args, ['M1', undefined, undefined]);
  host.answer('messages.dm', { error: { code: 'FORBIDDEN', detail: 'dms_closed', retryAfterMs: undefined } });
  assert.throws(() => m.send('hi'), (e) => e instanceof ZaunError && e.detail === 'dms_closed');
});

test('event messages and members are objects', () => {
  const bot = new Bot();
  host.answer('messages.send', 'MSG2');
  const seen = [];
  bot.on('messageCreate', (message) => {
    assert.ok(message instanceof Message);
    seen.push(message.isDM, message.id, message.createdTimestamp, message.reply('hello'));
    message.react('👋');
    message.unreact('👋');
    message.edit('edited');
    message.delete();
  });
  bot.on('memberAdd', (m) => seen.push(m instanceof Member, m.send ? 'send' : 'none'));
  const ex = bot.exports();
  ex.onEvent({ tag: 'message-created', val: { message: raw, isDm: false } });
  ex.onEvent({ tag: 'member-joined', val: member });
  assert.deepEqual(seen, [false, 'MSG1', 5, 'MSG2', true, 'send']);
  assert.deepEqual(host.last('messages.send').args.slice(0, 1).concat(host.last('messages.send').args[2]), ['C1', 'MSG1']);
  assert.deepEqual(host.last('messages.react').args, ['C1', 'MSG1', '👋']);
  assert.deepEqual(host.last('messages.unreact').args, ['C1', 'MSG1', '👋']);
  assert.equal(host.last('messages.edit').args[2].content, 'edited');
  assert.deepEqual(host.last('messages.delete').args, ['C1', 'MSG1']);
});

test('reads return objects too', () => {
  const bot = new Bot();
  host.answer('community.getMember', member);
  host.answer('messages.history', [raw]);
  assert.ok(bot.community.getMember('M1') instanceof Member);
  const [m] = bot.messages.history('C1');
  assert.ok(m instanceof Message);
  assert.equal(m.content, 'hi');
});

test("the invoker's voice channel and the bot's participants", () => {
  const bot = new Bot();
  let channel;
  bot.command({ data: { name: 'play', toWit: () => ({}) }, execute: (i) => { channel = i.member.voiceChannelId; } });
  const raw = slash('play');
  raw.member = { ...member, voiceChannel: 'V1' };
  bot.exports().onInteraction(raw);
  assert.equal(channel, 'V1');
  host.answer('voice.state', { channel: 'V1', status: 'idle', current: undefined, queued: [], participants: ['M1', 'M2'] });
  assert.deepEqual(bot.voice.state().participants, ['M1', 'M2']);
});
