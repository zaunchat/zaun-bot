//! [`MemberManager`] (and its [`Members`] pages), [`BanManager`], and a member's
//! [`MemberRoleManager`] and [`MemberVoice`].

use crate::host::{community, voice_moderation};
use crate::types::{HostError, Id, Member};

/// The community's members, from `community.members()`.
#[derive(Debug, Clone, Copy, Default)]
pub struct MemberManager;

impl MemberManager {
    /// One member (capability `members` for members the bot has not seen).
    ///
    /// # Errors
    /// The host's refusal (`NOT_FOUND` for someone who is not a member).
    pub fn fetch(&self, member_id: &str) -> Result<Member, HostError> {
        community::get_member(member_id)
    }

    /// Every member, a page of 100 at a time, as an iterator that asks the host when it runs
    /// out: `community.members().list().take(250)`. A refusal ends it with one `Err`.
    #[must_use]
    pub const fn list(&self) -> Members {
        Members::new(None)
    }

    /// Every member holding `role_id`, in pages (zaun:bot 1.1).
    #[must_use]
    pub fn with_role(&self, role_id: &str) -> Members {
        Members::new(Some(role_id.to_owned()))
    }

    /// Members whose name starts with `prefix` (case ignored), at most `limit` (1-100;
    /// zaun:bot 1.1).
    ///
    /// # Errors
    /// The host's refusal.
    pub fn search(&self, prefix: &str, limit: u32) -> Result<Vec<Member>, HostError> {
        community::search_members(prefix, limit)
    }

    /// Kicks member `member_id` (`KICK_MEMBERS`).
    ///
    /// # Errors
    /// The host's refusal.
    pub fn kick(&self, member_id: &str, reason: Option<&str>) -> Result<(), HostError> {
        community::kick(member_id, reason)
    }
}

/// Every member, from [`MemberManager::list`] or [`MemberManager::with_role`].
#[derive(Debug)]
pub struct Members {
    role: Option<Id>,
    page: Vec<Member>,
    after: Option<Id>,
    done: bool,
}

impl Members {
    const fn new(role: Option<Id>) -> Self {
        Self {
            role,
            page: Vec::new(),
            after: None,
            done: false,
        }
    }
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

/// Bans, from `community.bans()`.
#[derive(Debug, Clone, Copy, Default)]
pub struct BanManager;

impl BanManager {
    /// Bans `member_id` (`BAN_MEMBERS`), deleting their messages of the last
    /// `delete_message_seconds` (at most seven days).
    ///
    /// # Errors
    /// The host's refusal.
    pub fn create(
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
    pub fn remove(&self, member_id: &str, reason: Option<&str>) -> Result<(), HostError> {
        crate::moderation::unban(member_id, reason)
    }
}

/// A member's roles, from `member.roles()`.
#[derive(Debug, Clone, Copy)]
pub struct MemberRoleManager<'a> {
    pub(crate) member: &'a Member,
}

impl<'a> MemberRoleManager<'a> {
    /// The role ids it held when the bot saw it (`@everyone` left out).
    #[must_use]
    pub fn ids(&self) -> &'a [Id] {
        &self.member.role_ids
    }

    /// Whether it held `role_id` when the bot saw it.
    #[must_use]
    pub fn has(&self, role_id: &str) -> bool {
        self.member.has_role(role_id)
    }

    /// Gives it a role below the bot's own (`MANAGE_ROLES`).
    ///
    /// # Errors
    /// The host's refusal.
    pub fn add(&self, role_id: &str) -> Result<(), HostError> {
        community::add_role(&self.member.member_id, role_id)
    }

    /// Takes a role away (`MANAGE_ROLES`).
    ///
    /// # Errors
    /// The host's refusal.
    pub fn remove(&self, role_id: &str) -> Result<(), HostError> {
        community::remove_role(&self.member.member_id, role_id)
    }
}

/// A member in voice, from `member.voice()` (moderation: zaun:bot 1.1).
#[derive(Debug, Clone, Copy)]
pub struct MemberVoice<'a> {
    pub(crate) member: &'a Member,
}

impl<'a> MemberVoice<'a> {
    /// The voice channel it is in, if any and if the bot can see that channel.
    #[must_use]
    pub fn channel_id(&self) -> Option<&'a str> {
        self.member.voice_channel.as_deref()
    }

    /// Server-mutes (`true`) or unmutes it (`MUTE_MEMBERS` in its channel).
    ///
    /// # Errors
    /// The host's refusal: `NOT_FOUND` when it is in no voice channel.
    pub fn set_mute(&self, muted: bool) -> Result<(), HostError> {
        voice_moderation::mute(&self.member.member_id, muted)
    }

    /// Server-deafens (`true`) or undeafens it (`DEAFEN_MEMBERS`).
    ///
    /// # Errors
    /// The host's refusal.
    pub fn set_deaf(&self, deafened: bool) -> Result<(), HostError> {
        voice_moderation::deafen(&self.member.member_id, deafened)
    }

    /// Moves it to voice channel `channel_id` (`MOVE_MEMBERS` in both).
    ///
    /// # Errors
    /// The host's refusal.
    pub fn set_channel(&self, channel_id: &str) -> Result<(), HostError> {
        voice_moderation::move_(&self.member.member_id, channel_id)
    }

    /// Disconnects it from voice (`MOVE_MEMBERS`).
    ///
    /// # Errors
    /// The host's refusal.
    pub fn disconnect(&self) -> Result<(), HostError> {
        voice_moderation::disconnect(&self.member.member_id)
    }
}
