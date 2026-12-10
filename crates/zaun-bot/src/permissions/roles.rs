//! What a member's roles grant, and the permissions handlers already hold.

use super::Permissions;
use crate::types::{ReviewItem, Role};

/// The `@everyone` role's id: 16 zero bytes (permissions.md §2.1). Every member holds it.
pub const EVERYONE_ROLE_ID: &str = "AAAAAAAAAAAAAAAAAAAAAA";

impl Permissions {
    /// What `role_ids` grant at community level, from the community's `roles`
    /// ([`crate::raw::community::list_roles`]): `@everyone`'s bits, each held role's, and every
    /// known bit but [`MANAGE_BOTS`](Self::MANAGE_BOTS) for an `ADMINISTRATOR` (permissions.md
    /// §3 `base`).
    ///
    /// An estimate for showing or pre-checking, never a decision: a bot cannot see the owner
    /// (who holds every permission, often with no role), channel overrides, timeouts or
    /// lockdowns, and the host checks every command anyway. Where the host gives the real
    /// value, use it: `InteractionContext::app_permissions` (the bot's, in the channel) and
    /// `ReviewItem::author_permissions` (the author's). To keep members without a permission
    /// away from a command, set it on the command
    /// ([`CreateCommand::needs`](crate::CreateCommand::needs)): the host enforces that, owner
    /// and overrides included.
    #[must_use]
    pub fn from_roles(role_ids: &[String], roles: &[Role]) -> Self {
        let p: Self = roles
            .iter()
            .filter(|r| r.role_id == EVERYONE_ROLE_ID || role_ids.contains(&r.role_id))
            .map(|r| Self::from_bits(r.permissions))
            .collect();
        if p.contains(Self::ADMINISTRATOR) {
            return Self::KNOWN.difference(Self::OWNER_GRANTED)
                | p.intersection(Self::OWNER_GRANTED);
        }
        p.known()
    }
}

impl crate::InteractionContext {
    /// The bot's effective permissions in the interaction's channel, as the host computed
    /// them.
    #[must_use]
    pub const fn bot_permissions(&self) -> Permissions {
        Permissions::from_bits(self.app_permissions)
    }

    /// Whether the bot holds every bit of `needed` in this channel.
    #[must_use]
    pub const fn bot_has(&self, needed: Permissions) -> bool {
        self.bot_permissions().contains(needed)
    }
}

impl ReviewItem {
    /// The author's effective permissions in the channel, as the host computed them.
    #[must_use]
    pub const fn author_permission_set(&self) -> Permissions {
        Permissions::from_bits(self.author_permissions)
    }
}

/// The highest position among `role_ids` in `roles`, or 0 (only `@everyone`). The owner
/// stands above every position, which a bot cannot see: compare with the owner's id first
/// when the bot knows it.
#[must_use]
pub fn top_position(role_ids: &[String], roles: &[Role]) -> u32 {
    roles
        .iter()
        .filter(|r| role_ids.contains(&r.role_id))
        .map(|r| r.position)
        .max()
        .unwrap_or(0)
}

/// Whether a member holding `actor` roles stands strictly above one holding `target` roles
/// (permissions.md §4: moderation needs a higher top role). As [`top_position`], the owner is
/// not accounted for.
#[must_use]
pub fn outranks(actor: &[String], target: &[String], roles: &[Role]) -> bool {
    top_position(actor, roles) > top_position(target, roles)
}
