/**
 * Durations as members type them (`'10m'`, `'1h30m'`, `'2 days, 3 hours'`) and as bots write
 * them, and times as text. All in milliseconds, the protocol's unit.
 *
 * ```ts
 * parseDuration('1h30m');            // 5_400_000
 * formatDuration(5_400_000);         // '1h 30m'
 * describeDuration(5_400_000);       // '1 hour 30 minutes'
 * ago(Date.now() - 3 * 3_600_000);   // '3 hours ago'
 * ```
 */

import { plural } from './format.js';

const UNITS: [short: string, long: string, ms: number, words: string[]][] = [
  ['w', 'week', 604_800_000, ['w', 'wk', 'wks', 'week', 'weeks']],
  ['d', 'day', 86_400_000, ['d', 'day', 'days']],
  ['h', 'hour', 3_600_000, ['h', 'hr', 'hrs', 'hour', 'hours']],
  ['m', 'minute', 60_000, ['m', 'min', 'mins', 'minute', 'minutes']],
  ['s', 'second', 1000, ['s', 'sec', 'secs', 'second', 'seconds']],
];

/** Why a text is not a duration; `message` is a sentence to show the member. */
export class DurationError extends Error {
  constructor(
    /** `empty`, `missing-unit`, `unknown-unit`, `invalid`, `too-short` or `too-long`. */
    readonly kind: 'empty' | 'missing-unit' | 'unknown-unit' | 'invalid' | 'too-short' | 'too-long',
    message: string,
  ) {
    super(message);
    this.name = 'DurationError';
  }
}

/**
 * Parses a sequence of `<number><unit>` with optional spaces and commas, any case. Units: `s`,
 * `sec(s)`, `second(s)`, `m`, `min(s)`, `minute(s)`, `h`, `hr(s)`, `hour(s)`, `d`, `day(s)`, `w`,
 * `wk(s)`, `week(s)`. Throws a {@link DurationError}; `min`/`max` (ms) bound the result.
 */
export function parseDuration(text: string, bounds: { min?: number; max?: number } = {}): number {
  const t = text.trim().toLowerCase();
  if (!t) throw new DurationError('empty', 'Give a duration, like 10m, 2h or 1d.');
  let total = 0;
  const re = /[\s,]*(\d+)\s*([a-z]*)/y;
  let at = 0;
  while (at < t.length) {
    re.lastIndex = at;
    const m = re.exec(t);
    if (!m || m[0].length === 0) {
      if (/^[\s,]*$/.test(t.slice(at))) break;
      throw new DurationError('invalid', `\`${text.trim()}\` is not a duration: try 10m, 1h30m or 2d.`);
    }
    const [, num = '0', unit = ''] = m;
    if (!unit) throw new DurationError('missing-unit', `${num} what? Add a unit: ${num}m, ${num}h or ${num}d.`);
    const u = UNITS.find(([, , , words]) => words.includes(unit));
    if (!u) throw new DurationError('unknown-unit', `\`${unit}\` is not a unit: use s, m, h, d or w.`);
    total += Number(num) * u[2];
    at = re.lastIndex;
  }
  if (!Number.isSafeInteger(total)) throw new DurationError('too-long', 'That is too long to count.');
  if (bounds.min !== undefined && total < bounds.min) {
    throw new DurationError('too-short', `That is too short: at least ${describeDuration(bounds.min)}.`);
  }
  if (bounds.max !== undefined && total > bounds.max) {
    throw new DurationError('too-long', `That is too long: at most ${describeDuration(bounds.max)}.`);
  }
  return total;
}

function parts(ms: number): [number, string, string][] {
  let left = Math.max(0, Math.floor(ms / 1000)) * 1000;
  const out: [number, string, string][] = [];
  for (const [short, long, size] of UNITS) {
    const n = Math.floor(left / size);
    left -= n * size;
    if (n > 0) out.push([n, short, long]);
  }
  return out;
}

/** The compact, exact form a member could type back: `'1h 30m'`, `'2w 1d'`, `'0s'`. */
export function formatDuration(ms: number): string {
  return parts(ms).map(([n, s]) => `${n}${s}`).join(' ') || '0s';
}

/** Words, at most `maxUnits` of the largest units: `'1 hour 30 minutes'`; the rest is left out. */
export function describeDuration(ms: number, maxUnits = 2): string {
  return parts(ms).slice(0, Math.max(1, maxUnits)).map(([n, , long]) => plural(n, long, `${long}s`)).join(' ') || '0 seconds';
}

/** `ms` since the epoch as `'YYYY-MM-DD HH:MM UTC'`. */
export function utc(ms: number): string {
  return `${new Date(ms).toISOString().slice(0, 16).replace('T', ' ')} UTC`;
}

function largest(ms: number): string {
  const s = Math.floor(ms / 1000);
  const [n, unit] = s < 60 ? [s, 'second'] : s < 3600 ? [s / 60, 'minute'] : s < 86_400 ? [s / 3600, 'hour']
    : s < 5_184_000 ? [s / 86_400, 'day'] : s < 31_536_000 ? [s / 2_592_000, 'month'] : [s / 31_536_000, 'year'];
  return plural(Math.floor(n as number), unit as string, `${unit}s`);
}

/** How long ago `then` was: `'just now'` under a minute, else `'5 minutes ago'`, `'3 days ago'`. */
export function ago(then: number, now = Date.now()): string {
  const past = now - then;
  return past < 60_000 ? 'just now' : `${largest(past)} ago`;
}

/** How long until `then`: `'now'` when it has come, else `'in 30 seconds'`, `'in 2 hours'`. */
export function until(then: number, now = Date.now()): string {
  const left = then - now;
  return left < 1000 ? 'now' : `in ${largest(left)}`;
}
