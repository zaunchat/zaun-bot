//! [`Community`] reads that are not a manager's: the audit log, and from zaun:bot 1.1 its
//! settings, presences, message search and the audit log by target.

use crate::Community;
use crate::host::audit::{self, AuditQuery};
use crate::host::community_settings::{self, CommunityEdit, CommunityInfo};
use crate::host::presences;
use crate::host::search::{self, SearchPage, SearchQuery};
use crate::types::{AuditEntry, HostError, Presence};

impl Community {
    /// Up to `limit` (1-100) audit entries, newest first, older than `before`
    /// (`VIEW_AUDIT_LOG`), of `action` and by `actor` when given.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn audit_log(
        &self,
        before: Option<&str>,
        limit: u32,
        action: Option<&str>,
        actor: Option<&str>,
    ) -> Result<Vec<AuditEntry>, HostError> {
        audit::list(before, limit, action, actor)
    }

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

    /// Every presence the host has (capability `presence`); offline members are left out.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn presences(&self) -> Result<Vec<Presence>, HostError> {
        presences::list()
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
