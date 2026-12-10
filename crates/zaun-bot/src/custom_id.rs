//! Custom ids that carry state: `"vote:<poll>:<option>"`, built and read back in one place.
//!
//! A component's `custom_id` is all the state a click brings back (1–100 bytes). The
//! convention here is a route name, then arguments, joined by `:`; the
//! [`Router`](crate::framework::Router) routes on the name and hands the handler the
//! arguments.
//!
//! ```
//! use zaun_bot::custom_id::{self, Args};
//!
//! let id = custom_id::make("vote", &["AAAAAAAAAAAAAAAAAAAAAA", "2"]).unwrap();
//! assert_eq!(id, "vote:AAAAAAAAAAAAAAAAAAAAAA:2");
//!
//! let (name, mut args) = custom_id::split(&id);
//! assert_eq!(name, "vote");
//! assert_eq!(args.next(), Some("AAAAAAAAAAAAAAAAAAAAAA"));
//! assert_eq!(args.parse::<u32>(), Some(2));
//! ```

use core::fmt;
use core::str::FromStr;

/// The separator between the name and each argument.
pub const SEP: char = ':';
/// The longest custom id the protocol takes, in bytes.
pub const MAX_LEN: usize = 100;

/// Why a custom id could not be made.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CustomIdError {
    /// The name or an argument (all but the last) holds the separator `:`.
    Separator(String),
    /// Longer than [`MAX_LEN`] bytes, or empty.
    Length(usize),
}

impl fmt::Display for CustomIdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Separator(part) => write!(f, "custom id part `{part}` holds `:`"),
            Self::Length(n) => write!(f, "custom id is {n} bytes (1-{MAX_LEN})"),
        }
    }
}

impl std::error::Error for CustomIdError {}

/// `name:arg1:arg2…`. The last argument may hold `:` (it is read back with [`Args::rest`]);
/// the others may not.
///
/// # Errors
/// [`CustomIdError`]: a separator where it would be ambiguous, or a length outside 1–100.
pub fn make<S: AsRef<str>>(name: &str, args: &[S]) -> Result<String, CustomIdError> {
    let mut out = name.to_owned();
    if name.contains(SEP) {
        return Err(CustomIdError::Separator(name.to_owned()));
    }
    for (i, arg) in args.iter().enumerate() {
        let arg = arg.as_ref();
        if i + 1 < args.len() && arg.contains(SEP) {
            return Err(CustomIdError::Separator(arg.to_owned()));
        }
        out.push(SEP);
        out.push_str(arg);
    }
    if out.is_empty() || out.len() > MAX_LEN {
        return Err(CustomIdError::Length(out.len()));
    }
    Ok(out)
}

/// The name of `custom_id` and its arguments.
#[must_use]
pub fn split(custom_id: &str) -> (&str, Args<'_>) {
    match custom_id.split_once(SEP) {
        Some((name, rest)) => (name, Args(Some(rest))),
        None => (custom_id, Args(None)),
    }
}

/// The arguments of a custom id, read in order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Args<'a>(Option<&'a str>);

impl<'a> Args<'a> {
    /// Arguments read from the text after the name (`"a:b"`).
    #[must_use]
    pub const fn from_rest(rest: &'a str) -> Self {
        Self(Some(rest))
    }

    /// The next argument, as text.
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Option<&'a str> {
        let rest = self.0?;
        match rest.split_once(SEP) {
            Some((head, tail)) => {
                self.0 = Some(tail);
                Some(head)
            }
            None => {
                self.0 = None;
                Some(rest)
            }
        }
    }

    /// The next argument, parsed (`u32`, `u64`, `bool`, …); `None` when absent or invalid.
    pub fn parse<T: FromStr>(&mut self) -> Option<T> {
        self.next()?.parse().ok()
    }

    /// Everything not read yet, separators included (a last argument that holds `:`).
    pub fn rest(&mut self) -> Option<&'a str> {
        self.0.take()
    }

    /// Whether every argument was read.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.0.is_none()
    }
}
