//! What a blocked display name gets, and whether the bot may give it.

use zaun_bot::community;
use zaun_bot::prelude::*;
use zaun_bot::types::Id;

/// `name_action`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Action {
    /// Reported only.
    #[default]
    Report,
    /// `member.kick` (`KICK_MEMBERS`).
    Kick,
    /// `member.timeout` for `name_timeout_minutes` (`TIMEOUT_MEMBERS`).
    Timeout,
}

impl Action {
    /// Parses `name_action`. `reset` (a new display name, `MANAGE_NICKNAMES`) and `ban` need
    /// host calls zaun:bot does not have yet: the bot says so in its log and only reports.
    pub fn parse(value: &str) -> Self {
        match value.trim() {
            "kick" => Self::Kick,
            "timeout" => Self::Timeout,
            "report" | "" => Self::Report,
            other => {
                let line =
                    format!("name_action \"{other}\" is not available to bots yet; only reporting");
                zaun_bot::log::write(zaun_bot::log::Level::Warn, &line);
                Self::Report
            }
        }
    }

    /// Applies it to `member`; what happened, for the report. A refusal (the owner, a role
    /// the bot does not outrank, a permission it lacks) is logged and reported, not retried.
    pub fn apply(self, member: &Member, minutes: u64, word: &str) -> String {
        let reason = format!("display name contains \"{word}\"");
        let done = match self {
            Self::Report => return "reported".to_owned(),
            Self::Kick => member.kick(Some(&reason)).map(|()| "kicked"),
            Self::Timeout => {
                let until = now_ms().saturating_add(minutes.saturating_mul(60_000));
                member
                    .timeout(Some(until), Some(&reason))
                    .map(|()| "timed out")
            }
        };
        match done {
            Ok(what) => what.to_owned(),
            Err(e) => {
                log_info!("could not act on {}: {}", member.member_id, e.code);
                format!("not acted on ({})", e.code)
            }
        }
    }
}

/// The position of the highest of `role_ids` among `roles` (0: `@everyone` only).
fn top(roles: &[Role], role_ids: &[Id]) -> u32 {
    roles
        .iter()
        .filter(|r| role_ids.contains(&r.role_id))
        .map(|r| r.position)
        .max()
        .unwrap_or(0)
}

/// Whether the bot (`me`) ranks above `member`, read from the host now; `None` when the host
/// cannot say (hosts that do not offer `list-roles` yet answer `UNSUPPORTED`). Then the host
/// decides: it refuses the action on a member at or above the bot, and on the owner.
pub fn outranks(me: &str, member: &Member) -> Option<bool> {
    let roles = community::list_roles().ok()?;
    let mine = community::get_member(me).ok()?;
    Some(top(&roles, &mine.role_ids) > top(&roles, &member.role_ids))
}

/// Milliseconds since the epoch.
fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
}
