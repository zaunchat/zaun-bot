//! Position, length and seeking (WIT 0.2.0).

use super::{Voice, wit};
use crate::types::HostError;

impl Voice {
    /// Jumps to `ms` into the current track; past the end, the track ends.
    ///
    /// # Errors
    /// `UNSUPPORTED` for live streams and pushed audio, and on hosts that cannot seek;
    /// `CONFLICT` when nothing plays.
    pub fn seek(ms: u64) -> Result<(), HostError> {
        wit::seek(ms)
    }
}
