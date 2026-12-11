//! What feeds the cache: members handed over with events, member and role events, and the
//! members interactions and fetches carry.

use super::{MemberSummary, with};
use crate::types::{Event, Member};

/// The summary of a whole record.
pub(super) fn summary_of(m: &Member) -> MemberSummary {
    MemberSummary {
        member_id: m.member_id.clone(),
        bot_id: m.bot_id.clone(),
        display_name: m.display_name.clone(),
        role_ids: m.role_ids.clone(),
    }
}

/// Keeps a whole member record (an event's, an interaction's, a fetch's).
pub(crate) fn remember(m: &Member) {
    let now = crate::time::now_ms();
    with(|s| s.put(&m.member_id, Some(summary_of(m)), Some(m.clone()), now));
}

/// Keeps the members a host handed over with an event.
pub(crate) fn remember_summaries(members: &[MemberSummary]) {
    let now = crate::time::now_ms();
    with(|s| {
        for m in members {
            s.put(&m.member_id, Some(m.clone()), None, now);
        }
    });
}

/// Keeps the cache in step with `event`.
pub(crate) fn apply_event(event: &Event) {
    match event {
        Event::MemberJoined(m) | Event::MemberUpdated(m) => remember(m),
        Event::MemberRolesUpdated(r) => {
            with(|s| s.patch(&r.member_id, |ids| ids.clone_from(&r.role_ids)))
        }
        Event::MemberLeft(id) => with(|s| s.remove(id)),
        Event::MemberBanned(b) => with(|s| s.remove(&b.member_id)),
        Event::RoleDeleted(id) => with(|s| {
            s.patch_all(|ids| ids.retain(|r| r != id));
            s.roles = None;
        }),
        Event::RoleCreated(_) | Event::RoleUpdated(_) => with(|s| s.roles = None),
        // A new connection: what was cached may have changed while the bot was away.
        Event::Ready(_) => with(super::store::Store::clear),
        _ => {}
    }
}
