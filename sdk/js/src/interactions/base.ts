/** The interaction classes' shared state and the answers every interaction can give. */

import type * as wit from 'zaun:bot/types@0.3.0';
import { call } from '../errors.js';
import { toBody, type MessagePayload } from '../message.js';
import type { ModalBuilder } from '../builders/modal.js';
import { interactions } from '../wit.js';
import { Member, member } from '../member.js';

/** Everything an interaction has, whatever its type (discord.js's `BaseInteraction`). */
export abstract class BaseInteraction {
  /** The interaction id. */
  readonly id: string;
  /** The bot's id in this community. */
  readonly botId: string;
  readonly channelId: string;
  /** Who triggered it: `interaction.member.send(...)` sends them a DM. */
  readonly member: Member;
  /** The bot's effective permissions in the channel. */
  readonly appPermissions: bigint;
  /** The invoker's locale (BCP 47), if their client sent one. */
  readonly locale: string | undefined;
  /** When the host received it, ms. */
  readonly createdTimestamp: number;
  /** The WIT interaction, for anything the classes do not expose. */
  readonly raw: wit.Interaction;
  /** Whether an initial response was sent. */
  replied = false;
  /** Whether the response was deferred. */
  deferred = false;

  constructor(raw: wit.Interaction) {
    this.raw = raw;
    this.id = raw.interactionId;
    this.botId = raw.botId;
    this.channelId = raw.channelId;
    this.member = member(raw.member);
    this.appPermissions = raw.appPermissions;
    this.locale = raw.locale;
    this.createdTimestamp = Number(raw.createdAt);
  }

  /** The invoker's member id (discord.js: `interaction.user.id`). */
  get userId(): string {
    return this.member.memberId;
  }

  /** Sends the initial response. Returns the created message id, if any. */
  protected sendResponse(response: wit.Response): string | undefined {
    const id = call(() => interactions.respond(this.id, response));
    this.replied = true;
    return id;
  }

  isChatInputCommand(): boolean { return false; }
  isContextMenuCommand(): boolean { return false; }
  isUserContextMenuCommand(): boolean { return false; }
  isMessageContextMenuCommand(): boolean { return false; }
  isCommand(): boolean { return this.isChatInputCommand() || this.isContextMenuCommand(); }
  isMessageComponent(): boolean { return false; }
  isButton(): boolean { return false; }
  isStringSelectMenu(): boolean { return false; }
  isUserSelectMenu(): boolean { return false; }
  isRoleSelectMenu(): boolean { return false; }
  isMentionableSelectMenu(): boolean { return false; }
  isChannelSelectMenu(): boolean { return false; }
  isAnySelectMenu(): boolean { return false; }
  isModalSubmit(): boolean { return false; }
  isAutocomplete(): boolean { return false; }
  isRepliable(): boolean { return !this.isAutocomplete(); }
}

/** Interactions that can be answered with messages (all but autocomplete). */
export abstract class RepliableInteraction extends BaseInteraction {
  /** Answers with a message in the channel (or only to the invoker with `ephemeral`). */
  reply(payload: MessagePayload): string | undefined {
    return this.sendResponse({ tag: 'message', val: toBody(payload) });
  }

  /** Shows "thinking…" and buys 15 minutes; finish with {@link editReply}. */
  deferReply(options: { ephemeral?: boolean } = {}): void {
    this.sendResponse({ tag: 'deferred-message', val: options.ephemeral ?? false });
    this.deferred = true;
  }

  /** Replaces the original response (ends a deferred reply). */
  editReply(payload: MessagePayload): void {
    call(() => interactions.editOriginal(this.id, toBody(payload)));
  }

  /** Deletes the original response. */
  deleteReply(): void {
    call(() => interactions.deleteOriginal(this.id));
  }

  /** Another message, within 15 minutes (at most 10). */
  followUp(payload: MessagePayload): string | undefined {
    return call(() => interactions.followup(this.id, toBody(payload)));
  }
}

/** Interactions that may open a modal (commands and components, not modal submits). */
export abstract class ModalCapableInteraction extends RepliableInteraction {
  /** Opens a modal for the invoker. */
  showModal(modal: ModalBuilder): void {
    this.sendResponse({ tag: 'modal', val: modal.toWit() });
  }
}
