import assert from 'node:assert/strict';
import { beforeEach, test } from 'node:test';
import { Bot, EVERYONE_ROLE_ID as EVERYONE, PermissionFlagsBits as ChannelBits, ZaunError, channels, memberOverride, roleOverride } from '../dist/index.js';
import { host } from './mocks/host.mjs';

beforeEach(() => host.reset());

test('a private channel: @everyone denied, one member and the bot allowed', () => {
  const talk = ChannelBits.ViewChannel | ChannelBits.SendMessages;
  const bot = new Bot();
  bot.channels.create({ kind: 'text', name: 'ticket-0001', parentId: 'CAT', overrides: [
    roleOverride(EVERYONE, 0n, ChannelBits.ViewChannel), memberOverride('M1', talk),
  ] });
  const [body] = host.last('channels.create').args;
  assert.equal(body.parentId, 'CAT');
  assert.deepEqual(body.overrides[0], { target: { tag: 'role', val: EVERYONE }, allow: 0n, deny: 1n });
  assert.deepEqual(body.overrides[1].target, { tag: 'member', val: 'M1' });
  assert.equal(body.overrides[1].allow, (1n << 16n) | 1n);
});

test('overrides change, and a refusal throws the host error', () => {
  channels.setOverrides('C1', [memberOverride('M2', ChannelBits.ViewChannel)]);
  assert.deepEqual(host.last('channels.setOverrides').args[2], []);
  channels.edit('C1', { name: 'ticket-0001-closed' });
  assert.deepEqual(host.last('channels.edit').args, ['C1', { name: 'ticket-0001-closed' }]);
  host.answer('channels.delete', { error: { code: 'FORBIDDEN', detail: undefined, retryAfterMs: undefined } });
  assert.throws(() => channels.delete('C1'), (e) => e instanceof ZaunError && e.code === 'FORBIDDEN');
});
