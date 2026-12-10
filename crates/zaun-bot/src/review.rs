//! Pre-delivery review ([`Bot::on_review`](crate::Bot::on_review), capability `review`): the
//! host holds a member's post or edit until every review bot decides, and the sender sees
//! nothing but a send that takes a little longer, or fails with `BLOCKED` and the reason.
//!
//! The host reviews everyone, moderators and the owner included. Skipping someone is the
//! bot's own choice, from what the item says about its author:
//!
//! ```ignore
//! fn review(&mut self, _: &Context, item: ReviewItem) -> Verdict {
//!     if item.author_has(permissions::MANAGE_MESSAGES) {
//!         return Verdict::Allow;
//!     }
//!     if item.content.contains("badword") {
//!         return Verdict::block("Please keep it civil.");
//!     }
//!     Verdict::Allow
//! }
//! ```

pub use crate::types::{ReviewItem, ReviewKind, Verdict};

/// Permission bits a review bot commonly tests (permissions.md §1).
pub mod permissions {
    /// `ADMINISTRATOR`.
    pub const ADMINISTRATOR: u64 = 1 << 12;
    /// `MANAGE_MESSAGES`: the moderators of a channel.
    pub const MANAGE_MESSAGES: u64 = 1 << 18;
    /// `EMBED_LINKS`.
    pub const EMBED_LINKS: u64 = 1 << 20;
    /// `MENTION_EVERYONE`.
    pub const MENTION_EVERYONE: u64 = 1 << 22;
}

/// The longest reason the host keeps; it cuts longer ones.
pub const REASON_MAX: usize = 200;

impl ReviewItem {
    /// Whether the author holds every bit of `bits` in this channel.
    #[must_use]
    pub const fn author_has(&self, bits: u64) -> bool {
        self.author_permissions & bits == bits
    }

    /// Whether this is an edit (its old text is in `previous_content`).
    #[must_use]
    pub const fn is_edit(&self) -> bool {
        matches!(self.kind, ReviewKind::Edit)
    }
}

impl Verdict {
    /// Refuse it: the sender's send fails with `BLOCKED` and `reason`, which only the sender
    /// sees (at most [`REASON_MAX`] characters).
    #[must_use]
    pub fn block(reason: impl Into<String>) -> Self {
        Self::Block(reason.into())
    }

    /// Publish it, and report it to the moderators with `reason`, the bot as the reporter.
    #[must_use]
    pub fn flag(reason: impl Into<String>) -> Self {
        Self::Flag(reason.into())
    }
}
