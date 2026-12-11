//! [`Context`]: the bot itself, handed to every handler; and the dispatch of [`Event`]s to the
//! typed handlers of the low-level [`Bot`] trait.

use crate::host::{log, messages};
use crate::types::{Event, HostError, Id, Message, Ready};
use crate::{Bot, ChannelHandle, Community, CreateMessage};

/// The bot as its handlers see it: who it is, its community, its log. Every handler gets one
/// (`ctx: &Context`).
///
/// Host calls need no context in Zaun (the host knows which bot calls), so the objects act on
/// their own (`message.reply("pong")?`); the context is for what belongs to the bot as a whole.
#[derive(Debug, Clone, Default)]
pub struct Context {
    /// Who and where the bot is, once `ready` has run (always, for every later event and
    /// interaction; `None` only in `start`).
    pub me: Option<Ready>,
}

impl Context {
    /// The context of the current call (the identity from the last `ready`).
    #[must_use]
    pub fn current() -> Self {
        Self {
            me: crate::run::me(),
        }
    }

    /// Who and where the bot is (`None` before `ready`).
    #[must_use]
    pub const fn me(&self) -> Option<&Ready> {
        self.me.as_ref()
    }

    /// The community the bot runs in: its managers (`members()`, `channels()`, `roles()`, …).
    #[must_use]
    pub fn community(&self) -> Community {
        Community {
            id: self.me.as_ref().map(|me| me.community_id.clone()),
        }
    }

    /// The members the bot has seen, answered without host calls where it can:
    /// `ctx.members().is_bot(id)`, `.display_name(id)`, `.has_role(id, role)`, `.fetch(id)`.
    /// See [`MemberCache`](crate::MemberCache).
    #[must_use]
    pub const fn members(&self) -> crate::MemberCache {
        crate::MemberCache
    }

    /// A channel by id, to send to or read from without fetching it first.
    #[must_use]
    pub fn channel(&self, channel_id: impl Into<Id>) -> ChannelHandle {
        ChannelHandle::new(channel_id)
    }

    /// The bot's log (`zaun-host bot logs`). Never write secrets or message content there.
    #[must_use]
    pub const fn log(&self) -> Log {
        Log
    }

    /// Sends a message to a channel (as a reply when the message says
    /// [`reply_to`](CreateMessage::reply_to)). Returns its id.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn send(
        &self,
        channel_id: &str,
        message: impl Into<CreateMessage>,
    ) -> Result<Id, HostError> {
        let (body, reply_to) = message.into().into_parts();
        messages::send(channel_id, &body, reply_to.as_deref())
    }

    /// Sends a direct message to a member (capability `dms`). Returns the DM's channel id and
    /// the message id. `FORBIDDEN` with reason `dms_closed` when the member does not take DMs
    /// from bots or closed this one.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn dm(
        &self,
        member_id: &str,
        message: impl Into<CreateMessage>,
    ) -> Result<(Id, Id), HostError> {
        messages::dm(member_id, &message.into().build())
    }

    /// Whether `member_id` is the bot itself (to ignore its own messages).
    #[must_use]
    pub fn is_me(&self, member_id: &str) -> bool {
        self.me.as_ref().is_some_and(|me| me.member_id == member_id)
    }

    /// Whether `message` mentions the bot: by its member id, by `@everyone`, or by one of its
    /// roles. Only when the message names roles does it read the bot's own roles, from the
    /// [member cache](crate::MemberCache) (asking the host on a miss); a refusal there counts
    /// as not mentioned.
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
            && crate::MemberCache
                .fetch(&me.member_id)
                .is_ok_and(|mine| m.includes(&me.member_id, &mine.role_ids))
    }
}

/// The bot's log, from [`Context::log`]. Lines go to the host's log for this bot, which the
/// community's operator reads.
#[derive(Debug, Clone, Copy, Default)]
pub struct Log;

impl Log {
    /// An `info` line.
    pub fn info(&self, line: impl AsRef<str>) {
        log::write(log::Level::Info, line.as_ref());
    }
    /// A `warn` line.
    pub fn warn(&self, line: impl AsRef<str>) {
        log::write(log::Level::Warn, line.as_ref());
    }
    /// An `error` line.
    pub fn error(&self, line: impl AsRef<str>) {
        log::write(log::Level::Error, line.as_ref());
    }
    /// A `debug` line.
    pub fn debug(&self, line: impl AsRef<str>) {
        log::write(log::Level::Debug, line.as_ref());
    }
}

/// Calls the [`Bot`] handler for `event`.
pub fn dispatch<B: Bot>(bot: &mut B, ctx: Context, event: Event) {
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
