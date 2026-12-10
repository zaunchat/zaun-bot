/** `MessageReaction` and the managers for a message's reactions. */

import { Collection } from '../../collection.js';
import * as w from '../../wit.js';
import { request } from '../request.js';
import type { Client } from '../client.js';
import type { Message } from './message.js';
import type { User } from './user.js';

/** A Unicode emoji (Zaun reactions have no custom emoji ids). */
export interface ReactionEmoji {
  name: string;
  id: null;
  toString(): string;
}

/** Who reacted with one emoji (`reaction.users`). */
export class ReactionUserManager {
  constructor(readonly reaction: MessageReaction) {}

  /** Members who reacted, up to `limit` (1–100) after `after` (zaun:bot 1.1). */
  fetch(options: { limit?: number; after?: string } = {}): Promise<Collection<string, User>> {
    const r = this.reaction;
    return request('reactions.list', () => new Collection(
      w.reactions.list(r.message.channelId, r.message.id, r.emoji.name, options.after, options.limit ?? 100)
        .map((id) => [id, r.client.users._add(id)] as const)));
  }

  /** Removes one member's reaction: the bot's own by default, another's with `MANAGE_MESSAGES`. */
  remove(user?: User | string): Promise<MessageReaction> {
    const r = this.reaction;
    const id = user === undefined ? r.client.user?.id : typeof user === 'string' ? user : user.id;
    if (id === undefined || id === r.client.user?.id) {
      return request('messages.unreact', () => (w.messages.unreact(r.message.channelId, r.message.id, r.emoji.name), r));
    }
    return request('reactions.remove', () => (w.reactions.remove(r.message.channelId, r.message.id, r.emoji.name, id), r));
  }
}

/**
 * A reaction on a message. Zaun's events name one member's reaction, not a count: `count` is
 * `null`, `userId` is who reacted (in an event), and `users.fetch()` asks who else did.
 */
export class MessageReaction {
  readonly emoji: ReactionEmoji;
  readonly count = null;
  readonly users = new ReactionUserManager(this);

  constructor(readonly client: Client, readonly message: Message, emoji: string, readonly userId: string | undefined) {
    this.emoji = { name: emoji, id: null, toString: () => emoji };
  }

  /** Who reacted, when known. */
  get user(): User | null {
    return this.userId === undefined ? null : this.client.users._add(this.userId);
  }

  /** Whether it is the bot's own. */
  get me(): boolean {
    return this.userId !== undefined && this.userId === this.client.user?.id;
  }

  /** Removes every reaction with this emoji (`MANAGE_MESSAGES`; zaun:bot 1.1). */
  remove(): Promise<MessageReaction> {
    return request('reactions.clear', () => (w.reactions.clear(this.message.channelId, this.message.id, this.emoji.name), this));
  }
}

/** `message.reactions`. */
export class ReactionManager {
  constructor(readonly message: Message) {}

  /** The reaction with `emoji`, to read its users or remove it. */
  resolve(emoji: string): MessageReaction {
    return new MessageReaction(this.message.client, this.message, emoji, undefined);
  }

  /** Removes every reaction from the message (`MANAGE_MESSAGES`; zaun:bot 1.1). */
  removeAll(): Promise<Message> {
    const m = this.message;
    return request('reactions.clear', () => (w.reactions.clear(m.channelId, m.id, undefined), m));
  }
}
