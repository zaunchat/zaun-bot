//! [`Seen`]: the messages whose creation and deletion the bot was already handed, so [`App`]
//! never runs a handler twice for one (a host that delivers an event again, after a restart
//! say: zaun-host 0.9.0 and older replayed the channels' history to every bot on restart).
//!
//! [`App`]: super::App

use std::collections::VecDeque;

use crate::kv::{Backend, HostStorage};
use crate::types::Event;

/// How many events are remembered (about 1.5 KB of storage).
pub const KEPT: usize = 64;
/// The storage key (needs `storage_bytes`; without it, [`Seen`] remembers only until the bot
/// stops).
pub const KEY: &str = "zaun-bot:seen";

/// The most recent message events handled, oldest first, kept in storage when the bot has it.
#[derive(Debug)]
pub struct Seen<B: Backend = HostStorage> {
    keys: VecDeque<String>,
    backend: B,
    /// Read from storage yet (on first use: storage is not there before the bot starts).
    loaded: bool,
    /// Storage refused once (no `storage_bytes`, or its quota): memory only from then on.
    memory_only: bool,
}

impl Default for Seen<HostStorage> {
    fn default() -> Self {
        Self::with_backend(HostStorage)
    }
}

impl<B: Backend> Seen<B> {
    /// Over `backend` ([`crate::kv::Memory`] in tests).
    #[must_use]
    pub const fn with_backend(backend: B) -> Self {
        Self {
            keys: VecDeque::new(),
            backend,
            loaded: false,
            memory_only: false,
        }
    }

    /// What identifies `event` once and for all: a message's creation or deletion (a message
    /// is created and deleted once). Other events (edits, reactions, members) can happen
    /// again for real, and are never held back.
    #[must_use]
    pub fn key_of(event: &Event) -> Option<String> {
        match event {
            Event::MessageCreated(m) => Some(format!("c{}", m.message.message_id)),
            Event::MessageDeleted(d) => Some(format!("d{}", d.message_id)),
            _ => None,
        }
    }

    /// Whether `event` is new: true the first time, false when it was handled already.
    /// Events [`Seen::key_of`] does not name are always new.
    pub fn first_time(&mut self, event: &Event) -> bool {
        let Some(key) = Self::key_of(event) else {
            return true;
        };
        self.load();
        if self.keys.contains(&key) {
            return false;
        }
        self.keys.push_back(key);
        while self.keys.len() > KEPT {
            self.keys.pop_front();
        }
        self.store();
        true
    }

    fn load(&mut self) {
        if self.loaded {
            return;
        }
        self.loaded = true;
        match self.backend.get(KEY) {
            Ok(Some(bytes)) => {
                let text = String::from_utf8_lossy(&bytes);
                self.keys = text
                    .split('\n')
                    .filter(|k| !k.is_empty())
                    .map(str::to_owned)
                    .collect();
            }
            Ok(None) => {}
            Err(_) => self.memory_only = true,
        }
    }

    fn store(&mut self) {
        if self.memory_only {
            return;
        }
        let text = self.keys.iter().map(String::as_str).collect::<Vec<_>>();
        if self.backend.set(KEY, text.join("\n").as_bytes()).is_err() {
            self.memory_only = true;
        }
    }
}
