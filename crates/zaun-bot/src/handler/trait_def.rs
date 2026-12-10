//! The [`EventHandler`] trait.

use crate::review::{ReviewItem, Verdict};
use crate::types::{
    Channel, CommunityProfile, Id, Invite, InviteUse, Member, MemberBan, MemberRoles,
    MemberTimeout, MemberUnban, Message, Presence, RawEvent, Reaction, Ready, Role, Typing,
    VoiceStateChange,
};
use crate::voice::VoiceEvent;
use crate::{Config, Context, CreateCommand, Interaction, Result};

/// A bot, as one handler per event. Every handler has a default that does nothing; implement
/// the ones you need, and export the type with [`export_bot!`](crate::export_bot).
///
/// - Each gets the bot's [`Context`] and the objects the event is about, which act on their
///   own: `msg.reply("pong")?`, `member.roles().add(id)?`, `cmd.reply("done")?`.
/// - Each returns [`Result`]: `?` works on every call. An error from
///   [`interaction_create`](Self::interaction_create) answers the invoker ephemerally (its
///   sentence; host refusals in plain words) and logs host refusals; from any other handler it
///   is logged.
/// - The host calls one handler at a time, so `&mut self` state is safe. It lives as long as
///   the instance; keep what must survive a restart in storage ([`crate::kv::Store`]).
/// - Calls are synchronous: each one has finished when it returns. There is nothing to await.
/// - Events arrive only for what the manifest's `events` asks for (`docs/events.md`). A
///   message's creation or deletion handed over again (after a restart) is dropped.
/// - For routes per command and button, with guards and cooldowns, implement
///   [`Framework`](crate::framework::Framework) too and export `App<YourBot>`: routes go first,
///   and what no route takes reaches these handlers.
#[allow(unused_variables)]
pub trait EventHandler: Default + 'static {
    /// The instance started, before `ready` (`ctx.me()` is `None`): read the configuration,
    /// set a presence.
    fn start(&mut self, ctx: &Context, config: &Config) -> Result {
        Ok(())
    }
    /// The owner changed the configuration while the bot runs: every value again.
    fn config_update(&mut self, ctx: &Context, config: &Config) -> Result {
        Ok(())
    }
    /// The application commands to register at start.
    fn commands(&mut self, config: &Config) -> Vec<CreateCommand> {
        Vec::new()
    }

    /// Every event, before its handler: feed a [`Cache`](crate::Cache) here
    /// (`self.cache.apply(event)`).
    fn before_event(&mut self, ctx: &Context, event: &crate::types::Event) -> Result {
        Ok(())
    }

    /// The bot's connection is up: its ids and community. Always the first event.
    fn ready(&mut self, ctx: &Context, ready: Ready) -> Result {
        Ok(())
    }
    /// A message was posted in a channel (`messages`); a DM goes to
    /// [`direct_message`](Self::direct_message), which by default comes here too.
    fn message_create(&mut self, ctx: &Context, message: Message) -> Result {
        Ok(())
    }
    /// A message in a direct message with the bot (`dms`). By default: `message_create`.
    fn direct_message(&mut self, ctx: &Context, message: Message) -> Result {
        self.message_create(ctx, message)
    }
    /// A message was edited (`messages`): its text before (only for a bot that reads it
    /// whole) and the message now.
    fn message_update(
        &mut self,
        ctx: &Context,
        old_content: Option<String>,
        message: Message,
    ) -> Result {
        Ok(())
    }
    /// A message was deleted (`messages`). A bot that keeps message content must drop it.
    fn message_delete(&mut self, ctx: &Context, channel_id: Id, message_id: Id) -> Result {
        Ok(())
    }
    /// Messages were deleted together, by a ban or the channel's retention (`messages`).
    fn message_delete_bulk(
        &mut self,
        ctx: &Context,
        channel_id: Id,
        message_ids: Vec<Id>,
    ) -> Result {
        Ok(())
    }
    /// A reaction was added (`reactions`).
    fn reaction_add(&mut self, ctx: &Context, reaction: Reaction) -> Result {
        Ok(())
    }
    /// A reaction was removed (`reactions`).
    fn reaction_remove(&mut self, ctx: &Context, reaction: Reaction) -> Result {
        Ok(())
    }

    /// A member joined (`members`, capability `members`).
    fn member_add(&mut self, ctx: &Context, member: Member) -> Result {
        Ok(())
    }
    /// A member's name or custom status changed (`members`; batched, up to ~3 s late).
    fn member_update(&mut self, ctx: &Context, member: Member) -> Result {
        Ok(())
    }
    /// A member left, was kicked or banned (`members`).
    fn member_remove(&mut self, ctx: &Context, member_id: Id) -> Result {
        Ok(())
    }
    /// A member's roles changed (`members`).
    fn member_roles_update(&mut self, ctx: &Context, roles: MemberRoles) -> Result {
        Ok(())
    }
    /// A member was timed out, or the timeout cleared (`members`).
    fn member_timeout(&mut self, ctx: &Context, timeout: MemberTimeout) -> Result {
        Ok(())
    }
    /// A member was banned (`members`; with `BAN_MEMBERS` or `VIEW_AUDIT_LOG`).
    fn ban_add(&mut self, ctx: &Context, ban: MemberBan) -> Result {
        Ok(())
    }
    /// A ban was lifted (`members`; as [`ban_add`](Self::ban_add)).
    fn ban_remove(&mut self, ctx: &Context, unban: MemberUnban) -> Result {
        Ok(())
    }
    /// The bot itself was removed (`kicked`, `banned`); it stops right after.
    fn removed(&mut self, ctx: &Context, reason: String) -> Result {
        Ok(())
    }

    /// A channel the bot can see was created (`channels`).
    fn channel_create(&mut self, ctx: &Context, channel: Channel) -> Result {
        Ok(())
    }
    /// A channel changed (`channels`).
    fn channel_update(&mut self, ctx: &Context, channel: Channel) -> Result {
        Ok(())
    }
    /// A channel was deleted, or the bot lost access (`channels`).
    fn channel_delete(&mut self, ctx: &Context, channel_id: Id) -> Result {
        Ok(())
    }
    /// A role was created (`roles`).
    fn role_create(&mut self, ctx: &Context, role: Role) -> Result {
        Ok(())
    }
    /// A role changed (`roles`).
    fn role_update(&mut self, ctx: &Context, role: Role) -> Result {
        Ok(())
    }
    /// A role was deleted (`roles`).
    fn role_delete(&mut self, ctx: &Context, role_id: Id) -> Result {
        Ok(())
    }

    /// Members are typing in a channel (`typing`): the whole list.
    fn typing_start(&mut self, ctx: &Context, typing: Typing) -> Result {
        Ok(())
    }
    /// A member's presence changed (`presence`, capability `presence`).
    fn presence_update(&mut self, ctx: &Context, presence: Presence) -> Result {
        Ok(())
    }
    /// The community's settings changed (`community`).
    fn community_update(&mut self, ctx: &Context, profile: CommunityProfile) -> Result {
        Ok(())
    }
    /// A bot's command list changed (`commands`); its bot id.
    fn commands_update(&mut self, ctx: &Context, bot_id: Id) -> Result {
        Ok(())
    }
    /// A DM with the bot was opened (`dms`).
    fn dm_open(&mut self, ctx: &Context, channel: Channel) -> Result {
        Ok(())
    }
    /// The bot closed a DM (`dms`).
    fn dm_close(&mut self, ctx: &Context, channel_id: Id) -> Result {
        Ok(())
    }
    /// A member joined, left, (un)muted or (un)deafened in voice (`voice`).
    fn voice_state_update(&mut self, ctx: &Context, state: VoiceStateChange) -> Result {
        Ok(())
    }
    /// An invitation was created (`invites`; with `MANAGE_INVITES`).
    fn invite_create(&mut self, ctx: &Context, invite: Invite) -> Result {
        Ok(())
    }
    /// Someone joined, or asked to, through an invitation (`invites`).
    fn invite_use(&mut self, ctx: &Context, used: InviteUse) -> Result {
        Ok(())
    }
    /// AutoMod acted on a message or a name (zaun:bot 1.1 host; feature `json`).
    #[cfg(feature = "json")]
    fn automod_action(
        &mut self,
        ctx: &Context,
        alert: crate::automod_alert::AutomodAlert,
    ) -> Result {
        Ok(())
    }
    /// An event without a typed handler: its wire type and JSON body.
    fn raw(&mut self, ctx: &Context, event: RawEvent) -> Result {
        Ok(())
    }

    /// A command, click, select, modal submit or autocomplete. Answer within 3 s (or
    /// `defer`); the runtime defers at 2.5 s. An autocomplete answers with `respond`.
    fn interaction_create(&mut self, ctx: &Context, interaction: Interaction) -> Result {
        Ok(())
    }
    /// A timer from [`crate::Scheduler`] or [`crate::raw::timers`] fired.
    fn timer(&mut self, ctx: &Context, id: u64, tag: String) -> Result {
        Ok(())
    }
    /// Something happened in the bot's voice stay or player ([`crate::Voice`]): a track
    /// started, ended or failed, someone joined or left, the audio stream wants more.
    fn voice_event(&mut self, ctx: &Context, event: VoiceEvent) -> Result {
        Ok(())
    }
    /// A member's post or edit, held until the bot decides (capability `review`). Answer fast:
    /// past the host's review timeout the community's `review_failure` decides. Default: allow.
    fn review(&mut self, ctx: &Context, item: ReviewItem) -> Verdict {
        Verdict::Allow
    }
}
