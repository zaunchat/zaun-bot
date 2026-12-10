//! [`App`]: a [`Bot`] made of the bot's own state and its [`Router`].

use crate::types::{
    ApplicationCommand, Choice, CommandData, ComponentData, Event, InteractionData, ModalData,
};
use crate::{Bot, Config, Context, EventContext};

use super::{Router, Seen};

/// A bot whose interactions go through a [`Router`]: implement it next to [`Bot`] and export
/// `App<YourBot>` with [`export_bot!`](crate::export_bot).
pub trait Framework: Bot {
    /// The routes, built once per instance before `init`.
    fn router() -> Router<Self>;
}

/// The exported bot: `state` (your type) and its router. Routed interactions go to their
/// handlers; everything else (events, timers, voice, review, and interactions no route
/// takes) reaches `state`'s own [`Bot`] handlers.
///
/// A message's creation or deletion reaches `state` once: one the host hands over again (a
/// replay after a restart) is dropped ([`Seen`]).
pub struct App<S: Framework> {
    /// The bot's own state.
    pub state: S,
    /// Its routes.
    pub router: Router<S>,
    /// The message events already handed to `state`.
    pub seen: Seen,
}

impl<S: Framework> Default for App<S> {
    fn default() -> Self {
        Self {
            state: S::default(),
            router: S::router(),
            seen: Seen::default(),
        }
    }
}

impl<S: Framework> Bot for App<S> {
    fn on_start(&mut self, config: &Config) {
        self.state.on_start(config);
    }
    fn on_config(&mut self, config: &Config) {
        self.state.on_config(config);
    }
    /// The router's definitions, then the state's own.
    fn commands(&mut self, config: &Config) -> Vec<ApplicationCommand> {
        let mut all = self.router.commands();
        all.extend(self.state.commands(config));
        all
    }
    /// Routed interactions go to their handlers; the rest reach the state's own
    /// [`Bot::on_interaction_create`] (by default its `on_command`, `on_component`, `on_modal`).
    fn on_interaction_create(&mut self, ctx: Context, interaction: InteractionData) {
        let rest = match interaction {
            InteractionData::Command(c) => self
                .router
                .dispatch_command(&mut self.state, ctx, c)
                .map(|(ctx, c)| (ctx, InteractionData::Command(c))),
            InteractionData::Component(c) => self
                .router
                .dispatch_component(&mut self.state, ctx, c)
                .map(|(ctx, c)| (ctx, InteractionData::Component(c))),
            InteractionData::ModalSubmit(m) => self
                .router
                .dispatch_modal(&mut self.state, ctx, m)
                .map(|(ctx, m)| (ctx, InteractionData::ModalSubmit(m))),
            InteractionData::Autocomplete(_) => None,
        };
        if let Some((ctx, data)) = rest {
            self.state.on_interaction_create(ctx, data);
        }
    }
    fn on_command(&mut self, ctx: Context, command: CommandData) {
        if let Some((ctx, command)) = self.router.dispatch_command(&mut self.state, ctx, command) {
            self.state.on_command(ctx, command);
        }
    }
    fn on_component(&mut self, ctx: Context, component: ComponentData) {
        if let Some((ctx, data)) = self
            .router
            .dispatch_component(&mut self.state, ctx, component)
        {
            self.state.on_component(ctx, data);
        }
    }
    fn on_modal(&mut self, ctx: Context, modal: ModalData) {
        if let Some((ctx, data)) = self.router.dispatch_modal(&mut self.state, ctx, modal) {
            self.state.on_modal(ctx, data);
        }
    }
    fn on_autocomplete(&mut self, ctx: Context, command: CommandData) -> Vec<Choice> {
        match self
            .router
            .dispatch_autocomplete(&mut self.state, &ctx, &command)
        {
            Some(choices) => choices,
            None => self.state.on_autocomplete(ctx, command),
        }
    }
    fn on_timer(&mut self, id: u64, tag: String) {
        self.state.on_timer(id, tag);
    }
    fn on_event(&mut self, ctx: EventContext, event: Event) {
        if !self.seen.first_time(&event) {
            return;
        }
        self.state.on_event(ctx, event);
    }
    fn on_voice_event(&mut self, event: crate::voice::VoiceEvent) {
        self.state.on_voice_event(event);
    }
    fn on_review(&mut self, item: crate::review::ReviewItem) -> crate::review::Verdict {
        self.state.on_review(item)
    }
}
