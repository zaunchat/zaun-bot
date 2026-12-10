//! [`BotError`]: why a handler stopped, said to the member who asked.

use core::fmt;

use crate::types::HostError;

/// A handler's failure. The [`Router`](super::Router) answers it with an ephemeral message
/// to the invoker ([`message`](Self::message)) and logs host errors for the operator.
///
/// `?` turns a [`HostError`] into one, with a sentence for the common codes; a
/// [`DurationError`](crate::duration::DurationError) or any `&str`/`String` also converts.
#[derive(Debug, Clone)]
pub struct BotError {
    message: String,
    host: Option<HostError>,
}

/// What a handler returns.
pub type HandlerResult = Result<(), BotError>;

impl BotError {
    /// A refusal or mistake to tell the member, as written: `"Pick a text channel."`.
    #[must_use]
    pub fn user(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            host: None,
        }
    }

    /// The sentence the member sees.
    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }

    /// The host's refusal behind it, if any.
    #[must_use]
    pub const fn host_error(&self) -> Option<&HostError> {
        self.host.as_ref()
    }

    /// The same error with another sentence (`.map_err(|e| e.with_message("Could not ban."))`).
    #[must_use]
    pub fn with_message(mut self, message: impl Into<String>) -> Self {
        self.message = message.into();
        self
    }
}

/// A sentence for a host refusal (spec §11 codes).
fn sentence(e: &HostError) -> String {
    let detail = e.detail.as_deref().unwrap_or("");
    match e.code.as_str() {
        "FORBIDDEN" if detail == "dms_closed" => {
            "That member does not take direct messages from bots.".to_owned()
        }
        "FORBIDDEN" => "I'm not allowed to do that here.".to_owned(),
        "NOT_GRANTED" => "The owner hasn't given me that capability.".to_owned(),
        "NOT_FOUND" => "That no longer exists.".to_owned(),
        "RATE_LIMITED" | "BUSY" => "Too fast: try again in a moment.".to_owned(),
        "QUOTA_EXCEEDED" => "My storage is full.".to_owned(),
        "CONFLICT" => "That can't be done right now.".to_owned(),
        "UNSUPPORTED" => "This community's host can't do that yet.".to_owned(),
        code => format!("That didn't work ({code})."),
    }
}

impl From<HostError> for BotError {
    fn from(e: HostError) -> Self {
        Self {
            message: sentence(&e),
            host: Some(e),
        }
    }
}

impl From<&str> for BotError {
    fn from(message: &str) -> Self {
        Self::user(message)
    }
}

impl From<String> for BotError {
    fn from(message: String) -> Self {
        Self::user(message)
    }
}

impl From<crate::duration::DurationError> for BotError {
    fn from(e: crate::duration::DurationError) -> Self {
        Self::user(e.to_string())
    }
}

impl fmt::Display for BotError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.host {
            Some(h) => write!(
                f,
                "{} [{}{}]",
                self.message,
                h.code,
                h.detail
                    .as_deref()
                    .map(|d| format!(": {d}"))
                    .unwrap_or_default()
            ),
            None => f.write_str(&self.message),
        }
    }
}

impl std::error::Error for BotError {}

/// Returns early with a [`BotError::user`] unless `cond` holds.
///
/// ```
/// # use zaun_bot::framework::{ensure, HandlerResult};
/// fn check(n: i64) -> HandlerResult {
///     ensure(n > 0, "Pick a positive number.")?;
///     Ok(())
/// }
/// assert!(check(0).is_err());
/// ```
///
/// # Errors
/// `message` as a [`BotError`] when `cond` is false.
pub fn ensure(cond: bool, message: &str) -> HandlerResult {
    if cond {
        Ok(())
    } else {
        Err(BotError::user(message))
    }
}
