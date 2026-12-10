/** The events a `Client` emits, and their arguments. */

import type { Collection } from '../collection.js';
import type { voiceTypes } from '../wit.js';
import type { Client } from './client.js';
import type { Interaction } from './interactions/index.js';
import type { Channel, DMChannel } from './structures/channels.js';
import type { Community } from './structures/community.js';
import type { GuildBan, Invite, Presence, Typing } from './structures/event-objects.js';
import type { GuildMember } from './structures/member.js';
import type { Message } from './structures/message.js';
import type { MessageReaction } from './structures/reaction.js';
import type { Role } from './structures/role.js';
import type { User } from './structures/user.js';
import type { AutoModerationActionExecution, AutoModerationRule } from './structures/automod.js';
import type { VoiceState } from './structures/voice-state.js';

/**
 * Listener arguments by event name. Community events arrive only when the manifest's `events`
 * names them or their group (`messages`, `reactions`, `members`, `channels`, `roles`, `typing`,
 * `presence`, `community`, `commands`, `dms`, `voice`, `invites`). An "old" object is the cached
 * copy from before the change, or a partial one when the bot had none.
 */
export interface ClientEvents {
  /** The bot's connection is up (`client.user` is set). Always the first event. */
  ready: [client: Client];
  /** The same as `ready`. */
  clientReady: [client: Client];
  /** The instance started, before its commands register; `client.config` is set. */
  init: [client: Client];
  /** The owner changed the configuration while the bot runs: every value. */
  config: [config: ReadonlyMap<string, string>, client: Client];
  /** Any interaction, after its command's handler ran. */
  interactionCreate: [interaction: Interaction];
  messageCreate: [message: Message];
  /** `oldMessage.content` is the text before the edit when the bot reads the message whole. */
  messageUpdate: [oldMessage: Message, newMessage: Message];
  messageDelete: [message: Message];
  messageDeleteBulk: [messages: Collection<string, Message>, channel: Channel];
  messageReactionAdd: [reaction: MessageReaction, user: User];
  messageReactionRemove: [reaction: MessageReaction, user: User];
  guildMemberAdd: [member: GuildMember];
  /** A name, custom status, roles or timeout change. */
  guildMemberUpdate: [oldMember: GuildMember, newMember: GuildMember];
  /** A member left, was kicked or banned. */
  guildMemberRemove: [member: GuildMember];
  /** Only to a bot holding `BAN_MEMBERS` or `VIEW_AUDIT_LOG`; `guildMemberRemove` follows. */
  guildBanAdd: [ban: GuildBan];
  guildBanRemove: [ban: GuildBan];
  /** The bot itself was removed (`kicked`, `banned`, …); it stops right after. */
  guildDelete: [community: Community, reason: string];
  guildUpdate: [old: { systemChannelId: string | null; defaultRateLimitPerUser: number }, community: Community];
  channelCreate: [channel: Channel];
  channelUpdate: [oldChannel: Channel, newChannel: Channel];
  /** Deleted, or the bot lost access. */
  channelDelete: [channel: Channel];
  roleCreate: [role: Role];
  roleUpdate: [oldRole: Role, newRole: Role];
  roleDelete: [role: Role];
  /** Once per member in the host's list of typers. */
  typingStart: [typing: Typing];
  presenceUpdate: [oldPresence: Presence | null, newPresence: Presence];
  voiceStateUpdate: [oldState: VoiceState, newState: VoiceState];
  /** Only with `MANAGE_INVITES`; never the link. */
  inviteCreate: [invite: Invite];
  /** Someone joined, or asked to, through an invitation. */
  inviteUse: [invite: Invite, user: User];
  /** A DM with the bot opened (capability `dms`). */
  dmCreate: [channel: DMChannel];
  /** The bot closed a DM. */
  dmDelete: [channel: DMChannel];
  /** An AutoMod rule matched (group `automod`, a bot that can view the alert channel; zaun:bot 1.1). */
  autoModerationActionExecution: [execution: AutoModerationActionExecution];
  /** A rule was made (group `automod`, `MANAGE_COMMUNITY`). */
  autoModerationRuleCreate: [rule: AutoModerationRule];
  /** A rule changed: the cached copy before, and the rule now. */
  autoModerationRuleUpdate: [oldRule: AutoModerationRule, newRule: AutoModerationRule];
  /** A cached rule was deleted. */
  autoModerationRuleDelete: [rule: AutoModerationRule];
  /** A bot's command list changed: its bot id. */
  commandsUpdate: [botId: string];
  /** An event this SDK has no typed form for: its wire type and JSON. */
  raw: [event: { kind: string; json: string }];
  /** A timer from `client.timers` fired. */
  timer: [timer: { id: number; tag: string }];
  /** The bot's own voice stay and player (see `client.voice`). */
  voiceEvent: [event: voiceTypes.VoiceEvent];
  trackStart: [title: string | undefined];
  trackEnd: [title: string | undefined];
  trackError: [error: string];
  voiceMemberJoin: [memberId: string];
  voiceMemberLeave: [memberId: string];
  voiceEnd: [reason: string | undefined];
  queueEnd: [];
  audioLow: [bufferedMs: number];
  audioClose: [];
  /** A listener or command handler threw or rejected. */
  error: [error: Error];
}

/** Event names as constants (`client.on(Events.MessageCreate, …)`). */
export const Events = {
  ClientReady: 'ready', InteractionCreate: 'interactionCreate', MessageCreate: 'messageCreate',
  MessageUpdate: 'messageUpdate', MessageDelete: 'messageDelete', MessageBulkDelete: 'messageDeleteBulk',
  MessageReactionAdd: 'messageReactionAdd', MessageReactionRemove: 'messageReactionRemove',
  GuildMemberAdd: 'guildMemberAdd', GuildMemberUpdate: 'guildMemberUpdate', GuildMemberRemove: 'guildMemberRemove',
  GuildBanAdd: 'guildBanAdd', GuildBanRemove: 'guildBanRemove', GuildDelete: 'guildDelete', GuildUpdate: 'guildUpdate',
  ChannelCreate: 'channelCreate', ChannelUpdate: 'channelUpdate', ChannelDelete: 'channelDelete',
  GuildRoleCreate: 'roleCreate', GuildRoleUpdate: 'roleUpdate', GuildRoleDelete: 'roleDelete',
  TypingStart: 'typingStart', PresenceUpdate: 'presenceUpdate', VoiceStateUpdate: 'voiceStateUpdate',
  InviteCreate: 'inviteCreate', AutoModerationActionExecution: 'autoModerationActionExecution',
  AutoModerationRuleCreate: 'autoModerationRuleCreate', AutoModerationRuleUpdate: 'autoModerationRuleUpdate',
  AutoModerationRuleDelete: 'autoModerationRuleDelete', Raw: 'raw', Error: 'error',
} as const satisfies Record<string, keyof ClientEvents>;
