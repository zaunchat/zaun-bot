/**
 * The WIT's `option<option<T>>` edit fields, as jco maps them (`{ tag: 'none' }` keeps a field,
 * `{ tag: 'some', val: undefined }` clears it), from the plain form the wrappers take:
 * `undefined` keeps it, `null` clears it, a value sets it.
 */

/** jco's tagged option. */
export type Tagged<T> = { tag: 'none' } | { tag: 'some'; val: T | undefined };

/** `undefined` → keep, `null` → clear, a value → set. */
export function clearable<T>(v: T | null | undefined): Tagged<T> {
  if (v === undefined) return { tag: 'none' };
  return { tag: 'some', val: v === null ? undefined : v };
}
