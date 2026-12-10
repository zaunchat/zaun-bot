//! [`ComponentInteraction`] (clicks and selects), [`ModalInteraction`] and
//! [`AutocompleteInteraction`].

use std::cell::RefCell;
use std::rc::Rc;

use super::CommandOptionRef;
use super::answer::{answers, opens_modals, updates};
use crate::InteractionContext;
use crate::types::{Choice, CommandData, ComponentData, Message, ModalData, OptionValue};

/// A button was clicked or a select changed, on one of the bot's messages.
#[derive(Debug, Clone)]
pub struct ComponentInteraction {
    pub(crate) ctx: InteractionContext,
    data: ComponentData,
}

answers!(ComponentInteraction);
opens_modals!(ComponentInteraction);
updates!(ComponentInteraction);

impl ComponentInteraction {
    /// From its context and data.
    #[must_use]
    pub const fn new(ctx: InteractionContext, data: ComponentData) -> Self {
        Self { ctx, data }
    }

    /// The component's custom id (`"vote:42:yes"`; [`crate::custom_id`] splits it).
    #[must_use]
    pub fn custom_id(&self) -> &str {
        &self.data.custom_id
    }

    /// What a select chose (empty for a button).
    #[must_use]
    pub fn values(&self) -> &[String] {
        &self.data.values
    }

    /// Whether it is a button (type 2) rather than a select.
    #[must_use]
    pub const fn is_button(&self) -> bool {
        self.data.component_type == 2
    }

    /// The message holding the component.
    #[must_use]
    pub const fn message(&self) -> Option<&Message> {
        self.ctx.message.as_ref()
    }

    /// The data as the host sent it.
    #[must_use]
    pub const fn data(&self) -> &ComponentData {
        &self.data
    }
}

/// A modal the bot opened was submitted.
#[derive(Debug, Clone)]
pub struct ModalInteraction {
    pub(crate) ctx: InteractionContext,
    data: ModalData,
}

answers!(ModalInteraction);
updates!(ModalInteraction);

impl ModalInteraction {
    /// From its context and data.
    #[must_use]
    pub const fn new(ctx: InteractionContext, data: ModalData) -> Self {
        Self { ctx, data }
    }

    /// The modal's custom id.
    #[must_use]
    pub fn custom_id(&self) -> &str {
        &self.data.custom_id
    }

    /// What input `custom_id` held: a text input's text, or a select's first value.
    #[must_use]
    pub fn value(&self, custom_id: &str) -> Option<&str> {
        self.data.value(custom_id)
    }

    /// Every value a select, checkbox group or file upload held.
    #[must_use]
    pub fn values(&self, custom_id: &str) -> &[String] {
        self.data.values(custom_id)
    }

    /// The data as the host sent it.
    #[must_use]
    pub const fn data(&self) -> &ModalData {
        &self.data
    }
}

/// The invoker is typing in an option with `autocomplete`. [`respond`](Self::respond) with up
/// to 25 choices; they reach the invoker when the handler returns.
#[derive(Debug, Clone)]
pub struct AutocompleteInteraction {
    pub(crate) ctx: InteractionContext,
    data: CommandData,
    choices: Rc<RefCell<Vec<Choice>>>,
}

impl AutocompleteInteraction {
    /// From its context and data.
    #[must_use]
    pub fn new(ctx: InteractionContext, data: CommandData) -> Self {
        Self {
            ctx,
            data,
            choices: Rc::default(),
        }
    }

    /// The context under it.
    #[must_use]
    pub const fn context(&self) -> &InteractionContext {
        &self.ctx
    }

    /// The command's path (`"tickets open"`).
    #[must_use]
    pub fn path(&self) -> String {
        self.data.path()
    }

    /// The option being typed in, and what it holds so far.
    #[must_use]
    pub fn focused(&self) -> Option<(&str, &OptionValue)> {
        self.data.focused()
    }

    /// The text typed so far (empty when the focused option is not text).
    #[must_use]
    pub fn query(&self) -> &str {
        match self.focused() {
            Some((_, OptionValue::Text(t))) => t,
            _ => "",
        }
    }

    /// Another option, as filled in so far.
    #[must_use]
    pub fn option<'a>(&'a self, name: &'a str) -> CommandOptionRef<'a> {
        CommandOptionRef {
            data: &self.data,
            name,
        }
    }

    /// The choices to show (at most 25 are sent; [`crate::framework::suggest`] builds them).
    pub fn respond(&self, choices: Vec<Choice>) {
        *self.choices.borrow_mut() = choices;
    }

    /// The choices [`respond`](Self::respond) set; a handle that outlives the interaction.
    #[must_use]
    pub fn responses(&self) -> Rc<RefCell<Vec<Choice>>> {
        Rc::clone(&self.choices)
    }

    /// The data as the host sent it.
    #[must_use]
    pub const fn data(&self) -> &CommandData {
        &self.data
    }
}
