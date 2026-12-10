/**
 * `@zaun/bot`: write Zaun bots in TypeScript. A bot is a WebAssembly component that runs inside
 * the community's own zaun-host, in a sandbox, with only the permissions it was granted.
 *
 * @packageDocumentation
 */

export { Bot, type Command, type CommandInteractionAny } from './bot.js';
export type { BotEvents } from './events.js';
export { EventContext, type EventMessage, type EventMessageUpdate, type Me } from './context.js';
export { dms } from './dms.js';
export { audit, type AuditQuery } from './audit.js';
export { channels, memberOverride, roleOverride } from './channels.js';
export { BULK_MAX, BAN_DELETE_SECONDS_MAX, type BanOptions } from './moderation.js';
export { Member, MemberRoles } from './member.js';
export { Message as BotMessage } from './message-object.js';
export {
  MessageMentions, MentionLimits, userMention, memberMention, roleMention, everyoneMention, parseMentions, isId,
} from './mention.js';
export { Activity, presence, type PresenceStatus } from './presence.js';
export { audio, type AudioFormat, type AudioStreamOptions } from './audio.js';
export { voice, type LoopMode, type TrackOptions, type VoiceState as PlayerState } from './voice.js';
export { messages, storage, timers, http, log, community, setCommands, HttpError, type HttpResponse, type PinnedMessage } from './api.js';
export { ZaunError, ZaunValidationError } from './errors.js';
// zaun:bot 1.1: thin wrappers over the new host interfaces.
export { roles, type NewRole, type RoleEdit } from './raw/roles.js';
export { voiceModeration } from './raw/voice-moderation.js';
export { automod } from './raw/automod.js';
export { invites } from './raw/invites.js';
export { attachments, reactions, search, type SearchQuery, type SearchPage } from './raw/content.js';
export {
  communitySettings, access, presences, expressions, type CommunityEdit, type ExpressionEdit,
} from './raw/community.js';
export type { HttpStreamHead, HttpInit } from './raw/http-stream.js';
export { Limits } from './limits.js';
export {
  PermissionFlagsBits, Permissions, hasPermission, EVERYONE_ROLE_ID, type PermissionName, type PermissionsResolvable,
} from './permissions.js';
export {
  channelMention, escapeMarkdown, bold, italic, underline, strikethrough, spoiler, subtext, inlineCode, codeBlock,
  quote, hyperlink, plural, truncate, fill, splitList, keyValues, parseMemberId, suggest, Colors,
} from './format.js';
export { parseDuration, formatDuration, describeDuration, DurationError, utc, ago, until } from './time.js';
export { Rng } from './rng.js';
export { makeCustomId, splitCustomId, CUSTOM_ID_SEPARATOR } from './custom-id.js';
export { Store, MemoryStorage, type StorageBackend } from './store.js';
export { Seen, SEEN_KEY, SEEN_KEPT, type SeenBackend } from './seen.js';
export { Scheduler, SCHEDULER_NAMESPACE, type TimerBackend, type Fired } from './scheduler.js';
export { Pages } from './pages.js';
export { UserError, errorSentence, type Guards } from './guards.js';
export { Verdict, authorHas, REASON_MAX, type ReviewItem, type ReviewHandler } from './review.js';
export { toBody, type MessageOptions, type MessagePayload } from './message.js';
export {
  SlashCommandBuilder, SlashCommandSubcommandBuilder, SlashCommandSubcommandGroupBuilder,
  ContextMenuCommandBuilder, ApplicationCommandType, ApplicationCommandOptionType, OptionBuilder,
  type CommandLike,
} from './builders/command.js';
export { EmbedBuilder, type EmbedData } from './builders/embed.js';
export {
  ButtonBuilder, ButtonStyle, StringSelectMenuBuilder, StringSelectMenuOptionBuilder,
  UserSelectMenuBuilder, RoleSelectMenuBuilder, MentionableSelectMenuBuilder,
  ChannelSelectMenuBuilder, ActionRowBuilder, type RowComponent,
} from './builders/components.js';
export {
  TextDisplayBuilder, ThumbnailBuilder, SectionBuilder, MediaGalleryBuilder, FileBuilder,
  SeparatorBuilder, SeparatorSpacingSize, ContainerBuilder, type MediaGalleryItem,
  type ContainerComponent, type TopLevelComponent,
} from './builders/layout.js';
export {
  ModalBuilder, LabelBuilder, TextInputBuilder, TextInputStyle, RadioGroupBuilder,
  CheckboxGroupBuilder, CheckboxBuilder, FileUploadBuilder, type LabelComponent,
} from './builders/modal.js';
export { ComponentType, interactionFromWit, type AutocompleteChoice } from './interactions/index.js';
export * from './client/index.js';
export type { wit } from './wit.js';
