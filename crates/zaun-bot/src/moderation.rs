//! Moderation: bans, bulk deletion and purging a channel's recent messages. Every call is an
//! ordinary command on the bot's member, checked by the host (permissions and hierarchy).
//!
//! ```ignore
//! // `/purge 20` from one member: their last 20 messages in this channel.
//! let author = cmd.member().member_id.clone();
//! let gone = cmd.context().purge(20, |m| m.author_id == author)?;
//! ```

use crate::InteractionContext;
use crate::host::{community, messages};
use crate::types::{HostError, Id, Message};

/// The most ids one [`crate::raw::messages::bulk_delete`] takes, and the most messages one history page
/// holds.
pub const BULK_MAX: usize = 100;
/// [`BULK_MAX`] as the `limit` of [`crate::raw::messages::history`].
const HISTORY_PAGE: u32 = 100;
/// The most seconds of a banned member's messages a ban deletes (seven days).
pub const BAN_DELETE_SECONDS_MAX: u32 = 604_800;

/// Bans a member (`BAN_MEMBERS`, and above them in the hierarchy). Their messages of the last
/// `delete_message_seconds` (at most [`BAN_DELETE_SECONDS_MAX`]) are deleted too.
///
/// # Errors
/// The host's refusal.
pub fn ban(
    member_id: &str,
    reason: Option<&str>,
    delete_message_seconds: Option<u32>,
) -> Result<(), HostError> {
    community::ban(member_id, reason, delete_message_seconds)
}

/// Lifts a member's ban (`BAN_MEMBERS`, and above whoever banned them: a bot cannot lift its
/// own bans).
///
/// # Errors
/// The host's refusal.
pub fn unban(member_id: &str, reason: Option<&str>) -> Result<(), HostError> {
    community::unban(member_id, reason)
}

/// Deletes messages of one channel (`MANAGE_MESSAGES`), [`BULK_MAX`] per host call. Ids that
/// name no live message are skipped. Returns the ids deleted.
///
/// # Errors
/// The host's first refusal; the batches before it stay deleted.
pub fn bulk_delete(channel_id: &str, message_ids: &[Id]) -> Result<Vec<Id>, HostError> {
    let mut deleted = Vec::new();
    for batch in message_ids.chunks(BULK_MAX) {
        deleted.extend(messages::bulk_delete(channel_id, batch)?);
    }
    Ok(deleted)
}

/// Deletes the `n` most recent messages of a channel that `filter` keeps (`MANAGE_MESSAGES`):
/// reads history a page of [`BULK_MAX`] at a time, newest first, and bulk-deletes each page's
/// matches, until `n` are gone or history ends. Returns the ids deleted. A filter that matches
/// little reads far back; bound it (by `created_at`, say) when the channel is long.
///
/// # Errors
/// The host's first refusal (history needs `READ_MESSAGE_HISTORY`); what was deleted before
/// it stays deleted.
pub fn purge(
    channel_id: &str,
    n: usize,
    filter: impl FnMut(&Message) -> bool,
) -> Result<Vec<Id>, HostError> {
    let page = |before| messages::history(channel_id, before, HISTORY_PAGE);
    crate::purge::run(n, filter, page, |ids| bulk_delete(channel_id, &ids))
}

impl InteractionContext {
    /// [`purge`] in the interaction's channel: the `n` most recent messages `filter` keeps.
    ///
    /// # Errors
    /// See [`purge`].
    pub fn purge(
        &self,
        n: usize,
        filter: impl FnMut(&Message) -> bool,
    ) -> Result<Vec<Id>, HostError> {
        purge(&self.channel_id, n, filter)
    }
}
