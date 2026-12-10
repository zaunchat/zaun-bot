//! [`Router`]: handlers by command path and custom-id name, with guards.

use super::guard::Guards;
use super::{BotError, HandlerResult};
use crate::custom_id::Args;
use crate::types::{ApplicationCommand, Choice};
use crate::{
    AutocompleteInteraction, CommandInteraction, ComponentInteraction, Context, CreateCommand,
    InteractionContext, ModalInteraction,
};

/// Answers a command.
pub type CommandFn<S> = Box<dyn Fn(&mut S, &Context, &CommandInteraction) -> HandlerResult>;
/// Answers a click or select; gets the custom id's arguments after its name.
pub type ComponentFn<S> =
    Box<dyn for<'a> Fn(&mut S, &Context, &ComponentInteraction, Args<'a>) -> HandlerResult>;
/// Answers a modal submit; gets the custom id's arguments after its name.
pub type ModalFn<S> =
    Box<dyn for<'a> Fn(&mut S, &Context, &ModalInteraction, Args<'a>) -> HandlerResult>;
/// Suggests choices for the option being typed (`i.query()`).
pub type AutocompleteFn<S> = Box<dyn Fn(&mut S, &Context, &AutocompleteInteraction) -> Vec<Choice>>;
/// Reports a handler's error to the invoker.
pub type ErrorFn = Box<dyn Fn(&InteractionContext, &BotError)>;

pub(super) struct Route<H> {
    pub key: String,
    pub handler: H,
    pub guards: Guards,
}

#[derive(Clone, Copy)]
pub(super) enum Last {
    Command(usize),
    Component(usize),
    Modal(usize),
}

/// Routes a bot's interactions to handlers. Build it once (in
/// [`Framework::router`](super::Framework::router)); every method returns the router, and
/// the guard methods ([`bot_needs`](Self::bot_needs), [`roles`](Self::roles),
/// [`cooldown`](Self::cooldown), [`check`](Self::check)) apply to the route added just
/// before them.
pub struct Router<S> {
    pub(super) definitions: Vec<ApplicationCommand>,
    pub(super) commands: Vec<Route<CommandFn<S>>>,
    pub(super) components: Vec<Route<ComponentFn<S>>>,
    pub(super) modals: Vec<Route<ModalFn<S>>>,
    pub(super) autocomplete: Vec<(String, AutocompleteFn<S>)>,
    pub(super) last: Option<Last>,
    pub(super) on_error: ErrorFn,
    pub(super) clock: fn() -> u64,
}

impl<S> Default for Router<S> {
    fn default() -> Self {
        Self::new()
    }
}

impl<S> Router<S> {
    /// An empty router whose errors answer the invoker ephemerally.
    #[must_use]
    pub fn new() -> Self {
        Self {
            definitions: Vec::new(),
            commands: Vec::new(),
            components: Vec::new(),
            modals: Vec::new(),
            autocomplete: Vec::new(),
            last: None,
            on_error: Box::new(super::dispatch::reply_error),
            clock: crate::time::now_ms,
        }
    }

    /// Registers `definition` (returned at start by [`commands`](Self::commands)) and routes
    /// its name to `handler`.
    #[must_use]
    pub fn command(
        mut self,
        definition: CreateCommand,
        handler: impl Fn(&mut S, &Context, &CommandInteraction) -> HandlerResult + 'static,
    ) -> Self {
        let def = definition.build();
        let name = def.name.clone();
        self.definitions.push(def);
        self.on(&name, handler)
    }

    /// Registers a command definition whose handlers are added with [`on`](Self::on) (one
    /// per sub-command).
    #[must_use]
    pub fn define(mut self, definition: CreateCommand) -> Self {
        self.definitions.push(definition.build());
        self
    }

    /// Routes the command path `path` to `handler`: `"poll"`, `"tickets open"` (a
    /// sub-command), `"tickets settings set"` (a group's). The longest registered path that
    /// starts a used command's path wins, so `"tickets"` catches every sub-command without
    /// its own route.
    #[must_use]
    pub fn on(
        mut self,
        path: &str,
        handler: impl Fn(&mut S, &Context, &CommandInteraction) -> HandlerResult + 'static,
    ) -> Self {
        let route = Route {
            key: path.to_owned(),
            handler: Box::new(handler) as CommandFn<S>,
            guards: Guards::default(),
        };
        self.commands.push(route);
        self.last = Some(Last::Command(self.commands.len() - 1));
        self
    }

    /// Routes clicks and selects whose custom id is `name` or starts with `"name:"`; the
    /// handler gets the arguments after it ([`crate::custom_id`]).
    #[must_use]
    pub fn component(
        mut self,
        name: &str,
        handler: impl for<'a> Fn(&mut S, &Context, &ComponentInteraction, Args<'a>) -> HandlerResult
        + 'static,
    ) -> Self {
        let route = Route {
            key: name.to_owned(),
            handler: Box::new(handler) as ComponentFn<S>,
            guards: Guards::default(),
        };
        self.components.push(route);
        self.last = Some(Last::Component(self.components.len() - 1));
        self
    }

    /// Routes modal submits by custom-id name, as [`component`](Self::component).
    #[must_use]
    pub fn modal(
        mut self,
        name: &str,
        handler: impl for<'a> Fn(&mut S, &Context, &ModalInteraction, Args<'a>) -> HandlerResult
        + 'static,
    ) -> Self {
        let route = Route {
            key: name.to_owned(),
            handler: Box::new(handler) as ModalFn<S>,
            guards: Guards::default(),
        };
        self.modals.push(route);
        self.last = Some(Last::Modal(self.modals.len() - 1));
        self
    }

    /// Answers autocomplete for the command path `path` (matched as in [`on`](Self::on));
    /// at most 25 choices reach the host ([`suggest`](super::suggest) builds them).
    #[must_use]
    pub fn autocomplete(
        mut self,
        path: &str,
        handler: impl Fn(&mut S, &Context, &AutocompleteInteraction) -> Vec<Choice> + 'static,
    ) -> Self {
        self.autocomplete.push((path.to_owned(), Box::new(handler)));
        self
    }

    /// Replaces how errors are reported (the default answers ephemerally, or follows up when
    /// the interaction was already answered, and logs host errors).
    #[must_use]
    pub fn on_error(mut self, report: impl Fn(&InteractionContext, &BotError) + 'static) -> Self {
        self.on_error = Box::new(report);
        self
    }

    /// Replaces the clock cooldowns read (ms since the epoch), for tests.
    #[must_use]
    pub fn with_clock(mut self, clock: fn() -> u64) -> Self {
        self.clock = clock;
        self
    }

    /// The command definitions to register at start.
    #[must_use]
    pub fn commands(&self) -> Vec<ApplicationCommand> {
        self.definitions.clone()
    }
}
