//! zaun:bot 1.1 methods on [`Member`]: its permissions as the host computes them, voice
//! moderation and its presence. A bot that calls them needs a host that runs zaun:bot 1.1.

use crate::Permissions;
use crate::types::{HostError, Member, Presence};
use crate::{access, presences, voice_moderation};

impl Member {
    /// Its permissions in `channel_id` (overrides included), or community-wide with `None`, as
    /// the host's permission engine computes them: the owner, timeouts and lockdowns included.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn permissions_in(&self, channel_id: Option<&str>) -> Result<Permissions, HostError> {
        access::permissions_of(&self.member_id, channel_id).map(Permissions::from_bits)
    }

    /// Server-mutes (`true`) or unmutes it in voice (`MUTE_MEMBERS` in its channel).
    ///
    /// # Errors
    /// The host's refusal: `NOT_FOUND` when it is in no voice channel.
    pub fn set_mute(&self, muted: bool) -> Result<(), HostError> {
        voice_moderation::mute(&self.member_id, muted)
    }

    /// Server-deafens (`true`) or undeafens it (`DEAFEN_MEMBERS`).
    ///
    /// # Errors
    /// The host's refusal.
    pub fn set_deaf(&self, deafened: bool) -> Result<(), HostError> {
        voice_moderation::deafen(&self.member_id, deafened)
    }

    /// Moves it to voice channel `channel_id` (`MOVE_MEMBERS` in both).
    ///
    /// # Errors
    /// The host's refusal.
    pub fn move_to(&self, channel_id: &str) -> Result<(), HostError> {
        voice_moderation::move_(&self.member_id, channel_id)
    }

    /// Disconnects it from voice (`MOVE_MEMBERS`).
    ///
    /// # Errors
    /// The host's refusal.
    pub fn disconnect(&self) -> Result<(), HostError> {
        voice_moderation::disconnect(&self.member_id)
    }

    /// Its presence (`offline` when the host has none; capability `presence`).
    ///
    /// # Errors
    /// The host's refusal.
    pub fn presence(&self) -> Result<Presence, HostError> {
        presences::get(&self.member_id)
    }
}
