//! Queue control: remove, move, shuffle, clear and loop (WIT 0.2.0). A host that does not
//! implement one yet answers `UNSUPPORTED` ([`HostError::is_unsupported`]).

use super::{LoopMode, Voice, wit};
use crate::types::HostError;

impl Voice {
    /// Removes the queued track at `index` (0 plays next); returns its title.
    ///
    /// # Errors
    /// `NOT_FOUND` past the end of the queue; `UNSUPPORTED` on hosts without queue control.
    pub fn remove(index: u32) -> Result<Option<String>, HostError> {
        wit::remove(index)
    }

    /// Moves the queued track at `from` to `to` (both 0-based); the tracks between shift.
    ///
    /// # Errors
    /// `NOT_FOUND` past the end of the queue; `UNSUPPORTED` on hosts without queue control.
    pub fn move_track(from: u32, to: u32) -> Result<(), HostError> {
        wit::move_(from, to)
    }

    /// Puts the queue in a random order; the current track keeps playing.
    ///
    /// # Errors
    /// `UNSUPPORTED` on hosts without queue control.
    pub fn shuffle() -> Result<(), HostError> {
        wit::shuffle()
    }

    /// Empties the queue; unlike [`Voice::stop`], the current track keeps playing.
    ///
    /// # Errors
    /// `UNSUPPORTED` on hosts without queue control.
    pub fn clear_queue() -> Result<(), HostError> {
        wit::clear_queue()
    }

    /// Sets what happens when a track ends: go on, repeat it, or requeue it at the end.
    ///
    /// # Errors
    /// `UNSUPPORTED` on hosts without looping.
    pub fn set_loop(mode: LoopMode) -> Result<(), HostError> {
        wit::set_loop(mode)
    }
}
