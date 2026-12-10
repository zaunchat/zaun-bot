//! [`ReactionManager`]: who reacted to a message, and removing reactions (zaun:bot 1.1).

use crate::host::{messages, reactions};
use crate::types::{HostError, Id};

/// A message's reactions, from `message.reactions()`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReactionManager {
    /// The message's channel.
    pub channel_id: Id,
    /// The message.
    pub message_id: Id,
}

impl ReactionManager {
    /// Adds the bot's reaction.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn add(&self, emoji: &str) -> Result<(), HostError> {
        messages::react(&self.channel_id, &self.message_id, emoji)
    }

    /// Members who reacted with `emoji`, up to `limit` (1-100) after `after`.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn users(
        &self,
        emoji: &str,
        after: Option<&str>,
        limit: u32,
    ) -> Result<Vec<Id>, HostError> {
        reactions::list(&self.channel_id, &self.message_id, emoji, after, limit)
    }

    /// Removes the bot's own reaction.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn remove_own(&self, emoji: &str) -> Result<(), HostError> {
        messages::unreact(&self.channel_id, &self.message_id, emoji)
    }

    /// Removes one member's reaction (`MANAGE_MESSAGES`).
    ///
    /// # Errors
    /// The host's refusal.
    pub fn remove(&self, emoji: &str, member_id: &str) -> Result<(), HostError> {
        reactions::remove(&self.channel_id, &self.message_id, emoji, member_id)
    }

    /// Removes every reaction with `emoji` (`MANAGE_MESSAGES`).
    ///
    /// # Errors
    /// The host's refusal.
    pub fn remove_emoji(&self, emoji: &str) -> Result<(), HostError> {
        reactions::clear(&self.channel_id, &self.message_id, Some(emoji))
    }

    /// Removes every reaction (`MANAGE_MESSAGES`).
    ///
    /// # Errors
    /// The host's refusal.
    pub fn remove_all(&self) -> Result<(), HostError> {
        reactions::clear(&self.channel_id, &self.message_id, None)
    }
}
