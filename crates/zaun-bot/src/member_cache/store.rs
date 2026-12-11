//! The cache's state: entries by member id, least recently used first out, each with when the
//! host last vouched for it.

use std::collections::{BTreeMap, HashMap};

use crate::types::{Id, Member, Role};

use super::MemberSummary;

/// What the cache knows of one member.
#[derive(Debug, Clone)]
pub(super) struct Entry {
    /// What it was last seen as; `None` when the host refused to say (no capability
    /// `members`): until it expires, the member counts as an unknown person.
    pub(super) summary: Option<MemberSummary>,
    /// The whole record, when an event, interaction or fetch carried one.
    pub(super) full: Option<Member>,
    /// When the host last vouched for it (ms).
    pub(super) at: u64,
    tick: u64,
}

/// Every entry, its use order, and the community's roles (for permission estimates).
#[derive(Debug)]
pub(super) struct Store {
    entries: HashMap<Id, Entry>,
    order: BTreeMap<u64, Id>,
    tick: u64,
    pub(super) capacity: usize,
    pub(super) ttl_ms: u64,
    pub(super) roles: Option<(Vec<Role>, u64)>,
}

impl Default for Store {
    fn default() -> Self {
        Self {
            entries: HashMap::new(),
            order: BTreeMap::new(),
            tick: 0,
            capacity: super::DEFAULT_CAPACITY,
            ttl_ms: super::DEFAULT_TTL_MS,
            roles: None,
        }
    }
}

impl Store {
    /// The entry for `id`, marked used.
    pub(super) fn get(&mut self, id: &str) -> Option<&Entry> {
        let tick = self.next();
        let entry = self.entries.get_mut(id)?;
        self.order.remove(&entry.tick);
        self.order.insert(tick, id.to_owned());
        entry.tick = tick;
        Some(entry)
    }

    /// Replaces what is known of `id` (a `full` of `None` keeps the whole record it had, with
    /// the summary's fields), and drops the least recently used past the capacity.
    pub(super) fn put(
        &mut self,
        id: &str,
        summary: Option<MemberSummary>,
        full: Option<Member>,
        at: u64,
    ) {
        let tick = self.next();
        let kept = self.entries.remove(id).and_then(|old| {
            self.order.remove(&old.tick);
            old.full
        });
        let full = full.or_else(|| {
            let s = summary.as_ref()?;
            let mut m = kept?;
            m.display_name.clone_from(&s.display_name);
            m.role_ids.clone_from(&s.role_ids);
            m.bot_id.clone_from(&s.bot_id);
            Some(m)
        });
        self.order.insert(tick, id.to_owned());
        self.entries.insert(
            id.to_owned(),
            Entry {
                summary,
                full,
                at,
                tick,
            },
        );
        while self.entries.len() > self.capacity.max(1) {
            let Some((_, old)) = self.order.pop_first() else {
                break;
            };
            self.entries.remove(&old);
        }
    }

    /// Changes a cached member in place (its roles, say); nothing when it is not cached.
    pub(super) fn patch(&mut self, id: &str, f: impl Fn(&mut Vec<Id>)) {
        if let Some(e) = self.entries.get_mut(id) {
            if let Some(s) = e.summary.as_mut() {
                f(&mut s.role_ids);
            }
            if let Some(m) = e.full.as_mut() {
                f(&mut m.role_ids);
            }
        }
    }

    /// [`Self::patch`] on every cached member.
    pub(super) fn patch_all(&mut self, f: impl Fn(&mut Vec<Id>)) {
        let ids: Vec<Id> = self.entries.keys().cloned().collect();
        for id in ids {
            self.patch(&id, &f);
        }
    }

    /// Forgets `id`.
    pub(super) fn remove(&mut self, id: &str) {
        if let Some(old) = self.entries.remove(id) {
            self.order.remove(&old.tick);
        }
    }

    /// Forgets every member (not the settings).
    pub(super) fn clear(&mut self) {
        self.entries.clear();
        self.order.clear();
        self.roles = None;
    }

    /// How many members are cached.
    pub(super) fn len(&self) -> usize {
        self.entries.len()
    }

    fn next(&mut self) -> u64 {
        self.tick += 1;
        self.tick
    }
}
