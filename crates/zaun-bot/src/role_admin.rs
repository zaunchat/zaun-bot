//! zaun:bot 1.1 role changes: `MANAGE_ROLES`, and only roles below the bot's top role. A
//! role's permissions may hold only bits the bot holds itself, never `MANAGE_BOTS`.
//!
//! ```ignore
//! let mods = ctx.community().roles().create(&NewRole::named("Moderators").permissions(Permissions::KICK_MEMBERS))?;
//! role.edit(&RoleEdit::new().color(None))?;   // clears the colour
//! ```

use crate::Permissions;
use crate::host::roles::{self, NewRole, RoleEdit, RolePosition};
use crate::types::{HostError, Role};

impl NewRole {
    /// A role named `name` (1-100 characters), no colour, not hoisted or mentionable, no
    /// permissions.
    #[must_use]
    pub fn named(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            color: None,
            hoist: false,
            mentionable: false,
            permissions: 0,
        }
    }

    /// With a colour `0x000000`-`0xFFFFFF`.
    #[must_use]
    pub const fn color(mut self, color: u32) -> Self {
        self.color = Some(color);
        self
    }

    /// With these permissions.
    #[must_use]
    pub const fn permissions(mut self, permissions: Permissions) -> Self {
        self.permissions = permissions.bits();
        self
    }

    /// Shown apart in the member list.
    #[must_use]
    pub const fn hoist(mut self) -> Self {
        self.hoist = true;
        self
    }
}

impl RoleEdit {
    /// An edit that changes nothing yet.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            name: None,
            color: None,
            hoist: None,
            mentionable: None,
            permissions: None,
        }
    }

    /// Renames it.
    #[must_use]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Sets the colour; `None` clears it.
    #[must_use]
    pub const fn color(mut self, color: Option<u32>) -> Self {
        self.color = Some(color);
        self
    }

    /// Sets its permissions.
    #[must_use]
    pub const fn permissions(mut self, permissions: Permissions) -> Self {
        self.permissions = Some(permissions.bits());
        self
    }
}

impl Default for RoleEdit {
    fn default() -> Self {
        Self::new()
    }
}

impl Role {
    /// Applies `edit` and keeps the role as the host now has it.
    ///
    /// # Errors
    /// The host's refusal; the role is left as it was.
    pub fn edit(&mut self, edit: &RoleEdit) -> Result<(), HostError> {
        *self = roles::edit(&self.role_id, edit)?;
        Ok(())
    }

    /// Moves it to `position` (1 and up, below the bot's top role).
    ///
    /// # Errors
    /// The host's refusal (`FORBIDDEN`, detail `hierarchy`).
    pub fn set_position(&mut self, position: u32) -> Result<(), HostError> {
        roles::reorder(&[RolePosition {
            role_id: self.role_id.clone(),
            position,
        }])?;
        self.position = position;
        Ok(())
    }

    /// Renames it.
    ///
    /// # Errors
    /// See [`edit`](Self::edit).
    pub fn set_name(&mut self, name: impl Into<String>) -> Result<(), HostError> {
        self.edit(&RoleEdit::new().name(name))
    }

    /// Sets its colour (`0xRRGGBB`); `None` clears it.
    ///
    /// # Errors
    /// See [`edit`](Self::edit).
    pub fn set_color(&mut self, color: Option<u32>) -> Result<(), HostError> {
        self.edit(&RoleEdit::new().color(color))
    }

    /// Sets what it grants.
    ///
    /// # Errors
    /// See [`edit`](Self::edit).
    pub fn set_permissions(&mut self, permissions: Permissions) -> Result<(), HostError> {
        self.edit(&RoleEdit::new().permissions(permissions))
    }

    /// Every member holding it, in pages.
    #[must_use]
    pub fn members(&self) -> crate::Members {
        crate::MemberManager.with_role(&self.role_id)
    }

    /// Deletes it, taking it from every member holding it.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn delete(&self) -> Result<(), HostError> {
        roles::delete(&self.role_id)
    }
}
