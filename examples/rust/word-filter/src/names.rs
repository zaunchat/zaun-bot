//! Display names: a member who joins with, renames itself to or is renamed to a name with a
//! blocked word gets `name_action`; a flagged word is only reported. Bots, the bot itself and
//! members whose highest role is not below the bot's are left alone; where the bot cannot read
//! the roles, the host's refusal (it always refuses the owner) is reported instead. Reports go
//! to the bot's log and `name_log_channel`.

use std::collections::HashMap;

use zaun_bot::prelude::*;

use crate::WordFilter;
use crate::act::{self, Action};

/// Names already handled, at most this many; then forgotten all at once.
const SEEN_MAX: usize = 1_000;

/// The settings and memory of the name check.
#[derive(Debug, Default)]
pub struct Names {
    action: Action,
    timeout_minutes: u64,
    log_channel: Option<String>,
    /// The last name checked per member: `member.updated` also comes for a custom status
    /// change, with the same name, which must not be acted on twice.
    seen: HashMap<Id, String>,
}

impl Names {
    /// Reads `name_action`, `name_timeout_minutes` and `name_log_channel`.
    pub fn configure(&mut self, config: &Config) {
        self.action = Action::parse(config.get_or("name_action", "report"));
        self.timeout_minutes = config
            .get_or("name_timeout_minutes", "10")
            .trim()
            .parse()
            .unwrap_or(10);
        let channel = config.get_or("name_log_channel", "").trim();
        self.log_channel = (!channel.is_empty()).then(|| channel.to_owned());
    }

    /// Whether `member`'s name is new since it was last checked.
    fn changed(&mut self, member: &Member) -> bool {
        if self.seen.get(&member.member_id) == Some(&member.display_name) {
            return false;
        }
        if self.seen.len() >= SEEN_MAX {
            self.seen.clear();
        }
        self.seen
            .insert(member.member_id.clone(), member.display_name.clone());
        true
    }

    /// Forgets `member`'s last name: it joined (again), so its name is checked afresh.
    pub fn joined(&mut self, member: &Member) {
        self.seen.remove(&member.member_id);
    }

    /// Checks `member`'s display name against the word lists, at its join or a change.
    pub fn check(
        &mut self,
        ctx: &Context,
        member: &Member,
        blocked: &[String],
        flagged: &[String],
    ) {
        let Some(me) = &ctx.me else { return };
        if member.is_bot() || ctx.is_me(&member.member_id) || !self.changed(member) {
            return;
        }
        let name = member.display_name.to_lowercase();
        let (action, word) = match WordFilter::find(blocked, &name) {
            Some(w) => (self.action, w),
            None => match WordFilter::find(flagged, &name) {
                Some(w) => (Action::Report, w),
                None => return,
            },
        };
        if act::outranks(ctx, &me.member_id, member) == Some(false) {
            log_info!("name of {} left alone: not below the bot", member.member_id);
            return;
        }
        let what = action.apply(member, self.timeout_minutes, word);
        let line = format!(
            "{} ({}): display name has \"{word}\"; {what}",
            mention::member(&member.member_id),
            member.display_name
        );
        log_info!("{line}");
        if let Some(channel) = &self.log_channel
            && let Err(e) = ctx
                .channel(channel.as_str())
                .send(CreateMessage::from(line).silent())
        {
            log_info!("could not post to the log channel: {}", e.code);
        }
    }
}
