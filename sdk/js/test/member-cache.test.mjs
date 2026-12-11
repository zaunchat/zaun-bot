// The member cache: members handed over with events answer with no host call, a miss asks once,
// refusals are remembered, member and role events keep it in step.
import assert from 'node:assert/strict';
import { beforeEach, test } from 'node:test';
import { host } from './mocks/host.mjs';
import { member, message, readyClient, record, role } from './client-fixtures.mjs';

beforeEach(() => host.reset());

const asked = (fn) => host.calls.filter((c) => c.fn === fn).length;
const summary = (id, extra = {}) => ({ memberId: id, botId: undefined, displayName: `name-${id}`, roleIds: [], ...extra });
const created = (id, authorId, seq) => ({ tag: 'message-created', val: { message: message(id, { authorId, sequence: seq }), isDm: false } });

test('authors handed over with the event: author.bot with no host call', () => {
  const { client, ex } = readyClient();
  const seen = record(client, 'messageCreate');
  ex.eventMembers.onEvent(created('X1', 'BOTM', 1n), [summary('BOTM', { botId: 'B9' })]);
  ex.eventMembers.onEvent(created('X2', 'P1', 2n), [summary('P1', { roleIds: ['R1'] })]);
  assert.equal(seen[0][0].author.bot, true);
  assert.equal(seen[1][0].author.bot, false);
  assert.equal(seen[1][0].author.username, 'name-P1');
  assert.ok(client.community.members.hasRole('P1', 'R1'));
  assert.equal(asked('community.getMember'), 0);
});

test('a miss asks the host once; fetch then answers from the cache', async () => {
  const { client, ex } = readyClient();
  host.answer('community.getMember', member('M2', { botId: 'B2' }));
  const seen = record(client, 'messageCreate');
  ex.onEvent(created('X1', 'M2', 1n));
  ex.onEvent(created('X2', 'M2', 2n));
  assert.ok(seen.every(([m]) => m.author.bot));
  assert.equal(asked('community.getMember'), 1);
  assert.equal((await client.community.members.fetch('M2')).displayName, 'name-M2');
  assert.equal(asked('community.getMember'), 1);
  await client.community.members.fetch('M2', { force: true });
  assert.equal(asked('community.getMember'), 2);
});

test('a refusal counts as a person and is not asked again until it expires', () => {
  const { client } = readyClient({ prefetch: false, cache: { memberTtl: 1000 } });
  let now = 0;
  client.now = () => now;
  host.answer('community.getMember', { error: { code: 'NOT_GRANTED', detail: 'members' } });
  const m = client.community.members;
  assert.equal(m.isBot('M2'), false);
  assert.equal(m.displayName('M2'), null);
  assert.equal(asked('community.getMember'), 1);
  now = 5000;
  assert.equal(m.displayName('M2'), null);
  assert.equal(asked('community.getMember'), 2);
});

test('member and role events keep it in step', () => {
  const { client, ex } = readyClient();
  const m = client.community.members;
  ex.onEvent({ tag: 'member-joined', val: member('M3', { roleIds: ['R1'] }) });
  assert.ok(m.hasRole('M3', 'R1'));
  ex.onEvent({ tag: 'member-roles-updated', val: { memberId: 'M3', roleIds: ['R2'] } });
  assert.ok(m.hasRole('M3', 'R2') && !m.hasRole('M3', 'R1'));
  ex.onEvent({ tag: 'role-deleted', val: 'R2' });
  assert.ok(!m.hasRole('M3', 'R2'));
  ex.onEvent({ tag: 'member-left', val: 'M3' });
  assert.equal(m.summary('M3'), undefined);
  assert.equal(asked('community.getMember'), 0);
});

test('permissionsOf estimates from the roles, read once', () => {
  const { client, ex } = readyClient();
  host.answer('community.listRoles', [role('MOD', 3, 2n)]);
  ex.eventMembers.onEvent(created('X1', 'P1', 1n), [summary('P1', { roleIds: ['MOD'] })]);
  assert.ok(client.community.members.permissionsOf('P1').has(2n));
  assert.ok(client.community.members.permissionsOf('P1').has(2n));
  assert.equal(asked('community.listRoles'), 1);
});
