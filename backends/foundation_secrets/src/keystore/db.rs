//! [`KeyStore`] backed by any `foundation_db` [`KeyValueStore`].

use std::sync::Arc;

use foundation_db::{KeyValueStore, StorageError};

use super::{
    ensure_sealed, CreateOutcome, KeyFuture, KeyId, KeyKind, KeyRecord, KeyStore, KeyStoreError,
    KeyStoreInfo,
};

/// Default key prefix for stored key records.
pub const DEFAULT_PREFIX: &str = "ewe/keystore/v1/";

/// Key store backed by a `foundation_db` key-value store.
pub struct DbKeyStore<K: KeyValueStore> {
    store: Arc<K>,
    prefix: String,
}

impl<K: KeyValueStore> std::fmt::Debug for DbKeyStore<K> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DbKeyStore")
            .field("prefix", &self.prefix)
            .finish_non_exhaustive()
    }
}

impl<K: KeyValueStore> DbKeyStore<K> {
    /// Create a key store using [`DEFAULT_PREFIX`].
    #[must_use]
    pub fn new(store: Arc<K>) -> Self {
        Self {
            store,
            prefix: DEFAULT_PREFIX.to_string(),
        }
    }

    /// Create a key store using a custom key prefix.
    #[must_use]
    pub fn with_prefix(store: Arc<K>, prefix: impl Into<String>) -> Self {
        Self {
            store,
            prefix: prefix.into(),
        }
    }

    fn storage_key(&self, id: &KeyId) -> String {
        format!("{}{}", self.prefix, id.as_str())
    }

    fn record_id(&self, key: &str) -> Result<KeyId, KeyStoreError> {
        let id = key
            .strip_prefix(&self.prefix)
            .ok_or_else(|| KeyStoreError::Corrupt(key.to_string()))?;
        KeyId::new(id).map_err(|_| KeyStoreError::Corrupt(key.to_string()))
    }
}

fn storage_error(error: &StorageError) -> KeyStoreError {
    KeyStoreError::Storage(error.to_string())
}

impl<K: KeyValueStore + 'static> KeyStore for DbKeyStore<K> {
    fn get<'a>(&'a self, id: &'a KeyId) -> KeyFuture<'a, Option<KeyRecord>> {
        Box::pin(async move {
            self.store
                .get::<KeyRecord>(&self.storage_key(id))
                .await
                .map_err(|e| storage_error(&e))
        })
    }

    fn create<'a>(&'a self, record: &'a KeyRecord) -> KeyFuture<'a, CreateOutcome> {
        Box::pin(async move {
            ensure_sealed(record, "database")?;
            let key = self.storage_key(&record.id);
            match self
                .store
                .insert_if_absent_async(&key, record.clone())
                .await
            {
                Ok(true) => Ok(CreateOutcome::Created),
                Ok(false) => match self
                    .store
                    .get::<KeyRecord>(&key)
                    .await
                    .map_err(|e| storage_error(&e))?
                {
                    Some(existing) => Ok(CreateOutcome::AlreadyExists(existing)),
                    None => Err(KeyStoreError::Corrupt(record.id.to_string())),
                },
                Err(StorageError::Unsupported(_)) => Err(KeyStoreError::NotAtomic),
                Err(error) => Err(storage_error(&error)),
            }
        })
    }

    fn replace<'a>(&'a self, record: &'a KeyRecord, expected_revision: u64) -> KeyFuture<'a, ()> {
        Box::pin(async move {
            ensure_sealed(record, "database")?;
            let key = self.storage_key(&record.id);
            let existing = self
                .store
                .get::<KeyRecord>(&key)
                .await
                .map_err(|e| storage_error(&e))?
                .ok_or_else(|| KeyStoreError::NotFound(record.id.to_string()))?;
            if existing.revision != expected_revision {
                return Err(KeyStoreError::Conflict(record.id.to_string()));
            }
            self.store
                .set(&key, record.clone())
                .await
                .map_err(|e| storage_error(&e))
        })
    }

    fn list(&self, kind: KeyKind) -> KeyFuture<'_, Vec<KeyRecord>> {
        Box::pin(async move {
            let keys = self
                .store
                .list_keys(Some(&self.prefix))
                .await
                .map_err(|e| storage_error(&e))?
                .collect_all()
                .await
                .map_err(|e| storage_error(&e))?;
            let mut records = Vec::with_capacity(keys.len());
            for key in keys {
                let id = self.record_id(&key)?;
                if let Some(record) = self
                    .store
                    .get::<KeyRecord>(&key)
                    .await
                    .map_err(|e| storage_error(&e))?
                {
                    if record.id != id || record.kind != kind {
                        continue;
                    }
                    records.push(record);
                }
            }
            Ok(records)
        })
    }

    fn info(&self) -> KeyStoreInfo {
        KeyStoreInfo {
            name: "database",
            atomic_create: true,
            shared: true,
            writable: true,
        }
    }
}
