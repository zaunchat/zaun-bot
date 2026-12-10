/** `channel.messages`. */

import type * as wit from 'zaun:bot/types@1.1.0';
import { Collection } from '../../collection.js';
import { ZaunValidationError } from '../../errors.js';
import * as w from '../../wit.js';
import { request } from '../request.js';
import type { BaseChannel } from '../structures/channel-base.js';
import { Message } from '../structures/message.js';

/** What `messages.fetch` takes. `before` is a message, its id (when cached) or its `sequence`. */
export interface FetchMessagesOptions {
  /** 1–100; 50 when absent. */
  limit?: number;
  before?: Message | string | bigint;
  /** Keep the messages in the client's cache (off by default: see `ClientOptions.cache.messages`). */
  cache?: boolean;
}

/** A pin and when it was made. */
export interface MessagePin {
  pinnedTimestamp: number;
  /** Who pinned it. */
  pinnedById: string;
  message: Message;
}

/** A channel's messages. `cache` holds those the bot saw in events; `fetch` reads history. */
export class MessageManager {
  constructor(readonly channel: BaseChannel) {}

  private get client() {
    return this.channel.client;
  }

  /** The cached messages of this channel. */
  get cache(): Collection<string, Message> {
    return this.client._messages.filter((m) => m.channelId === this.channel.id);
  }

  private wrap(raw: wit.Message, cache: boolean): Message {
    const m = new Message(this.client, raw, { isDM: this.channel.isDMBased() });
    if (cache) this.client._cacheMessage(m);
    return m;
  }

  private sequenceOf(before: FetchMessagesOptions['before']): bigint | undefined {
    if (before === undefined || typeof before === 'bigint') return before;
    const m = typeof before === 'string' ? this.client._messages.get(before) : before;
    if (!m || m.partial) {
      throw new ZaunValidationError('before', 'needs a message the bot read (with its sequence), or a sequence number');
    }
    return m.sequence;
  }

  /**
   * One message by id (zaun:bot 1.1), or up to `limit` messages before `before`, newest first (`READ_MESSAGE_HISTORY`). Content
   * follows `message_content`, as in events.
   */
  fetch(message: string, options?: { cache?: boolean }): Promise<Message>;
  fetch(options?: FetchMessagesOptions): Promise<Collection<string, Message>>;
  fetch(a: string | FetchMessagesOptions = {}, one: { cache?: boolean } = {}): Promise<Message | Collection<string, Message>> {
    if (typeof a === 'string') return request('messages.get', () => this.wrap(w.messages.get(this.channel.id, a), one.cache ?? false));
    const options = a;
    return request('messages.history', () => {
      const page = w.messages.history(this.channel.id, this.sequenceOf(options.before), options.limit ?? 50);
      page.sort((a, b) => (a.sequence < b.sequence ? 1 : a.sequence > b.sequence ? -1 : 0));
      return new Collection(page.map((m) => [m.messageId, this.wrap(m, options.cache ?? false)] as const));
    });
  }

  /** Pins, newest first, pinned before `before` (ms); an empty page is the end. */
  fetchPins(options: { before?: number; limit?: number } = {}): Promise<{ items: MessagePin[]; hasMore: boolean }> {
    const limit = options.limit ?? 50;
    return request('messages.pins', () => {
      const pins = w.messages.pins(this.channel.id, options.before === undefined ? undefined : BigInt(options.before), limit);
      const items = pins.map((p) => ({ pinnedTimestamp: Number(p.pinnedAt), pinnedById: p.pinnedBy, message: this.wrap(p.message, false) }));
      return { items, hasMore: pins.length === limit };
    });
  }

  /** Every pinned message (at most 250 a channel), newest pin first. */
  async fetchPinned(): Promise<Collection<string, Message>> {
    const out = new Collection<string, Message>();
    let before: number | undefined;
    for (;;) {
      const { items, hasMore } = await this.fetchPins({ before, limit: 50 });
      for (const p of items) out.set(p.message.id, p.message);
      if (!hasMore || items.length === 0) return out;
      before = items.at(-1)?.pinnedTimestamp;
    }
  }

  /** Deletes a message by id. */
  delete(message: Message | string): Promise<void> {
    const id = typeof message === 'string' ? message : message.id;
    return request('messages.delete', () => {
      w.messages.delete(this.channel.id, id);
      this.client._forgetMessage(id);
    });
  }

  /** Adds the bot's reaction to a message by id. */
  react(message: Message | string, emoji: string): Promise<void> {
    const id = typeof message === 'string' ? message : message.id;
    return request('messages.react', () => w.messages.react(this.channel.id, id, emoji));
  }

  /** Pins a message by id (`PIN_MESSAGES`). */
  pin(message: Message | string): Promise<void> {
    const id = typeof message === 'string' ? message : message.id;
    return request('messages.pin', () => w.messages.pin(this.channel.id, id));
  }

  /** Unpins a message by id. */
  unpin(message: Message | string): Promise<void> {
    const id = typeof message === 'string' ? message : message.id;
    return request('messages.unpin', () => w.messages.unpin(this.channel.id, id));
  }

  /**
   * Deletes the `n` most recent messages `filter` keeps (all by default), reading history a page of
   * 100 at a time; resolves with the ids deleted.
   */
  async purge(n: number, filter: (m: Message) => boolean = () => true): Promise<string[]> {
    const deleted: string[] = [];
    let before: bigint | undefined;
    while (deleted.length < n) {
      const page = [...(await this.fetch({ before, limit: 100 })).values()];
      if (page.length === 0) break;
      before = page.at(-1)?.sequence;
      const ids = page.filter(filter).slice(0, n - deleted.length).map((m) => m.id);
      if (ids.length) {
        const done = await request('messages.bulkDelete', () => w.messages.bulkDelete(this.channel.id, ids));
        for (const id of done) this.client._forgetMessage(id);
        deleted.push(...done);
      }
      if (page.length < 100) break;
    }
    return deleted;
  }
}
