//! Creating, editing and deleting channels, and their permission overrides ([`crate::raw::channels`],
//! zaun:bot 1.0). Each call is an ordinary command on the bot's member: it needs
//! `MANAGE_CHANNELS`, and `MANAGE_ROLES` for overrides, and an override may change only bits
//! the bot holds, for roles below its own and members below it (or itself).
//!
//! ```ignore
//! use zaun_bot::channel_admin::{EVERYONE, NewChannel, PermissionOverride, bits};
//!
//! // A private text channel for one member and the bot.
//! let talk = bits::VIEW_CHANNEL | bits::SEND_MESSAGES | bits::READ_MESSAGE_HISTORY;
//! let channel = NewChannel::text("ticket-0001")
//!     .parent(category)
//!     .overrides(vec![
//!         PermissionOverride::role(EVERYONE, 0, bits::VIEW_CHANNEL),
//!         PermissionOverride::member(&member, talk, 0),
//!         PermissionOverride::member(&me, talk, 0),
//!     ])
//!     .create()?;
//! ```

pub use crate::host::channels;
pub use crate::types::{ChannelEdit, NewChannel, OverrideTarget, PermissionOverride};

use crate::types::{Channel, HostError};

/// The `@everyone` role's id, a target for overrides that apply to every member.
pub const EVERYONE: &str = crate::permissions::EVERYONE_ROLE_ID;

/// Channel-scoped permission bits (permissions.md §1) as the numbers overrides take; the
/// same as [`Permissions`](crate::Permissions)'s.
pub mod bits {
    use crate::Permissions as P;

    /// `VIEW_CHANNEL`: see the channel and its messages as they arrive.
    pub const VIEW_CHANNEL: u64 = P::VIEW_CHANNEL.bits();
    /// `MANAGE_CHANNELS`: edit or delete the channel.
    pub const MANAGE_CHANNELS: u64 = P::MANAGE_CHANNELS.bits();
    /// `MANAGE_ROLES`: change the channel's overrides.
    pub const MANAGE_ROLES: u64 = P::MANAGE_ROLES.bits();
    /// `SEND_MESSAGES`.
    pub const SEND_MESSAGES: u64 = P::SEND_MESSAGES.bits();
    /// `READ_MESSAGE_HISTORY`: read messages sent before.
    pub const READ_MESSAGE_HISTORY: u64 = P::READ_MESSAGE_HISTORY.bits();
    /// `MANAGE_MESSAGES`: delete others' messages.
    pub const MANAGE_MESSAGES: u64 = P::MANAGE_MESSAGES.bits();
    /// `ATTACH_FILES`.
    pub const ATTACH_FILES: u64 = P::ATTACH_FILES.bits();
    /// `EMBED_LINKS`.
    pub const EMBED_LINKS: u64 = P::EMBED_LINKS.bits();
    /// `ADD_REACTIONS`.
    pub const ADD_REACTIONS: u64 = P::ADD_REACTIONS.bits();
    /// `MENTION_EVERYONE`.
    pub const MENTION_EVERYONE: u64 = P::MENTION_EVERYONE.bits();
}

impl PermissionOverride {
    /// An override for a role (`EVERYONE` for every member).
    #[must_use]
    pub fn role(role_id: &str, allow: u64, deny: u64) -> Self {
        Self {
            target: OverrideTarget::Role(role_id.to_owned()),
            allow,
            deny,
        }
    }

    /// An override for one member.
    #[must_use]
    pub fn member(member_id: &str, allow: u64, deny: u64) -> Self {
        Self {
            target: OverrideTarget::Member(member_id.to_owned()),
            allow,
            deny,
        }
    }
}

impl NewChannel {
    /// A text channel named `name` (1-100 characters), at the top level, last.
    #[must_use]
    pub fn text(name: impl Into<String>) -> Self {
        Self {
            kind: "text".to_owned(),
            name: name.into(),
            topic: None,
            parent_id: None,
            position: None,
            slowmode_s: None,
            overrides: None,
        }
    }

    /// A category named `name`.
    #[must_use]
    pub fn category(name: impl Into<String>) -> Self {
        Self {
            kind: "category".to_owned(),
            ..Self::text(name)
        }
    }

    /// In the category `parent_id`.
    #[must_use]
    pub fn parent(mut self, parent_id: impl Into<String>) -> Self {
        self.parent_id = Some(parent_id.into());
        self
    }

    /// With a topic.
    #[must_use]
    pub fn topic(mut self, topic: impl Into<String>) -> Self {
        self.topic = Some(topic.into());
        self
    }

    /// With its own overrides instead of its category's.
    #[must_use]
    pub fn overrides(mut self, overrides: Vec<PermissionOverride>) -> Self {
        self.overrides = Some(overrides);
        self
    }

    /// Creates it ([`crate::raw::channels::create`]).
    ///
    /// # Errors
    /// The host's refusal: `FORBIDDEN` without `MANAGE_CHANNELS` (or for an override the bot
    /// may not set), `NOT_FOUND` for a missing category or target, `CONFLICT` at the
    /// community's channel limit.
    pub fn create(&self) -> Result<Channel, HostError> {
        channels::create(self)
    }
}

impl ChannelEdit {
    /// An edit that changes nothing yet.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            name: None,
            topic: None,
            parent_id: None,
            slowmode_s: None,
            locked: None,
            sync_with_parent: None,
        }
    }

    /// Renames the channel.
    #[must_use]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Sets the topic; `None` clears it.
    #[must_use]
    pub fn topic(mut self, topic: Option<String>) -> Self {
        self.topic = Some(topic);
        self
    }

    /// Moves the channel into the category `parent_id`; `None` to the top level.
    #[must_use]
    pub fn parent(mut self, parent_id: Option<String>) -> Self {
        self.parent_id = Some(parent_id);
        self
    }

    /// Locks or unlocks the channel.
    #[must_use]
    pub const fn locked(mut self, locked: bool) -> Self {
        self.locked = Some(locked);
        self
    }

    /// Applies it to `channel_id` ([`crate::raw::channels::edit`]).
    ///
    /// # Errors
    /// The host's refusal.
    pub fn apply(&self, channel_id: &str) -> Result<Channel, HostError> {
        channels::edit(channel_id, self)
    }
}

impl Default for ChannelEdit {
    fn default() -> Self {
        Self::new()
    }
}
