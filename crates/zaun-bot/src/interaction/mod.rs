//! [`Interaction`]: a command, click, select, modal submit or autocomplete, as an object that
//! answers itself (`cmd.reply("done")?`).
//!
//! The first answer must come within 3 s: [`reply`](CommandInteraction::reply),
//! [`defer`](CommandInteraction::defer), [`update`](ComponentInteraction::update),
//! [`show_modal`](CommandInteraction::show_modal) (or the runtime defers at 2.5 s). After it,
//! [`edit_reply`](CommandInteraction::edit_reply) and
//! [`follow_up`](CommandInteraction::follow_up) work for 15 minutes.

mod answer;
mod autocomplete;
mod command;
mod component;

pub use autocomplete::AutocompleteInteraction;
pub use command::{CommandInteraction, CommandOptionRef};
pub use component::{ComponentInteraction, ModalInteraction};

use crate::InteractionContext;
use crate::types::{InteractionData, Member};

/// Any interaction, by kind. Match on it in
/// [`EventHandler::interaction_create`](crate::EventHandler::interaction_create).
#[derive(Debug)]
pub enum Interaction {
    /// A slash, user or message command.
    Command(CommandInteraction),
    /// A button was clicked.
    Button(ComponentInteraction),
    /// A select menu changed.
    Select(ComponentInteraction),
    /// A modal the bot opened was submitted.
    Modal(ModalInteraction),
    /// The invoker is typing in an option with `autocomplete`:
    /// [`respond`](AutocompleteInteraction::respond) with up to 25 choices.
    Autocomplete(AutocompleteInteraction),
}

/// Component type 2.
const BUTTON: u8 = 2;

impl Interaction {
    /// Builds the object for `ctx` and `data`.
    #[must_use]
    pub fn new(ctx: InteractionContext, data: InteractionData) -> Self {
        match data {
            InteractionData::Command(d) => Self::Command(CommandInteraction::new(ctx, d)),
            InteractionData::Component(d) if d.component_type == BUTTON => {
                Self::Button(ComponentInteraction::new(ctx, d))
            }
            InteractionData::Component(d) => Self::Select(ComponentInteraction::new(ctx, d)),
            InteractionData::ModalSubmit(d) => Self::Modal(ModalInteraction::new(ctx, d)),
            InteractionData::Autocomplete(d) => {
                Self::Autocomplete(AutocompleteInteraction::new(ctx, d))
            }
        }
    }

    /// The interaction's context: its id, channel, invoker and the bot's permissions there.
    #[must_use]
    pub const fn context(&self) -> &InteractionContext {
        match self {
            Self::Command(i) => i.context(),
            Self::Button(i) | Self::Select(i) => i.context(),
            Self::Modal(i) => i.context(),
            Self::Autocomplete(i) => i.context(),
        }
    }

    /// Who used it.
    #[must_use]
    pub const fn member(&self) -> &Member {
        &self.context().member
    }

    /// The custom id of a button, select or modal; `None` for commands.
    #[must_use]
    pub fn custom_id(&self) -> Option<&str> {
        match self {
            Self::Button(i) | Self::Select(i) => Some(i.custom_id()),
            Self::Modal(i) => Some(i.custom_id()),
            Self::Command(_) | Self::Autocomplete(_) => None,
        }
    }
}
