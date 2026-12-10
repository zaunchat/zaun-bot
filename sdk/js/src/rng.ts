/**
 * `Rng`: random numbers for dice, giveaways and shuffles. SplitMix64, the same generator as the
 * Rust SDK's `Rng`: a seed gives the same sequence in both. Not for keys or secrets.
 *
 * ```ts
 * const rng = new Rng();          // seeded from the host's randomness
 * rng.range(1, 6);                // a die roll
 * rng.pick(['ana', 'bo', 'cy']);  // a winner
 * Rng.seeded(42n).next();         // repeatable, for tests
 * ```
 */

const MASK = (1n << 64n) - 1n;

function randomSeed(): bigint {
  const c = (globalThis as { crypto?: { getRandomValues?: (a: Uint32Array) => Uint32Array } }).crypto;
  if (c?.getRandomValues) {
    const [a = 0, b = 0] = c.getRandomValues(new Uint32Array(2));
    return (BigInt(a) << 32n) | BigInt(b);
  }
  return BigInt(Math.floor(Math.random() * 2 ** 32)) << 32n | BigInt(Math.floor(Math.random() * 2 ** 32));
}

/** A SplitMix64 generator. */
export class Rng {
  private state: bigint;

  /** Seeded from the host's randomness (WASI `random`), or from `seed`. */
  constructor(seed?: bigint) {
    this.state = (seed ?? randomSeed()) & MASK;
  }

  /** The same numbers for the same seed. */
  static seeded(seed: bigint): Rng {
    return new Rng(seed);
  }

  /** The next 64 random bits. */
  next(): bigint {
    this.state = (this.state + 0x9e3779b97f4a7c15n) & MASK;
    let z = this.state;
    z = ((z ^ (z >> 30n)) * 0xbf58476d1ce4e5b9n) & MASK;
    z = ((z ^ (z >> 27n)) * 0x94d049bb133111ebn) & MASK;
    return z ^ (z >> 31n);
  }

  /** A uniform integer in `0..n` (`n` > 0), without modulo bias. */
  below(n: number): number {
    if (n <= 0) return 0;
    const big = BigInt(Math.floor(n));
    const zone = MASK - (MASK % big);
    for (;;) {
      const x = this.next();
      if (x < zone) return Number(x % big);
    }
  }

  /** A uniform integer between `a` and `b`, both included, in either order. */
  range(a: number, b: number): number {
    const [lo, hi] = a <= b ? [a, b] : [b, a];
    return lo + this.below(hi - lo + 1);
  }

  /** `true` with probability `p` (0–1). */
  chance(p: number): boolean {
    return Number(this.next() >> 11n) / 2 ** 53 < Math.min(1, Math.max(0, p));
  }

  /** A random item; `undefined` for an empty list. */
  pick<T>(items: readonly T[]): T | undefined {
    return items.length ? items[this.below(items.length)] : undefined;
  }

  /** Shuffles `items` in place (Fisher–Yates) and returns it. */
  shuffle<T>(items: T[]): T[] {
    for (let i = items.length - 1; i > 0; i--) {
      const j = this.below(i + 1);
      [items[i], items[j]] = [items[j] as T, items[i] as T];
    }
    return items;
  }

  /** Up to `k` distinct items in random order (a giveaway's winners). */
  sample<T>(items: readonly T[], k: number): T[] {
    return this.shuffle([...items]).slice(0, k);
  }
}
