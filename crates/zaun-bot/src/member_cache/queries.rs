//! The questions [`MemberCache`] answers about one member: bot or person, name, roles and
//! what the roles grant.

use super::{MemberCache, MemberSummary, apply, with};
use crate::Permissions;

impl MemberCache {
    /// What is known of a member while trusted, asking the host on a miss; `None` when it
    /// refused (remembered until the entry expires).
    fn known(&self, member_id: &str) -> Option<MemberSummary> {
        let now = crate::time::now_ms();
        let hit = with(|s| {
            let ttl = s.ttl_ms;
            s.get(member_id)
                .filter(|e| now.saturating_sub(e.at) < ttl)
                .map(|e| e.summary.clone())
        });
        match hit {
            Some(known) => known,
            None => self.fetch(member_id).ok().map(|m| apply::summary_of(&m)),
        }
    }

    /// Whether the member is a bot: no call once the cache has seen it (at any age); else one
    /// host call. Unknown (refused, not a member) counts as a person.
    #[must_use]
    pub fn is_bot(&self, member_id: &str) -> bool {
        if let Some(s) = self.summary(member_id) {
            return s.bot_id.is_some();
        }
        self.known(member_id).is_some_and(|s| s.bot_id.is_some())
    }

    /// The member's display name; `None` when the host would not say.
    #[must_use]
    pub fn display_name(&self, member_id: &str) -> Option<String> {
        self.known(member_id).map(|s| s.display_name)
    }

    /// Whether the member holds `role_id`; `false` when the host would not say.
    #[must_use]
    pub fn has_role(&self, member_id: &str, role_id: &str) -> bool {
        self.known(member_id)
            .is_some_and(|s| s.role_ids.iter().any(|r| r == role_id))
    }

    /// What the member's roles grant community-wide (an estimate:
    /// [`Permissions::from_roles`], no channel overrides, no owner). The community's roles are
    /// read once per expiry (`community.list_roles`) and kept fresh from role events. For the
    /// host's own answer use `member.permissions_in(..)`.
    #[must_use]
    pub fn permissions(&self, member_id: &str) -> Option<Permissions> {
        let known = self.known(member_id)?;
        let now = crate::time::now_ms();
        let cached = with(|s| {
            let ttl = s.ttl_ms;
            s.roles
                .clone()
                .filter(|(_, at)| now.saturating_sub(*at) < ttl)
        });
        let roles = match cached {
            Some((roles, _)) => roles,
            None => {
                let roles = crate::host::community::list_roles().ok()?;
                with(|s| s.roles = Some((roles.clone(), now)));
                roles
            }
        };
        Some(Permissions::from_roles(&known.role_ids, &roles))
    }
}
