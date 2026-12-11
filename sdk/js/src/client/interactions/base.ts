/** What every interaction has, and the answers. */

import type * as wit from 'zaun:bot/types@1.2.0';
import type { ModalBuilder } from '../../builders/modal.js';
import { Permissions } from '../../permissions.js';
import * as w from '../../wit.js';
import { request } from '../request.js';
import { bodyOf, MessageFlags, type MessageCreateOptions } from '../payload.js';
import type { Client } from '../client.js';
import type { Channel } from '../structures/channels.js';
import type { Community } from '../structures/community.js';
import type { GuildMember } from '../structures/member.js';
import type { Message } from '../structures/message.js';
import type { User } from '../structures/user.js';
import type * as I from './index.js';

/** Interaction kinds as numbers. */
export const InteractionType = { ApplicationCommand: 2, MessageComponent: 3, ApplicationCommandAutocomplete: 4, ModalSubmit: 5 } as const;

/** The initial answer: edit or delete it later. */
export class InteractionResponse {
  constructor(readonly interaction: RepliableInteraction, readonly messageId: string | undefined) {}
  /** The interaction id. */
  get id(): string { return this.interaction.id; }
  edit(payload: MessageCreateOptions): Promise<void> { return this.interaction.editReply(payload); }
  delete(): Promise<void> { return this.interaction.deleteReply(); }
}

/** Any interaction. Its `member` is the invoker, always filled in (with its voice channel). */
export abstract class BaseInteraction {
  abstract readonly type: (typeof InteractionType)[keyof typeof InteractionType];
  readonly id: string;
  /** The bot's id in this community. */
  readonly applicationId: string;
  readonly channelId: string;
  readonly member: GuildMember;
  /** The bot's effective permissions in the channel. */
  readonly appPermissions: Permissions;
  /** The invoker's locale (BCP 47), if their client sent one. */
  readonly locale: string | undefined;
  readonly createdTimestamp: number;
  /** Whether the first answer was a message, an update or a modal. */
  replied = false;
  /** Whether the first answer was a deferral. */
  deferred = false;
  /** Whether the answer is ephemeral (`null` before one). */
  ephemeral: boolean | null = null;

  constructor(readonly client: Client, readonly raw: wit.Interaction) {
    this.id = raw.interactionId;
    this.applicationId = raw.botId;
    this.channelId = raw.channelId;
    this.member = client.community.members._add(raw.member);
    this.appPermissions = new Permissions(raw.appPermissions);
    this.locale = raw.locale;
    this.createdTimestamp = Number(raw.createdAt);
  }

  get user(): User { return this.member.user; }
  get createdAt(): Date { return new Date(this.createdTimestamp); }
  get community(): Community { return this.client.community; }
  get guild(): Community { return this.client.community; }
  get guildId(): string { return this.client.community.id; }
  /** The channel (cached, or partial). */
  get channel(): Channel {
    return this.client.channels.cache.get(this.channelId) ?? this.client.channels._partial(this.channelId, 'text');
  }
  inGuild(): boolean { return true; }

  isCommand(): this is I.CommandInteraction { return false; }
  isChatInputCommand(): this is I.ChatInputCommandInteraction { return false; }
  isContextMenuCommand(): this is I.UserContextMenuCommandInteraction | I.MessageContextMenuCommandInteraction { return false; }
  isUserContextMenuCommand(): this is I.UserContextMenuCommandInteraction { return false; }
  isMessageContextMenuCommand(): this is I.MessageContextMenuCommandInteraction { return false; }
  isAutocomplete(): this is I.AutocompleteInteraction { return false; }
  isMessageComponent(): this is I.MessageComponentInteraction { return false; }
  isButton(): this is I.ButtonInteraction { return false; }
  isAnySelectMenu(): this is I.AnySelectMenuInteraction { return false; }
  isStringSelectMenu(): this is I.StringSelectMenuInteraction { return false; }
  isUserSelectMenu(): this is I.UserSelectMenuInteraction { return false; }
  isRoleSelectMenu(): this is I.RoleSelectMenuInteraction { return false; }
  isMentionableSelectMenu(): this is I.MentionableSelectMenuInteraction { return false; }
  isChannelSelectMenu(): this is I.ChannelSelectMenuInteraction { return false; }
  isModalSubmit(): this is I.ModalSubmitInteraction { return false; }
  isRepliable(): this is RepliableInteraction { return false; }
}

/** What `reply`, `editReply` and `followUp` take. */
export type InteractionReplyOptions = MessageCreateOptions;

/** Interactions answered with messages: every kind but autocomplete. */
export abstract class RepliableInteraction extends BaseInteraction {
  override isRepliable(): this is RepliableInteraction { return true; }

  /** @internal Sends the first answer. */
  protected respond(make: () => wit.Response, deferred = false): Promise<InteractionResponse> {
    return request('interactions.respond', () => {
      const response = make();
      const id = w.interactions.respond(this.id, response);
      if (deferred) this.deferred = true;
      else this.replied = true;
      this.ephemeral = response.tag === 'deferred-message' ? response.val
        : response.tag === 'message' || response.tag === 'update-message' ? (response.val.flags.ephemeral ?? false) : false;
      return new InteractionResponse(this, id);
    });
  }

  /** Answers with a message (`ephemeral: true`, or `flags: MessageFlags.Ephemeral`, for the invoker only). */
  reply(payload: InteractionReplyOptions): Promise<InteractionResponse> {
    return this.respond(() => ({ tag: 'message', val: bodyOf(this.channelId, payload) }));
  }

  /** Shows "thinking…" and buys 15 minutes; finish with {@link editReply}. */
  deferReply(options: { ephemeral?: boolean; flags?: number } = {}): Promise<InteractionResponse> {
    const ephemeral = options.ephemeral ?? ((options.flags ?? 0) & MessageFlags.Ephemeral) !== 0;
    return this.respond(() => ({ tag: 'deferred-message', val: ephemeral }), true);
  }

  /** Replaces the first answer (ends a deferred reply). */
  editReply(payload: InteractionReplyOptions): Promise<void> {
    return request('interactions.editOriginal', () => w.interactions.editOriginal(this.id, bodyOf(this.channelId, payload)));
  }

  /** Deletes the first answer. */
  deleteReply(): Promise<void> {
    return request('interactions.deleteOriginal', () => w.interactions.deleteOriginal(this.id));
  }

  /**
   * Another message, within 15 minutes (at most 10). Resolves with it as sent (partial), or `null`
   * when the host made no channel message (an ephemeral one).
   */
  followUp(payload: InteractionReplyOptions): Promise<Message | null> {
    return request('interactions.followup', () => {
      const body = bodyOf(this.channelId, payload);
      const id = w.interactions.followup(this.id, body);
      return id === undefined ? null : this.client._sentMessage(this.channelId, id, body);
    });
  }
}

/** Interactions that may open a modal: commands and components. */
export abstract class ModalCapableInteraction extends RepliableInteraction {
  /** Opens a modal (the first answer). Its submit arrives as a new `ModalSubmitInteraction`. */
  showModal(modal: ModalBuilder | wit.Modal): Promise<void> {
    return this.respond(() => ({ tag: 'modal', val: 'toWit' in modal ? modal.toWit() : modal })).then(() => undefined);
  }
}
