//! A channel's permission overrides, edited bit by bit: allow some bits, deny others, let the
//! rest follow the roles. `MANAGE_ROLES` in the channel, and only bits the bot holds.
//!
//! ```ignore
//! use zaun_bot::Permissions as P;
//! use zaun_bot::channel_overrides::OverrideEdit;
//!
//! // Mute @everyone here, keeping whatever else the override said.
//! channel.edit_override(OverrideTarget::Role(EVERYONE.into()), OverrideEdit::new().deny(P::SEND_MESSAGES))?;
//! ```

use crate::Permissions;
use crate::host::channels;
use crate::types::{Channel, HostError, OverrideTarget, PermissionOverride};

/// Bits to allow, deny, or hand back to the roles, applied over an override's current bits.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct OverrideEdit {
    allow: Permissions,
    deny: Permissions,
    inherit: Permissions,
}

impl OverrideEdit {
    /// An edit that changes nothing yet.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            allow: Permissions::NONE,
            deny: Permissions::NONE,
            inherit: Permissions::NONE,
        }
    }

    /// Allows `bits` (and stops denying them).
    #[must_use]
    pub const fn allow(mut self, bits: Permissions) -> Self {
        self.allow = self.allow.union(bits);
        self
    }

    /// Denies `bits` (and stops allowing them).
    #[must_use]
    pub const fn deny(mut self, bits: Permissions) -> Self {
        self.deny = self.deny.union(bits);
        self
    }

    /// Neither allows nor denies `bits`: the member's roles decide.
    #[must_use]
    pub const fn inherit(mut self, bits: Permissions) -> Self {
        self.inherit = self.inherit.union(bits);
        self
    }

    /// `current`'s bits for `target` after this edit (pure: what
    /// [`Channel::edit_override`] sends). A later call to `allow` and `deny` of the same bit:
    /// deny wins.
    #[must_use]
    pub fn apply(
        &self,
        target: OverrideTarget,
        current: Option<&PermissionOverride>,
    ) -> PermissionOverride {
        let (allow, deny) = current.map_or((0, 0), |o| (o.allow, o.deny));
        let touched = self.allow.union(self.deny).union(self.inherit).bits();
        let allow = (allow & !touched) | self.allow.difference(self.deny).bits();
        let deny = (deny & !touched) | self.deny.bits();
        PermissionOverride {
            target,
            allow,
            deny,
        }
    }
}

fn same(a: &OverrideTarget, b: &OverrideTarget) -> bool {
    match (a, b) {
        (OverrideTarget::Role(x), OverrideTarget::Role(y))
        | (OverrideTarget::Member(x), OverrideTarget::Member(y)) => x == y,
        _ => false,
    }
}

impl Channel {
    /// The channel's own overrides, as stored (none when it follows its category).
    ///
    /// # Errors
    /// The host's refusal.
    pub fn overrides(&self) -> Result<Vec<PermissionOverride>, HostError> {
        channels::overrides(&self.channel_id)
    }

    /// Replaces `target`'s override with `o` (or sets it).
    ///
    /// # Errors
    /// The host's refusal.
    pub fn set_override(&self, o: PermissionOverride) -> Result<(), HostError> {
        channels::set_overrides(&self.channel_id, &[o], &[])
    }

    /// Changes `target`'s override bit by bit, keeping the bits `edit` does not name (reads
    /// the overrides, then sets the one). Returns the override as sent.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn edit_override(
        &self,
        target: OverrideTarget,
        edit: OverrideEdit,
    ) -> Result<PermissionOverride, HostError> {
        let now = self.overrides()?;
        let current = now.iter().find(|o| same(&o.target, &target));
        let next = edit.apply(target, current);
        self.set_override(next.clone())?;
        Ok(next)
    }

    /// Removes `target`'s override.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn remove_override(&self, target: OverrideTarget) -> Result<(), HostError> {
        channels::set_overrides(&self.channel_id, &[], &[target])
    }
}
