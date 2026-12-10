//! [`Permissions`]: the protocol's permission bitfield as a typed set (Zaun permissions.md §1).
//!
//! The WIT carries permissions as a plain `u64` (`app_permissions`, a role's `permissions`, a
//! review item's `author_permissions`); this type names the bits, prints them, parses them
//! and does the set arithmetic, so a bot never writes `1 << 18` by hand:
//!
//! ```
//! use zaun_bot::Permissions;
//!
//! let moderator = Permissions::MANAGE_MESSAGES | Permissions::TIMEOUT_MEMBERS;
//! assert!(moderator.contains(Permissions::MANAGE_MESSAGES));
//! assert_eq!(moderator.to_string(), "TIMEOUT_MEMBERS | MANAGE_MESSAGES");
//! assert_eq!("262144".parse::<Permissions>(), Ok(Permissions::MANAGE_MESSAGES));
//! assert_eq!(moderator.missing(Permissions::BAN_MEMBERS), Permissions::BAN_MEMBERS);
//! ```
//!
//! The host is always the authority: these helpers only explain or pre-check what it decides.

mod bits;
mod ops;
mod roles;
mod text;

pub use roles::{EVERYONE_ROLE_ID, outranks, top_position};
pub use text::ParsePermissionsError;

/// A set of permission bits. Unknown bits (from a newer host) are kept as they are and never
/// dropped, as the protocol asks (permissions.md §1.2); [`Permissions::known`] masks them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PartialOrd, Ord)]
pub struct Permissions(u64);

impl Permissions {
    /// No permission.
    pub const NONE: Self = Self(0);

    /// The raw bits, as the WIT carries them.
    #[must_use]
    pub const fn bits(self) -> u64 {
        self.0
    }

    /// From raw bits, unknown ones kept.
    #[must_use]
    pub const fn from_bits(bits: u64) -> Self {
        Self(bits)
    }

    /// Whether no bit is set.
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// Whether every bit of `other` is set.
    #[must_use]
    pub const fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }

    /// Whether at least one bit of `other` is set.
    #[must_use]
    pub const fn intersects(self, other: Self) -> bool {
        self.0 & other.0 != 0
    }

    /// Both sets together.
    #[must_use]
    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    /// The bits in both sets.
    #[must_use]
    pub const fn intersection(self, other: Self) -> Self {
        Self(self.0 & other.0)
    }

    /// The bits of `self` that are not in `other`.
    #[must_use]
    pub const fn difference(self, other: Self) -> Self {
        Self(self.0 & !other.0)
    }

    /// The bits of `needed` this set lacks: empty when [`contains`](Self::contains) holds.
    #[must_use]
    pub const fn missing(self, needed: Self) -> Self {
        needed.difference(self)
    }

    /// Only the bits this SDK knows ([`Permissions::KNOWN`]).
    #[must_use]
    pub const fn known(self) -> Self {
        self.intersection(Self::KNOWN)
    }

    /// Adds the bits of `other`.
    pub const fn insert(&mut self, other: Self) {
        self.0 |= other.0;
    }

    /// Removes the bits of `other`.
    pub const fn remove(&mut self, other: Self) {
        self.0 &= !other.0;
    }

    /// Sets or clears the bits of `other`.
    pub const fn set(&mut self, other: Self, on: bool) {
        if on {
            self.insert(other);
        } else {
            self.remove(other);
        }
    }

    /// Each known bit that is set, with its protocol name (`"MANAGE_MESSAGES"`), lowest first.
    pub fn iter(self) -> impl Iterator<Item = (&'static str, Self)> {
        bits::TABLE
            .iter()
            .filter(move |(_, bit)| self.contains(*bit))
            .copied()
    }

    /// The bits set that this SDK has no name for.
    #[must_use]
    pub const fn unknown(self) -> Self {
        self.difference(Self::KNOWN)
    }

    /// The known bit named `name` (`"MANAGE_MESSAGES"`, case and `-`/`_`/space ignored, so
    /// `"manage messages"` works too).
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        let key = |s: &str| -> String {
            s.chars()
                .filter(|c| !matches!(c, '_' | '-' | ' '))
                .map(|c| c.to_ascii_uppercase())
                .collect()
        };
        let wanted = key(name);
        bits::TABLE
            .iter()
            .find(|(n, _)| key(n) == wanted)
            .map(|(_, bit)| *bit)
    }

    /// The protocol names of the known bits set (`["SEND_MESSAGES", "EMBED_LINKS"]`), as a
    /// manifest's `permissions` lists them.
    #[must_use]
    pub fn names(self) -> Vec<&'static str> {
        self.iter().map(|(name, _)| name).collect()
    }

    /// Plain words for the known bits set (`"Manage Messages, Ban Members"`), for messages to
    /// members ("I need Manage Messages here").
    #[must_use]
    pub fn describe(self) -> String {
        let words: Vec<String> = self
            .iter()
            .map(|(name, _)| text::title_case(name))
            .collect();
        words.join(", ")
    }
}
