/**
 * Messages as objects you can act on, like discord.js's `Message`: `message.reply(...)`,
 * `message.react(...)`, `message.pin()`. A `Message` keeps every field of the WIT record.
 */

import type * as wit from 'zaun:bot/types@1.0.0';
import { call } from './errors.js';
import { toBody, type MessagePayload } from './message.js';
import { MessageMentions } from './mention.js';
import * as w from './wit.js';

/** A channel message (discord.js's `Message`). */
export class Message implements wit.Message {
  readonly messageId: string;
  readonly channelId: string;
  readonly sequence: bigint;
  readonly authorId: string;
  readonly createdAt: bigint;
  readonly editedAt: bigint | undefined;
  /** Empty when the bot lacks `message_content` (unless it is mentioned). */
  readonly content: string;
  readonly embeds: wit.Embed[];
  readonly components: wit.Component[];
  readonly flags: number;
  readonly replyTo: string | undefined;
  /** Who it mentions, as the host honoured them (on an edit event: the new mentions, or none
   * when the edit left them unchanged). */
  readonly mentions: MessageMentions;
  readonly attachments: wit.Attachment[];
  readonly interaction: wit.InteractionMetadata | undefined;

  constructor(raw: wit.Message) {
    this.messageId = raw.messageId;
    this.channelId = raw.channelId;
    this.sequence = raw.sequence;
    this.authorId = raw.authorId;
    this.createdAt = raw.createdAt;
    this.editedAt = raw.editedAt;
    this.content = raw.content;
    this.embeds = raw.embeds;
    this.components = raw.components;
    this.flags = raw.flags;
    this.replyTo = raw.replyTo;
    this.mentions = raw.mentions instanceof MessageMentions ? raw.mentions : new MessageMentions(raw.mentions);
    this.attachments = raw.attachments;
    this.interaction = raw.interaction;
  }

  /** The message id (discord.js: `message.id`). */
  get id(): string {
    return this.messageId;
  }

  /** When it was posted, ms since the epoch. */
  get createdTimestamp(): number {
    return Number(this.createdAt);
  }

  /** Replies in the same channel; returns the reply's id. */
  reply(payload: MessagePayload): string {
    return call(() => w.messages.send(this.channelId, toBody(payload), this.messageId));
  }

  /** Edits it (the bot's own messages only). */
  edit(payload: MessagePayload): void {
    call(() => w.messages.edit(this.channelId, this.messageId, toBody(payload)));
  }

  /** Deletes it (the bot's own, or any with `MANAGE_MESSAGES`). */
  delete(): void {
    call(() => w.messages.delete(this.channelId, this.messageId));
  }

  /** Adds a reaction. */
  react(emoji: string): void {
    call(() => w.messages.react(this.channelId, this.messageId, emoji));
  }

  /** Removes the bot's own reaction. */
  unreact(emoji: string): void {
    call(() => w.messages.unreact(this.channelId, this.messageId, emoji));
  }

  /** Pins it (`PIN_MESSAGES`; at most 250 per channel). Pinning a pinned message changes nothing. */
  pin(): void {
    call(() => w.messages.pin(this.channelId, this.messageId));
  }

  /** Unpins it (`PIN_MESSAGES`). */
  unpin(): void {
    call(() => w.messages.unpin(this.channelId, this.messageId));
  }
}

/** Wraps a WIT message; `undefined` stays `undefined`. */
export function message(raw: wit.Message): Message;
export function message(raw: wit.Message | undefined): Message | undefined;
export function message(raw: wit.Message | undefined): Message | undefined {
  return raw === undefined ? undefined : raw instanceof Message ? raw : new Message(raw);
}
