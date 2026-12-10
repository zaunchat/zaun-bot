//! [`App`]: an [`EventHandler`] with its [`Router`], exported as one bot.

use crate::handler::{dispatch_event, run_interaction};
use crate::review::{ReviewItem, Verdict};
use crate::types::{ApplicationCommand, Choice, Event, InteractionData};
use crate::voice::VoiceEvent;
use crate::{Bot, Config, Context, EventHandler, Interaction, InteractionContext};

use super::{Router, Seen};

/// A bot whose interactions go through a [`Router`] first: implement it next to
/// [`EventHandler`] and export `App<YourBot>` with [`export_bot!`](crate::export_bot).
pub trait Framework: EventHandler {
    /// The routes, built once per instance before `start`.
    fn router() -> Router<Self>;
}

/// The exported bot: `state` (your type) and its router. Routed interactions go to their
/// handlers; everything else (events, timers, voice, review, and interactions no route
/// takes) reaches `state`'s [`EventHandler`] handlers.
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

impl<S: Framework> App<S> {
    /// Routes `interaction`, then hands what no route took to `state`.
    pub fn interaction(&mut self, ctx: &Context, interaction: Interaction) {
        if let Some(rest) = self.router.dispatch(&mut self.state, ctx, interaction) {
            run_interaction(&mut self.state, ctx, rest);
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
        all.extend(Bot::commands(&mut self.state, config));
        all
    }
    fn on_interaction_create(&mut self, ctx: InteractionContext, data: InteractionData) {
        self.interaction(&Context::current(), Interaction::new(ctx, data));
    }
    fn on_autocomplete_raw(
        &mut self,
        ctx: InteractionContext,
        data: InteractionData,
    ) -> Vec<Choice> {
        let interaction = Interaction::new(ctx, data);
        let Interaction::Autocomplete(a) = &interaction else {
            return Vec::new();
        };
        let choices = a.responses();
        self.interaction(&Context::current(), interaction);
        let mut out = choices.take();
        out.truncate(25);
        out
    }
    fn on_timer(&mut self, id: u64, tag: String) {
        self.state.on_timer(id, tag);
    }
    fn on_event(&mut self, ctx: Context, event: Event) {
        if self.seen.first_time(&event) {
            dispatch_event(&mut self.state, &ctx, event);
        }
    }
    fn on_voice_event(&mut self, event: VoiceEvent) {
        self.state.on_voice_event(event);
    }
    fn on_review(&mut self, item: ReviewItem) -> Verdict {
        self.state.on_review(item)
    }
}
