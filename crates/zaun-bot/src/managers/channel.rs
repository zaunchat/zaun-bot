//! [`ChannelHandle`] and [`MessageManager`].

use crate::host::{access, channels, community, messages};
use crate::types::{Channel, ChannelEdit, HostError, Id, Message, PinnedMessage, Timestamp};
use crate::{CreateMessage, Permissions};

/// A channel known by its id: send to it and read it without fetching it first
/// (`ctx.channel(id)`, `message.channel()`, `interaction.channel()`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChannelHandle {
    /// The channel's id.
    pub id: Id,
}

impl ChannelHandle {
    /// The channel `id`.
    #[must_use]
    pub fn new(id: impl Into<Id>) -> Self {
        Self { id: id.into() }
    }

    /// Posts a message (`SEND_MESSAGES`), as a reply when it says
    /// [`reply_to`](CreateMessage::reply_to). Returns its id.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn send(&self, message: impl Into<CreateMessage>) -> Result<Id, HostError> {
        let (body, reply_to) = message.into().into_parts();
        messages::send(&self.id, &body, reply_to.as_deref())
    }

    /// Its messages: fetch, history, pins, bulk delete.
    #[must_use]
    pub fn messages(&self) -> MessageManager {
        MessageManager {
            channel_id: self.id.clone(),
        }
    }

    /// The channel as the host has it now.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn fetch(&self) -> Result<Channel, HostError> {
        community::get_channel(&self.id)
    }

    /// Applies `edit` (`MANAGE_CHANNELS`); returns the channel as it now is.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn edit(&self, edit: &ChannelEdit) -> Result<Channel, HostError> {
        channels::edit(&self.id, edit)
    }

    /// Deletes it, with its messages (`MANAGE_CHANNELS`).
    ///
    /// # Errors
    /// The host's refusal.
    pub fn delete(&self) -> Result<(), HostError> {
        channels::delete(&self.id)
    }

    /// A member's permissions here, overrides included, as the host computes them (zaun:bot 1.1).
    ///
    /// # Errors
    /// The host's refusal.
    pub fn permissions_for(&self, member_id: &str) -> Result<Permissions, HostError> {
        access::permissions_of(member_id, Some(&self.id)).map(Permissions::from_bits)
    }
}

/// A channel's messages, from `channel.messages()`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MessageManager {
    /// The channel's id.
    pub channel_id: Id,
}

impl MessageManager {
    /// One message by id (zaun:bot 1.1).
    ///
    /// # Errors
    /// The host's refusal (`NOT_FOUND` once deleted).
    pub fn fetch(&self, message_id: &str) -> Result<Message, HostError> {
        messages::get(&self.channel_id, message_id)
    }

    /// Pins message `message_id` (`PIN_MESSAGES`; at most 250 per channel).
    ///
    /// # Errors
    /// The host's refusal: `CONFLICT` at the channel's limit or for a system message.
    pub fn pin(&self, message_id: &str) -> Result<(), HostError> {
        messages::pin(&self.channel_id, message_id)
    }

    /// Unpins message `message_id` (`PIN_MESSAGES`).
    ///
    /// # Errors
    /// The host's refusal.
    pub fn unpin(&self, message_id: &str) -> Result<(), HostError> {
        messages::unpin(&self.channel_id, message_id)
    }

    /// Deletes message `message_id` (the bot's own, or any with `MANAGE_MESSAGES`).
    ///
    /// # Errors
    /// The host's refusal.
    pub fn delete(&self, message_id: &str) -> Result<(), HostError> {
        messages::delete(&self.channel_id, message_id)
    }

    /// Up to `limit` (1-100) messages before the sequence `before` (`None`: the newest), as
    /// the host returns them (`READ_MESSAGE_HISTORY`).
    ///
    /// # Errors
    /// The host's refusal.
    pub fn history(&self, before: Option<u64>, limit: u32) -> Result<Vec<Message>, HostError> {
        messages::history(&self.channel_id, before, limit)
    }

    /// Up to `limit` (1-50) pins, newest first, pinned before `before`.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn pins(
        &self,
        before: Option<Timestamp>,
        limit: u32,
    ) -> Result<Vec<PinnedMessage>, HostError> {
        messages::pins(&self.channel_id, before, limit)
    }

    /// Deletes messages of any age at once (`MANAGE_MESSAGES`), 100 per host call; returns
    /// the ids deleted.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn bulk_delete(&self, message_ids: &[Id]) -> Result<Vec<Id>, HostError> {
        crate::moderation::bulk_delete(&self.channel_id, message_ids)
    }
}
