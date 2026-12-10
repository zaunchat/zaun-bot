/**
 * `Store`: the bot's storage with namespaces, JSON values and counters, over the raw `storage`
 * (which stays). It takes a stand-in for tests ({@link MemoryStorage}).
 *
 * ```ts
 * const polls = new Store('polls');           // keys 'polls:…'
 * polls.set('p1', { question: 'Tea?', yes: [] });
 * polls.update('p1', (p) => p.yes.push(id), { question: '', yes: [] as string[] });
 * polls.incr('made');                          // 1, 2, …
 * polls.keys();                                // ['made', 'p1']
 * ```
 */

import { storage as hostStorage } from './api.js';

/** The storage calls a {@link Store} makes (the host's `storage` has this shape). */
export interface StorageBackend {
  getString(key: string): string | null;
  setString(key: string, value: string): void;
  delete(key: string): void;
  keys(prefix?: string, options?: { after?: string; limit?: number }): string[];
}

/** An in-memory {@link StorageBackend}, for tests without a host. */
export class MemoryStorage implements StorageBackend {
  readonly map = new Map<string, string>();
  getString(key: string): string | null { return this.map.get(key) ?? null; }
  setString(key: string, value: string): void { this.map.set(key, value); }
  delete(key: string): void { this.map.delete(key); }
  keys(prefix = '', options: { after?: string; limit?: number } = {}): string[] {
    const after = options.after;
    return [...this.map.keys()].filter((k) => k.startsWith(prefix) && (after === undefined || k > after)).sort()
      .slice(0, options.limit ?? 1000);
  }
}

const PAGE = 1000;

/** A namespace of the bot's storage (capability `storage_bytes`): keys are `'<name>:<key>'`. */
export class Store {
  private readonly prefix: string;

  constructor(name = '', private readonly backend: StorageBackend = hostStorage) {
    this.prefix = name ? `${name}:` : '';
  }

  /** A namespace inside this one: `new Store('polls').scope('votes')` keeps `'polls:votes:…'`. */
  scope(name: string): Store {
    return new Store(`${this.prefix}${name}`, this.backend);
  }

  /** The full key `key` is stored under. */
  key(key: string): string {
    return this.prefix + key;
  }

  /** The JSON value of `key`, or `fallback` (default `null`) when missing or unreadable. */
  get<T>(key: string): T | null;
  get<T>(key: string, fallback: T): T;
  get<T>(key: string, fallback: T | null = null): T | null {
    const s = this.backend.getString(this.key(key));
    if (s === null) return fallback;
    try {
      return JSON.parse(s) as T;
    } catch {
      return fallback;
    }
  }

  /** Stores `value` as JSON (bigints are not JSON: store them as strings). */
  set(key: string, value: unknown): void {
    this.backend.setString(this.key(key), JSON.stringify(value));
  }

  /** Loads `key` (or `fallback`), lets `f` change it, saves it; returns `f`'s result. */
  update<T, R>(key: string, f: (value: T) => R, fallback: T): R {
    const value = this.get<T>(key, fallback);
    const out = f(value);
    this.set(key, value);
    return out;
  }

  /** Deletes `key`. */
  delete(key: string): void {
    this.backend.delete(this.key(key));
  }

  /** Adds `by` to the counter `key` (0 when missing) and returns the new value. */
  incr(key: string, by = 1): number {
    const n = (Number(this.get<number>(key, 0)) || 0) + by;
    this.set(key, n);
    return n;
  }

  /** Every key of this namespace (without the prefix), in order, across pages. */
  keys(): string[] {
    const out: string[] = [];
    let after: string | undefined;
    for (;;) {
      const page = this.backend.keys(this.prefix, { after, limit: PAGE });
      out.push(...page.map((k) => k.slice(this.prefix.length)));
      if (page.length < PAGE) return out;
      after = page.at(-1);
    }
  }

  /** Every key and its JSON value. */
  entries<T>(): [string, T][] {
    return this.keys().flatMap((k) => {
      const v = this.get<T>(k);
      return v === null ? [] : [[k, v] as [string, T]];
    });
  }

  /** Deletes every key of this namespace; returns how many. */
  clear(): number {
    const keys = this.keys();
    keys.forEach((k) => this.delete(k));
    return keys.length;
  }
}
