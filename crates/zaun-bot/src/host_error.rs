//! Helpers on [`HostError`], the host's refusal of a call.

use crate::types::HostError;

impl HostError {
    /// Whether the host does not implement this call (or this case of it) yet: an older host,
    /// or a feature it lacks, such as volume without an Opus encoder. Fall back to what the bot
    /// did before; trying again will not help.
    #[must_use]
    pub fn is_unsupported(&self) -> bool {
        self.code == "UNSUPPORTED"
    }
}
