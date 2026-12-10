//! [`AutocompleteInteraction`].

use std::cell::RefCell;
use std::rc::Rc;

use super::CommandOptionRef;
use crate::InteractionContext;
use crate::types::{Choice, CommandData, OptionValue};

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

    /// The interaction id.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.ctx.id
    }

    /// Who is typing.
    #[must_use]
    pub const fn member(&self) -> &crate::types::Member {
        &self.ctx.member
    }

    /// The channel it happens in.
    #[must_use]
    pub fn channel_id(&self) -> &str {
        &self.ctx.channel_id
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
