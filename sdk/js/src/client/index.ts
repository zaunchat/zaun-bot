/**
 * The object layer: a `Client` whose events carry objects (`Message`, `GuildMember`, channels,
 * roles) that act on themselves, managers with a small cache, and `Promise`-returning calls.
 *
 * @module
 */

export { Client, type ClientOptions } from './client.js';
export { Events, type ClientEvents } from './events.js';
export { CommandRegistry, type ClientCommand, type CommandOptions, type InteractionFor, type Route } from './commands.js';
export { InteractionRoutes, type CustomIdMatch } from './routes.js';
export { Collection } from '../collection.js';
export { LimitedCollection } from './limited.js';
export { ZaunAPIError } from './request.js';
export { MessageFlags, type AttachmentPayload, type BaseMessageOptions, type MessageCreateOptions } from './payload.js';
export { User, ClientUser, ActivityType, type ActivityOptions } from './structures/user.js';
export { GuildMember } from './structures/member.js';
export { GuildMemberRoleManager, type RoleResolvable } from './structures/member-roles.js';
export { VoiceState } from './structures/voice-state.js';
export { Role } from './structures/role.js';
export {
  BaseChannel, GuildChannel, TextChannel, AnnouncementChannel, VoiceChannel, CategoryChannel, DMChannel, ChannelType,
  type Channel, type ChannelTypeValue, type ChannelEditOptions,
} from './structures/channels.js';
export { Message } from './structures/message.js';
export { Attachment } from './structures/attachment.js';
export { MessageReaction, ReactionManager, ReactionUserManager, type ReactionEmoji } from './structures/reaction.js';
export { Community, Guild, GuildAuditLogsEntry } from './structures/community.js';
export { GuildBan, Presence, Typing, type PresenceActivity } from './structures/event-objects.js';
export { GuildMemberManager, GuildBanManager, UserManager, type UserResolvable } from './managers/members.js';
export { MemberLookups, type MemberSummary } from './managers/member-cache.js';
export { GuildChannelManager, type ChannelCreateOptions, type ChannelResolvable } from './managers/channels.js';
export { RoleManager } from './managers/roles.js';
export { MessageManager, type FetchMessagesOptions, type MessagePin } from './managers/messages.js';
export {
  PermissionOverwriteManager, PermissionOverwrites, OverwriteType, applyOverwriteOptions,
  type OverwriteData, type OverwriteTarget, type PermissionOverwriteOptions,
} from './managers/overwrites.js';
export * from './interactions/index.js';
export { time, TimestampStyles, type TimestampStyle } from './time-format.js';
export { Invite, type InviteData, type InviteUse } from './structures/invite.js';
export { InviteManager, type InviteCreateOptions } from './managers/invites.js';
export { PresenceManager } from './managers/presences.js';
export { Expression, GuildEmoji, Sticker, ExpressionManager, type ExpressionCreateOptions } from './managers/expressions.js';
export { AutoModerationRule, AutoModerationRuleManager, AutoModerationActionExecution } from './structures/automod.js';
export type { HttpStream } from './storage.js';
