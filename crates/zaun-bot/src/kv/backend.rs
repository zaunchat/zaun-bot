//! Where a [`Store`](super::Store) keeps its bytes: the host, or memory (tests).

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use crate::types::HostError;

/// A key-value backend with the host `storage` interface's shape.
pub trait Backend {
    /// The value of `key`.
    ///
    /// # Errors
    /// The backend's refusal.
    fn get(&self, key: &str) -> Result<Option<Vec<u8>>, HostError>;
    /// Sets `key` (`QUOTA_EXCEEDED` on the host when the grant is used up).
    ///
    /// # Errors
    /// The backend's refusal.
    fn set(&self, key: &str, value: &[u8]) -> Result<(), HostError>;
    /// Deletes `key`; deleting a missing key is no error.
    ///
    /// # Errors
    /// The backend's refusal.
    fn delete(&self, key: &str) -> Result<(), HostError>;
    /// Up to `limit` keys starting with `prefix`, in order, after `after`.
    ///
    /// # Errors
    /// The backend's refusal.
    fn list_keys(
        &self,
        prefix: &str,
        after: Option<&str>,
        limit: u32,
    ) -> Result<Vec<String>, HostError>;
}

/// The host's storage (capability `storage_bytes`): [`crate::raw::storage`].
#[derive(Debug, Clone, Copy, Default)]
pub struct HostStorage;

impl Backend for HostStorage {
    fn get(&self, key: &str) -> Result<Option<Vec<u8>>, HostError> {
        crate::host::storage::get(key)
    }
    fn set(&self, key: &str, value: &[u8]) -> Result<(), HostError> {
        crate::host::storage::set(key, value)
    }
    fn delete(&self, key: &str) -> Result<(), HostError> {
        crate::host::storage::delete(key)
    }
    fn list_keys(
        &self,
        prefix: &str,
        after: Option<&str>,
        limit: u32,
    ) -> Result<Vec<String>, HostError> {
        crate::host::storage::list_keys(prefix, after, limit)
    }
}

/// An in-memory backend, for testing a bot natively (`cargo test`) without a host. Clones
/// share the same map.
#[derive(Debug, Clone, Default)]
pub struct Memory(Rc<RefCell<BTreeMap<String, Vec<u8>>>>);

impl Memory {
    /// An empty store.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Every key and value, in order.
    #[must_use]
    pub fn dump(&self) -> Vec<(String, Vec<u8>)> {
        self.0
            .borrow()
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect()
    }
}

impl Backend for Memory {
    fn get(&self, key: &str) -> Result<Option<Vec<u8>>, HostError> {
        Ok(self.0.borrow().get(key).cloned())
    }
    fn set(&self, key: &str, value: &[u8]) -> Result<(), HostError> {
        self.0.borrow_mut().insert(key.to_owned(), value.to_vec());
        Ok(())
    }
    fn delete(&self, key: &str) -> Result<(), HostError> {
        self.0.borrow_mut().remove(key);
        Ok(())
    }
    fn list_keys(
        &self,
        prefix: &str,
        after: Option<&str>,
        limit: u32,
    ) -> Result<Vec<String>, HostError> {
        let map = self.0.borrow();
        let keys = map
            .keys()
            .filter(|k| k.starts_with(prefix) && after.is_none_or(|a| k.as_str() > a))
            .take(usize::try_from(limit).unwrap_or(usize::MAX))
            .cloned()
            .collect();
        Ok(keys)
    }
}
