/**
 * Pre-delivery review (capability `review`): the host holds a member's post or edit until every
 * review bot decides, and the sender sees only a send that takes a little longer, or one that
 * fails with `BLOCKED` and the reason.
 *
 * The host reviews everyone, moderators and the owner included; skipping someone is the bot's
 * own choice, from what the item says about its author:
 *
 * ```ts
 * client.onReview((item) => {
 *   if (authorHas(item, PermissionFlagsBits.ManageMessages)) return Verdict.allow();
 *   if (item.content.includes('badword')) return Verdict.block('Please keep it civil.');
 *   return Verdict.allow();
 * });
 * ```
 */

import type * as wit from 'zaun:bot/types@1.1.0';
import { hasPermission } from './permissions.js';

/** A held post or edit. `kind` is `'post'` or `'edit'` (then `previousContent` is its old text). */
export type ReviewItem = wit.ReviewItem;

/** What the host does with it. */
export type Verdict = wit.Verdict;

/** The longest reason the host keeps; it cuts longer ones. */
export const REASON_MAX = 200;

/** The three verdicts. */
export const Verdict = {
  /** Publish it (when every review bot allows it). */
  allow: (): Verdict => ({ tag: 'allow' }),
  /** Refuse it: the sender's send fails with `BLOCKED` and `reason`, seen by the sender only. */
  block: (reason: string): Verdict => ({ tag: 'block', val: reason }),
  /** Publish it, and report it to the moderators with `reason`, the bot as the reporter. */
  flag: (reason: string): Verdict => ({ tag: 'flag', val: reason }),
} as const;

/** Whether the item's author holds every bit of `bits` in the channel. */
export function authorHas(item: ReviewItem, bits: bigint): boolean {
  return hasPermission(item.authorPermissions, bits);
}

/**
 * A review handler. It must answer synchronously: the sender waits, and past the host's review
 * timeout (3 s by default) the community's `review_failure` decides instead.
 */
export type ReviewHandler = (item: ReviewItem) => Verdict;
