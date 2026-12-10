/** Channels that hold messages: `TextChannel`, `AnnouncementChannel` and `DMChannel`. */

import { Collection } from '../../collection.js';
import * as w from '../../wit.js';
import { request } from '../request.js';
import { bodyOf, type MessageCreateOptions } from '../payload.js';
import { MessageManager } from '../managers/messages.js';
import type { Client } from '../client.js';
import { BaseChannel, GuildChannel } from './channel-base.js';
import type { Message } from './message.js';
import type { User } from './user.js';

/** Sends in `channelId`; the message as sent (partial: the host returns only its id). */
export function sendIn(client: Client, channelId: string, payload: MessageCreateOptions, replyTo?: string): Promise<Message> {
  return request('messages.send', () => {
    const body = bodyOf(channelId, payload);
    return client._sentMessage(channelId, w.messages.send(channelId, body, replyTo), body, replyTo);
  });
}

/** A text channel. */
export class TextChannel extends GuildChannel {
  /** Its messages: `fetch`, `fetchPinned`, the cached ones. */
  readonly messages: MessageManager = new MessageManager(this);

  get topic(): string | null {
    return this.raw.topic ?? null;
  }

  /**
   * Posts a message (`SEND_MESSAGES`). Resolves with it as sent, `partial` (the host returns only
   * its id, so `sequence` and the host's own fields are unknown until fetched).
   */
  send(payload: MessageCreateOptions): Promise<Message> {
    return sendIn(this.client, this.id, payload);
  }

  /**
   * Deletes messages at once (`MANAGE_MESSAGES`): the `n` most recent, or the given ones (100 per
   * host call). Resolves with the ids deleted. Age does not matter.
   */
  async bulkDelete(messages: number | readonly (Message | string)[] | Collection<string, Message>, filter?: (m: Message) => boolean): Promise<Collection<string, Message | string>> {
    const out = new Collection<string, Message | string>();
    if (typeof messages === 'number') {
      for (const m of await this.messages.purge(messages, filter)) out.set(m, m);
      return out;
    }
    const all = messages instanceof Collection ? [...messages.values()] : messages;
    const ids = all.map((m) => (typeof m === 'string' ? m : m.id));
    for (let i = 0; i < ids.length; i += 100) {
      const done = await request('messages.bulkDelete', () => w.messages.bulkDelete(this.id, ids.slice(i, i + 100)));
      for (const id of done) {
        out.set(id, this.messages.cache.get(id) ?? id);
        this.client._forgetMessage(id);
      }
    }
    return out;
  }

  /** Sets the topic; `null` clears it. */
  setTopic(topic: string | null): Promise<this> {
    return this.edit({ topic });
  }

  /** Seconds between a member's messages (slowmode), 0–21 600. */
  setRateLimitPerUser(seconds: number): Promise<this> {
    return this.edit({ rateLimitPerUser: seconds });
  }

  /** Locks or unlocks it: locked, only members with `MANAGE_CHANNELS` may send. */
  setLocked(locked: boolean): Promise<this> {
    return this.edit({ locked });
  }
}

/** An announcement channel: a text channel `@everyone` cannot post in by default. */
export class AnnouncementChannel extends TextChannel {}

/** A direct-message channel with one member (capability `dms`). */
export class DMChannel extends BaseChannel {
  readonly messages: MessageManager = new MessageManager(this);

  /** The member on the other side. */
  get recipientId(): string | undefined {
    const me = this.client.user?.id;
    return this.raw.participants.find((p) => p !== me);
  }

  get recipient(): User | null {
    const id = this.recipientId;
    return id === undefined ? null : this.client.users._add(id);
  }

  send(payload: MessageCreateOptions): Promise<Message> {
    return sendIn(this.client, this.id, payload);
  }

  /** Closes the DM (hides it from the bot's list). */
  delete(): Promise<this> {
    return request('dms.close', () => {
      w.dms.close(this.id);
      this.client.channels.cache.delete(this.id);
      return this;
    });
  }
}
