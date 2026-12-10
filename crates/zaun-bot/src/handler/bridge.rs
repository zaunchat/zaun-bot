//! Runs an [`EventHandler`] as a [`Bot`]: the export calls the bot, the bot calls the handlers.

use super::EventHandler;
use crate::review::{ReviewItem, Verdict};
use crate::types::{ApplicationCommand, Choice, Event, InteractionData};
use crate::voice::VoiceEvent;
use crate::{Bot, Config, Context, Interaction, InteractionContext};

/// Logs a handler's error (`what`: which handler).
pub(crate) fn log_error(what: &str, result: crate::Result) {
    if let Err(e) = result {
        Context::current().log().warn(format!("{what}: {e}"));
    }
}

/// Runs `interaction_create`; an error answers the invoker (see
/// [`reply_error`](crate::framework::reply_error)), or is logged for an autocomplete.
pub fn run_interaction<H: EventHandler>(handler: &mut H, ctx: &Context, interaction: Interaction) {
    let report = match &interaction {
        Interaction::Autocomplete(_) => None,
        other => Some(other.context().clone()),
    };
    if let Err(e) = handler.interaction_create(ctx, interaction) {
        match report {
            Some(ictx) => crate::framework::reply_error(&ictx, &e),
            None => log_error("autocomplete", Err(e)),
        }
    }
}

/// Runs an autocomplete through `interaction_create`; the choices it responded with (≤ 25).
pub(crate) fn autocomplete<H: EventHandler>(
    handler: &mut H,
    ictx: InteractionContext,
    data: InteractionData,
) -> Vec<Choice> {
    let interaction = Interaction::new(ictx, data);
    let Interaction::Autocomplete(a) = &interaction else {
        return Vec::new();
    };
    let choices = a.responses();
    run_interaction(handler, &Context::current(), interaction);
    let mut out = choices.take();
    out.truncate(25);
    out
}

/// Calls the handler for `event`; logs its error.
pub fn dispatch_event<H: EventHandler>(h: &mut H, ctx: &Context, event: Event) {
    log_error("before_event", h.before_event(ctx, &event));
    let (what, result): (&str, crate::Result) = match event {
        Event::Ready(r) => ("ready", h.ready(ctx, r)),
        Event::MessageCreated(m) if m.is_dm => ("direct_message", h.direct_message(ctx, m.message)),
        Event::MessageCreated(m) => ("message_create", h.message_create(ctx, m.message)),
        Event::MessageUpdated(m) => ("message_update", h.message_update(ctx, m.before, m.message)),
        Event::MessageDeleted(d) => (
            "message_delete",
            h.message_delete(ctx, d.channel_id, d.message_id),
        ),
        Event::MessagesBulkDeleted(d) => (
            "message_delete_bulk",
            h.message_delete_bulk(ctx, d.channel_id, d.message_ids),
        ),
        Event::ReactionAdded(r) => ("reaction_add", h.reaction_add(ctx, r)),
        Event::ReactionRemoved(r) => ("reaction_remove", h.reaction_remove(ctx, r)),
        Event::MemberJoined(m) => ("member_add", h.member_add(ctx, m)),
        Event::MemberUpdated(m) => ("member_update", h.member_update(ctx, m)),
        Event::MemberLeft(id) => ("member_remove", h.member_remove(ctx, id)),
        Event::MemberRemoved(reason) => ("removed", h.removed(ctx, reason)),
        Event::MemberRolesUpdated(r) => ("member_roles_update", h.member_roles_update(ctx, r)),
        Event::MemberTimedOut(t) => ("member_timeout", h.member_timeout(ctx, t)),
        Event::MemberBanned(b) => ("ban_add", h.ban_add(ctx, b)),
        Event::MemberUnbanned(u) => ("ban_remove", h.ban_remove(ctx, u)),
        Event::ChannelCreated(c) => ("channel_create", h.channel_create(ctx, c)),
        Event::ChannelUpdated(c) => ("channel_update", h.channel_update(ctx, c)),
        Event::ChannelDeleted(id) => ("channel_delete", h.channel_delete(ctx, id)),
        Event::RoleCreated(r) => ("role_create", h.role_create(ctx, r)),
        Event::RoleUpdated(r) => ("role_update", h.role_update(ctx, r)),
        Event::RoleDeleted(id) => ("role_delete", h.role_delete(ctx, id)),
        Event::TypingStarted(t) => ("typing_start", h.typing_start(ctx, t)),
        Event::PresenceUpdated(p) => ("presence_update", h.presence_update(ctx, p)),
        Event::CommunityUpdated(c) => ("community_update", h.community_update(ctx, c)),
        Event::CommandUpdated(id) => ("commands_update", h.commands_update(ctx, id)),
        Event::DmCreated(c) => ("dm_open", h.dm_open(ctx, c)),
        Event::DmClosed(id) => ("dm_close", h.dm_close(ctx, id)),
        Event::VoiceStateUpdated(v) => ("voice_state_update", h.voice_state_update(ctx, v)),
        Event::InviteCreated(i) => ("invite_create", h.invite_create(ctx, i)),
        Event::InviteUsed(u) => ("invite_use", h.invite_use(ctx, u)),
        Event::Other(raw) => other(h, ctx, raw),
    };
    log_error(what, result);
}

#[cfg(feature = "json")]
fn other<H: EventHandler>(
    h: &mut H,
    ctx: &Context,
    raw: crate::types::RawEvent,
) -> (&'static str, crate::Result) {
    match raw.automod_alert() {
        Some(alert) => ("automod_action", h.automod_action(ctx, alert)),
        None => ("raw", h.raw(ctx, raw)),
    }
}

#[cfg(not(feature = "json"))]
fn other<H: EventHandler>(
    h: &mut H,
    ctx: &Context,
    raw: crate::types::RawEvent,
) -> (&'static str, crate::Result) {
    ("raw", h.raw(ctx, raw))
}

/// The commands an [`EventHandler`] registers, as the host takes them.
pub(crate) fn commands<H: EventHandler>(h: &mut H, config: &Config) -> Vec<ApplicationCommand> {
    h.commands(config)
        .into_iter()
        .map(crate::CreateCommand::build)
        .collect()
}

/// Every [`EventHandler`] is a [`Bot`], so `export_bot!(MyBot)` exports it.
impl<H: EventHandler> Bot for H {
    const DEDUPE_EVENTS: bool = true;

    fn on_start(&mut self, config: &Config) {
        log_error("start", self.start(&Context::current(), config));
    }
    fn on_config(&mut self, config: &Config) {
        log_error(
            "config_update",
            self.config_update(&Context::current(), config),
        );
    }
    fn commands(&mut self, config: &Config) -> Vec<ApplicationCommand> {
        commands(self, config)
    }
    fn on_interaction_create(&mut self, ctx: InteractionContext, data: InteractionData) {
        run_interaction(self, &Context::current(), Interaction::new(ctx, data));
    }
    fn on_autocomplete_raw(
        &mut self,
        ctx: InteractionContext,
        data: InteractionData,
    ) -> Vec<Choice> {
        autocomplete(self, ctx, data)
    }
    fn on_timer(&mut self, id: u64, tag: String) {
        log_error("timer", self.timer(&Context::current(), id, tag));
    }
    fn on_event(&mut self, ctx: Context, event: Event) {
        dispatch_event(self, &ctx, event);
    }
    fn on_voice_event(&mut self, event: VoiceEvent) {
        log_error("voice_event", self.voice_event(&Context::current(), event));
    }
    fn on_review(&mut self, item: ReviewItem) -> Verdict {
        self.review(&Context::current(), item)
    }
}
