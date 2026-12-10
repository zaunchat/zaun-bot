/**
 * Custom ids that carry state: `'vote:<poll>:<option>'`, a route name then arguments joined by
 * `:`. A component's custom id (1–100 bytes) is all the state a click brings back.
 *
 * ```ts
 * const id = makeCustomId('vote', pollId, 2);   // 'vote:<pollId>:2'
 * client.components.add('vote:', (i) => {
 *   const { args } = splitCustomId(i.customId);  // [pollId, '2']
 * });
 * ```
 */

import { ZaunValidationError } from './errors.js';
import { Limits } from './limits.js';

/** The separator between the name and each argument. */
export const CUSTOM_ID_SEPARATOR = ':';

/**
 * `name:arg1:arg2…`. Only the last argument may hold `:` (read it back with `rest`). Throws a
 * {@link ZaunValidationError} for an ambiguous separator or a length outside 1–100 bytes.
 */
export function makeCustomId(name: string, ...args: (string | number | bigint | boolean)[]): string {
  const parts = [name, ...args.map(String)];
  parts.slice(0, -1).forEach((p) => {
    if (p.includes(CUSTOM_ID_SEPARATOR)) throw new ZaunValidationError('custom_id', `part \`${p}\` holds \`:\``);
  });
  const id = parts.join(CUSTOM_ID_SEPARATOR);
  const bytes = new TextEncoder().encode(id).length;
  if (bytes < 1 || bytes > Limits.customId) throw new ZaunValidationError('custom_id', `is ${bytes} bytes (1-${Limits.customId})`);
  return id;
}

/** A custom id's name, its arguments, and everything after the name (`rest`). */
export function splitCustomId(customId: string): { name: string; args: string[]; rest: string } {
  const at = customId.indexOf(CUSTOM_ID_SEPARATOR);
  if (at < 0) return { name: customId, args: [], rest: '' };
  const rest = customId.slice(at + 1);
  return { name: customId.slice(0, at), args: rest.split(CUSTOM_ID_SEPARATOR), rest };
}
