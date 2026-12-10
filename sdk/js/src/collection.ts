/**
 * `Collection`: a `Map` with helpers (`find`, `filter`, `map`, `first`, …). Managers keep
 * their caches in one, and `fetch()` of many returns one.
 *
 * ```ts
 * const bots = community.members.cache.filter((m) => m.user.bot);
 * bots.first()?.displayName;
 * bots.map((m) => m.id);
 * ```
 */
export class Collection<K, V> extends Map<K, V> {
  /** The first value (insertion order), or the first `n`. */
  first(): V | undefined;
  first(n: number): V[];
  first(n?: number): V | V[] | undefined {
    if (n === undefined) return this.values().next().value;
    return [...this.values()].slice(0, Math.max(0, n));
  }

  /** The last value, or the last `n`. */
  last(): V | undefined;
  last(n: number): V[];
  last(n?: number): V | V[] | undefined {
    const all = [...this.values()];
    return n === undefined ? all.at(-1) : n <= 0 ? [] : all.slice(-n);
  }

  /** The first key, or the first `n`. */
  firstKey(): K | undefined {
    return this.keys().next().value;
  }

  /** The last key. */
  lastKey(): K | undefined {
    return [...this.keys()].at(-1);
  }

  /** The value at `index` (negative counts from the end). */
  at(index: number): V | undefined {
    return [...this.values()].at(index);
  }

  /** The key at `index`. */
  keyAt(index: number): K | undefined {
    return [...this.keys()].at(index);
  }

  /** A random value (or `undefined` when empty). Not for anything that needs fairness: see `Rng`. */
  random(): V | undefined {
    const all = [...this.values()];
    return all[Math.floor(Math.random() * all.length)];
  }

  /** The first value `fn` accepts. */
  find(fn: (value: V, key: K, collection: this) => unknown): V | undefined {
    for (const [k, v] of this) if (fn(v, k, this)) return v;
    return undefined;
  }

  /** The key of the first value `fn` accepts. */
  findKey(fn: (value: V, key: K, collection: this) => unknown): K | undefined {
    for (const [k, v] of this) if (fn(v, k, this)) return k;
    return undefined;
  }

  /** The entries `fn` accepts, as a new collection. */
  filter<V2 extends V>(fn: (value: V, key: K, collection: this) => value is V2): Collection<K, V2>;
  filter(fn: (value: V, key: K, collection: this) => unknown): Collection<K, V>;
  filter(fn: (value: V, key: K, collection: this) => unknown): Collection<K, V> {
    const out = new Collection<K, V>();
    for (const [k, v] of this) if (fn(v, k, this)) out.set(k, v);
    return out;
  }

  /** `[accepted, rejected]`. */
  partition(fn: (value: V, key: K, collection: this) => unknown): [Collection<K, V>, Collection<K, V>] {
    const yes = new Collection<K, V>();
    const no = new Collection<K, V>();
    for (const [k, v] of this) (fn(v, k, this) ? yes : no).set(k, v);
    return [yes, no];
  }

  /** The values mapped, as an array. */
  map<T>(fn: (value: V, key: K, collection: this) => T): T[] {
    const out: T[] = [];
    for (const [k, v] of this) out.push(fn(v, k, this));
    return out;
  }

  /** The values mapped, as a collection under the same keys. */
  mapValues<T>(fn: (value: V, key: K, collection: this) => T): Collection<K, T> {
    const out = new Collection<K, T>();
    for (const [k, v] of this) out.set(k, fn(v, k, this));
    return out;
  }

  /** Whether `fn` accepts at least one value. */
  some(fn: (value: V, key: K, collection: this) => unknown): boolean {
    for (const [k, v] of this) if (fn(v, k, this)) return true;
    return false;
  }

  /** Whether `fn` accepts every value. */
  every(fn: (value: V, key: K, collection: this) => unknown): boolean {
    for (const [k, v] of this) if (!fn(v, k, this)) return false;
    return true;
  }

  /** Folds the values, as `Array.prototype.reduce`. */
  reduce<T>(fn: (acc: T, value: V, key: K, collection: this) => T, initial: T): T {
    let acc = initial;
    for (const [k, v] of this) acc = fn(acc, v, k, this);
    return acc;
  }

  /** Removes the entries `fn` accepts; returns how many. */
  sweep(fn: (value: V, key: K, collection: this) => unknown): number {
    let n = 0;
    for (const [k, v] of this) if (fn(v, k, this) && this.delete(k)) n += 1;
    return n;
  }

  /** Whether every key is present. */
  hasAll(...keys: K[]): boolean {
    return keys.every((k) => this.has(k));
  }

  /** Whether at least one key is present. */
  hasAny(...keys: K[]): boolean {
    return keys.some((k) => this.has(k));
  }

  /** The value of `key`, set to `make(key)` first when absent. */
  ensure(key: K, make: (key: K, collection: this) => V): V {
    if (!this.has(key)) this.set(key, make(key, this));
    return this.get(key) as V;
  }

  /** A shallow copy. */
  clone(): Collection<K, V> {
    return new Collection(this);
  }

  /** This and `others` merged (later ones win). */
  concat(...others: ReadonlyMap<K, V>[]): Collection<K, V> {
    const out = this.clone();
    for (const o of others) for (const [k, v] of o) out.set(k, v);
    return out;
  }

  /** Sorted in place (values compared; by default as strings), and returned. */
  sort(compare: (a: V, b: V, ka: K, kb: K) => number = (a, b) => String(a).localeCompare(String(b))): this {
    const all = [...this].sort(([ka, a], [kb, b]) => compare(a, b, ka, kb));
    this.clear();
    for (const [k, v] of all) this.set(k, v);
    return this;
  }

  /** A sorted copy. */
  toSorted(compare?: (a: V, b: V, ka: K, kb: K) => number): Collection<K, V> {
    return this.clone().sort(compare);
  }

  /** The values, as an array (what `JSON.stringify` writes). */
  toJSON(): V[] {
    return [...this.values()];
  }
}
