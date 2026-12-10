//! zaun:bot 1.1 methods on messages, attachments and channels: a message read again, the one it
//! replies to, attachment bytes, and permissions in a channel.

use crate::Permissions;
use crate::host::{access, attachments, messages};
use crate::types::{Attachment, Channel, HostError, Message};

impl Message {
    /// Reads it again from the host.
    ///
    /// # Errors
    /// The host's refusal (`NOT_FOUND` once deleted).
    pub fn refresh(&mut self) -> Result<(), HostError> {
        *self = messages::get(&self.channel_id, &self.message_id)?;
        Ok(())
    }

    /// The message it replies to, read from the host; `None` when it replies to none.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn referenced(&self) -> Result<Option<Self>, HostError> {
        self.reply_to
            .as_deref()
            .map(|id| messages::get(&self.channel_id, id))
            .transpose()
    }

    /// The bytes of one of its attachments (up to 16 MiB; see [`Attachment::download`]).
    ///
    /// # Errors
    /// The host's refusal.
    pub fn download(&self, attachment: &Attachment) -> Result<Vec<u8>, HostError> {
        attachment.download(&self.channel_id)
    }
}

impl Attachment {
    /// The whole file, up to 16 MiB (`PAYLOAD_TOO_LARGE` beyond: use [`read`](Self::read)), of a
    /// message in `channel_id` the bot may read. Relay-only files the host does not keep are
    /// `UNSUPPORTED` (detail `relay_only`).
    ///
    /// # Errors
    /// The host's refusal.
    pub fn download(&self, channel_id: &str) -> Result<Vec<u8>, HostError> {
        attachments::download(channel_id, &self.attachment_id)
    }

    /// `length` bytes (1 B-4 MiB) from `offset`; fewer at the end, none past it.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn read(&self, channel_id: &str, offset: u64, length: u32) -> Result<Vec<u8>, HostError> {
        attachments::read(channel_id, &self.attachment_id, offset, length)
    }
}

impl Channel {
    /// A member's permissions here, overrides included, as the host computes them.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn permissions_for(&self, member_id: &str) -> Result<Permissions, HostError> {
        access::permissions_of(member_id, Some(&self.channel_id)).map(Permissions::from_bits)
    }

    /// The bot's own permissions here.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn my_permissions(&self) -> Result<Permissions, HostError> {
        access::my_permissions(Some(&self.channel_id)).map(Permissions::from_bits)
    }
}
