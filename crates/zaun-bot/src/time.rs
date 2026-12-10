//! Wall-clock time in the protocol's unit (ms since the Unix epoch) and how to write it.
//!
//! Zaun has no timestamp tag that clients localise, so a bot writes times as text: relative
//! (`"in 5 minutes"`, `"3 hours ago"`) or in UTC (`"2026-12-10 14:03 UTC"`).
//!
//! ```
//! use zaun_bot::time::{ago, until, utc};
//!
//! let now = 1_765_375_380_000; // 2025-12-10 14:03 UTC
//! assert_eq!(utc(now), "2025-12-10 14:03 UTC");
//! assert_eq!(ago(now - 3 * 3_600_000, now), "3 hours ago");
//! assert_eq!(until(now + 90_000, now), "in 1 minute");
//! ```

use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Now, in ms since the Unix epoch (the unit of every protocol timestamp). 0 if the clock is
/// before 1970.
#[must_use]
pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
}

/// `ms` (since the epoch) as `"YYYY-MM-DD HH:MM UTC"`.
#[must_use]
pub fn utc(ms: u64) -> String {
    let secs = ms / 1000;
    let (days, rem) = (secs / 86_400, secs % 86_400);
    let (y, m, d) = civil(days);
    format!(
        "{y:04}-{m:02}-{d:02} {:02}:{:02} UTC",
        rem / 3600,
        rem % 3600 / 60
    )
}

/// The date of day `days` since 1970-01-01 (H. Hinnant's `civil_from_days`).
fn civil(days: u64) -> (u64, u64, u64) {
    let z = days + 719_468;
    let era = z / 146_097;
    let doe = z % 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + u64::from(m <= 2);
    (y, m, d)
}

/// The largest whole unit of `ms`: `"5 minutes"`, `"3 hours"`, `"2 months"` (30 days).
fn largest(ms: u64) -> String {
    let s = ms / 1000;
    let (n, unit) = match s {
        0..60 => (s, "second"),
        60..3_600 => (s / 60, "minute"),
        3_600..86_400 => (s / 3_600, "hour"),
        86_400..5_184_000 => (s / 86_400, "day"),
        5_184_000..31_536_000 => (s / 2_592_000, "month"),
        _ => (s / 31_536_000, "year"),
    };
    crate::text::plural(n, unit, &format!("{unit}s"))
}

/// How long ago `then` was: `"just now"` under a minute, else `"5 minutes ago"`,
/// `"3 days ago"`, … A `then` in the future is `"just now"`.
#[must_use]
pub fn ago(then_ms: u64, now_ms: u64) -> String {
    let past = now_ms.saturating_sub(then_ms);
    if past < 60_000 {
        "just now".to_owned()
    } else {
        format!("{} ago", largest(past))
    }
}

/// How long until `then`: `"now"` when it has come, else `"in 30 seconds"`, `"in 2 hours"`.
#[must_use]
pub fn until(then_ms: u64, now_ms: u64) -> String {
    let left = then_ms.saturating_sub(now_ms);
    if left < 1000 {
        "now".to_owned()
    } else {
        format!("in {}", largest(left))
    }
}

/// `now_ms() + d`, saturating: the timestamp a timeout or reminder ends at.
#[must_use]
pub fn after(d: Duration) -> u64 {
    now_ms().saturating_add(u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
}
