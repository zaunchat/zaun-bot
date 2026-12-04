//! The bot's presence and custom status, shown to every member next to its name:
//! "Listening to lofi radio", "🎵 Type /play".
//!
//! ```no_run
//! use zaun_bot::presence::{self, Activity, Status};
//!
//! presence::set(Status::Online, Activity::listening("lofi radio").state("ChilledCow"));
//! presence::set_status_text("Type /play").ok();
//! ```
//!
//! The host shows a change at most every 3 s; a later call within that time replaces an
//! earlier one that has not gone out yet. A bot is `online`, without an activity, when it
//! starts.

use crate::bindings::zaun::bot::presence as wit;
use crate::types::Activity as WitActivity;
use crate::types::HostError;

pub use crate::types::ActivityType;
pub use wit::Status;

/// What the bot is doing: build one with [`Activity::playing`], [`Activity::listening`], …
#[derive(Debug, Clone)]
pub struct Activity(WitActivity);

impl Activity {
    fn new(kind: ActivityType, name: impl Into<String>) -> Self {
        Self(WitActivity {
            kind,
            name: name.into(),
            details: None,
            state: None,
            url: None,
            started_at: None,
            emoji: None,
        })
    }

    /// "Playing {name}".
    pub fn playing(name: impl Into<String>) -> Self {
        Self::new(ActivityType::Playing, name)
    }

    /// "Streaming {name}", with an `https://` link members may open (after confirming).
    pub fn streaming(name: impl Into<String>, url: impl Into<String>) -> Self {
        let mut a = Self::new(ActivityType::Streaming, name);
        a.0.url = Some(url.into());
        a
    }

    /// "Listening to {name}".
    pub fn listening(name: impl Into<String>) -> Self {
        Self::new(ActivityType::Listening, name)
    }

    /// "Watching {name}".
    pub fn watching(name: impl Into<String>) -> Self {
        Self::new(ActivityType::Watching, name)
    }

    /// "Competing in {name}".
    pub fn competing(name: impl Into<String>) -> Self {
        Self::new(ActivityType::Competing, name)
    }

    /// Free text, with an optional emoji ([`Activity::emoji`]).
    pub fn custom(text: impl Into<String>) -> Self {
        Self::new(ActivityType::Custom, text)
    }

    /// A second line, e.g. the track (≤ 128 characters).
    #[must_use]
    pub fn details(mut self, details: impl Into<String>) -> Self {
        self.0.details = Some(details.into());
        self
    }

    /// A third line, e.g. the artist (≤ 128 characters).
    #[must_use]
    pub fn state(mut self, state: impl Into<String>) -> Self {
        self.0.state = Some(state.into());
        self
    }

    /// When it started, ms since the epoch (clients show the elapsed time).
    #[must_use]
    pub fn started_at(mut self, ms: u64) -> Self {
        self.0.started_at = Some(ms);
        self
    }

    /// A Unicode emoji, for [`Activity::custom`] only.
    #[must_use]
    pub fn emoji(mut self, emoji: impl Into<String>) -> Self {
        self.0.emoji = Some(emoji.into());
        self
    }
}

/// Sets the bot's status and activity (`None`: no activity).
pub fn set(status: Status, activity: impl Into<Option<Activity>>) {
    wit::set(status, activity.into().as_ref().map(|a| &a.0));
}

/// Sets the custom status text, kept until changed.
///
/// # Errors
/// The host's refusal (too long, rate limited).
pub fn set_status_text(text: impl Into<String>) -> Result<(), HostError> {
    wit::set_status_text(Some(&text.into()), None, None)
}

/// Sets the custom status text and emoji, cleared by the host at `expires_at` (ms) if given.
///
/// # Errors
/// The host's refusal.
pub fn set_status(
    text: Option<&str>,
    emoji: Option<&str>,
    expires_at: Option<u64>,
) -> Result<(), HostError> {
    wit::set_status_text(text, emoji, expires_at)
}

/// Clears the custom status.
///
/// # Errors
/// The host's refusal.
pub fn clear_status() -> Result<(), HostError> {
    wit::set_status_text(None, None, None)
}
