//! In-memory [`CasBlobBackend`] and [`CasPinStore`] implementations with injected clocks.

use std::collections::BTreeMap;
use std::sync::{Arc, RwLock};

use foundation_storage::cas::{
    CasBlobBackend, CasDigest, CasError, CasFuture, CasObjectMeta, CasPin, CasPinStore,
};

type ClockFn = Arc<dyn Fn() -> Option<u64> + Send + Sync>;

/// Operation counters recorded by [`MemoryCasBackend`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MemoryCasCounters {
    /// Total `put` calls.
    pub puts: u64,
    /// Total `get` calls.
    pub gets: u64,
    /// Total `head` and `head_many` calls.
    pub heads: u64,
    /// Total `delete` calls.
    pub deletes: u64,
}

#[derive(Clone, Debug)]
struct StoredEntry {
    bytes: Vec<u8>,
    created_at_ms: Option<u64>,
}

#[derive(Debug, Default)]
struct BackendState {
    entries: BTreeMap<String, StoredEntry>,
    counters: MemoryCasCounters,
    put_log: Vec<String>,
}

/// In-memory [`CasBlobBackend`] with an injected clock and operation counters.
#[derive(Clone)]
pub struct MemoryCasBackend {
    state: Arc<RwLock<BackendState>>,
    clock: ClockFn,
}

impl core::fmt::Debug for MemoryCasBackend {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("MemoryCasBackend").finish_non_exhaustive()
    }
}

impl Default for MemoryCasBackend {
    fn default() -> Self {
        Self::new()
    }
}

impl MemoryCasBackend {
    /// Creates an in-memory backend that stamps entries with `Some(0)` by default.
    #[must_use]
    pub fn new() -> Self {
        Self::with_clock(|| Some(0))
    }

    /// Creates an in-memory backend using an injected timestamp provider.
    #[must_use]
    pub fn with_clock<F>(clock: F) -> Self
    where
        F: Fn() -> Option<u64> + Send + Sync + 'static,
    {
        Self {
            state: Arc::new(RwLock::new(BackendState::default())),
            clock: Arc::new(clock),
        }
    }

    /// Creates an in-memory backend that reports `created_at_ms: None` for all stored entries.
    #[must_use]
    pub fn with_no_timestamps() -> Self {
        Self::with_clock(|| None)
    }

    /// Returns a snapshot of recorded operation counters.
    ///
    /// # Panics
    ///
    /// Panics if the internal lock is poisoned.
    #[must_use]
    pub fn counters(&self) -> MemoryCasCounters {
        self.state.read().expect("memory cas backend lock").counters
    }

    /// Resets recorded operation counters and the recorded `put` key log.
    ///
    /// # Panics
    ///
    /// Panics if the internal lock is poisoned.
    pub fn reset_counters(&self) {
        let mut guard = self.state.write().expect("memory cas backend lock");
        guard.counters = MemoryCasCounters::default();
        guard.put_log.clear();
    }

    /// Returns the ordered list of keys passed to `put`.
    ///
    /// # Panics
    ///
    /// Panics if the internal lock is poisoned.
    #[must_use]
    pub fn put_log(&self) -> Vec<String> {
        self.state
            .read()
            .expect("memory cas backend lock")
            .put_log
            .clone()
    }

    /// Overwrites the raw bytes of an existing key without changing its timestamp.
    ///
    /// Intended for testing integrity verification against storage corruption.
    ///
    /// # Panics
    ///
    /// Panics if the internal lock is poisoned.
    pub fn corrupt_key(&self, key: &str, bytes: Vec<u8>) {
        let mut guard = self.state.write().expect("memory cas backend lock");
        let created_at_ms = guard.entries.get(key).and_then(|e| e.created_at_ms);
        guard.entries.insert(
            key.to_string(),
            StoredEntry {
                bytes,
                created_at_ms,
            },
        );
    }

    /// Inserts raw bytes with an explicit optional creation timestamp.
    ///
    /// # Panics
    ///
    /// Panics if the internal lock is poisoned.
    pub fn insert_raw(&self, key: &str, bytes: Vec<u8>, created_at_ms: Option<u64>) {
        let mut guard = self.state.write().expect("memory cas backend lock");
        guard.entries.insert(
            key.to_string(),
            StoredEntry {
                bytes,
                created_at_ms,
            },
        );
    }

    /// Updates the creation timestamp of an existing key.
    ///
    /// # Panics
    ///
    /// Panics if the internal lock is poisoned.
    pub fn set_entry_timestamp(&self, key: &str, created_at_ms: Option<u64>) {
        let mut guard = self.state.write().expect("memory cas backend lock");
        if let Some(entry) = guard.entries.get_mut(key) {
            entry.created_at_ms = created_at_ms;
        }
    }
}

impl CasBlobBackend for MemoryCasBackend {
    fn put<'a>(&'a self, key: &'a str, bytes: Vec<u8>) -> CasFuture<'a, ()> {
        Box::pin(async move {
            let mut guard = self.state.write().map_err(|_| CasError::Backend {
                message: "memory cas backend lock poisoned".to_string(),
            })?;
            guard.counters.puts += 1;
            guard.put_log.push(key.to_string());
            let created_at_ms = (self.clock)();
            guard.entries.insert(
                key.to_string(),
                StoredEntry {
                    bytes,
                    created_at_ms,
                },
            );
            Ok(())
        })
    }

    fn get<'a>(&'a self, key: &'a str) -> CasFuture<'a, Vec<u8>> {
        Box::pin(async move {
            let mut guard = self.state.write().map_err(|_| CasError::Backend {
                message: "memory cas backend lock poisoned".to_string(),
            })?;
            guard.counters.gets += 1;
            guard
                .entries
                .get(key)
                .map(|entry| entry.bytes.clone())
                .ok_or_else(|| CasError::NotFound {
                    key: key.to_string(),
                })
        })
    }

    fn head<'a>(&'a self, key: &'a str) -> CasFuture<'a, Option<CasObjectMeta>> {
        Box::pin(async move {
            let mut guard = self.state.write().map_err(|_| CasError::Backend {
                message: "memory cas backend lock poisoned".to_string(),
            })?;
            guard.counters.heads += 1;
            Ok(guard.entries.get(key).map(|entry| CasObjectMeta {
                key: key.to_string(),
                byte_length: u64::try_from(entry.bytes.len()).unwrap_or(u64::MAX),
                created_at_ms: entry.created_at_ms,
            }))
        })
    }

    fn head_many<'a>(&'a self, keys: &'a [String]) -> CasFuture<'a, Vec<bool>> {
        Box::pin(async move {
            let mut guard = self.state.write().map_err(|_| CasError::Backend {
                message: "memory cas backend lock poisoned".to_string(),
            })?;
            guard.counters.heads += 1;
            let results = keys
                .iter()
                .map(|key| guard.entries.contains_key(key))
                .collect();
            Ok(results)
        })
    }

    fn delete<'a>(&'a self, key: &'a str) -> CasFuture<'a, ()> {
        Box::pin(async move {
            let mut guard = self.state.write().map_err(|_| CasError::Backend {
                message: "memory cas backend lock poisoned".to_string(),
            })?;
            guard.counters.deletes += 1;
            guard.entries.remove(key);
            Ok(())
        })
    }

    fn list_prefix<'a>(&'a self, prefix: &'a str) -> CasFuture<'a, Vec<CasObjectMeta>> {
        Box::pin(async move {
            let guard = self.state.read().map_err(|_| CasError::Backend {
                message: "memory cas backend lock poisoned".to_string(),
            })?;
            let items = guard
                .entries
                .iter()
                .filter(|(key, _)| key.starts_with(prefix))
                .map(|(key, entry)| CasObjectMeta {
                    key: key.clone(),
                    byte_length: u64::try_from(entry.bytes.len()).unwrap_or(u64::MAX),
                    created_at_ms: entry.created_at_ms,
                })
                .collect();
            Ok(items)
        })
    }
}

/// In-memory [`CasPinStore`] backed by a sorted map.
#[derive(Clone, Debug, Default)]
pub struct MemoryCasPinStore {
    pins: Arc<RwLock<BTreeMap<String, CasPin>>>,
}

impl MemoryCasPinStore {
    /// Creates an empty [`MemoryCasPinStore`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

impl CasPinStore for MemoryCasPinStore {
    fn pin<'a>(
        &'a self,
        pin_id: &'a str,
        manifest_digest: CasDigest,
        created_at_ms: u64,
        metadata: BTreeMap<String, String>,
    ) -> CasFuture<'a, ()> {
        Box::pin(async move {
            if pin_id.is_empty() {
                return Err(CasError::InvalidConfig {
                    reason: "pin_id must not be empty".to_string(),
                });
            }
            let mut guard = self.pins.write().map_err(|_| CasError::Backend {
                message: "memory cas pin store lock poisoned".to_string(),
            })?;
            if let Some(existing) = guard.get(pin_id) {
                if existing.manifest_digest == manifest_digest {
                    return Ok(());
                }
                return Err(CasError::PinConflict {
                    pin_id: pin_id.to_string(),
                });
            }
            guard.insert(
                pin_id.to_string(),
                CasPin {
                    pin_id: pin_id.to_string(),
                    manifest_digest,
                    created_at_ms,
                    metadata,
                },
            );
            Ok(())
        })
    }

    fn unpin<'a>(&'a self, pin_id: &'a str) -> CasFuture<'a, ()> {
        Box::pin(async move {
            let mut guard = self.pins.write().map_err(|_| CasError::Backend {
                message: "memory cas pin store lock poisoned".to_string(),
            })?;
            guard.remove(pin_id);
            Ok(())
        })
    }

    fn get_pin<'a>(&'a self, pin_id: &'a str) -> CasFuture<'a, Option<CasPin>> {
        Box::pin(async move {
            let guard = self.pins.read().map_err(|_| CasError::Backend {
                message: "memory cas pin store lock poisoned".to_string(),
            })?;
            Ok(guard.get(pin_id).cloned())
        })
    }

    fn list_pins(&self) -> CasFuture<'_, Vec<CasPin>> {
        Box::pin(async move {
            let guard = self.pins.read().map_err(|_| CasError::Backend {
                message: "memory cas pin store lock poisoned".to_string(),
            })?;
            Ok(guard.values().cloned().collect())
        })
    }

    fn is_manifest_pinned(&self, manifest_digest: CasDigest) -> CasFuture<'_, bool> {
        Box::pin(async move {
            let guard = self.pins.read().map_err(|_| CasError::Backend {
                message: "memory cas pin store lock poisoned".to_string(),
            })?;
            Ok(guard
                .values()
                .any(|pin| pin.manifest_digest == manifest_digest))
        })
    }
}
