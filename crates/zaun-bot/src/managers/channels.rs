//! [`ChannelManager`]: the community's channels.

use super::ChannelHandle;
use crate::host::{channels, community};
use crate::types::{Channel, HostError, Id, NewChannel};

/// The community's channels, from `community.channels()`.
#[derive(Debug, Clone, Copy, Default)]
pub struct ChannelManager;

impl ChannelManager {
    /// A handle on channel `id`, without a host call.
    #[must_use]
    pub fn get(&self, id: impl Into<Id>) -> ChannelHandle {
        ChannelHandle::new(id)
    }

    /// One channel the bot can see.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn fetch(&self, channel_id: &str) -> Result<Channel, HostError> {
        community::get_channel(channel_id)
    }

    /// Every channel the bot can see.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn fetch_all(&self) -> Result<Vec<Channel>, HostError> {
        community::list_channels()
    }

    /// Creates a channel (`MANAGE_CHANNELS`): `NewChannel::text("logs")`.
    ///
    /// # Errors
    /// The host's refusal; see [`NewChannel::create`].
    pub fn create(&self, channel: &NewChannel) -> Result<Channel, HostError> {
        channels::create(channel)
    }
}
