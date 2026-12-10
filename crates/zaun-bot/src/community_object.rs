//! [`Community`]: the one community a bot runs in, as a value with methods, so the community
//! reads and moderation calls sit together: `community.member(id)?`,
//! `community.members().take(500)`, `community.create_channel(NewChannel::text("logs"))?`.

use crate::types::{AuditEntry, Channel, HostError, Id, Member, NewChannel, Role};
use crate::{audit, community};

/// The community the bot runs in. Its calls need no id (the host knows where the bot is);
/// [`id`](Self::id) is filled from the `ready` event when the handle comes from an
/// [`EventContext`](crate::EventContext).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Community {
    /// The community's id, when known.
    pub id: Option<Id>,
}

impl Community {
    /// A handle without an id.
    #[must_use]
    pub const fn new() -> Self {
        Self { id: None }
    }

    /// One member (capability `members` for members the bot has not seen).
    ///
    /// # Errors
    /// The host's refusal (`NOT_FOUND` for someone who is not a member).
    pub fn member(&self, member_id: &str) -> Result<Member, HostError> {
        community::get_member(member_id)
    }

    /// Every member, a page of 100 at a time, as an iterator that asks the host when it runs
    /// out: `community.members().take(250)`. A refusal ends it with one `Err`.
    #[must_use]
    pub const fn members(&self) -> Members {
        Members {
            role: None,
            page: Vec::new(),
            after: None,
            done: false,
        }
    }

    /// Every member holding `role_id`, as [`members`](Self::members) pages (zaun:bot 1.1).
    #[must_use]
    pub fn members_with_role(&self, role_id: &str) -> Members {
        Members {
            role: Some(role_id.to_owned()),
            ..self.members()
        }
    }

    /// One channel the bot can see.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn channel(&self, channel_id: &str) -> Result<Channel, HostError> {
        community::get_channel(channel_id)
    }

    /// Every channel the bot can see.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn channels(&self) -> Result<Vec<Channel>, HostError> {
        community::list_channels()
    }

    /// One role.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn role(&self, role_id: &str) -> Result<Role, HostError> {
        community::get_role(role_id)
    }

    /// Every role.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn roles(&self) -> Result<Vec<Role>, HostError> {
        community::list_roles()
    }

    /// Creates a channel (`MANAGE_CHANNELS`).
    ///
    /// # Errors
    /// See [`NewChannel::create`].
    pub fn create_channel(&self, channel: &NewChannel) -> Result<Channel, HostError> {
        channel.create()
    }

    /// Bans a member (`BAN_MEMBERS`); see [`crate::moderation::ban`].
    ///
    /// # Errors
    /// The host's refusal.
    pub fn ban(
        &self,
        member_id: &str,
        reason: Option<&str>,
        delete_message_seconds: Option<u32>,
    ) -> Result<(), HostError> {
        crate::moderation::ban(member_id, reason, delete_message_seconds)
    }

    /// Lifts a ban (a bot cannot lift its own).
    ///
    /// # Errors
    /// The host's refusal.
    pub fn unban(&self, member_id: &str, reason: Option<&str>) -> Result<(), HostError> {
        crate::moderation::unban(member_id, reason)
    }

    /// Kicks a member (`KICK_MEMBERS`).
    ///
    /// # Errors
    /// The host's refusal.
    pub fn kick(&self, member_id: &str, reason: Option<&str>) -> Result<(), HostError> {
        community::kick(member_id, reason)
    }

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
}

/// Every member, from [`Community::members`] or [`Community::members_with_role`].
#[derive(Debug)]
pub struct Members {
    role: Option<Id>,
    page: Vec<Member>,
    after: Option<Id>,
    done: bool,
}

impl Iterator for Members {
    type Item = Result<Member, HostError>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.page.is_empty() && !self.done {
            let after = self.after.as_deref();
            let page = match &self.role {
                Some(role) => community::members_with_role(role, after, 100),
                None => community::list_members(after, 100),
            };
            match page {
                Ok(mut page) => {
                    self.done = page.len() < 100;
                    self.after = page.last().map(|m| m.member_id.clone());
                    page.reverse();
                    self.page = page;
                }
                Err(e) => {
                    self.done = true;
                    return Some(Err(e));
                }
            }
        }
        self.page.pop().map(Ok)
    }
}

impl crate::EventContext {
    /// The community the bot runs in, with its id once `ready` has run.
    #[must_use]
    pub fn community(&self) -> Community {
        Community {
            id: self.me.as_ref().map(|me| me.community_id.clone()),
        }
    }
}

impl crate::Context {
    /// The community the bot runs in (its id is not in an interaction).
    #[must_use]
    pub const fn community(&self) -> Community {
        Community::new()
    }
}
