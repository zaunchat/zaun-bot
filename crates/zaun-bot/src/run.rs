//! Glue between the generated `Guest` exports and [`Bot`]. Used by
//! [`export_bot!`](crate::export_bot); not a public API.

use crate::types::{Choice, Interaction, InteractionData, Registration};
use crate::{Bot, Config, InteractionContext};

/// `init`: asks the bot for its commands.
pub fn init<B: Bot>(bot: &mut B, config: Vec<(String, String)>) -> Registration {
    let config = Config(config);
    bot.on_start(&config);
    Registration {
        commands: bot.commands(&config),
    }
}

/// `on-config-change`: hands the new configuration to the bot.
pub fn config<B: Bot>(bot: &mut B, config: Vec<(String, String)>) {
    bot.on_config(&Config(config));
}

/// `on-interaction`: hands it to [`Bot::on_interaction_create`].
pub fn interaction<B: Bot>(bot: &mut B, interaction: Interaction) {
    remember_interaction(&interaction);
    let (ctx, data) = InteractionContext::split(interaction);
    bot.on_interaction_create(ctx, data);
}

/// [`Bot::on_interaction_create`]'s default: routes by interaction type.
pub fn split_interaction<B: Bot>(bot: &mut B, ctx: InteractionContext, data: InteractionData) {
    match data {
        InteractionData::Command(command) => bot.on_command(ctx, command),
        InteractionData::Component(component) => bot.on_component(ctx, component),
        InteractionData::ModalSubmit(modal) => bot.on_modal(ctx, modal),
        // The host sends autocomplete through `on-autocomplete`; answer nothing here.
        InteractionData::Autocomplete(_) => {}
    }
}

/// `on-autocomplete`: at most 25 choices reach the host.
pub fn autocomplete<B: Bot>(bot: &mut B, interaction: Interaction) -> Vec<Choice> {
    remember_interaction(&interaction);
    let (ctx, data) = InteractionContext::split(interaction);
    let mut choices = bot.on_autocomplete_raw(ctx, data);
    choices.truncate(25);
    choices
}

std::thread_local! {
    /// The bot's identity from its `ready` event, for every later [`Context`](crate::Context).
    static ME: std::cell::RefCell<Option<crate::types::Ready>> =
        const { std::cell::RefCell::new(None) };
    /// The message events handed over already, for bots that ask ([`Bot::DEDUPE_EVENTS`]).
    static SEEN: std::cell::RefCell<crate::framework::Seen> =
        std::cell::RefCell::new(crate::framework::Seen::default());
}

/// The identity from the last `ready`, if any.
#[must_use]
pub fn me() -> Option<crate::types::Ready> {
    ME.with_borrow(Clone::clone)
}

/// Keeps the invoker and the members a command or select resolved in the member cache.
fn remember_interaction(interaction: &Interaction) {
    crate::member_cache::remember(&interaction.member);
    let resolved = match &interaction.data {
        InteractionData::Command(c) | InteractionData::Autocomplete(c) => &c.resolved.members,
        InteractionData::Component(c) => &c.resolved.members,
        InteractionData::ModalSubmit(_) => return,
    };
    resolved.iter().for_each(crate::member_cache::remember);
}

/// `event-members.on-event` (hosts 1.2.0 and newer): keeps the members the event names in the
/// member cache, then as [`event`].
pub fn event_with<B: Bot>(
    bot: &mut B,
    event: crate::types::Event,
    members: &[crate::MemberSummary],
) {
    crate::member_cache::remember_summaries(members);
    self::event(bot, event);
}

/// `on-event`: keeps the member cache in step, remembers `ready`, drops a message event handed over again when the bot asks
/// for it, then calls [`Bot::on_event`] with a [`Context`](crate::Context).
pub fn event<B: Bot>(bot: &mut B, event: crate::types::Event) {
    if let crate::types::Event::Ready(r) = &event {
        ME.with_borrow_mut(|me| *me = Some(r.clone()));
    }
    crate::member_cache::apply_event(&event);
    if B::DEDUPE_EVENTS && !SEEN.with_borrow_mut(|seen| seen.first_time(&event)) {
        return;
    }
    bot.on_event(crate::Context::current(), event);
}
