/**
 * Attachment bytes, others' reactions and message search (zaun:bot 1.1). Each follows the
 * history rules a member's reads do.
 */

import { call } from '../errors.js';
import { Message, message } from '../message-object.js';
import * as w from '../wit.js';
import type { searchTypes as t } from '../wit.js';

/**
 * Attachment bytes of a message the bot may read (without `message_content`, only one that
 * concerns it). Relay-only files the host does not keep are `UNSUPPORTED` (`relay_only`).
 */
export const attachments = {
  /** The whole file, up to 16 MiB (`PAYLOAD_TOO_LARGE` beyond: use `read`). */
  download(channelId: string, attachmentId: string): Uint8Array {
    return call(() => w.attachments.download(channelId, attachmentId));
  },
  /** `length` (1 B–4 MiB) bytes from `offset`; fewer at the end, none past it. */
  read(channelId: string, attachmentId: string, offset: number | bigint, length: number): Uint8Array {
    return call(() => w.attachments.read(channelId, attachmentId, BigInt(offset), length));
  },
};

/** Who reacted, and removing others' reactions (`MANAGE_MESSAGES`). */
export const reactions = {
  /** `reaction.list`: member ids who reacted with `emoji`, up to `limit` (1–100, default 100). */
  list(channelId: string, messageId: string, emoji: string, options: { after?: string; limit?: number } = {}): string[] {
    return call(() => w.reactions.list(channelId, messageId, emoji, options.after, options.limit ?? 100));
  },
  /** `reaction.remove` of one member's reaction (never the owner's). */
  remove(channelId: string, messageId: string, emoji: string, memberId: string): void {
    call(() => w.reactions.remove(channelId, messageId, emoji, memberId));
  },
  /** `reaction.clear`: every reaction on the message, or every one with `emoji`. */
  clear(channelId: string, messageId: string, emoji?: string): void {
    call(() => w.reactions.clear(channelId, messageId, emoji));
  },
};

/** What `search.messages` matches; every list defaults to empty. */
export type SearchQuery = Partial<t.SearchQuery>;

/** A page of matches. */
export interface SearchPage extends Omit<t.SearchPage, 'messages'> {
  messages: Message[];
}

/** `message.search` (capability `message_content`), as a member searches. */
export const search = {
  /** One page of matches; pass `next` back as `cursor` with the same query for the next. */
  messages(query: SearchQuery): SearchPage {
    const page = call(() => w.search.messages({
      ...query, authorIds: query.authorIds ?? [], mentions: query.mentions ?? [],
      has: query.has ?? [], channelIds: query.channelIds ?? [],
    }));
    return { ...page, messages: page.messages.map((m) => message(m)) };
  },
};
