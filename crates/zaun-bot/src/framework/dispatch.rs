//! Running the routes: find one, pass its guards, call it, report its error.

use super::router::{Route, Router};
use super::{BotError, HandlerResult};
use crate::custom_id;
use crate::types::Choice;
use crate::{Context, Interaction, InteractionContext};

/// The default error report: an ephemeral answer, or an ephemeral follow-up when the
/// interaction was answered already; host errors also go to the bot's log.
pub fn reply_error(ctx: &InteractionContext, error: &BotError) {
    if error.host_error().is_some() {
        crate::host::log::write(
            crate::host::log::Level::Warn,
            &format!("interaction {}: {error}", ctx.id),
        );
    }
    let text = error.message();
    if ctx.reply_ephemeral(text).is_err() {
        let _ = ctx.followup(crate::CreateMessage::from(text).ephemeral(true));
    }
}

/// Whether the command path `path` falls under the route key `key` (`"a b"` under `"a"`).
fn under(path: &str, key: &str) -> bool {
    path == key
        || path
            .strip_prefix(key)
            .is_some_and(|rest| rest.starts_with(' '))
}

/// The route with the longest key `path` falls under.
fn best<'r, H>(routes: &'r mut [Route<H>], path: &str) -> Option<&'r mut Route<H>> {
    routes
        .iter_mut()
        .filter(|r| under(path, &r.key))
        .max_by_key(|r| r.key.len())
}

impl<S> Router<S> {
    fn finish(&self, ctx: &InteractionContext, result: HandlerResult) {
        if let Err(e) = result {
            (self.on_error)(ctx, &e);
        }
    }

    /// Runs the route that takes `interaction`: a command by its path, a click, select or
    /// modal by its custom id's name, an autocomplete by its command's path (its choices go to
    /// [`respond`](crate::AutocompleteInteraction::respond)). Gives the interaction back when
    /// no route takes it, for [`EventHandler::interaction_create`](crate::EventHandler::interaction_create).
    pub fn dispatch(
        &mut self,
        state: &mut S,
        ctx: &Context,
        interaction: Interaction,
    ) -> Option<Interaction> {
        let now = (self.clock)();
        let ran = match &interaction {
            Interaction::Command(cmd) => best(&mut self.commands, &cmd.path()).map(|route| {
                route
                    .guards
                    .pass(cmd.context(), now)
                    .and_then(|()| (route.handler)(state, ctx, cmd))
            }),
            Interaction::Button(c) | Interaction::Select(c) => {
                let (name, args) = custom_id::split(c.custom_id());
                self.components
                    .iter_mut()
                    .find(|r| r.key == name)
                    .map(|route| {
                        route
                            .guards
                            .pass(c.context(), now)
                            .and_then(|()| (route.handler)(state, ctx, c, args))
                    })
            }
            Interaction::Modal(m) => {
                let (name, args) = custom_id::split(m.custom_id());
                self.modals.iter_mut().find(|r| r.key == name).map(|route| {
                    route
                        .guards
                        .pass(m.context(), now)
                        .and_then(|()| (route.handler)(state, ctx, m, args))
                })
            }
            Interaction::Autocomplete(a) => {
                let path = a.path();
                self.autocomplete
                    .iter()
                    .filter(|(key, _)| under(&path, key))
                    .max_by_key(|(key, _)| key.len())
                    .map(|(_, handler)| {
                        let mut choices = handler(state, ctx, a);
                        choices.truncate(25);
                        a.respond(choices);
                        Ok(())
                    })
            }
        };
        match ran {
            Some(result) => {
                self.finish(interaction.context(), result);
                None
            }
            None => Some(interaction),
        }
    }
}

/// Up to 25 text choices from `items` (`(shown name, value)`) for what was typed: names
/// starting with `query` first, then names containing it, case ignored, in `items` order.
#[must_use]
pub fn suggest<N: AsRef<str>, V: AsRef<str>>(
    query: &str,
    items: impl IntoIterator<Item = (N, V)>,
) -> Vec<Choice> {
    let q = query.trim().to_lowercase();
    let (mut starts, mut contains) = (Vec::new(), Vec::new());
    for (name, value) in items {
        let lower = name.as_ref().to_lowercase();
        if lower.starts_with(&q) {
            starts.push(crate::text_choice(name.as_ref(), value.as_ref()));
        } else if lower.contains(&q) {
            contains.push(crate::text_choice(name.as_ref(), value.as_ref()));
        }
    }
    starts.extend(contains);
    starts.truncate(25);
    starts
}
