/** `Message`: a channel message you can act on. */

import type * as wit from 'zaun:bot/types@1.2.0';
import { Collection } from '../../collection.js';
import { MessageMentions } from '../../mention.js';
import * as w from '../../wit.js';
import { request } from '../request.js';
import { bodyOf, type MessageCreateOptions } from '../payload.js';
import type { Client } from '../client.js';
import type { Community } from './community.js';
import type { GuildMember } from './member.js';
import { sendIn } from './text-channels.js';
import type { DMChannel, TextChannel } from './text-channels.js';
import type { User } from './user.js';
import { Attachment } from './attachment.js';
import { MessageReaction, ReactionManager } from './reaction.js';

/**
 * A message as the bot saw it. Content is empty when the bot lacks `message_content` (unless the
 * message names it or is in a DM with it).
 *
 * ```ts
 * client.on('messageCreate', async (message) => {
 *   if (message.author.bot) return;
 *   if (message.content === '!ping') await message.reply('pong');
 * });
 * ```
 */
export class Message {
  raw: wit.Message;
  /** Whether it is the bot's own message as sent (the host returned only its id) or known by id only. */
  partial: boolean;
  /** Whether it is in a direct message with the bot. */
  readonly isDM: boolean;

  constructor(readonly client: Client, data: wit.Message, options: { partial?: boolean; isDM?: boolean } = {}) {
    this.raw = data;
    this.partial = options.partial ?? false;
    this.isDM = options.isDM ?? false;
  }

  /** @internal Replaces the data with a newer record. */
  _patch(data: wit.Message): this {
    this.raw = data;
    this.partial = false;
    return this;
  }

  get id(): string { return this.raw.messageId; }
  get channelId(): string { return this.raw.channelId; }
  /** The channel's ordering number for it (0 for a partial message). `messages.fetch({ before })` uses it. */
  get sequence(): bigint { return this.raw.sequence; }
  get content(): string { return this.raw.content; }
  get embeds(): wit.Embed[] { return this.raw.embeds; }
  get components(): wit.Component[] { return this.raw.components; }
  /** Raw flag bits (`MessageFlags`). */
  get flags(): number { return this.raw.flags; }
  get createdTimestamp(): number { return Number(this.raw.createdAt); }
  get createdAt(): Date { return new Date(this.createdTimestamp); }
  get editedTimestamp(): number | null { return this.raw.editedAt === undefined ? null : Number(this.raw.editedAt); }
  get editedAt(): Date | null { const t = this.editedTimestamp; return t === null ? null : new Date(t); }
  /** The interaction that made it, for a bot's answer. */
  get interactionMetadata(): wit.InteractionMetadata | undefined { return this.raw.interaction; }

  /** Who it mentions, as the host honoured them. */
  get mentions(): MessageMentions { return new MessageMentions(this.raw.mentions); }

  /**
   * Whether it mentions the bot: by its member id, by `@everyone`, or by one of its roles (read
   * from the cache, or asked of the host when the message names roles; a refusal counts as no).
   */
  mentionsMe(): boolean {
    const me = this.client.user?.id;
    const m = this.raw.mentions;
    if (me === undefined) return false;
    if (m.everyone || m.members.includes(me)) return true;
    if (m.roles.length === 0) return false;
    try {
      const mine = this.client.community.members.cache.get(me)?.raw ?? w.community.getMember(me);
      return mine.roleIds.some((r) => m.roles.includes(r));
    } catch {
      return false;
    }
  }

  /** The message it replies to. */
  get reference(): { messageId: string; channelId: string } | null {
    return this.raw.replyTo === undefined ? null : { messageId: this.raw.replyTo, channelId: this.channelId };
  }

  /** Its files, by attachment id. */
  get attachments(): Collection<string, Attachment> {
    return new Collection(this.raw.attachments.map((a) => [a.attachmentId, new Attachment(a, this.channelId)]));
  }

  get author(): User { return this.client.users._add(this.raw.authorId); }

  /** The author's member, when cached (`null` otherwise, or in a DM). */
  get member(): GuildMember | null {
    return this.isDM ? null : this.client.community.members.cache.get(this.raw.authorId) ?? null;
  }

  /** The channel (cached, or partial: only its id). */
  get channel(): TextChannel | DMChannel {
    const c = this.client.channels.cache.get(this.channelId);
    if (c && 'send' in c) return c as TextChannel | DMChannel;
    return this.client.channels._partial(this.channelId, this.isDM ? 'dm' : 'text') as TextChannel | DMChannel;
  }

  get community(): Community | null { return this.isDM ? null : this.client.community; }
  get guild(): Community | null { return this.community; }
  inGuild(): boolean { return !this.isDM; }

  /** Replies in its channel; resolves with the reply as sent (partial). */
  reply(payload: MessageCreateOptions): Promise<Message> {
    return sendIn(this.client, this.channelId, payload, this.id);
  }

  /** Edits it (the bot's own only); resolves with it, its content and embeds as sent. */
  edit(payload: MessageCreateOptions): Promise<Message> {
    return request('messages.edit', () => {
      const body = bodyOf(this.channelId, payload);
      w.messages.edit(this.channelId, this.id, body);
      this.raw = { ...this.raw, content: body.content ?? this.raw.content, embeds: body.embeds, components: body.components };
      return this;
    });
  }

  /** Deletes it (the bot's own, or any with `MANAGE_MESSAGES`). */
  delete(): Promise<Message> {
    return request('messages.delete', () => {
      w.messages.delete(this.channelId, this.id);
      this.client._forgetMessage(this.id);
      return this;
    });
  }

  /** Adds the bot's reaction (a Unicode emoji). */
  react(emoji: string): Promise<MessageReaction> {
    return request('messages.react', () => {
      w.messages.react(this.channelId, this.id, emoji);
      return new MessageReaction(this.client, this, emoji, this.client.user?.id);
    });
  }

  /** Its reactions: `reactions.resolve('👍').users.fetch()`, `reactions.removeAll()`. */
  get reactions(): ReactionManager { return new ReactionManager(this); }

  /** Reads it again from the host (zaun:bot 1.1), completing a partial message. */
  fetch(): Promise<this> {
    return request('messages.get', () => this._patch(w.messages.get(this.channelId, this.id)));
  }

  /** The message it replies to, read from the host; `null` when it replies to none. */
  fetchReference(): Promise<Message | null> {
    const ref = this.raw.replyTo;
    if (ref === undefined) return Promise.resolve(null);
    return request('messages.get', () => new Message(this.client, w.messages.get(this.channelId, ref), { isDM: this.isDM }));
  }

  /** Pins it (`PIN_MESSAGES`; at most 250 per channel). */
  pin(): Promise<Message> {
    return request('messages.pin', () => (w.messages.pin(this.channelId, this.id), this));
  }

  /** Unpins it. */
  unpin(): Promise<Message> {
    return request('messages.unpin', () => (w.messages.unpin(this.channelId, this.id), this));
  }

  /** The content. */
  toString(): string {
    return this.content;
  }
}
