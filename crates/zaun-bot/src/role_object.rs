//! Methods on [`Role`]s and more on [`Member`]s: what a role grants, where it ranks, and a
//! member's roles read against the community's.

use std::cmp::Ordering;
use std::time::Duration;

use crate::Permissions;
use crate::permissions::EVERYONE_ROLE_ID;
use crate::types::{HostError, Member, Role};

impl Role {
    /// What it grants at community level.
    #[must_use]
    pub const fn permission_set(&self) -> Permissions {
        Permissions::from_bits(self.permissions)
    }

    /// Whether it is `@everyone`.
    #[must_use]
    pub fn is_everyone(&self) -> bool {
        self.role_id == EVERYONE_ROLE_ID
    }

    /// Whether a bot's install manages it (it cannot be given or taken by hand).
    #[must_use]
    pub const fn is_managed(&self) -> bool {
        self.managed_by.is_some()
    }

    /// `#rrggbb` (`#000000` for none).
    #[must_use]
    pub fn hex_color(&self) -> String {
        format!("#{:06x}", self.color.unwrap_or(0))
    }

    /// Where it ranks against `other`: `Greater` when above.
    #[must_use]
    pub fn compare_position(&self, other: &Self) -> Ordering {
        self.position.cmp(&other.position)
    }
}

impl Member {
    /// Its roles among `roles` (the community's, from [`crate::raw::community::list_roles`]),
    /// `@everyone` included.
    #[must_use]
    pub fn roles_in<'a>(&self, roles: &'a [Role]) -> Vec<&'a Role> {
        roles
            .iter()
            .filter(|r| r.is_everyone() || self.has_role(&r.role_id))
            .collect()
    }

    /// Its highest role among `roles`.
    #[must_use]
    pub fn top_role<'a>(&self, roles: &'a [Role]) -> Option<&'a Role> {
        self.roles_in(roles).into_iter().max_by_key(|r| r.position)
    }

    /// What its roles grant at community level; an estimate (see
    /// [`Permissions::from_roles`]).
    #[must_use]
    pub fn permissions(&self, roles: &[Role]) -> Permissions {
        Permissions::from_roles(&self.role_ids, roles)
    }

    /// Times it out for `d` from now (`TIMEOUT_MEMBERS`).
    ///
    /// # Errors
    /// The host's refusal.
    pub fn timeout_for(&self, d: Duration, reason: Option<&str>) -> Result<(), HostError> {
        self.timeout(Some(crate::time::after(d)), reason)
    }

    /// Lifts its timeout.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn remove_timeout(&self, reason: Option<&str>) -> Result<(), HostError> {
        self.timeout(None, reason)
    }

    /// Gives every role of `role_ids` it lacks, then takes away the others it holds
    /// (`MANAGE_ROLES`), one host call each; keeps `role_ids` as they now are.
    ///
    /// # Errors
    /// The first refusal; the roles changed before it stay changed (and recorded).
    pub fn set_roles(&mut self, role_ids: &[String]) -> Result<(), HostError> {
        let missing: Vec<String> = role_ids
            .iter()
            .filter(|id| !self.role_ids.contains(id))
            .cloned()
            .collect();
        for id in missing {
            crate::host::community::add_role(&self.member_id, &id)?;
            self.role_ids.push(id);
        }
        let extra: Vec<String> = self
            .role_ids
            .iter()
            .filter(|id| !role_ids.contains(id))
            .cloned()
            .collect();
        for id in extra {
            crate::host::community::remove_role(&self.member_id, &id)?;
            self.role_ids.retain(|r| *r != id);
        }
        Ok(())
    }
}
