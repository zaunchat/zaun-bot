//! Durations as members type them (`"10m"`, `"1h30m"`, `"2 days, 3 hours"`) and as bots
//! write them (`"1h 30m"`, `"1 hour 30 minutes"`).
//!
//! ```
//! use std::time::Duration;
//! use zaun_bot::duration::{describe, format, parse};
//!
//! let d = parse("1h30m").unwrap();
//! assert_eq!(d, Duration::from_secs(5400));
//! assert_eq!(format(d), "1h 30m");
//! assert_eq!(describe(d, 2), "1 hour 30 minutes");
//! assert!(parse("10").is_err()); // "10 what?"
//! ```

use core::fmt;
use std::time::Duration;

/// Units, longest first: `(short, long, seconds, words that name it)`.
const UNITS: &[(&str, &str, u64, &[&str])] = &[
    ("w", "week", 604_800, &["w", "wk", "wks", "week", "weeks"]),
    ("d", "day", 86_400, &["d", "day", "days"]),
    ("h", "hour", 3_600, &["h", "hr", "hrs", "hour", "hours"]),
    (
        "m",
        "minute",
        60,
        &["m", "min", "mins", "minute", "minutes"],
    ),
    ("s", "second", 1, &["s", "sec", "secs", "second", "seconds"]),
];

/// Why a text is not a duration. Its `Display` is a sentence to show the member.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DurationError {
    /// Nothing was typed.
    Empty,
    /// A number without a unit (`"10"`).
    MissingUnit(u64),
    /// A unit this parser does not know (`"10y"`).
    UnknownUnit(String),
    /// Something that is not a number and unit (`"soon"`).
    Invalid(String),
    /// Shorter than allowed ([`parse_within`]).
    TooShort(Duration),
    /// Longer than allowed, or too long to count.
    TooLong(Duration),
}

impl fmt::Display for DurationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => f.write_str("Give a duration, like 10m, 2h or 1d."),
            Self::MissingUnit(n) => write!(f, "{n} what? Add a unit: {n}m, {n}h or {n}d."),
            Self::UnknownUnit(u) => write!(f, "`{u}` is not a unit: use s, m, h, d or w."),
            Self::Invalid(t) => write!(f, "`{t}` is not a duration: try 10m, 1h30m or 2d."),
            Self::TooShort(min) => write!(f, "That is too short: at least {}.", describe(*min, 2)),
            Self::TooLong(max) => write!(f, "That is too long: at most {}.", describe(*max, 2)),
        }
    }
}

impl std::error::Error for DurationError {}

/// Parses a sequence of `<number><unit>`, with optional spaces and commas between them, any
/// case. Units: `s`/`sec`/`second(s)`, `m`/`min(s)`/`minute(s)`, `h`/`hr(s)`/`hour(s)`,
/// `d`/`day(s)`, `w`/`wk(s)`/`week(s)`.
///
/// # Errors
/// [`DurationError`]: empty, a number without a unit, an unknown unit, anything else, or a
/// total that overflows.
pub fn parse(text: &str) -> Result<Duration, DurationError> {
    let lower = text.trim().to_lowercase();
    let mut rest = lower.as_str();
    let mut total: u64 = 0;
    let mut any = false;
    loop {
        rest = rest.trim_start_matches(|c: char| c.is_whitespace() || c == ',');
        if rest.is_empty() {
            break;
        }
        let digits = rest.len() - rest.trim_start_matches(|c: char| c.is_ascii_digit()).len();
        if digits == 0 {
            return Err(DurationError::Invalid(text.trim().to_owned()));
        }
        let too_long = || DurationError::TooLong(Duration::from_secs(u64::MAX));
        let n: u64 = rest[..digits].parse().map_err(|_| too_long())?;
        rest = rest[digits..].trim_start();
        let letters = rest.len() - rest.trim_start_matches(|c: char| c.is_alphabetic()).len();
        let unit = &rest[..letters];
        rest = &rest[letters..];
        if unit.is_empty() {
            return Err(DurationError::MissingUnit(n));
        }
        let (_, _, secs, _) = UNITS
            .iter()
            .find(|(_, _, _, words)| words.contains(&unit))
            .ok_or_else(|| DurationError::UnknownUnit(unit.to_owned()))?;
        total = n
            .checked_mul(*secs)
            .and_then(|s| total.checked_add(s))
            .ok_or_else(too_long)?;
        any = true;
    }
    if any {
        Ok(Duration::from_secs(total))
    } else {
        Err(DurationError::Empty)
    }
}

/// [`parse`], then checks `min ≤ d ≤ max`.
///
/// # Errors
/// As [`parse`], or [`DurationError::TooShort`] / [`DurationError::TooLong`].
pub fn parse_within(text: &str, min: Duration, max: Duration) -> Result<Duration, DurationError> {
    let d = parse(text)?;
    if d < min {
        return Err(DurationError::TooShort(min));
    }
    if d > max {
        return Err(DurationError::TooLong(max));
    }
    Ok(d)
}

/// Each non-zero unit of `d`, longest first: `(count, short, long)`. Below a second: none.
fn parts(d: Duration) -> Vec<(u64, &'static str, &'static str)> {
    let mut left = d.as_secs();
    let mut out = Vec::new();
    for (short, long, secs, _) in UNITS {
        let n = left / secs;
        left %= secs;
        if n > 0 {
            out.push((n, *short, *long));
        }
    }
    out
}

/// The compact, exact form a member could type back: `"1h 30m"`, `"2w 1d"`, `"0s"`.
#[must_use]
pub fn format(d: Duration) -> String {
    let parts: Vec<String> = parts(d).iter().map(|(n, s, _)| format!("{n}{s}")).collect();
    if parts.is_empty() {
        "0s".to_owned()
    } else {
        parts.join(" ")
    }
}

/// Words, at most `max_units` of the largest units: `"1 hour 30 minutes"`, `"2 days"`,
/// `"0 seconds"`. The rest is left out, not rounded.
#[must_use]
pub fn describe(d: Duration, max_units: usize) -> String {
    let words: Vec<String> = parts(d)
        .into_iter()
        .take(max_units.max(1))
        .map(|(n, _, long)| crate::text::plural(n, long, &format!("{long}s")))
        .collect();
    if words.is_empty() {
        "0 seconds".to_owned()
    } else {
        words.join(" ")
    }
}
