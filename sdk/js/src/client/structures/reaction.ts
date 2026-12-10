/** `MessageReaction`: one member's reaction. */

import * as w from '../../wit.js';
import { ZaunValidationError } from '../../errors.js';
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

/**
 * A reaction on a message. Zaun's events name one member's reaction, not a count: `count` is
 * `null`, and `user` is who reacted.
 */
export class MessageReaction {
  readonly emoji: ReactionEmoji;
  readonly count = null;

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

  /** Removes the bot's own reaction (a bot cannot remove others' in zaun:bot 1.0). */
  remove(): Promise<MessageReaction> {
    if (this.userId !== undefined && !this.me) {
      return Promise.reject(new ZaunValidationError('reaction', "a bot can remove only its own reactions"));
    }
    return request('messages.unreact', () => (w.messages.unreact(this.message.channelId, this.message.id, this.emoji.name), this));
  }
}
