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

    /// Whether the host refused a post, edit or public interaction response because the
    /// channel is end-to-end encrypted (`BAD_REQUEST`, detail `sealed`; zaun:bot 1.3): a bot
    /// the host runs cannot write there. Trying again will not help; answer ephemerally or
    /// elsewhere.
    #[must_use]
    pub fn is_encrypted_channel(&self) -> bool {
        self.code == "BAD_REQUEST" && self.detail.as_deref() == Some("sealed")
    }
}
