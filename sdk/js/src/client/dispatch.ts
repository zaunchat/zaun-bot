/** How WIT events update the client's caches and become client events. */

import type * as wit from 'zaun:bot/types@1.2.0';
import { Collection } from '../collection.js';
import type { Client } from './client.js';
import type { Channel, DMChannel } from './structures/channels.js';
import { GuildBan, Invite, Presence, Typing } from './structures/event-objects.js';
import { GuildMember } from './structures/member.js';
import { Message } from './structures/message.js';
import { MessageReaction } from './structures/reaction.js';
import { Role } from './structures/role.js';
import { VoiceState } from './structures/voice-state.js';
import { ClientUser } from './structures/user.js';
import { automod } from './dispatch-automod.js';

function messageOf(client: Client, channelId: string, id: string): Message {
  return client._messages.get(id) ?? new Message(client, {
    messageId: id, channelId, sequence: 0n, authorId: '', createdAt: 0n, editedAt: undefined, content: '', embeds: [],
    components: [], flags: 0, replyTo: undefined, mentions: { everyone: false, members: [], roles: [] }, attachments: [], interaction: undefined,
  }, { partial: true });
}

function memberChange(client: Client, id: string, change: (m: GuildMember) => void): void {
  const now = client.community.members._add({ memberId: id }, false);
  const old = new GuildMember(client, now.raw);
  old.partial = now.partial;
  old.communicationDisabledUntilTimestamp = now.communicationDisabledUntilTimestamp;
  change(now);
  if (!now.partial) client.community.members.cache.set(now.id, now);
  client.emit('guildMemberUpdate', old, now);
}

function channelChange(client: Client, data: wit.Channel): void {
  const hit = client.channels.cache.get(data.channelId);
  const old = hit ? client.channels._partial(data.channelId, hit.kind)._patch(hit.raw) : client.channels._partial(data.channelId, data.kind);
  client.emit('channelUpdate', old, client.channels._add(data));
}

function gone<T>(cache: Map<string, T>, id: string, make: () => T): T {
  const hit = cache.get(id);
  cache.delete(id);
  return hit ?? make();
}

/** Applies `e` to the caches and emits its client event. */
export function dispatchEvent(client: Client, e: wit.Event): void {
  const c = client.community;
  switch (e.tag) {
    case 'ready':
      // A new connection: what was known may have changed while the bot was away.
      c.members._known.clear();
      c.id = e.val.communityId;
      client.user = new ClientUser(client, e.val.memberId, e.val.botId, e.val.communityId);
      client.users.cache.set(client.user.id, client.user);
      client._prefetch();
      client.readyTimestamp = Date.now();
      client.emit('ready', client);
      return void client.emit('clientReady', client);
    case 'message-created': {
      const m = new Message(client, e.val.message, { isDM: e.val.isDm });
      client._cacheMessage(m);
      return void client.emit('messageCreate', m);
    }
    case 'message-updated': {
      const hit = client._messages.get(e.val.message.messageId);
      const old = new Message(client, { ...(hit?.raw ?? e.val.message), content: e.val.before ?? hit?.raw.content ?? '' }, { partial: !hit, isDM: e.val.isDm });
      const now = new Message(client, e.val.message, { isDM: e.val.isDm });
      client._cacheMessage(now);
      return void client.emit('messageUpdate', old, now);
    }
    case 'message-deleted': {
      const m = messageOf(client, e.val.channelId, e.val.messageId);
      client._forgetMessage(m.id);
      return void client.emit('messageDelete', m);
    }
    case 'messages-bulk-deleted': {
      const all = new Collection(e.val.messageIds.map((id) => [id, messageOf(client, e.val.channelId, id)] as const));
      for (const id of all.keys()) client._forgetMessage(id);
      return void client.emit('messageDeleteBulk', all, client.channels.cache.get(e.val.channelId) ?? client.channels._partial(e.val.channelId, 'text'));
    }
    case 'reaction-added':
    case 'reaction-removed': {
      const r = new MessageReaction(client, messageOf(client, e.val.channelId, e.val.messageId), e.val.emoji, e.val.memberId);
      return void client.emit(e.tag === 'reaction-added' ? 'messageReactionAdd' : 'messageReactionRemove', r, client.users._add(e.val.memberId));
    }
    case 'member-joined': return void client.emit('guildMemberAdd', c.members._add(e.val));
    case 'member-updated': return memberChange(client, e.val.memberId, (m) => m._patch(e.val));
    case 'member-roles-updated':
      c.members._patchRoles(e.val.memberId, () => e.val.roleIds);
      return memberChange(client, e.val.memberId, (m) => { m.raw = { ...m.raw, roleIds: e.val.roleIds }; });
    case 'member-timed-out':
      return memberChange(client, e.val.memberId, (m) => { m.communicationDisabledUntilTimestamp = e.val.until === undefined ? null : Number(e.val.until); });
    case 'member-left': {
      c.members._known.delete(e.val);
      c.voiceStates.delete(e.val);
      return void client.emit('guildMemberRemove', gone(c.members.cache, e.val, () => new GuildMember(client, { memberId: e.val })));
    }
    case 'member-removed': return void client.emit('guildDelete', c, e.val);
    case 'member-banned':
      c.members._known.delete(e.val.memberId);
      return void client.emit('guildBanAdd', new GuildBan(client, e.val));
    case 'member-unbanned': return void client.emit('guildBanRemove', new GuildBan(client, e.val));
    case 'channel-created': return void client.emit('channelCreate', client.channels._add(e.val));
    case 'channel-updated': return channelChange(client, e.val);
    case 'channel-deleted':
      return void client.emit('channelDelete', gone<Channel>(client.channels.cache, e.val, () => client.channels._partial(e.val, 'text')));
    case 'role-created': return void client.emit('roleCreate', c.roles._add(e.val));
    case 'role-updated': {
      const hit = c.roles.cache.get(e.val.roleId);
      const old = hit ? new Role(client, hit.raw) : new Role(client, { roleId: e.val.roleId });
      return void client.emit('roleUpdate', old, c.roles._add(e.val));
    }
    case 'role-deleted':
      for (const id of c.members._known.keys()) c.members._patchRoles(id, (ids) => ids.filter((r) => r !== e.val));
      return void client.emit('roleDelete', gone(c.roles.cache, e.val, () => new Role(client, { roleId: e.val })));
    case 'typing-started':
      for (const id of e.val.memberIds) client.emit('typingStart', new Typing(client, e.val.channelId, id));
      return;
    case 'presence-updated': {
      const now = new Presence(client, e.val);
      const old = c.presences.cache.get(e.val.memberId) ?? null;
      c.presences._add(now);
      return void client.emit('presenceUpdate', old, now);
    }
    case 'community-updated': {
      const old = { systemChannelId: c.systemChannelId, defaultRateLimitPerUser: c.defaultRateLimitPerUser };
      return void client.emit('guildUpdate', old, c._patchProfile(e.val));
    }
    case 'command-updated': return void client.emit('commandsUpdate', e.val);
    case 'dm-created': return void client.emit('dmCreate', client.channels._add(e.val) as DMChannel);
    case 'dm-closed':
      return void client.emit('dmDelete', gone(client.channels.cache, e.val, () => client.channels._partial(e.val, 'dm')) as DMChannel);
    case 'voice-state-updated': {
      const now = new VoiceState(client, e.val);
      const old = c.voiceStates.get(e.val.memberId) ?? new VoiceState(client, { memberId: e.val.memberId });
      if (now.channelId === null) c.voiceStates.delete(now.id);
      else c.voiceStates.set(now.id, now);
      return void client.emit('voiceStateUpdate', old, now);
    }
    case 'invite-created': return void client.emit('inviteCreate', new Invite(client, e.val));
    case 'invite-used': return void client.emit('inviteUse', new Invite(client, { inviteId: e.val.inviteId }), client.users._add(e.val.memberId));
    case 'other':
      client.emit('raw', e.val);
      return automod(client, e.val);
    default: e satisfies never;
  }
}
