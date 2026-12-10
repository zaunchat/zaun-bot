import assert from 'node:assert/strict';
import { beforeEach, test } from 'node:test';
import {
  Client, MessageMentions, ZaunValidationError, everyoneMention, isId, parseMentions, roleMention, userMention,
} from '../dist/index.js';
import { toBody } from '../dist/raw.js';
import { readyClient } from './client-fixtures.mjs';
import { host } from './mocks/host.mjs';
import { member } from './fixtures.mjs';

beforeEach(() => host.reset());

const A = 'AAAAAAAAAAAAAAAAAAAAAA';
const B = 'BBBBBBBBBBBBBBBBBBBBBQ';
const raw = (mentions) => ({ messageId: 'MSG1', channelId: 'C1', sequence: 1n, authorId: 'M2', createdAt: 1n,
  editedAt: undefined, content: 'hi', embeds: [], components: [], flags: 0, replyTo: undefined, mentions,
  attachments: [], interaction: undefined });

test('the text of a mention, for members, roles and everyone', () => {
  assert.equal(userMention(A), `<@${A}>`);
  assert.equal(roleMention(B), `<@&${B}>`);
  assert.equal(everyoneMention, '@everyone');
  const { client } = readyClient();
  const m = client.community.members._add({ ...member, memberId: A });
  assert.equal(`${m}`, `<@${A}>`);
  assert.equal(`${m.user}`, `<@${A}>`);
});

test('parseMentions finds each well-formed id once, within the limits', () => {
  // `<@ x` and `<@&` are not tags; the well-formed tags right after them still count.
  const C = 'CCCCCCCCCCCCCCCCCCCCCg';
  const found = parseMentions(`hi <@ x <@${C}> <@${A}> <@!${A}> <@&<@&${B}> @everyone <@${B}x> <@&short>`);
  assert.deepEqual(found, { everyone: true, members: [C, A], roles: [B] });
  assert.equal(isId('AAAAAAAAAAAAAAAAAAAAAB'), false, 'a 16-byte id ends in A, Q, g or w');
  const many = Array.from({ length: 60 }, (_, n) => `<@${String(n).padStart(21, '0')}A>`).join(' ');
  assert.equal(parseMentions(many).members.length, 50);
  assert.deepEqual(parseMentions('plain'), { everyone: false, members: [], roles: [] });
});

test('a body names mentions explicitly; content is parsed only when asked', () => {
  const text = `hi ${userMention(A)} @everyone`;
  assert.equal(toBody(text).mentions, undefined);
  assert.deepEqual(toBody({ content: text, mentions: { members: [A, A], roles: [B] } }).mentions,
    { everyone: false, members: [A], roles: [B] });
  assert.deepEqual(toBody({ content: text, mentions: { roles: [B] }, mentionsFromContent: true }).mentions,
    { everyone: true, members: [A], roles: [B] });
  assert.deepEqual(toBody({ content: 'cleared', mentions: {} }).mentions, { everyone: false, members: [], roles: [] });
  const tooMany = Array.from({ length: 21 }, (_, n) => `${String(n).padStart(21, '0')}A`);
  assert.throws(() => toBody({ content: 'x', mentions: { roles: tooMany } }), ZaunValidationError);
});

test('a message says who it mentions', () => {
  const { client } = readyClient();
  const seen = [];
  client.on('messageCreate', (m) => seen.push(m));
  client.exports().onEvent({ tag: 'message-created', val: { message: raw({ everyone: false, members: [A], roles: [B] }), isDm: false } });
  client.exports().onEvent({ tag: 'message-created', val: { message: { ...raw({ everyone: false, members: [], roles: [] }), messageId: 'MSG2' }, isDm: false } });
  const [m, empty] = seen;
  assert.ok(m.mentions instanceof MessageMentions);
  assert.equal(m.mentions.hasMember(A), true);
  assert.equal(m.mentions.hasRole(B), true);
  assert.equal(m.mentions.includes('OTHER', [B]), true);
  assert.equal(m.mentions.includes('OTHER'), false);
  assert.equal(empty.mentions.isEmpty(), true);
});

test('message.mentionsMe: by id or everyone without a host call; by role with one', () => {
  const client = new Client({ prefetch: false });
  const seen = [];
  client.on('messageCreate', (m) => seen.push(m.mentionsMe()));
  const ex = client.exports();
  ex.onEvent({ tag: 'ready', val: { botId: 'B1', memberId: A, communityId: 'CM' } });
  // Each a message of its own: one message delivered twice is handled once (seen.test.mjs).
  let n = 0;
  const send = (mentions) => ex.onEvent({ tag: 'message-created',
    val: { message: { ...raw(mentions), messageId: `MSG${++n}` }, isDm: false } });
  send({ everyone: false, members: [A], roles: [] });
  send({ everyone: true, members: [], roles: [] });
  send({ everyone: false, members: [], roles: [] });
  assert.equal(host.last('community.getMember'), undefined);
  host.answer('community.getMember', { ...member, memberId: A, roleIds: [B] });
  send({ everyone: false, members: [], roles: [B] });
  host.answer('community.getMember', { error: { code: 'FORBIDDEN', message: undefined } });
  send({ everyone: false, members: [], roles: [B] });
  assert.deepEqual(seen, [true, true, false, true, false]);
});
