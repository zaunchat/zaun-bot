//! [`Store`]: the bot's key-value storage with namespaces, text, counters and (feature
//! `json`) typed values.
//!
//! The raw [`crate::raw::storage`] interface stays: a store only prefixes keys (`"polls:"`) and
//! encodes values. Needs the `storage_bytes` capability, like the raw calls.
//!
//! ```ignore
//! use zaun_bot::kv::Store;
//!
//! let polls = Store::new("polls");
//! polls.set_str("last", "AAAAAAAAAAAAAAAAAAAAAA")?;      // key "polls:last"
//! let total = polls.incr("created", 1)?;                  // a decimal counter
//! # #[cfg(feature = "json")]
//! polls.save("p1", &poll)?;                               // serde JSON
//! let all: Vec<String> = polls.keys()?;                    // ["created", "last", "p1"]
//! ```

mod backend;
#[cfg(feature = "json")]
mod json;

pub use backend::{Backend, HostStorage, Memory};

use crate::types::HostError;

/// The most keys one `list_keys` page returns.
const PAGE: u32 = 1000;

/// A namespace of the bot's storage: every key is stored as `"<namespace>:<key>"`.
#[derive(Debug, Clone)]
pub struct Store<B: Backend = HostStorage> {
    prefix: String,
    backend: B,
}

impl Store<HostStorage> {
    /// The namespace `name` of the host's storage (`""` for keys without a prefix).
    #[must_use]
    pub fn new(name: &str) -> Self {
        Self::with_backend(name, HostStorage)
    }
}

impl<B: Backend> Store<B> {
    /// The namespace `name` of `backend` ([`Memory`] in tests).
    #[must_use]
    pub fn with_backend(name: &str, backend: B) -> Self {
        let prefix = if name.is_empty() {
            String::new()
        } else {
            format!("{name}:")
        };
        Self { prefix, backend }
    }

    /// A namespace inside this one: `Store::new("polls").scope("votes")` keeps
    /// `"polls:votes:…"`.
    #[must_use]
    pub fn scope(&self, name: &str) -> Self
    where
        B: Clone,
    {
        Self {
            prefix: format!("{}{name}:", self.prefix),
            backend: self.backend.clone(),
        }
    }

    /// The full key `key` is stored under.
    #[must_use]
    pub fn key(&self, key: &str) -> String {
        format!("{}{key}", self.prefix)
    }

    /// The bytes of `key`.
    ///
    /// # Errors
    /// The host's refusal (`NOT_GRANTED` without `storage_bytes`).
    pub fn get(&self, key: &str) -> Result<Option<Vec<u8>>, HostError> {
        self.backend.get(&self.key(key))
    }

    /// Sets `key` to `value`.
    ///
    /// # Errors
    /// The host's refusal (`QUOTA_EXCEEDED` when the grant is used up).
    pub fn set(&self, key: &str, value: &[u8]) -> Result<(), HostError> {
        self.backend.set(&self.key(key), value)
    }

    /// Deletes `key` (no error when it is missing).
    ///
    /// # Errors
    /// The host's refusal.
    pub fn delete(&self, key: &str) -> Result<(), HostError> {
        self.backend.delete(&self.key(key))
    }

    /// The text of `key`; `None` when missing or not UTF-8.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn get_str(&self, key: &str) -> Result<Option<String>, HostError> {
        Ok(self.get(key)?.and_then(|b| String::from_utf8(b).ok()))
    }

    /// Sets `key` to `text`.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn set_str(&self, key: &str, text: &str) -> Result<(), HostError> {
        self.set(key, text.as_bytes())
    }

    /// The counter `key` (decimal text); 0 when missing or not a number.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn count(&self, key: &str) -> Result<i64, HostError> {
        Ok(self.get_str(key)?.and_then(|s| s.parse().ok()).unwrap_or(0))
    }

    /// Adds `by` (which may be negative) to the counter `key` and returns the new value. The
    /// host runs one handler at a time, so no other handler of the bot runs in between.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn incr(&self, key: &str, by: i64) -> Result<i64, HostError> {
        let n = self.count(key)?.saturating_add(by);
        self.set_str(key, &n.to_string())?;
        Ok(n)
    }

    /// Every key of this namespace (without the prefix), in order, across as many pages as
    /// it takes.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn keys(&self) -> Result<Vec<String>, HostError> {
        let mut out = Vec::new();
        let mut after: Option<String> = None;
        loop {
            let page = self
                .backend
                .list_keys(&self.prefix, after.as_deref(), PAGE)?;
            let full = page.len() == PAGE as usize;
            after = page.last().cloned();
            out.extend(
                page.iter()
                    .map(|k| k.strip_prefix(self.prefix.as_str()).unwrap_or(k).to_owned()),
            );
            if !full {
                return Ok(out);
            }
        }
    }

    /// Deletes every key of this namespace; returns how many.
    ///
    /// # Errors
    /// The host's refusal.
    pub fn clear(&self) -> Result<usize, HostError> {
        let keys = self.keys()?;
        for k in &keys {
            self.delete(k)?;
        }
        Ok(keys.len())
    }
}
