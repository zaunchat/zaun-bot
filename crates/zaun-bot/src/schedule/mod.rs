//! [`Scheduler`]: named timers with a payload that survive restarts.
//!
//! Host timers ([`crate::raw::timers`]) die with the instance. A scheduler keeps each timer's due
//! time and payload in storage, re-arms them on start, and on
//! [`EventHandler::timer`](crate::EventHandler::timer) tells which one fired. Needs the `timers` and `storage_bytes` capabilities.
//!
//! ```ignore
//! #[derive(Default)]
//! struct Reminders { timers: Scheduler }
//!
//! impl EventHandler for Reminders {
//!     fn start(&mut self, _: &Context, _: &Config) -> Result {
//!         self.timers.restore()?; // re-arms what was pending before a restart
//!         Ok(())
//!     }
//!     fn interaction_create(&mut self, _: &Context, _: Interaction) -> Result {
//!         self.timers.schedule("r:42", Duration::from_secs(600), "channel|text")?;
//!         Ok(())
//!     }
//!     fn timer(&mut self, _: &Context, id: u64, tag: String) -> Result {
//!         if let Some(fired) = self.timers.fired(id, &tag) {
//!             // fired.name == "r:42", fired.payload == "channel|text"
//!         }
//!         Ok(())
//!     }
//! }
//! ```

use std::collections::HashMap;
use std::time::Duration;

use crate::kv::{Backend, HostStorage, Store};
use crate::types::HostError;

mod host;
mod record;

use record::{decode, encode, ms};

pub use host::{Fired, HostTimers, Timers};

/// The storage namespace (and timer tag prefix) a scheduler keeps its records under.
pub const NAMESPACE: &str = "~timers";

/// Named, persistent timers. See the [module docs](self).
#[derive(Debug)]
pub struct Scheduler<B: Backend = HostStorage, T: Timers = HostTimers> {
    store: Store<B>,
    timers: T,
    /// Name → the host timer armed for it in this instance.
    armed: HashMap<String, u64>,
}

impl Default for Scheduler {
    fn default() -> Self {
        Self::with(Store::new(NAMESPACE), HostTimers)
    }
}

impl<B: Backend, T: Timers> Scheduler<B, T> {
    /// A scheduler over `store` and `timers` (a [`crate::kv::Memory`] store and a fake in
    /// tests).
    pub fn with(store: Store<B>, timers: T) -> Self {
        Self {
            store,
            timers,
            armed: HashMap::new(),
        }
    }

    fn tag(name: &str) -> String {
        format!("{NAMESPACE}:{name}")
    }

    fn arm(&mut self, name: &str, delay_ms: u64, every: u64) -> Result<(), HostError> {
        self.disarm(name);
        let tag = Self::tag(name);
        let id = if every > 0 {
            self.timers.every(every, &tag)?
        } else {
            self.timers.after(delay_ms.max(1), &tag)?
        };
        self.armed.insert(name.to_owned(), id);
        Ok(())
    }

    fn disarm(&mut self, name: &str) {
        if let Some(id) = self.armed.remove(name) {
            self.timers.cancel(id);
        }
    }

    /// Fires `name` once, `delay` from now, with `payload`; replaces a timer of that name.
    ///
    /// # Errors
    /// The host's refusal (storage or timers).
    pub fn schedule(
        &mut self,
        name: &str,
        delay: Duration,
        payload: &str,
    ) -> Result<(), HostError> {
        let due = crate::time::now_ms().saturating_add(ms(delay));
        self.store.set_str(name, &encode(due, 0, payload))?;
        self.arm(name, ms(delay), 0)
    }

    /// Fires `name` every `interval` (≥ 1 s) until cancelled; after a restart the first
    /// firing comes one interval after [`restore`](Self::restore).
    ///
    /// # Errors
    /// The host's refusal.
    pub fn repeat(
        &mut self,
        name: &str,
        interval: Duration,
        payload: &str,
    ) -> Result<(), HostError> {
        let every = ms(interval).max(1000);
        self.store.set_str(name, &encode(0, every, payload))?;
        self.arm(name, every, every)
    }

    /// Cancels `name` and forgets it. Nothing happens when there is none.
    ///
    /// # Errors
    /// The host's refusal (storage).
    pub fn cancel(&mut self, name: &str) -> Result<(), HostError> {
        self.disarm(name);
        self.store.delete(name)
    }

    /// The pending timers: `(name, due ms or 0 for repeating, payload)`.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn pending(&self) -> Result<Vec<(String, u64, String)>, HostError> {
        let mut out = Vec::new();
        for name in self.store.keys()? {
            if let Some(text) = self.store.get_str(&name)?
                && let Some((due, _, payload)) = decode(&text)
            {
                out.push((name, due, payload.to_owned()));
            }
        }
        Ok(out)
    }

    /// Re-arms every stored timer (call it in [`Bot::on_start`](crate::Bot::on_start)): those
    /// past due fire right away. Returns how many were armed.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn restore(&mut self) -> Result<usize, HostError> {
        let now = crate::time::now_ms();
        let mut n = 0;
        for name in self.store.keys()? {
            let Some(text) = self.store.get_str(&name)? else {
                continue;
            };
            let Some((due, every, _)) = decode(&text) else {
                continue;
            };
            self.arm(&name, due.saturating_sub(now), every)?;
            n += 1;
        }
        Ok(n)
    }

    /// The timer behind a [`Bot::on_timer`](crate::Bot::on_timer) call, if it is one of this
    /// scheduler's. A one-shot timer is forgotten as it is returned.
    pub fn fired(&mut self, id: u64, tag: &str) -> Option<Fired> {
        let name = tag.strip_prefix(NAMESPACE)?.strip_prefix(':')?.to_owned();
        if self.armed.get(&name).is_some_and(|armed| *armed != id) {
            return None; // a timer replaced since: its successor is armed
        }
        let text = self.store.get_str(&name).ok().flatten()?;
        let (_, every, payload) = decode(&text)?;
        let fired = Fired {
            name,
            payload: payload.to_owned(),
            repeating: every > 0,
        };
        if !fired.repeating {
            self.armed.remove(&fired.name);
            let _ = self.store.delete(&fired.name);
        }
        Some(fired)
    }
}
