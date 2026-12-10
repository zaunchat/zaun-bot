/**
 * `time(date, style)`: a moment as text. Zaun's markdown has no timestamp tag that each reader's
 * client shows in their own time zone, so the text is written once, when the message is made:
 * UTC for dates and times, words for `RelativeTime`.
 */

import { ago, until, utc } from '../time.js';

/** The styles `time` takes (one letter each). */
export const TimestampStyles = {
  ShortTime: 't', LongTime: 'T', ShortDate: 'd', LongDate: 'D', ShortDateTime: 'f', LongDateTime: 'F', RelativeTime: 'R',
} as const;
/** One of {@link TimestampStyles}' letters. */
export type TimestampStyle = (typeof TimestampStyles)[keyof typeof TimestampStyles];

const iso = (ms: number): string => new Date(ms).toISOString();

/**
 * `ms` since the epoch (a `Date`, or seconds when below 10¹¹) as text, as of `now`:
 * `'14:05 UTC'`, `'2026-12-10'`, `'2026-12-10 14:05 UTC'`, `'in 3 hours'`, `'5 minutes ago'`.
 */
export function time(date: Date | number = Date.now(), style: TimestampStyle = 'f', now = Date.now()): string {
  const t = typeof date === 'number' ? (date < 1e11 ? date * 1000 : date) : date.getTime();
  switch (style) {
    case 't': return `${iso(t).slice(11, 16)} UTC`;
    case 'T': return `${iso(t).slice(11, 19)} UTC`;
    case 'd': case 'D': return iso(t).slice(0, 10);
    case 'R': return t >= now ? until(t, now) : ago(t, now);
    default: return utc(t);
  }
}
