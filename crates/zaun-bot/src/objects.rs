//! Methods on the members and messages handlers receive, so a handler acts on what it holds:
//! `member.send("Here are your details")`, `message.reply("pong")`, `message.pin()`,
//! `member.kick(None)`, `member.roles().add(id)`, `member.ban(None, None)`.
//! Every call is an ordinary command on the bot's member, checked by the host.

use crate::CreateMessage;
use crate::host::{community, messages};
use crate::managers::{ChannelHandle, MemberRoleManager, MemberVoice, ReactionManager};
use crate::types::{HostError, Id, Member, Message, MessageBody, Timestamp};

fn body(reply: impl Into<CreateMessage>) -> MessageBody {
    reply.into().build()
}

impl Member {
    /// Its id.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.member_id
    }

    /// Its roles: `ids`, `has`, `add`, `remove` (and [`Member::set_roles`] for a whole set).
    #[must_use]
    pub const fn roles(&self) -> MemberRoleManager<'_> {
        MemberRoleManager { member: self }
    }

    /// Its voice: the channel it is in, and moderation (`set_mute`, `set_deaf`, `set_channel`,
    /// `disconnect`).
    #[must_use]
    pub const fn voice(&self) -> MemberVoice<'_> {
        MemberVoice { member: self }
    }

    /// Sends the member a direct message (capability `dms`), opening the DM when needed.
    /// Returns the DM's channel id and the message id.
    ///
    /// # Errors
    /// `FORBIDDEN` with detail `dms_closed` when the member does not take DMs from bots.
    pub fn send(&self, reply: impl Into<CreateMessage>) -> Result<(Id, Id), HostError> {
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
    pub fn set_nickname(&self, display_name: &str) -> Result<(), HostError> {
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
    /// Its id.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.message_id
    }

    /// Its channel, to send to or read from.
    #[must_use]
    pub fn channel(&self) -> ChannelHandle {
        ChannelHandle::new(self.channel_id.clone())
    }

    /// Its reactions: who reacted, and removing them (zaun:bot 1.1 but `add`/`remove_own`).
    #[must_use]
    pub fn reactions(&self) -> ReactionManager {
        ReactionManager {
            channel_id: self.channel_id.clone(),
            message_id: self.message_id.clone(),
        }
    }

    /// Replies in the same channel. Returns the reply's id.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn reply(&self, reply: impl Into<CreateMessage>) -> Result<Id, HostError> {
        messages::send(&self.channel_id, &body(reply), Some(&self.message_id))
    }

    /// Edits it (the bot's own messages only).
    ///
    /// # Errors
    /// The host's refusal.
    pub fn edit(&self, reply: impl Into<CreateMessage>) -> Result<(), HostError> {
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
