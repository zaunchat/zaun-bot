//! End-to-end encrypted channels (zaun:bot 1.3, specification §8.18). Only the members who may
//! view such a channel hold its keys, and a bot the host runs never does: its messages there
//! arrive with empty content and no embeds or components (author, mentions, reply, attachment
//! ids, reactions and pins stay), and the host refuses the bot's posts and public interaction
//! responses there ([`HostError::is_encrypted_channel`]). Ephemeral responses still work. The
//! bot can still manage the channel: rename it, move it, set its overrides, delete it.
//!
//! ```ignore
//! fn message_create(&mut self, ctx: &Context, message: Message) -> Result {
//!     if message.channel().is_encrypted()? {
//!         return Ok(()); // nothing to read, and no way to answer there
//!     }
//!     // …
//! }
//! ```
//!
//! These calls need a host that runs zaun:bot 1.3.

use crate::host::channels;
use crate::managers::{ChannelHandle, ChannelManager};
use crate::types::{Channel, HostError, NewChannel};

impl ChannelHandle {
    /// Whether the channel is end-to-end encrypted. Fixed when it was created, so the answer
    /// can be kept.
    ///
    /// # Errors
    /// The host's refusal (`NOT_FOUND` for a channel the bot cannot see).
    pub fn is_encrypted(&self) -> Result<bool, HostError> {
        channels::encrypted(&self.id)
    }
}

impl Channel {
    /// Whether it is end-to-end encrypted (a host call: the record does not carry it).
    ///
    /// # Errors
    /// See [`ChannelHandle::is_encrypted`].
    pub fn is_encrypted(&self) -> Result<bool, HostError> {
        channels::encrypted(&self.channel_id)
    }
}

impl NewChannel {
    /// Creates it end-to-end encrypted (`text` or `announcement` only; `MANAGE_CHANNELS`). The
    /// bot cannot read or post in it afterwards.
    ///
    /// # Errors
    /// As [`create`](Self::create), and `BAD_REQUEST` (detail `encrypted`) for another kind.
    pub fn create_encrypted(&self) -> Result<Channel, HostError> {
        channels::create_encrypted(self)
    }
}

impl ChannelManager {
    /// Creates an end-to-end encrypted channel: `NewChannel::text("private")`.
    ///
    /// # Errors
    /// See [`NewChannel::create_encrypted`].
    pub fn create_encrypted(&self, channel: &NewChannel) -> Result<Channel, HostError> {
        channels::create_encrypted(channel)
    }
}
