//! Running the routes: find one, pass its guards, call it, report its error.

use super::router::{Route, Router};
use super::{BotError, HandlerResult};
use crate::Context;
use crate::custom_id;
use crate::types::{Choice, CommandData, ComponentData, ModalData};

/// The default error report: an ephemeral answer, or an ephemeral follow-up when the
/// interaction was answered already; host errors also go to the bot's log.
pub fn reply_error(ctx: &Context, error: &BotError) {
    if error.host_error().is_some() {
        crate::log::write(
            crate::log::Level::Warn,
            &format!("interaction {}: {error}", ctx.id),
        );
    }
    let text = error.message();
    if ctx.reply_ephemeral(text).is_err() {
        let _ = ctx.followup(crate::Reply::from(text).ephemeral());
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
    fn finish(&self, ctx: &Context, result: HandlerResult) {
        if let Err(e) = result {
            (self.on_error)(ctx, &e);
        }
    }

    /// Runs the command's route. Gives the command back when no route takes it (to the
    /// bot's own [`Bot::on_command`](crate::Bot::on_command), say).
    pub fn dispatch_command(
        &mut self,
        state: &mut S,
        ctx: Context,
        cmd: CommandData,
    ) -> Option<(Context, CommandData)> {
        let now = (self.clock)();
        let path = cmd.path();
        let Some(route) = best(&mut self.commands, &path) else {
            return Some((ctx, cmd));
        };
        let result = route
            .guards
            .pass(&ctx, now)
            .and_then(|()| (route.handler)(state, &ctx, &cmd));
        self.finish(&ctx, result);
        None
    }

    /// Runs the route named by the custom id. Gives the click back when no route takes it.
    pub fn dispatch_component(
        &mut self,
        state: &mut S,
        ctx: Context,
        data: ComponentData,
    ) -> Option<(Context, ComponentData)> {
        let now = (self.clock)();
        let (name, args) = custom_id::split(&data.custom_id);
        let Some(route) = self.components.iter_mut().find(|r| r.key == name) else {
            return Some((ctx, data));
        };
        let result = route
            .guards
            .pass(&ctx, now)
            .and_then(|()| (route.handler)(state, &ctx, &data, args));
        self.finish(&ctx, result);
        None
    }

    /// Runs the route named by the modal's custom id. Gives the submit back when no route
    /// takes it.
    pub fn dispatch_modal(
        &mut self,
        state: &mut S,
        ctx: Context,
        data: ModalData,
    ) -> Option<(Context, ModalData)> {
        let now = (self.clock)();
        let (name, args) = custom_id::split(&data.custom_id);
        let Some(route) = self.modals.iter_mut().find(|r| r.key == name) else {
            return Some((ctx, data));
        };
        let result = route
            .guards
            .pass(&ctx, now)
            .and_then(|()| (route.handler)(state, &ctx, &data, args));
        self.finish(&ctx, result);
        None
    }

    /// The choices for the option being typed; `None` when no route takes the command.
    pub fn dispatch_autocomplete(
        &self,
        state: &mut S,
        ctx: &Context,
        cmd: &CommandData,
    ) -> Option<Vec<Choice>> {
        let path = cmd.path();
        let (_, handler) = self
            .autocomplete
            .iter()
            .filter(|(key, _)| under(&path, key))
            .max_by_key(|(key, _)| key.len())?;
        let mut choices = handler(state, ctx, cmd);
        choices.truncate(25);
        Some(choices)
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
