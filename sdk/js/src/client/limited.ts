/** A {@link Collection} that keeps at most `maxSize` entries, dropping the least recently set. */

import { Collection } from '../collection.js';

/**
 * A bounded cache. Setting a key moves it to the end; past `maxSize` the oldest
 * entry goes. `maxSize` 0 keeps nothing; `Infinity` keeps everything.
 */
export class LimitedCollection<K, V> extends Collection<K, V> {
  constructor(readonly maxSize: number = Infinity, entries?: Iterable<readonly [K, V]>) {
    super();
    for (const [k, v] of entries ?? []) this.set(k, v);
  }

  override set(key: K, value: V): this {
    if (this.maxSize <= 0) return this;
    super.delete(key);
    super.set(key, value);
    while (this.size > this.maxSize) {
      const oldest = this.firstKey();
      if (oldest === undefined) break;
      super.delete(oldest);
    }
    return this;
  }
}
