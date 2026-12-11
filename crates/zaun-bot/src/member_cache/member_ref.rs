//! [`MemberRef`]: one member by id (a message's author, a reaction's member), answered from
//! the member cache.

use super::{MemberCache, MemberSummary};
use crate::Permissions;
use crate::types::{HostError, Id, Member, Message, Reaction};

/// A member known by id: `msg.author().is_bot()`. Each question is answered from the
/// [member cache](super), asking the host only on a miss.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemberRef {
    id: Id,
}

impl MemberRef {
    /// The member with id `id`.
    #[must_use]
    pub fn new(id: impl Into<Id>) -> Self {
        Self { id: id.into() }
    }

    /// Its member id.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Whether it is a bot (unknown counts as a person). See [`MemberCache::is_bot`].
    #[must_use]
    pub fn is_bot(&self) -> bool {
        MemberCache.is_bot(&self.id)
    }

    /// Its display name, when known or the host says.
    #[must_use]
    pub fn display_name(&self) -> Option<String> {
        MemberCache.display_name(&self.id)
    }

    /// Whether it holds `role_id`.
    #[must_use]
    pub fn has_role(&self, role_id: &str) -> bool {
        MemberCache.has_role(&self.id, role_id)
    }

    /// What its roles grant (an estimate; see [`MemberCache::permissions`]).
    #[must_use]
    pub fn permissions(&self) -> Option<Permissions> {
        MemberCache.permissions(&self.id)
    }

    /// What the cache knows of it, without asking the host.
    #[must_use]
    pub fn summary(&self) -> Option<MemberSummary> {
        MemberCache.summary(&self.id)
    }

    /// The whole member: cached, or from the host.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn fetch(&self) -> Result<Member, HostError> {
        MemberCache.fetch(&self.id)
    }

    /// `<@id>`, to show a mention.
    #[must_use]
    pub fn mention(&self) -> String {
        crate::mention::member(&self.id)
    }
}

impl Message {
    /// Who wrote it: `msg.author().is_bot()`, `.display_name()`, `.has_role(id)`, `.fetch()`.
    #[must_use]
    pub fn author(&self) -> MemberRef {
        MemberRef::new(self.author_id.clone())
    }
}

impl Reaction {
    /// Who reacted (or took the reaction back).
    #[must_use]
    pub fn member(&self) -> MemberRef {
        MemberRef::new(self.member_id.clone())
    }
}
