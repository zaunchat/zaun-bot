//! How a scheduled timer is stored, and durations in ms.

use std::time::Duration;

/// One stored record: `"<due ms>\n<every ms, 0 for once>\n<payload>"`.
pub(super) fn encode(due: u64, every: u64, payload: &str) -> String {
    format!("{due}\n{every}\n{payload}")
}

pub(super) fn decode(text: &str) -> Option<(u64, u64, &str)> {
    let mut parts = text.splitn(3, '\n');
    let due = parts.next()?.parse().ok()?;
    let every = parts.next()?.parse().ok()?;
    Some((due, every, parts.next().unwrap_or("")))
}

pub(super) fn ms(d: Duration) -> u64 {
    u64::try_from(d.as_millis()).unwrap_or(u64::MAX)
}
