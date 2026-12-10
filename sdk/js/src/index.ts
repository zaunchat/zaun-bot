/**
 * `@zaun/bot`: write Zaun bots in TypeScript. A bot is a WebAssembly component that runs inside
 * the community's own zaun-host, in a sandbox, with only the permissions it was granted.
 *
 * ```ts
 * import { Client, SlashCommandBuilder } from '@zaun/bot';
 *
 * const client = new Client();
 * client.commands.add(new SlashCommandBuilder().setName('ping').setDescription('Pong'),
 *   (interaction) => interaction.reply('pong'));
 * export default client;
 * ```
 *
 * The root exports the `Client` and its objects, the builders, and the helpers. The typed
 * wrappers over each host interface (`messages.send`, `roles.create`, …) are in `@zaun/bot/raw`.
 *
 * @packageDocumentation
 */

export * from './client/index.js';
export { ZaunError, ZaunValidationError } from './errors.js';
export { HttpError, type HttpResponse } from './api.js';
export type { HttpStreamHead, HttpInit } from './raw/http-stream.js';
export { Limits } from './limits.js';
export {
  PermissionFlagsBits, Permissions, hasPermission, EVERYONE_ROLE_ID, type PermissionName, type PermissionsResolvable,
} from './permissions.js';
export {
  MessageMentions, MentionLimits, userMention, memberMention, roleMention, everyoneMention, parseMentions, isId,
} from './mention.js';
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
export { Activity, type PresenceStatus } from './presence.js';
export type { AudioFormat, AudioStreamOptions } from './audio.js';
export type { LoopMode, TrackOptions, VoiceState as PlayerState } from './voice.js';
export { BAN_DELETE_SECONDS_MAX, type BanOptions } from './moderation.js';
export type { MessageOptions } from './message.js';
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
export type { wit } from './wit.js';
