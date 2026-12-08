/** The events a `Bot` emits (discord.js-style names), and how WIT events become them. */

import type * as wit from 'zaun:bot/types@0.5.0';
import type { Bot } from './bot.js';
import type { EventContext, EventMessage, EventMessageUpdate, Me } from './context.js';
import type { Interaction } from './interactions/index.js';
import { Member, member } from './member.js';
import { message } from './message-object.js';

/** Handlers may return anything (a reply's id, a promise); the result is ignored. */
type Maybe<_T> = unknown;
/** A listener of a community event: its payload and an {@link EventContext}. */
type On<T> = (payload: T, ctx: EventContext) => Maybe<void>;

/**
 * Listener signatures by event name. Community events arrive only when the manifest's `events`
 * names them (or their group: `messages`, `reactions`, `members`, `channels`, `roles`,
 * `typing`, `presence`, `community`, `commands`, `dms`, `voice`, `invites`).
 */
export interface BotEvents {
  /** The instance started (`init`), before its commands register. `bot.config` is set. */
  init: (bot: Bot) => Maybe<void>;
  /** The owner changed the configuration while the bot runs (no restart): every value. */
  config: (config: ReadonlyMap<string, string>, bot: Bot) => Maybe<void>;
  /** The bot's connection is up: who it is. (`ready`) */
  ready: On<Me>;
  /** Any interaction, after its command/component/modal handler ran. (`interactionCreate`) */
  interactionCreate: (interaction: Interaction) => Maybe<void>;
  /** (`messages`) Content follows the `message_content` capability; DMs arrive whole. */
  messageCreate: On<EventMessage>;
  /** An edit: the new message, and its text `before` the edit when the bot reads it whole. */
  messageUpdate: On<EventMessageUpdate>;
  /** Always delivered with `message_content`; a bot that keeps message content drops it. */
  messageDelete: On<{ channelId: string; messageId: string }>;
  /** By a ban or the channel's `retention`; always delivered with `message_content`. */
  messageDeleteBulk: On<{ channelId: string; messageIds: string[] }>;
  /** (`reactions`) */
  messageReactionAdd: On<wit.Reaction>;
  messageReactionRemove: On<wit.Reaction>;
  /** (`members`, capability `members`) discord.js `guildMemberAdd`. */
  memberAdd: On<Member>;
  /**
   * (`members`, capability `members`) A member's display name changed: by itself, by a
   * moderator with `MANAGE_NICKNAMES`, or the host's for a bot. A custom status change sends
   * it too, with the same name. Batched per community: up to about 3 s after the change.
   */
  memberUpdate: On<Member>;
  /** A member left, was kicked or banned: its id. */
  memberRemove: On<string>;
  /** This bot was removed (kicked or banned): the reason. */
  removed: On<string>;
  memberRolesUpdate: On<wit.MemberRoles>;
  memberTimeout: On<wit.MemberTimeout>;
  /** A member was banned (only with `BAN_MEMBERS` or `VIEW_AUDIT_LOG`); `memberRemove` follows. */
  memberBan: On<wit.MemberBan>;
  /** A member's ban was lifted (as `memberBan`). */
  memberUnban: On<wit.MemberUnban>;
  /** (`channels`) */
  channelCreate: On<wit.Channel>;
  channelUpdate: On<wit.Channel>;
  channelDelete: On<string>;
  /** (`roles`) */
  roleCreate: On<wit.Role>;
  roleUpdate: On<wit.Role>;
  roleDelete: On<string>;
  /** (`typing`) */
  typingStart: On<wit.Typing>;
  /** (`presence`, capability `presence`) */
  presenceUpdate: On<wit.Presence>;
  /** (`community`) */
  communityUpdate: On<wit.CommunityProfile>;
  /** (`commands`) A bot's command list changed: its bot id. */
  commandsUpdate: On<string>;
  /** (`dms`) A DM with the bot opened, by the bot or a member. */
  dmCreate: On<wit.Channel>;
  /** (`dms`) The bot closed a DM: its channel id. */
  dmDelete: On<string>;
  /** (`voice`) A member joined or left a voice channel, or (un)muted or (un)deafened. */
  voiceStateUpdate: On<wit.VoiceStateChange>;
  /** (`invites`, only with `MANAGE_INVITES`) An invitation was created; never its link. */
  inviteCreate: On<wit.Invite>;
  /** (`invites`) Someone joined, or asked to, through an invitation. */
  inviteUse: On<wit.InviteUse>;
  /** An event without a typed form: its type and JSON body. (`raw`) */
  raw: On<{ kind: string; json: string }>;
  /** A timer from `bot.timers` fired. */
  timer: (timer: { id: number; tag: string }) => Maybe<void>;
  /** Voice: anything from the bot's stay or player (the WIT event). */
  voiceEvent: (event: import('./wit.js').voiceTypes.VoiceEvent) => Maybe<void>;
  trackStart: (title: string | undefined) => Maybe<void>;
  trackEnd: (title: string | undefined) => Maybe<void>;
  /** A track could not be read (the text names no URL). */
  trackError: (error: string) => Maybe<void>;
  voiceMemberJoin: (memberId: string) => Maybe<void>;
  voiceMemberLeave: (memberId: string) => Maybe<void>;
  /** The bot's voice stay ended (left, moved, disconnected). */
  voiceEnd: (reason: string | undefined) => Maybe<void>;
  /** The last track played out with nothing queued (not after `stop` or `leave`). */
  queueEnd: () => Maybe<void>;
  /** The `audio` stream's buffer fell below its low-water mark: write more (ms still buffered). */
  audioLow: (bufferedMs: number) => Maybe<void>;
  /** The `audio` stream closed (drained, closed at once, or the voice stay ended). */
  audioClose: () => Maybe<void>;
  /** A handler threw or rejected. */
  error: (error: Error) => Maybe<void>;
}

const msg = (e: wit.MessageEvent): EventMessage => Object.assign(message(e.message), { isDM: e.isDm });
const edited = (e: wit.MessageUpdate): EventMessageUpdate => Object.assign(msg(e), { before: e.before });

/** Emits the `BotEvents` form of a WIT event. */
export function emitEvent(bot: Bot, e: wit.Event, ctx: EventContext): void {
  switch (e.tag) {
    case 'ready': return bot.emit('ready', e.val, ctx);
    case 'message-created': return bot.emit('messageCreate', msg(e.val), ctx);
    case 'message-updated': return bot.emit('messageUpdate', edited(e.val), ctx);
    case 'message-deleted': return bot.emit('messageDelete', e.val, ctx);
    case 'messages-bulk-deleted': return bot.emit('messageDeleteBulk', e.val, ctx);
    case 'reaction-added': return bot.emit('messageReactionAdd', e.val, ctx);
    case 'reaction-removed': return bot.emit('messageReactionRemove', e.val, ctx);
    case 'member-joined': return bot.emit('memberAdd', member(e.val), ctx);
    case 'member-updated': return bot.emit('memberUpdate', member(e.val), ctx);
    case 'member-left': return bot.emit('memberRemove', e.val, ctx);
    case 'member-removed': return bot.emit('removed', e.val, ctx);
    case 'member-roles-updated': return bot.emit('memberRolesUpdate', e.val, ctx);
    case 'member-timed-out': return bot.emit('memberTimeout', e.val, ctx);
    case 'member-banned': return bot.emit('memberBan', e.val, ctx);
    case 'member-unbanned': return bot.emit('memberUnban', e.val, ctx);
    case 'channel-created': return bot.emit('channelCreate', e.val, ctx);
    case 'channel-updated': return bot.emit('channelUpdate', e.val, ctx);
    case 'channel-deleted': return bot.emit('channelDelete', e.val, ctx);
    case 'role-created': return bot.emit('roleCreate', e.val, ctx);
    case 'role-updated': return bot.emit('roleUpdate', e.val, ctx);
    case 'role-deleted': return bot.emit('roleDelete', e.val, ctx);
    case 'typing-started': return bot.emit('typingStart', e.val, ctx);
    case 'presence-updated': return bot.emit('presenceUpdate', e.val, ctx);
    case 'community-updated': return bot.emit('communityUpdate', e.val, ctx);
    case 'command-updated': return bot.emit('commandsUpdate', e.val, ctx);
    case 'dm-created': return bot.emit('dmCreate', e.val, ctx);
    case 'dm-closed': return bot.emit('dmDelete', e.val, ctx);
    case 'voice-state-updated': return bot.emit('voiceStateUpdate', e.val, ctx);
    case 'invite-created': return bot.emit('inviteCreate', e.val, ctx);
    case 'invite-used': return bot.emit('inviteUse', e.val, ctx);
    case 'other': return bot.emit('raw', e.val, ctx);
    default: e satisfies never; // every WIT case has a branch above
  }
}

/** Emits a voice event as `voiceEvent` and its specific name. */
export function emitVoiceEvent(bot: Bot, e: import('./wit.js').voiceTypes.VoiceEvent): void {
  bot.emit('voiceEvent', e);
  switch (e.tag) {
    case 'track-start': return bot.emit('trackStart', e.val);
    case 'track-end': return bot.emit('trackEnd', e.val);
    case 'track-error': return bot.emit('trackError', e.val);
    case 'member-joined': return bot.emit('voiceMemberJoin', e.val);
    case 'member-left': return bot.emit('voiceMemberLeave', e.val);
    case 'ended': return bot.emit('voiceEnd', e.val);
    case 'queue-ended': return bot.emit('queueEnd');
    case 'audio-low': return bot.emit('audioLow', e.val);
    case 'audio-closed': return bot.emit('audioClose');
  }
}
