//! Methods on the members and messages handlers receive, so a handler acts on what it holds:
//! `ctx.member.send("Here are your details")`, `message.reply("pong")`, `message.pin()`,
//! `member.kick(None)`, `member.ban(None, None)`.
//! Every call is an ordinary command on the bot's member, checked by the host.

use crate::types::{HostError, Id, Member, Message, MessageBody, Timestamp};
use crate::{Reply, community, messages};

fn body(reply: impl Into<Reply>) -> MessageBody {
    reply.into().build()
}

impl Member {
    /// Sends the member a direct message (capability `dms`), opening the DM when needed.
    /// Returns the DM's channel id and the message id.
    ///
    /// # Errors
    /// `FORBIDDEN` with detail `dms_closed` when the member does not take DMs from bots.
    pub fn send(&self, reply: impl Into<Reply>) -> Result<(Id, Id), HostError> {
        messages::dm(&self.member_id, &body(reply))
    }

    /// Removes the member from the community (`KICK_MEMBERS`).
    ///
    /// # Errors
    /// The host's refusal.
    pub fn kick(&self, reason: Option<&str>) -> Result<(), HostError> {
        community::kick(&self.member_id, reason)
    }

    /// Renames the member (`MANAGE_NICKNAMES`, and above them in the hierarchy): 1-32
    /// characters.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn set_display_name(&self, display_name: &str) -> Result<(), HostError> {
        community::set_display_name(&self.member_id, display_name)
    }

    /// Bans the member (`BAN_MEMBERS`), deleting their messages of the last
    /// `delete_message_seconds` (at most seven days); see [`crate::moderation::ban`].
    ///
    /// # Errors
    /// The host's refusal.
    pub fn ban(
        &self,
        reason: Option<&str>,
        delete_message_seconds: Option<u32>,
    ) -> Result<(), HostError> {
        community::ban(&self.member_id, reason, delete_message_seconds)
    }

    /// Times the member out until `until` (ms since the epoch); `None` clears it
    /// (`TIMEOUT_MEMBERS`).
    ///
    /// # Errors
    /// The host's refusal.
    pub fn timeout(&self, until: Option<Timestamp>, reason: Option<&str>) -> Result<(), HostError> {
        community::timeout(&self.member_id, until, reason)
    }

    /// Gives the member a role below the bot's own (`MANAGE_ROLES`).
    ///
    /// # Errors
    /// The host's refusal.
    pub fn add_role(&self, role_id: &str) -> Result<(), HostError> {
        community::add_role(&self.member_id, role_id)
    }

    /// Takes a role away (`MANAGE_ROLES`).
    ///
    /// # Errors
    /// The host's refusal.
    pub fn remove_role(&self, role_id: &str) -> Result<(), HostError> {
        community::remove_role(&self.member_id, role_id)
    }

    /// Whether the member had `role_id` when the bot saw it.
    #[must_use]
    pub fn has_role(&self, role_id: &str) -> bool {
        self.role_ids.iter().any(|r| r == role_id)
    }

    /// Whether the member is a bot.
    #[must_use]
    pub fn is_bot(&self) -> bool {
        self.bot_id.is_some()
    }
}

impl Message {
    /// Replies in the same channel. Returns the reply's id.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn reply(&self, reply: impl Into<Reply>) -> Result<Id, HostError> {
        messages::send(&self.channel_id, &body(reply), Some(&self.message_id))
    }

    /// Edits it (the bot's own messages only).
    ///
    /// # Errors
    /// The host's refusal.
    pub fn edit(&self, reply: impl Into<Reply>) -> Result<(), HostError> {
        messages::edit(&self.channel_id, &self.message_id, &body(reply))
    }

    /// Deletes it (the bot's own, or any with `MANAGE_MESSAGES`).
    ///
    /// # Errors
    /// The host's refusal.
    pub fn delete(&self) -> Result<(), HostError> {
        messages::delete(&self.channel_id, &self.message_id)
    }

    /// Adds a reaction.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn react(&self, emoji: &str) -> Result<(), HostError> {
        messages::react(&self.channel_id, &self.message_id, emoji)
    }

    /// Removes the bot's own reaction.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn unreact(&self, emoji: &str) -> Result<(), HostError> {
        messages::unreact(&self.channel_id, &self.message_id, emoji)
    }

    /// Pins it (`PIN_MESSAGES`; at most 250 pins per channel). Pinning a pinned message
    /// changes nothing.
    ///
    /// # Errors
    /// The host's refusal: `CONFLICT` at the channel's limit or for a system message.
    pub fn pin(&self) -> Result<(), HostError> {
        messages::pin(&self.channel_id, &self.message_id)
    }

    /// Unpins it (`PIN_MESSAGES`).
    ///
    /// # Errors
    /// The host's refusal.
    pub fn unpin(&self) -> Result<(), HostError> {
        messages::unpin(&self.channel_id, &self.message_id)
    }
}
