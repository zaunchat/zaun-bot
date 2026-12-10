import assert from 'node:assert/strict';
import { test } from 'node:test';
import { EVERYONE_ROLE_ID, PermissionFlagsBits as F, Permissions } from '../dist/index.js';

// zaun-community-protocol's table (bits.rs): bit → protocol name.
const PROTOCOL = {
  0: 'VIEW_CHANNEL', 1: 'MANAGE_CHANNELS', 2: 'MANAGE_ROLES', 3: 'MANAGE_COMMUNITY', 4: 'VIEW_AUDIT_LOG',
  5: 'CREATE_INVITE', 6: 'MANAGE_INVITES', 7: 'KICK_MEMBERS', 8: 'BAN_MEMBERS', 9: 'TIMEOUT_MEMBERS',
  10: 'MANAGE_WEBHOOKS', 11: 'MANAGE_EMOJIS', 12: 'ADMINISTRATOR', 13: 'CHANGE_NICKNAME', 14: 'MANAGE_NICKNAMES',
  15: 'APPROVE_MEMBERS', 16: 'SEND_MESSAGES', 17: 'READ_MESSAGE_HISTORY', 18: 'MANAGE_MESSAGES', 19: 'ATTACH_FILES',
  20: 'EMBED_LINKS', 21: 'ADD_REACTIONS', 22: 'MENTION_EVERYONE', 23: 'CREATE_THREADS', 24: 'MANAGE_THREADS',
  25: 'SEND_MESSAGES_IN_THREADS', 26: 'BYPASS_SLOWMODE', 27: 'USE_APPLICATION_COMMANDS', 28: 'KEEP_FILES',
  29: 'PIN_MESSAGES', 30: 'MANAGE_BOTS', 32: 'CONNECT', 33: 'SPEAK', 34: 'STREAM', 35: 'VIDEO', 36: 'MUTE_MEMBERS',
  37: 'DEAFEN_MEMBERS', 38: 'MOVE_MEMBERS', 48: 'MANAGE_REPORTS', 49: 'MANAGE_SAFETY',
};

test('every protocol bit has its name and position', () => {
  for (const [bit, name] of Object.entries(PROTOCOL)) {
    const p = Permissions.parse(name);
    assert.equal(p.bitfield, 1n << BigInt(bit), name);
    assert.equal(String(p), name);
  }
  assert.equal(Object.keys(F).length, Object.keys(PROTOCOL).length);
  assert.equal(new Permissions(Permissions.All).toProtocolNames().length, 40);
});

test('set operations and text forms', () => {
  const p = new Permissions(['ManageMessages', F.BanMembers]);
  assert.ok(p.has('MANAGE_MESSAGES'));
  assert.ok(!p.has([F.ManageMessages, F.KickMembers]));
  assert.ok(p.any('kick members | ban members'));
  assert.deepEqual(p.missing([F.BanMembers, F.PinMessages]), ['PinMessages']);
  assert.equal(String(p), 'BAN_MEMBERS | MANAGE_MESSAGES');
  assert.equal(JSON.stringify({ p }), '{"p":"262400"}');
  assert.equal(Permissions.parse('262400').bitfield, p.bitfield);
  assert.equal(Permissions.parse('0x40100').bitfield, p.bitfield);
  assert.equal(Permissions.parse(String(p)).bitfield, p.bitfield);
  assert.equal(p.add(F.PinMessages).remove(F.BanMembers).describe(), 'Manage Messages, Pin Messages');
  assert.equal(String(new Permissions()), 'NONE');
  assert.equal(String(new Permissions((1n << 63n) | 1n)), 'VIEW_CHANNEL | 0x8000000000000000');
  assert.throws(() => Permissions.parse('MANAGE_EVERYTHING'), /unknown permission/);
});

test('fromRoles follows the base algorithm', () => {
  const role = (roleId, permissions) => ({ roleId, name: roleId, color: undefined, position: 1, permissions, managedBy: undefined });
  const roles = [role(EVERYONE_ROLE_ID, F.ViewChannel), role('mods', F.ManageMessages), role('admins', F.Administrator), role('bots', F.ManageBots)];
  assert.deepEqual(Permissions.fromRoles(['mods'], roles).toArray(), ['ViewChannel', 'ManageMessages']);
  const admin = Permissions.fromRoles(['admins'], roles);
  assert.ok(!admin.has(F.ManageBots) && admin.has(F.BanMembers));
  assert.equal(Permissions.fromRoles(['admins', 'bots'], roles).bitfield, Permissions.All);
});
