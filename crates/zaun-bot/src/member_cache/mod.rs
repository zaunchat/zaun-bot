//! The built-in member cache, [`MemberCache`] (`ctx.members()`): who the bot has seen, so
//! telling people from bots, showing names and checking roles need no host call.
//!
//! ```no_run
//! use zaun_bot::prelude::*;
//!
//! #[derive(Default)]
//! struct Echo;
//!
//! impl EventHandler for Echo {
//!     fn message_create(&mut self, ctx: &Context, msg: Message) -> Result {
//!         if msg.author().is_bot() {
//!             return Ok(()); // no call on a host that hands over the author (1.2.0)
//!         }
//!         let name = ctx.members().display_name(&msg.author_id).unwrap_or_default();
//!         msg.reply(format!("hi {name}"))?;
//!         Ok(())
//!     }
//! }
//! ```
//!
//! It fills itself, with nothing to opt into: from the members a newer host hands over with
//! each event (a message's author, a reaction's member; zaun:bot 1.2.0), member events
//! (`member_add`, `member_update`, role and leave events, when the manifest asks for the
//! `members` group), interactions (the invoker and resolved members) and fetches. On a miss it
//! asks the host once (`community.get_member`, capability `members` for a member the bot has
//! not seen); a refusal is remembered as "unknown" until the entry expires, so a bot without
//! `members` does not ask again on every message.
//!
//! Bounded: at most [`DEFAULT_CAPACITY`] members (the least recently used go first), each
//! trusted for [`DEFAULT_TTL_MS`] after the host last vouched for it; change both with
//! [`MemberCache::configure`]. Whether a member is a bot never changes, so
//! [`MemberCache::is_bot`] answers from an entry of any age.

mod apply;
mod member_ref;
mod queries;
mod store;

use std::cell::RefCell;

pub use crate::bindings::exports::zaun::bot::event_members::MemberSummary;
pub(crate) use apply::{apply_event, remember, remember_summaries};
pub use member_ref::MemberRef;

use crate::types::{HostError, Member};
use store::Store;

/// How many members the cache keeps by default.
pub const DEFAULT_CAPACITY: usize = 5_000;
/// How long (ms) a cached member is trusted by default: 10 minutes.
pub const DEFAULT_TTL_MS: u64 = 600_000;

std::thread_local! {
    static STORE: RefCell<Store> = RefCell::new(Store::default());
}

fn with<R>(f: impl FnOnce(&mut Store) -> R) -> R {
    STORE.with_borrow_mut(f)
}

/// The bot's member cache, from `ctx.members()` (one per instance; every handle is the same).
#[derive(Debug, Clone, Copy, Default)]
pub struct MemberCache;

impl MemberCache {
    /// Keeps at most `capacity` members (at least 1), each trusted for `ttl_ms` after the host
    /// last vouched for it. Call it in `start`.
    pub fn configure(&self, capacity: usize, ttl_ms: u64) {
        with(|s| {
            s.capacity = capacity.max(1);
            s.ttl_ms = ttl_ms;
        });
    }

    /// A whole member record the cache holds and still trusts. Never asks the host.
    #[must_use]
    pub fn get(&self, member_id: &str) -> Option<Member> {
        let now = crate::time::now_ms();
        with(|s| {
            let ttl = s.ttl_ms;
            let e = s.get(member_id)?;
            e.full.clone().filter(|_| now.saturating_sub(e.at) < ttl)
        })
    }

    /// What the cache knows of a member (its bot id, name and roles), whatever its age. Never
    /// asks the host.
    #[must_use]
    pub fn summary(&self, member_id: &str) -> Option<MemberSummary> {
        with(|s| s.get(member_id).and_then(|e| e.summary.clone()))
    }

    /// The member: from the cache while trusted, else from the host (then cached).
    ///
    /// # Errors
    /// The host's refusal (`NOT_FOUND`, or `NOT_GRANTED` without capability `members`).
    pub fn fetch(&self, member_id: &str) -> Result<Member, HostError> {
        if let Some(m) = self.get(member_id) {
            return Ok(m);
        }
        let answer = crate::host::community::get_member(member_id);
        let now = crate::time::now_ms();
        match &answer {
            Ok(m) => remember(m),
            Err(_) => with(|s| s.put(member_id, None, None, now)),
        }
        answer
    }

    /// A handle on one member, to ask the questions above about it.
    #[must_use]
    pub fn member(&self, member_id: impl Into<String>) -> MemberRef {
        MemberRef::new(member_id)
    }

    /// Forgets one member (the next question asks the host).
    pub fn forget(&self, member_id: &str) {
        with(|s| s.remove(member_id));
    }

    /// Forgets every member and the roles.
    pub fn clear(&self) {
        with(Store::clear);
    }

    /// How many members are cached.
    #[must_use]
    pub fn len(&self) -> usize {
        with(|s| s.len())
    }

    /// Whether none is.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}
