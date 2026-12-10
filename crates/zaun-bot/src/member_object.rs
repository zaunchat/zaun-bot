//! zaun:bot 1.1 methods on [`Member`]: its permissions as the host computes them and its
//! presence (voice moderation: [`Member::voice`]). A bot that calls them needs a host that runs zaun:bot 1.1.

use crate::Permissions;
use crate::host::{access, presences};
use crate::types::{HostError, Member, Presence};

impl Member {
    /// Its permissions in `channel_id` (overrides included), or community-wide with `None`, as
    /// the host's permission engine computes them: the owner, timeouts and lockdowns included.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn permissions_in(&self, channel_id: Option<&str>) -> Result<Permissions, HostError> {
        access::permissions_of(&self.member_id, channel_id).map(Permissions::from_bits)
    }

    /// Its presence (`offline` when the host has none; capability `presence`).
    ///
    /// # Errors
    /// The host's refusal.
    pub fn presence(&self) -> Result<Presence, HostError> {
        presences::get(&self.member_id)
    }
}
