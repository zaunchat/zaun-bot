// WIT-shaped records and a ready client, for the object layer's tests.
import { Client } from '../dist/index.js';

export const member = (id = 'M1', extra = {}) => ({
  memberId: id, displayName: `name-${id}`, roleIds: [], joinedAt: 1n, botId: undefined, voiceChannel: undefined,
  statusText: undefined, statusEmoji: undefined, ...extra,
});
export const role = (id, position = 1, permissions = 0n) => ({ roleId: id, name: `role-${id}`, color: 0xff0000, position, permissions, managedBy: undefined });
export const channel = (id, kind = 'text', extra = {}) => ({
  channelId: id, name: `chan-${id}`, kind, topic: undefined, parentId: undefined, position: 0, participants: [], retention: undefined, ...extra,
});
export const message = (id, extra = {}) => ({
  messageId: id, channelId: 'C1', sequence: 10n, authorId: 'M2', createdAt: 5n, editedAt: undefined, content: 'hi',
  embeds: [], components: [], flags: 0, replyTo: undefined, mentions: { everyone: false, members: [], roles: [] },
  attachments: [], interaction: undefined, ...extra,
});

/** A client that received `ready` (prefetch off unless asked). */
export function readyClient(options = { prefetch: false }) {
  const client = new Client(options);
  const ex = client.exports();
  ex.onEvent({ tag: 'ready', val: { botId: 'B1', memberId: 'ME', communityId: 'G1' } });
  return { client, ex };
}

/** Collects every emit of `event`. */
export function record(client, event) {
  const seen = [];
  client.on(event, (...args) => { seen.push(args); });
  return seen;
}

/** Lets rejected promises' handlers run. */
export const settle = () => new Promise((r) => setImmediate(r));
