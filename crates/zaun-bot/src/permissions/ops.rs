//! Operators and conversions: `a | b`, `a & b`, `a - b`, `!a`, `u64` both ways.

use core::ops::{BitAnd, BitAndAssign, BitOr, BitOrAssign, Not, Sub, SubAssign};

use super::Permissions;

impl BitOr for Permissions {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        self.union(rhs)
    }
}

impl BitOrAssign for Permissions {
    fn bitor_assign(&mut self, rhs: Self) {
        self.insert(rhs);
    }
}

impl BitAnd for Permissions {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self {
        self.intersection(rhs)
    }
}

impl BitAndAssign for Permissions {
    fn bitand_assign(&mut self, rhs: Self) {
        *self = self.intersection(rhs);
    }
}

impl Sub for Permissions {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        self.difference(rhs)
    }
}

impl SubAssign for Permissions {
    fn sub_assign(&mut self, rhs: Self) {
        self.remove(rhs);
    }
}

/// The known bits that are not set (unknown bits never appear in the complement).
impl Not for Permissions {
    type Output = Self;
    fn not(self) -> Self {
        Self::KNOWN.difference(self)
    }
}

impl From<u64> for Permissions {
    fn from(bits: u64) -> Self {
        Self::from_bits(bits)
    }
}

impl From<Permissions> for u64 {
    fn from(p: Permissions) -> Self {
        p.bits()
    }
}

impl FromIterator<Permissions> for Permissions {
    fn from_iter<I: IntoIterator<Item = Permissions>>(iter: I) -> Self {
        iter.into_iter().fold(Self::NONE, Self::union)
    }
}

impl Extend<Permissions> for Permissions {
    fn extend<I: IntoIterator<Item = Permissions>>(&mut self, iter: I) {
        for p in iter {
            self.insert(p);
        }
    }
}

impl PartialEq<u64> for Permissions {
    fn eq(&self, other: &u64) -> bool {
        self.bits() == *other
    }
}
