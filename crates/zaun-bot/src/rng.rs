//! [`Rng`]: a small random number generator for dice, giveaways and shuffles.
//!
//! [`Rng::new`] seeds itself from the host's randomness (WASI `random`, through the standard
//! library), so two instances never repeat each other; [`Rng::seeded`] repeats the same
//! sequence for a seed, for tests and replays. Not for keys or secrets.
//!
//! ```
//! use zaun_bot::Rng;
//!
//! let mut rng = Rng::seeded(42);
//! let roll = rng.range(1, 6);
//! assert!((1..=6).contains(&roll));
//! let winner = rng.pick(&["ana", "bo", "cy"]);
//! assert!(winner.is_some());
//! assert_eq!(Rng::seeded(7).next_u64(), Rng::seeded(7).next_u64());
//! ```

use std::collections::hash_map::RandomState;
use std::hash::BuildHasher;

/// SplitMix64: fast, small state, good statistical quality for a bot's needs.
#[derive(Debug, Clone)]
pub struct Rng(u64);

impl Rng {
    /// A generator seeded from the host's randomness.
    #[must_use]
    pub fn new() -> Self {
        Self(RandomState::new().hash_one(0x5a75_6e00_u64))
    }

    /// A generator that yields the same numbers for the same `seed`.
    #[must_use]
    pub const fn seeded(seed: u64) -> Self {
        Self(seed)
    }

    /// The next 64 random bits.
    pub const fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// A uniform number in `0..n`, without modulo bias; 0 when `n` is 0.
    pub fn below(&mut self, n: u64) -> u64 {
        if n == 0 {
            return 0;
        }
        // Rejects the top partial range so every value is equally likely.
        let zone = u64::MAX - (u64::MAX % n);
        loop {
            let x = self.next_u64();
            if x < zone {
                return x % n;
            }
        }
    }

    /// A uniform number between `a` and `b`, both included, in either order.
    pub fn range(&mut self, a: i64, b: i64) -> i64 {
        let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
        let span = hi.abs_diff(lo);
        if span == u64::MAX {
            return lo.wrapping_add_unsigned(self.next_u64());
        }
        lo.wrapping_add_unsigned(self.below(span + 1))
    }

    /// `true` with probability `p` (clamped to 0–1).
    pub fn chance(&mut self, p: f64) -> bool {
        // 53 random bits make a uniform float in [0, 1).
        #[allow(clippy::cast_precision_loss)]
        let x = (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64;
        x < p.clamp(0.0, 1.0)
    }

    /// A random item of `items`; `None` when it is empty.
    pub fn pick<'a, T>(&mut self, items: &'a [T]) -> Option<&'a T> {
        let i = self.index(items.len())?;
        items.get(i)
    }

    /// Shuffles `items` in place (Fisher–Yates).
    pub fn shuffle<T>(&mut self, items: &mut [T]) {
        for i in (1..items.len()).rev() {
            if let Some(j) = self.index(i + 1) {
                items.swap(i, j);
            }
        }
    }

    /// Up to `k` distinct items of `items`, in random order (a giveaway's winners).
    pub fn sample<T: Clone>(&mut self, items: &[T], k: usize) -> Vec<T> {
        let mut all = items.to_vec();
        self.shuffle(&mut all);
        all.truncate(k);
        all
    }

    fn index(&mut self, len: usize) -> Option<usize> {
        if len == 0 {
            return None;
        }
        usize::try_from(self.below(len as u64)).ok()
    }
}

impl Default for Rng {
    fn default() -> Self {
        Self::new()
    }
}
