//! [`EventContext`]: what an event handler can do, and the dispatch of [`Event`]s to the
//! typed handlers of [`Bot`].

use crate::types::{Event, HostError, Id, Message, MessageBody, Ready};
use crate::{Bot, Reply, messages};

/// What an event handler can do: send, reply, react, delete and send direct messages. Every
/// call is an ordinary command on the bot's member, checked by the host.
#[derive(Debug, Clone, Default)]
pub struct EventContext {
    /// Who and where the bot is, once `on_ready` has run (always, for every later event).
    pub me: Option<Ready>,
}

impl EventContext {
    /// Sends a message to a channel. Returns its id.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn send(&self, channel_id: &str, reply: impl Into<Reply>) -> Result<Id, HostError> {
        let body: MessageBody = reply.into().build();
        messages::send(channel_id, &body, None)
    }

    /// Replies to a message, in its channel.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn reply_to(&self, message: &Message, reply: impl Into<Reply>) -> Result<Id, HostError> {
        let body: MessageBody = reply.into().build();
        messages::send(&message.channel_id, &body, Some(&message.message_id))
    }

    /// Adds a reaction.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn react(&self, message: &Message, emoji: &str) -> Result<(), HostError> {
        messages::react(&message.channel_id, &message.message_id, emoji)
    }

    /// Deletes a message (the bot's own, or any with `MANAGE_MESSAGES`).
    ///
    /// # Errors
    /// The host's refusal.
    pub fn delete_message(&self, message: &Message) -> Result<(), HostError> {
        messages::delete(&message.channel_id, &message.message_id)
    }

    /// Sends a direct message to a member (capability `dms`). Returns the DM's channel id and
    /// the message id. `FORBIDDEN` with reason `dms_closed` when the member does not take DMs
    /// from bots or closed this one.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn dm(&self, member_id: &str, reply: impl Into<Reply>) -> Result<(Id, Id), HostError> {
        let body: MessageBody = reply.into().build();
        messages::dm(member_id, &body)
    }

    /// Whether `member_id` is the bot itself (to ignore its own messages).
    #[must_use]
    pub fn is_me(&self, member_id: &str) -> bool {
        self.me.as_ref().is_some_and(|me| me.member_id == member_id)
    }

    /// Whether `message` mentions the bot: by its member id, by `@everyone`, or by one of its
    /// roles. Only when the message names roles does it ask the host for the bot's own roles
    /// (`community::get_member`); a refusal there counts as not mentioned.
    #[must_use]
    pub fn mentions_me(&self, message: &Message) -> bool {
        let Some(me) = &self.me else {
            return false;
        };
        let m = &message.mentions;
        if m.everyone || m.has_member(&me.member_id) {
            return true;
        }
        !m.roles.is_empty()
            && crate::community::get_member(&me.member_id)
                .is_ok_and(|mine| m.includes(&me.member_id, &mine.role_ids))
    }
}

/// Calls the [`Bot`] handler for `event`.
pub fn dispatch<B: Bot>(bot: &mut B, ctx: EventContext, event: Event) {
    match event {
        Event::Ready(r) => bot.on_ready(ctx, r),
        Event::MessageCreated(m) => bot.on_message_create(ctx, m.message, m.is_dm),
        Event::MessageUpdated(m) => bot.on_message_update(ctx, m.before, m.message, m.is_dm),
        Event::MessageDeleted(d) => bot.on_message_delete(ctx, d.channel_id, d.message_id),
        Event::MessagesBulkDeleted(d) => {
            bot.on_message_delete_bulk(ctx, d.channel_id, d.message_ids)
        }
        Event::ReactionAdded(r) => bot.on_reaction_add(ctx, r),
        Event::ReactionRemoved(r) => bot.on_reaction_remove(ctx, r),
        Event::MemberJoined(m) => bot.on_member_join(ctx, m),
        Event::MemberUpdated(m) => bot.on_member_update(ctx, m),
        Event::MemberLeft(id) => bot.on_member_leave(ctx, id),
        Event::MemberRemoved(reason) => bot.on_removed(ctx, reason),
        Event::MemberRolesUpdated(r) => bot.on_member_roles_update(ctx, r),
        Event::MemberTimedOut(t) => bot.on_member_timeout(ctx, t),
        Event::MemberBanned(b) => bot.on_member_ban(ctx, b),
        Event::MemberUnbanned(u) => bot.on_member_unban(ctx, u),
        Event::ChannelCreated(c) => bot.on_channel_create(ctx, c),
        Event::ChannelUpdated(c) => bot.on_channel_update(ctx, c),
        Event::ChannelDeleted(id) => bot.on_channel_delete(ctx, id),
        Event::RoleCreated(r) => bot.on_role_create(ctx, r),
        Event::RoleUpdated(r) => bot.on_role_update(ctx, r),
        Event::RoleDeleted(id) => bot.on_role_delete(ctx, id),
        Event::TypingStarted(t) => bot.on_typing_start(ctx, t),
        Event::PresenceUpdated(p) => bot.on_presence_update(ctx, p),
        Event::CommunityUpdated(c) => bot.on_community_update(ctx, c),
        Event::CommandUpdated(bot_id) => bot.on_commands_update(ctx, bot_id),
        Event::DmCreated(c) => bot.on_dm_open(ctx, c),
        Event::DmClosed(id) => bot.on_dm_close(ctx, id),
        Event::VoiceStateUpdated(v) => bot.on_voice_state_update(ctx, v),
        Event::InviteCreated(i) => bot.on_invite_create(ctx, i),
        Event::InviteUsed(u) => bot.on_invite_use(ctx, u),
        Event::Other(raw) => bot.on_raw(ctx, raw),
    }
}
