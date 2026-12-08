/** Moderation: bans, bulk deletion and purging a channel's recent messages. */

import { call } from './errors.js';
import { Message, message } from './message-object.js';
import * as w from './wit.js';

/** The most ids one host bulk delete takes, and the most messages one history page holds. */
export const BULK_MAX = 100;
/** The most seconds of a banned member's messages a ban deletes (seven days). */
export const BAN_DELETE_SECONDS_MAX = 604_800;

/** How to ban: the moderator's reason, and how much of the member's recent history to delete. */
export interface BanOptions {
  reason?: string;
  /** Seconds back (≤ {@link BAN_DELETE_SECONDS_MAX}); none deleted when absent. */
  deleteMessageSeconds?: number;
}

/** Bans a member (`BAN_MEMBERS`, and above them in the hierarchy). */
export function ban(memberId: string, options: BanOptions = {}): void {
  call(() => w.community.ban(memberId, options.reason, options.deleteMessageSeconds));
}

/** Lifts a ban (`BAN_MEMBERS`, and above whoever banned them: a bot cannot lift its own bans). */
export function unban(memberId: string, reason?: string): void {
  call(() => w.community.unban(memberId, reason));
}

/**
 * Deletes messages of one channel (`MANAGE_MESSAGES`), {@link BULK_MAX} per host call. Ids that
 * name no live message are skipped. Returns the ids deleted.
 */
export function bulkDelete(channelId: string, messageIds: readonly string[]): string[] {
  const deleted: string[] = [];
  for (let i = 0; i < messageIds.length; i += BULK_MAX) {
    deleted.push(...call(() => w.messages.bulkDelete(channelId, messageIds.slice(i, i + BULK_MAX))));
  }
  return deleted;
}

/**
 * Deletes the `n` most recent messages of a channel that `filter` keeps (all by default): reads
 * history a page of {@link BULK_MAX} at a time, newest first, and bulk-deletes each page's
 * matches until `n` are gone or history ends. Returns the ids deleted. A filter that matches
 * little reads far back; bound it (by `createdAt`, say) when the channel is long.
 */
export function purge(channelId: string, n: number, filter: (m: Message) => boolean = () => true): string[] {
  const deleted: string[] = [];
  let before: bigint | undefined;
  while (deleted.length < n) {
    const page = call(() => w.messages.history(channelId, before, BULK_MAX)).map((m) => message(m));
    if (page.length === 0) break;
    page.sort((a, b) => (a.sequence < b.sequence ? 1 : a.sequence > b.sequence ? -1 : 0));
    before = page.at(-1)?.sequence;
    const ids = page.filter(filter).slice(0, n - deleted.length).map((m) => m.messageId);
    if (ids.length > 0) deleted.push(...bulkDelete(channelId, ids));
    if (page.length < BULK_MAX) break;
  }
  return deleted;
}
