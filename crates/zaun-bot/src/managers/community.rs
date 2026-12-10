//! The community's roles, invitations, emoji and stickers, and AutoMod rules (zaun:bot 1.1).

use crate::host::{automod, community, expressions, invites, roles};
use crate::types::{HostError, Role};
use automod::{AutomodRule, AutomodRuleEdit, NewAutomodRule};
use expressions::{Expression, ExpressionEdit, ExpressionKind, NewExpression};
use invites::{CreatedInvite, InviteDetails, InviteMember, NewInvite};
use roles::{NewRole, RolePosition};

/// The community's roles, from `community.roles()`.
#[derive(Debug, Clone, Copy, Default)]
pub struct RoleManager;

impl RoleManager {
    /// One role.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn fetch(&self, role_id: &str) -> Result<Role, HostError> {
        community::get_role(role_id)
    }

    /// Every role.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn fetch_all(&self) -> Result<Vec<Role>, HostError> {
        community::list_roles()
    }

    /// Creates a role just above `@everyone` (`MANAGE_ROLES`): `NewRole::named("Mods")`.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn create(&self, role: &NewRole) -> Result<Role, HostError> {
        roles::create(role)
    }

    /// New positions for roles below the bot's top role, in one call.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn set_positions(&self, positions: &[RolePosition]) -> Result<(), HostError> {
        roles::reorder(positions)
    }
}

/// Invitations, from `community.invites()`.
#[derive(Debug, Clone, Copy, Default)]
pub struct InviteManager;

impl InviteManager {
    /// Creates one (`CREATE_INVITES`). Its `link` lets people join: post it only where you
    /// mean to, never in logs.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn create(&self, invite: &NewInvite) -> Result<CreatedInvite, HostError> {
        invites::create(invite)
    }

    /// Up to `limit` (1-100) invitations after `after`, in id order, without links
    /// (`MANAGE_INVITES`).
    ///
    /// # Errors
    /// The host's refusal.
    pub fn fetch(&self, after: Option<&str>, limit: u32) -> Result<Vec<InviteDetails>, HostError> {
        invites::list(after, limit)
    }

    /// Who joined through `invite_id`, up to `limit` after `after`.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn uses(
        &self,
        invite_id: &str,
        after: Option<&str>,
        limit: u32,
    ) -> Result<Vec<InviteMember>, HostError> {
        invites::uses(invite_id, after, limit)
    }

    /// Revokes one (`MANAGE_INVITES`).
    ///
    /// # Errors
    /// The host's refusal.
    pub fn delete(&self, invite_id: &str) -> Result<(), HostError> {
        invites::revoke(invite_id)
    }
}

/// Custom emoji or stickers, from `community.emojis()` and `community.stickers()`.
#[derive(Debug, Clone, Copy)]
pub struct ExpressionManager {
    pub(crate) kind: ExpressionKind,
}

impl ExpressionManager {
    /// Every one of this kind.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn fetch_all(&self) -> Result<Vec<Expression>, HostError> {
        let kind = self.kind;
        expressions::list().map(|all| all.into_iter().filter(|e| e.kind == kind).collect())
    }

    /// Creates one from an image the bot uploaded (`MANAGE_EXPRESSIONS`).
    ///
    /// # Errors
    /// The host's refusal.
    pub fn create(&self, expression: &NewExpression) -> Result<Expression, HostError> {
        expressions::create(expression)
    }

    /// Renames or re-describes one.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn edit(
        &self,
        expression_id: &str,
        edit: &ExpressionEdit,
    ) -> Result<Expression, HostError> {
        expressions::edit(expression_id, edit)
    }

    /// Deletes one.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn delete(&self, expression_id: &str) -> Result<(), HostError> {
        expressions::delete(expression_id)
    }
}

/// AutoMod rules, from `community.automod()` (`MANAGE_COMMUNITY`).
#[derive(Debug, Clone, Copy, Default)]
pub struct AutomodManager;

impl AutomodManager {
    /// Every rule.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn fetch_all(&self) -> Result<Vec<AutomodRule>, HostError> {
        automod::list()
    }

    /// Creates a rule.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn create(&self, rule: &NewAutomodRule) -> Result<AutomodRule, HostError> {
        automod::create(rule)
    }

    /// Changes a rule.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn edit(&self, rule_id: &str, edit: &AutomodRuleEdit) -> Result<AutomodRule, HostError> {
        automod::edit(rule_id, edit)
    }

    /// Deletes a rule.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn delete(&self, rule_id: &str) -> Result<(), HostError> {
        automod::delete(rule_id)
    }
}
