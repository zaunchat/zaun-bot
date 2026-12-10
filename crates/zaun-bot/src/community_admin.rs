//! zaun:bot 1.1 on [`Community`]: its settings, member search, roles, invitations, presences,
//! custom emoji and stickers, AutoMod rules, message search and the audit log by target.

use crate::Community;
use crate::audit::{self, AuditQuery};
use crate::automod::{self, AutomodRule};
use crate::community_settings::{self, CommunityEdit, CommunityInfo};
use crate::expressions::{self, Expression};
use crate::invites::{self, CreatedInvite, InviteDetails, NewInvite};
use crate::roles::{self, NewRole, RolePosition};
use crate::search::{self, SearchPage, SearchQuery};
use crate::types::{AuditEntry, HostError, Member, Presence, Role};
use crate::{community, presences};

impl Community {
    /// Its name, owner, member count, rules and settings.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn info(&self) -> Result<CommunityInfo, HostError> {
        community_settings::get()
    }

    /// Changes the settings a bot may (`MANAGE_COMMUNITY`): the system channel and new
    /// channels' slowmode. Name, description, icon and review policy are the owner's.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn edit_settings(&self, edit: &CommunityEdit) -> Result<CommunityInfo, HostError> {
        community_settings::edit(edit)
    }

    /// Members whose name starts with `prefix` (case ignored), at most `limit` (1-100).
    ///
    /// # Errors
    /// The host's refusal.
    pub fn search_members(&self, prefix: &str, limit: u32) -> Result<Vec<Member>, HostError> {
        community::search_members(prefix, limit)
    }

    /// Creates a role, just above `@everyone` (`MANAGE_ROLES`).
    ///
    /// # Errors
    /// The host's refusal.
    pub fn create_role(&self, role: &NewRole) -> Result<Role, HostError> {
        roles::create(role)
    }

    /// New positions for roles below the bot's top role, in one call.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn reorder_roles(&self, positions: &[RolePosition]) -> Result<(), HostError> {
        roles::reorder(positions)
    }

    /// Creates an invitation (`CREATE_INVITES`). Its `link` lets people join: post it only
    /// where you mean to, never in logs.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn create_invite(&self, invite: &NewInvite) -> Result<CreatedInvite, HostError> {
        invites::create(invite)
    }

    /// Up to `limit` (1-100) invitations after `after`, in id order, without links
    /// (`MANAGE_INVITES`).
    ///
    /// # Errors
    /// The host's refusal.
    pub fn invites(
        &self,
        after: Option<&str>,
        limit: u32,
    ) -> Result<Vec<InviteDetails>, HostError> {
        invites::list(after, limit)
    }

    /// Every presence the host has (capability `presence`); offline members are left out.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn presences(&self) -> Result<Vec<Presence>, HostError> {
        presences::list()
    }

    /// The custom emoji and stickers.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn expressions(&self) -> Result<Vec<Expression>, HostError> {
        expressions::list()
    }

    /// The AutoMod rules (`MANAGE_COMMUNITY`).
    ///
    /// # Errors
    /// The host's refusal.
    pub fn automod_rules(&self) -> Result<Vec<AutomodRule>, HostError> {
        automod::list()
    }

    /// One page of messages matching `query`, as a member searches (capability
    /// `message_content`); pass its `next` back as `cursor` for the next.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn search_messages(&self, query: &SearchQuery) -> Result<SearchPage, HostError> {
        search::messages(query)
    }

    /// Audit entries by action, actor and target (`VIEW_AUDIT_LOG`).
    ///
    /// # Errors
    /// The host's refusal.
    pub fn audit_query(&self, query: &AuditQuery) -> Result<Vec<AuditEntry>, HostError> {
        audit::query(query)
    }
}
