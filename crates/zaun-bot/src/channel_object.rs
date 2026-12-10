//! Methods on the [`Channel`]s handlers receive, so a handler acts on what it holds:
//! `channel.send("hello")?`, `channel.history(None, 50)?`, `channel.set_name("general")?`,
//! `channel.delete()?`. Every call is an ordinary command on the bot's member, checked by the
//! host. Overrides: [`crate::channel_overrides`].

use crate::types::{Channel, ChannelEdit, HostError, Id, Message, PinnedMessage, Timestamp};
use crate::{Reply, channels, messages};

/// What kind of channel it is. `Other` keeps a kind a newer host added.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChannelKind {
    /// Members post messages.
    Text,
    /// A text channel `@everyone` cannot post in by default.
    Announcement,
    /// Members talk.
    Voice,
    /// Holds other channels.
    Category,
    /// A direct-message channel with one member.
    Dm,
    /// A kind this SDK does not know yet.
    Other(String),
}

impl ChannelKind {
    /// From the WIT's kind string.
    #[must_use]
    pub fn parse(kind: &str) -> Self {
        match kind {
            "text" => Self::Text,
            "announcement" => Self::Announcement,
            "voice" => Self::Voice,
            "category" => Self::Category,
            "dm" => Self::Dm,
            other => Self::Other(other.to_owned()),
        }
    }

    /// Whether channels of this kind hold messages.
    #[must_use]
    pub const fn holds_messages(&self) -> bool {
        matches!(self, Self::Text | Self::Announcement | Self::Dm)
    }
}

impl Channel {
    /// Its kind.
    #[must_use]
    pub fn kind(&self) -> ChannelKind {
        ChannelKind::parse(&self.kind)
    }

    /// `<#id>`.
    #[must_use]
    pub fn mention(&self) -> String {
        crate::mention::channel(&self.channel_id)
    }

    /// Posts a message (`SEND_MESSAGES`). Returns its id.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn send(&self, reply: impl Into<Reply>) -> Result<Id, HostError> {
        messages::send(&self.channel_id, &reply.into().build(), None)
    }

    /// Up to `limit` (1-100) messages before the sequence `before`
    /// (`READ_MESSAGE_HISTORY`), as [`messages::history`] returns them.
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

    /// Deletes messages at once (`MANAGE_MESSAGES`), 100 per host call; returns the ids
    /// deleted. See [`crate::moderation::bulk_delete`].
    ///
    /// # Errors
    /// The host's refusal.
    pub fn bulk_delete(&self, message_ids: &[Id]) -> Result<Vec<Id>, HostError> {
        crate::moderation::bulk_delete(&self.channel_id, message_ids)
    }

    /// Applies `edit` (`MANAGE_CHANNELS`) and keeps the channel as the host now has it.
    ///
    /// # Errors
    /// The host's refusal; the channel is left as it was.
    pub fn edit(&mut self, edit: &ChannelEdit) -> Result<(), HostError> {
        *self = channels::edit(&self.channel_id, edit)?;
        Ok(())
    }

    /// Renames it (1-100 characters).
    ///
    /// # Errors
    /// See [`edit`](Self::edit).
    pub fn set_name(&mut self, name: impl Into<String>) -> Result<(), HostError> {
        self.edit(&ChannelEdit::new().name(name))
    }

    /// Sets the topic; `None` clears it.
    ///
    /// # Errors
    /// See [`edit`](Self::edit).
    pub fn set_topic(&mut self, topic: Option<String>) -> Result<(), HostError> {
        self.edit(&ChannelEdit::new().topic(topic))
    }

    /// Moves it into the category `parent_id`; `None` to the top level.
    ///
    /// # Errors
    /// See [`edit`](Self::edit).
    pub fn set_parent(&mut self, parent_id: Option<String>) -> Result<(), HostError> {
        self.edit(&ChannelEdit::new().parent(parent_id))
    }

    /// Seconds between a member's messages (slowmode), 0-21 600.
    ///
    /// # Errors
    /// See [`edit`](Self::edit).
    pub fn set_slowmode(&mut self, seconds: u32) -> Result<(), HostError> {
        self.edit(&ChannelEdit {
            slowmode_s: Some(seconds),
            ..ChannelEdit::new()
        })
    }

    /// Locks or unlocks it: locked, only members with `MANAGE_CHANNELS` may send.
    ///
    /// # Errors
    /// See [`edit`](Self::edit).
    pub fn set_locked(&mut self, locked: bool) -> Result<(), HostError> {
        self.edit(&ChannelEdit::new().locked(locked))
    }

    /// Takes its category's overrides again, replacing its own.
    ///
    /// # Errors
    /// See [`edit`](Self::edit).
    pub fn sync_with_parent(&mut self) -> Result<(), HostError> {
        self.edit(&ChannelEdit {
            sync_with_parent: Some(true),
            ..ChannelEdit::new()
        })
    }

    /// Deletes it, with its messages (`MANAGE_CHANNELS`).
    ///
    /// # Errors
    /// The host's refusal.
    pub fn delete(&self) -> Result<(), HostError> {
        channels::delete(&self.channel_id)
    }
}
