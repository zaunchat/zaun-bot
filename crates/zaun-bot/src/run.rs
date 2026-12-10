//! Glue between the generated `Guest` exports and [`Bot`]. Used by
//! [`export_bot!`](crate::export_bot); not a public API.

use crate::types::{Choice, Interaction, InteractionData, Registration};
use crate::{Bot, Config, Context};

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
    let (ctx, data) = Context::split(interaction);
    bot.on_interaction_create(ctx, data);
}

/// [`Bot::on_interaction_create`]'s default: routes by interaction type.
pub fn split_interaction<B: Bot>(bot: &mut B, ctx: Context, data: InteractionData) {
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
    let (ctx, data) = Context::split(interaction);
    let mut choices = match data {
        InteractionData::Autocomplete(command) | InteractionData::Command(command) => {
            bot.on_autocomplete(ctx, command)
        }
        InteractionData::Component(_) | InteractionData::ModalSubmit(_) => Vec::new(),
    };
    choices.truncate(25);
    choices
}

std::thread_local! {
    /// The bot's identity from its `ready` event, for every later [`EventContext`].
    static ME: std::cell::RefCell<Option<crate::types::Ready>> =
        const { std::cell::RefCell::new(None) };
}

/// `on-event`: remembers `ready`, then calls [`Bot::on_event`] with an [`EventContext`](crate::EventContext).
pub fn event<B: Bot>(bot: &mut B, event: crate::types::Event) {
    if let crate::types::Event::Ready(r) = &event {
        ME.with_borrow_mut(|me| *me = Some(r.clone()));
    }
    let ctx = crate::EventContext {
        me: ME.with_borrow(Clone::clone),
    };
    bot.on_event(ctx, event);
}
