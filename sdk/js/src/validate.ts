/** Small checks shared by the builders; each throws {@link ZaunValidationError}. */

import { ZaunValidationError } from './errors.js';
import { Limits } from './limits.js';

/** Unicode scalar count (what the protocol limits count). */
export function scalars(s: string): number {
  let n = 0;
  for (const _ of s) n++;
  return n;
}

/** `min ≤ scalars(value) ≤ max`. */
export function text(field: string, value: string, min: number, max: number): string {
  const n = scalars(value);
  if (n < min || n > max) {
    throw new ZaunValidationError(field, `must be ${min}–${max} characters (is ${n})`);
  }
  return value;
}

/** A component or modal `custom_id`: 1–100 bytes. */
export function customId(field: string, value: string): string {
  const bytes = new TextEncoder().encode(value).length;
  if (bytes < 1 || bytes > Limits.customId) {
    throw new ZaunValidationError(field, `must be 1–${Limits.customId} bytes`);
  }
  return value;
}

/** A Unicode emoji: non-ASCII, ≤ 64 bytes, no whitespace. */
export function emoji(field: string, value: string): string {
  const bytes = new TextEncoder().encode(value).length;
  const ascii = [...value].every((c) => (c.codePointAt(0) ?? 0) < 128);
  if (bytes === 0 || bytes > 64 || ascii || /\s/u.test(value)) {
    throw new ZaunValidationError(field, 'must be a Unicode emoji');
  }
  return value;
}

/** An `https://` link with a host and no user name or password (spec §8.5). */
export function httpsUrl(field: string, value: string): string {
  let url: URL;
  try {
    url = new URL(value);
  } catch {
    throw new ZaunValidationError(field, 'is not a URL');
  }
  if (url.protocol !== 'https:' || !url.hostname || url.username || url.password) {
    throw new ZaunValidationError(field, 'must be an https:// link without credentials');
  }
  if (value.length > 2048) throw new ZaunValidationError(field, 'is longer than 2048 bytes');
  return value;
}

/** At most `max` entries. */
export function count(field: string, n: number, min: number, max: number): void {
  if (n < min || n > max) throw new ZaunValidationError(field, `needs ${min}–${max} entries (has ${n})`);
}

/** An integer in `[min, max]`. */
export function int(field: string, value: number, min: number, max: number): number {
  if (!Number.isInteger(value) || value < min || value > max) {
    throw new ZaunValidationError(field, `must be an integer ${min}–${max}`);
  }
  return value;
}

/** `0x000000`–`0xFFFFFF`, also from `#rrggbb`. */
export function color(field: string, value: number | string): number {
  const n = typeof value === 'string' ? Number.parseInt(value.replace(/^#/, ''), 16) : value;
  return int(field, n, 0, 0xffffff);
}

/**
 * The protocol's command and option name rule, `^[-_\p{Ll}\p{Lo}\p{N}]{1,32}$`, without Unicode
 * property escapes (the bot's JavaScript engine has no Unicode tables): `-`, `_`, digits,
 * lower-case letters, and letters without case (non-ASCII characters that are not upper case).
 */
export function commandName(field: string, name: string): string {
  const chars = [...name];
  const ok = chars.length >= 1 && chars.length <= 32 && chars.every((c) => {
    if (c === '-' || c === '_' || (c >= '0' && c <= '9')) return true;
    if (c >= 'a' && c <= 'z') return true;
    const code = c.codePointAt(0) ?? 0;
    return code > 0x7f && c === c.toLowerCase() && !/\s/.test(c);
  });
  if (!ok) throw new ZaunValidationError(field, 'must be 1–32 lower-case letters, digits, - or _');
  return name;
}
