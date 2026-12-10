import assert from 'node:assert/strict';
import { beforeEach, test } from 'node:test';
import { ZaunError } from '../dist/index.js';
import { audit, community, messages } from '../dist/raw.js';
import { readyClient } from './client-fixtures.mjs';
import { host } from './mocks/host.mjs';
import { member } from './fixtures.mjs';

beforeEach(() => host.reset());

const message = (sequence) => ({ messageId: `m${sequence}`, channelId: 'C1', sequence: BigInt(sequence),
  authorId: sequence % 2 === 0 ? 'even' : 'odd', createdAt: 1n, editedAt: undefined, content: '', embeds: [],
  components: [], flags: 0, replyTo: undefined, mentions: { everyone: false, members: [], roles: [] },
  attachments: [], interaction: undefined });

/** A channel with sequences 1..total; each page comes back oldest first, as a host may. */
const history = (total) => (_channel, before, limit) => {
  const top = before === undefined ? total + 1 : Number(before);
  const low = Math.max(top - limit, 1);
  return Array.from({ length: Math.max(top - low, 0) }, (_, i) => message(low + i));
};

test('ban and unban pass the reason and the seconds of messages to delete', async () => {
  community.ban('M1', { reason: 'spam', deleteMessageSeconds: 3600 });
  assert.deepEqual(host.last('community.ban').args, ['M1', 'spam', 3600]);
  const { client } = readyClient();
  await client.community.members._add(member).ban();
  assert.deepEqual(host.last('community.ban').args, ['M1', undefined, undefined]);
  community.unban('M1', 'appeal');
  assert.deepEqual(host.last('community.unban').args, ['M1', 'appeal']);
  host.answer('community.unban', { error: { code: 'FORBIDDEN', detail: 'hierarchy', retryAfterMs: undefined } });
  assert.throws(() => community.unban('M1'), (e) => e instanceof ZaunError && e.code === 'FORBIDDEN');
});

test('bulkDelete sends at most 100 ids a call and returns what the host deleted', () => {
  host.answer('messages.bulkDelete', (_c, ids) => ids.slice(1));
  const ids = Array.from({ length: 250 }, (_, i) => `m${i}`);
  assert.equal(messages.bulkDelete('C1', ids).length, 247);
  assert.deepEqual(host.calls.map((c) => c.args[1].length), [100, 100, 50]);
});

test('purge deletes the newest matches page by page until n are gone', () => {
  host.answer('messages.history', history(500));
  host.answer('messages.bulkDelete', (_c, ids) => ids);
  const gone = messages.purge('C1', 120, (m) => m.authorId === 'even');
  assert.equal(gone.length, 120);
  assert.equal(gone[0], 'm500');
  assert.equal(gone.at(-1), 'm262');
  const pages = host.calls.filter((c) => c.fn === 'messages.history').map((c) => c.args[1]);
  assert.deepEqual(pages, [undefined, 401n, 301n]);
  assert.deepEqual(host.calls.filter((c) => c.fn === 'messages.bulkDelete').map((c) => c.args[1].length), [50, 50, 20]);
});

test('purge stops when history ends, and never deletes nothing', () => {
  host.answer('messages.history', history(150));
  host.answer('messages.bulkDelete', (_c, ids) => ids);
  assert.equal(messages.purge('C1', 1000).length, 150);
  host.reset();
  host.answer('messages.history', history(10));
  assert.deepEqual(messages.purge('C1', 5, () => false), []);
  assert.deepEqual(messages.purge('C1', 0), []);
  assert.equal(host.last('messages.bulkDelete'), undefined);
});

test('audit.list passes its query, with a default limit', () => {
  const entry = { auditId: 'A1', actorId: 'M9', action: 'member.ban', targetKind: 'member', targetId: 'M1',
    at: 5n, reason: 'spam', changes: [] };
  host.answer('audit.list', [entry]);
  assert.deepEqual(audit.list({ action: 'member.ban' }), [entry]);
  assert.deepEqual(host.last('audit.list').args, [undefined, 50, 'member.ban', undefined]);
  audit.list({ before: 'A0', limit: 10, actor: 'M9' });
  assert.deepEqual(host.last('audit.list').args, ['A0', 10, undefined, 'M9']);
});

test('setDisplayName renames a member; a member carries its custom status', async () => {
  community.setDisplayName('M1', 'Ada L.');
  assert.deepEqual(host.last('community.setDisplayName').args, ['M1', 'Ada L.']);
  const { client } = readyClient();
  const m = client.community.members._add({ ...member, statusText: 'away', statusEmoji: '🌙' });
  await m.setNickname('Ada');
  assert.deepEqual(host.last('community.setDisplayName').args, ['M1', 'Ada']);
  assert.deepEqual(m.customStatus, { text: 'away', emoji: '🌙' });
});
