//! The [`Bot`] trait.

use crate::types::{
    ApplicationCommand, Channel, Choice, CommandData, CommunityProfile, ComponentData, Event, Id,
    InteractionData, Invite, InviteUse, Member, MemberBan, MemberRoles, MemberTimeout, MemberUnban,
    Message, ModalData, Presence, RawEvent, Reaction, Ready, Role, Typing, VoiceStateChange,
};
use crate::{Config, Context, InteractionContext};

/// The low-level bot: the world's exports as handlers over the plain WIT records, with an
/// [`InteractionContext`] beside each interaction's data. Most bots implement
/// [`EventHandler`](crate::EventHandler) instead (every `EventHandler` is a `Bot`). Every
/// handler has a no-op default; implement the ones you need.
///
/// The host calls one handler at a time, so `&mut self` state is safe. State lives only as
/// long as the instance; use [`crate::raw::storage`] for anything that must survive a restart.
///
/// Event handlers run only for events the manifest's `events` asks for (wire types such as
/// `message.created`, groups such as `messages`, `members`, `dms`, or `*`); see
/// `docs/events.md`. `on_ready` always runs first.
#[allow(unused_variables)]
pub trait Bot: Default + 'static {
    /// Whether the export drops a message's creation or deletion handed over again (a replay
    /// after a restart; [`framework::Seen`](crate::framework::Seen)). Set by the
    /// [`EventHandler`](crate::EventHandler) bridge; [`App`](crate::framework::App) keeps its own.
    #[doc(hidden)]
    const DEDUPE_EVENTS: bool = false;

    /// The bot started (each instance start, before [`Bot::commands`]): a good place to set
    /// its presence ([`crate::presence`]).
    fn on_start(&mut self, config: &Config) {
        let _ = config;
    }

    /// The owner changed the bot's configuration while it runs: every value again, as at
    /// start. The bot is not restarted; refresh whatever it derived from the old values.
    fn on_config(&mut self, config: &Config) {}

    /// The application commands to register when the bot starts.
    fn commands(&mut self, config: &Config) -> Vec<ApplicationCommand> {
        Vec::new()
    }

    /// Any interaction but autocomplete, before it is split by kind. The default sends commands
    /// to [`Bot::on_command`], clicks and selects to [`Bot::on_component`] and modal submits to
    /// [`Bot::on_modal`]; override it to take every interaction in one place.
    fn on_interaction_create(&mut self, ctx: InteractionContext, interaction: InteractionData) {
        crate::run::split_interaction(self, ctx, interaction);
    }

    /// A slash, user or message command was used. Answer within 3 s (or call
    /// [`InteractionContext::defer`]); the runtime defers automatically at 2.5 s.
    fn on_command(&mut self, ctx: InteractionContext, command: CommandData) {}

    /// A button was clicked or a select changed on one of the bot's messages.
    fn on_component(&mut self, ctx: InteractionContext, component: ComponentData) {}

    /// A modal the bot opened was submitted.
    fn on_modal(&mut self, ctx: InteractionContext, modal: ModalData) {}

    /// The invoker is typing in an option with `autocomplete`. Return up to 25 choices.
    fn on_autocomplete(&mut self, ctx: InteractionContext, command: CommandData) -> Vec<Choice> {
        Vec::new()
    }

    /// An autocomplete as the host sent it; the default reads the command and calls
    /// [`Bot::on_autocomplete`].
    #[doc(hidden)]
    fn on_autocomplete_raw(
        &mut self,
        ctx: InteractionContext,
        data: InteractionData,
    ) -> Vec<Choice> {
        match data {
            InteractionData::Autocomplete(command) | InteractionData::Command(command) => {
                self.on_autocomplete(ctx, command)
            }
            InteractionData::Component(_) | InteractionData::ModalSubmit(_) => Vec::new(),
        }
    }

    /// A timer from [`crate::raw::timers`] fired.
    fn on_timer(&mut self, id: u64, tag: String) {}

    /// Every event; the default calls the typed handlers below. Override it to see events
    /// raw, before (or instead of) them.
    fn on_event(&mut self, ctx: Context, event: Event) {
        crate::events::dispatch(self, ctx, event);
    }

    /// The bot's connection is up: its ids and community. Always the first event.
    fn on_ready(&mut self, ctx: Context, me: Ready) {}
    /// A message was posted (`messages`). `is_dm`: in a direct message with the bot.
    fn on_message_create(&mut self, ctx: Context, message: Message, is_dm: bool) {}
    /// A message was edited (`messages`): its text `before` the edit (only for a bot that reads
    /// the message whole, else `None`) and the new `message`.
    fn on_message_update(
        &mut self,
        ctx: Context,
        before: Option<String>,
        message: Message,
        is_dm: bool,
    ) {
    }
    /// A message was deleted (`messages`; always delivered with `message_content`). A bot that
    /// keeps message content must drop it.
    fn on_message_delete(&mut self, ctx: Context, channel_id: Id, message_id: Id) {}
    /// Messages were deleted together, by a ban or the channel's `retention` (`messages`; always
    /// delivered with `message_content`). A bot that keeps message content must drop them.
    fn on_message_delete_bulk(&mut self, ctx: Context, channel_id: Id, ids: Vec<Id>) {}
    /// A reaction was added (`reactions`).
    fn on_reaction_add(&mut self, ctx: Context, reaction: Reaction) {}
    /// A reaction was removed (`reactions`).
    fn on_reaction_remove(&mut self, ctx: Context, reaction: Reaction) {}
    /// A member joined (`members`, capability `members`), with the display name it chose.
    fn on_member_join(&mut self, ctx: Context, member: Member) {}
    /// A member's display name changed (`member.updated`; group `members`, capability
    /// `members`): the member renamed itself, a moderator with `MANAGE_NICKNAMES` renamed it,
    /// or the host renamed a bot. A custom status change sends it too, with the same name
    /// (`member` carries no status), so compare with the name you last saw before acting.
    ///
    /// Member events are batched per community (specification §10.5): the first after a
    /// quiet interval goes at once, later ones within 3 s wait for the next batch, so this can
    /// arrive up to about 3 s after the change. Only the member as others see it arrives: its
    /// `display_name` (there is no separate handle) and roles.
    fn on_member_update(&mut self, ctx: Context, member: Member) {}
    /// A member left, was kicked or banned (`members`).
    fn on_member_leave(&mut self, ctx: Context, member_id: Id) {}
    /// The bot itself was removed (`kicked`, `banned`); it stops right after.
    fn on_removed(&mut self, ctx: Context, reason: String) {}
    /// A member's roles changed (`members`).
    fn on_member_roles_update(&mut self, ctx: Context, roles: MemberRoles) {}
    /// A member was timed out, or their timeout cleared (`members`).
    fn on_member_timeout(&mut self, ctx: Context, timeout: MemberTimeout) {}
    /// A member was banned (`members`; only with `BAN_MEMBERS` or `VIEW_AUDIT_LOG`). They also
    /// leave ([`Bot::on_member_leave`]).
    fn on_member_ban(&mut self, ctx: Context, ban: MemberBan) {}
    /// A member's ban was lifted (`members`; as for [`Bot::on_member_ban`]).
    fn on_member_unban(&mut self, ctx: Context, unban: MemberUnban) {}
    /// A channel the bot can see was created (`channels`).
    fn on_channel_create(&mut self, ctx: Context, channel: Channel) {}
    /// A channel changed (`channels`).
    fn on_channel_update(&mut self, ctx: Context, channel: Channel) {}
    /// A channel was deleted, or the bot lost access (`channels`).
    fn on_channel_delete(&mut self, ctx: Context, channel_id: Id) {}
    /// A role was created (`roles`).
    fn on_role_create(&mut self, ctx: Context, role: Role) {}
    /// A role changed (`roles`).
    fn on_role_update(&mut self, ctx: Context, role: Role) {}
    /// A role was deleted (`roles`).
    fn on_role_delete(&mut self, ctx: Context, role_id: Id) {}
    /// Members are typing in a channel the bot can see (`typing`).
    fn on_typing_start(&mut self, ctx: Context, typing: Typing) {}
    /// A member's presence changed (`presence`, capability `presence`).
    fn on_presence_update(&mut self, ctx: Context, presence: Presence) {}
    /// The community's settings changed (`community`).
    fn on_community_update(&mut self, ctx: Context, profile: CommunityProfile) {}
    /// A bot's command list changed (`commands`); its bot id.
    fn on_commands_update(&mut self, ctx: Context, bot_id: Id) {}
    /// A DM with the bot was opened, by the bot or a member (`dms`, capability `dms`).
    fn on_dm_open(&mut self, ctx: Context, channel: Channel) {}
    /// The bot closed a DM (`dms`).
    fn on_dm_close(&mut self, ctx: Context, channel_id: Id) {}
    /// A member joined or left a voice channel, or (un)muted or (un)deafened (`voice`). Not the
    /// bot's own stay: that is [`Bot::on_voice_event`].
    fn on_voice_state_update(&mut self, ctx: Context, state: VoiceStateChange) {}
    /// An invitation was created (`invites`; only with `MANAGE_INVITES`).
    fn on_invite_create(&mut self, ctx: Context, invite: Invite) {}
    /// Someone joined, or asked to, through an invitation (`invites`).
    fn on_invite_use(&mut self, ctx: Context, used: InviteUse) {}
    /// An event without a typed handler: its wire type and JSON body.
    fn on_raw(&mut self, ctx: Context, event: RawEvent) {}

    /// Something happened in the bot's voice stay or player ([`crate::Voice`]): a track
    /// started, ended or failed, someone joined or left, or the stay ended.
    fn on_voice_event(&mut self, event: crate::voice::VoiceEvent) {}

    /// A member's post or edit, held until the bot decides (capability `review`; see
    /// [`crate::review`]). The sender waits, so answer fast: past the host's review timeout
    /// (3 s by default) the community's `review_failure` decides instead. The default allows
    /// everything.
    fn on_review(&mut self, item: crate::review::ReviewItem) -> crate::review::Verdict {
        crate::review::Verdict::Allow
    }
}
