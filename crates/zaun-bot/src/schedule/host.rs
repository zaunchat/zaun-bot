//! The host's timers behind a trait, and what a firing returns.

use crate::types::HostError;

/// The host's timer calls, as a trait so tests can stand in for them.
pub trait Timers {
    /// Fires once after `ms`; returns the timer id.
    ///
    /// # Errors
    /// The host's refusal.
    fn after(&self, ms: u64, tag: &str) -> Result<u64, HostError>;
    /// Fires every `ms` (≥ 1000).
    ///
    /// # Errors
    /// The host's refusal.
    fn every(&self, ms: u64, tag: &str) -> Result<u64, HostError>;
    /// Cancels a timer.
    fn cancel(&self, id: u64);
}

/// The host's timers (capability `timers`).
#[derive(Debug, Clone, Copy, Default)]
pub struct HostTimers;

impl Timers for HostTimers {
    fn after(&self, ms: u64, tag: &str) -> Result<u64, HostError> {
        crate::raw::timers::after(ms, tag)
    }
    fn every(&self, ms: u64, tag: &str) -> Result<u64, HostError> {
        crate::raw::timers::every(ms, tag)
    }
    fn cancel(&self, id: u64) {
        crate::raw::timers::cancel(id);
    }
}

/// A timer that fired: its name and payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fired {
    /// The name it was scheduled under.
    pub name: String,
    /// What was stored with it.
    pub payload: String,
    /// Whether it repeats (it stays scheduled).
    pub repeating: bool,
}
