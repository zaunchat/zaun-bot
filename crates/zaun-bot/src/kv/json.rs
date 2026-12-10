//! Typed values as JSON (feature `json`: `serde` and `serde_json`).

use serde::Serialize;
use serde::de::DeserializeOwned;

use super::{Backend, Store};
use crate::types::HostError;

/// A value that does not encode or decode, as a [`HostError`] with code `INVALID_DATA` and
/// serde's message as the detail, so one `?` covers storage and data.
fn invalid(e: &serde_json::Error) -> HostError {
    HostError {
        code: "INVALID_DATA".to_owned(),
        detail: Some(e.to_string()),
        retry_after_ms: None,
    }
}

impl<B: Backend> Store<B> {
    /// The value of `key`, decoded from JSON; `None` when missing.
    ///
    /// # Errors
    /// The host's refusal, or `INVALID_DATA` when the stored JSON is not a `T`.
    pub fn load<T: DeserializeOwned>(&self, key: &str) -> Result<Option<T>, HostError> {
        match self.get(key)? {
            Some(bytes) => serde_json::from_slice(&bytes)
                .map(Some)
                .map_err(|e| invalid(&e)),
            None => Ok(None),
        }
    }

    /// The value of `key`, or `T::default()` when it is missing or no longer decodes (a
    /// settings record from an older version, say).
    ///
    /// # Errors
    /// The host's refusal.
    pub fn load_or_default<T: DeserializeOwned + Default>(
        &self,
        key: &str,
    ) -> Result<T, HostError> {
        Ok(self.load(key).ok().flatten().unwrap_or_default())
    }

    /// Stores `value` under `key` as JSON.
    ///
    /// # Errors
    /// The host's refusal (`QUOTA_EXCEEDED`), or `INVALID_DATA` when `value` does not encode.
    pub fn save<T: Serialize + ?Sized>(&self, key: &str, value: &T) -> Result<(), HostError> {
        let bytes = serde_json::to_vec(value).map_err(|e| invalid(&e))?;
        self.set(key, &bytes)
    }

    /// Loads `key` (or the default), lets `f` change it, saves it, and returns `f`'s result.
    ///
    /// # Errors
    /// As [`load`](Self::load) and [`save`](Self::save).
    pub fn update<T, R>(&self, key: &str, f: impl FnOnce(&mut T) -> R) -> Result<R, HostError>
    where
        T: Serialize + DeserializeOwned + Default,
    {
        let mut value: T = self.load(key)?.unwrap_or_default();
        let out = f(&mut value);
        self.save(key, &value)?;
        Ok(out)
    }
}
