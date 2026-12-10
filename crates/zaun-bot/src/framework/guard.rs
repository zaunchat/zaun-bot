//! Guards on a route: the bot's permissions, the member's roles, a custom check, and a
//! per-member cooldown.

use std::collections::HashMap;
use std::time::Duration;

use super::router::{Last, Router};
use super::{BotError, HandlerResult};
use crate::{InteractionContext, Permissions};

/// A custom guard.
pub(super) type CheckFn = Box<dyn Fn(&InteractionContext) -> HandlerResult>;

/// What a route checks before its handler runs.
#[derive(Default)]
pub(super) struct Guards {
    pub bot_needs: Permissions,
    pub roles: Vec<String>,
    pub cooldown: Option<Duration>,
    pub check: Option<CheckFn>,
    /// Member id → when it last used the route (ms).
    pub used: HashMap<String, u64>,
}

impl Guards {
    /// Runs every guard; on success records the use for the cooldown.
    pub fn pass(&mut self, ctx: &InteractionContext, now: u64) -> HandlerResult {
        if !self.roles.is_empty() && !self.roles.iter().any(|r| ctx.member.role_ids.contains(r)) {
            let names: Vec<String> = self.roles.iter().map(|r| crate::mention::role(r)).collect();
            return Err(BotError::user(format!(
                "You need one of these roles: {}.",
                names.join(", ")
            )));
        }
        let lacking = ctx.bot_permissions().missing(self.bot_needs);
        if !lacking.is_empty() {
            return Err(BotError::user(format!(
                "I need {} in this channel.",
                lacking.describe()
            )));
        }
        if let Some(check) = &self.check {
            check(ctx)?;
        }
        if let Some(period) = self.cooldown {
            let period_ms = u64::try_from(period.as_millis()).unwrap_or(u64::MAX);
            let member = &ctx.member.member_id;
            if let Some(last) = self.used.get(member) {
                let left = last.saturating_add(period_ms).saturating_sub(now);
                if left > 0 {
                    let wait = crate::duration::describe(Duration::from_millis(left.max(1000)), 1);
                    return Err(BotError::user(format!("Slow down: try again in {wait}.")));
                }
            }
            self.used.retain(|_, t| t.saturating_add(period_ms) > now);
            self.used.insert(member.clone(), now);
        }
        Ok(())
    }
}

impl<S> Router<S> {
    fn last_guards(&mut self) -> Option<&mut Guards> {
        match self.last? {
            Last::Command(i) => self.commands.get_mut(i).map(|r| &mut r.guards),
            Last::Component(i) => self.components.get_mut(i).map(|r| &mut r.guards),
            Last::Modal(i) => self.modals.get_mut(i).map(|r| &mut r.guards),
        }
    }

    fn guard(mut self, f: impl FnOnce(&mut Guards)) -> Self {
        if let Some(g) = self.last_guards() {
            f(g);
        }
        self
    }

    /// The last route runs only where the bot holds `needed` (the interaction's
    /// `app_permissions`); otherwise the invoker reads which permissions the bot lacks.
    #[must_use]
    pub fn bot_needs(self, needed: Permissions) -> Self {
        self.guard(|g| g.bot_needs = needed)
    }

    /// The last route runs only for members holding at least one of `role_ids`.
    #[must_use]
    pub fn roles<S2: Into<String>>(self, role_ids: impl IntoIterator<Item = S2>) -> Self {
        let ids: Vec<String> = role_ids.into_iter().map(Into::into).collect();
        self.guard(|g| g.roles = ids)
    }

    /// Each member may use the last route once per `period`.
    #[must_use]
    pub fn cooldown(self, period: Duration) -> Self {
        self.guard(|g| g.cooldown = Some(period))
    }

    /// The last route runs only when `check` passes; its error is the answer.
    #[must_use]
    pub fn check(self, check: impl Fn(&InteractionContext) -> HandlerResult + 'static) -> Self {
        self.guard(|g| g.check = Some(Box::new(check)))
    }
}
