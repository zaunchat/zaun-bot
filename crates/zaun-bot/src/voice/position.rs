//! Position, length, seeking and volume (WIT 0.2.0).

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

    /// Sets the playback volume, 0–200 % (100 when the bot joins).
    ///
    /// # Errors
    /// `BAD_REQUEST` (detail `percent`) above 200, checked before the call; `UNSUPPORTED` on
    /// hosts without an Opus encoder, which is most of them for now: tell the member and go on.
    pub fn set_volume(percent: u16) -> Result<(), HostError> {
        if percent > 200 {
            return Err(HostError {
                code: "BAD_REQUEST".to_owned(),
                detail: Some("percent".to_owned()),
                retry_after_ms: None,
            });
        }
        wit::set_volume(percent)
    }
}
