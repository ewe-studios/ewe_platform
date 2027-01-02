//! Structured Query Language (SQL)-backed key-value store over any [`QueryStore`].
//!
//! This store persists JavaScript Object Notation (JSON)-encoded values in the
//! canonical `kv_store` table from `DB_CORE` migration `001_create_kv_store`.
//! It works on native `SQLite` backends (Turso, libsql, rusqlite) and on
//! WebAssembly (`wasm32`) Cloudflare D1 (`D1WasmStorage`).

use futures_lite::StreamExt;
use serde::{de::DeserializeOwned, Serialize};

use crate::core::errors::{StorageError, StorageResult};
use crate::core::storage_provider::{AsyncListStream, DataValue, KeyValueStore, QueryStore};

/// Key-value store backed by any [`QueryStore`] over the `kv_store` table.
#[derive(Clone)]
pub struct SqlKvStore<Q> {
    query_store: Q,
    table: String,
}

impl<Q: Default> Default for SqlKvStore<Q> {
    fn default() -> Self {
        Self::new(Q::default())
    }
}

impl<Q> SqlKvStore<Q> {
    /// Create a key-value store over `query_store` using the `kv_store` table.
    #[must_use]
    pub fn new(query_store: Q) -> Self {
        Self {
            query_store,
            table: "kv_store".to_string(),
        }
    }

    /// Override the backing SQL table name.
    #[must_use]
    pub fn with_table(mut self, table: impl Into<String>) -> Self {
        self.table = table.into();
        self
    }

    /// Return the configured SQL table name.
    #[must_use]
    pub fn table(&self) -> &str {
        &self.table
    }

    /// Borrow the underlying [`QueryStore`].
    #[must_use]
    pub fn inner(&self) -> &Q {
        &self.query_store
    }
}

#[async_trait::async_trait]
impl<Q: QueryStore> KeyValueStore for SqlKvStore<Q> {
    async fn get<V: DeserializeOwned + Send + 'static>(
        &self,
        key: &str,
    ) -> StorageResult<Option<V>> {
        let sql = format!("SELECT value FROM {} WHERE key = ?", self.table);
        let mut stream = self
            .query_store
            .query(&sql, &[DataValue::Text(key.to_string())])
            .await?;
        match stream.next().await {
            Some(Ok(row)) => {
                let raw: String = row.get_by_name("value")?;
                let parsed: V = serde_json::from_str(&raw)
                    .map_err(|e| StorageError::Serialization(e.to_string()))?;
                Ok(Some(parsed))
            }
            Some(Err(e)) => Err(e),
            None => Ok(None),
        }
    }

    async fn set<V: Serialize + Send + 'static>(&self, key: &str, value: V) -> StorageResult<()> {
        let encoded = serde_json::to_string(&value)
            .map_err(|e| StorageError::Serialization(e.to_string()))?;
        let sql = format!(
            "INSERT INTO {} (key, value, updated_at) \
             VALUES (?, ?, strftime('%s', 'now') * 1000) \
             ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = excluded.updated_at",
            self.table
        );
        self.query_store
            .execute(
                &sql,
                &[DataValue::Text(key.to_string()), DataValue::Text(encoded)],
            )
            .await?;
        Ok(())
    }

    async fn delete(&self, key: &str) -> StorageResult<()> {
        let sql = format!("DELETE FROM {} WHERE key = ?", self.table);
        self.query_store
            .execute(&sql, &[DataValue::Text(key.to_string())])
            .await?;
        Ok(())
    }

    fn take_is_atomic(&self) -> bool {
        true
    }

    async fn take<V: DeserializeOwned + Send + 'static>(
        &self,
        key: &str,
    ) -> StorageResult<Option<V>> {
        let sql = format!("DELETE FROM {} WHERE key = ? RETURNING value", self.table);
        let mut stream = self
            .query_store
            .query(&sql, &[DataValue::Text(key.to_string())])
            .await?;
        match stream.next().await {
            Some(Ok(row)) => {
                let raw: String = row.get_by_name("value")?;
                let parsed: V = serde_json::from_str(&raw)
                    .map_err(|e| StorageError::Serialization(e.to_string()))?;
                Ok(Some(parsed))
            }
            Some(Err(e)) => Err(e),
            None => Ok(None),
        }
    }

    async fn exists(&self, key: &str) -> StorageResult<bool> {
        let sql = format!("SELECT 1 FROM {} WHERE key = ? LIMIT 1", self.table);
        let mut stream = self
            .query_store
            .query(&sql, &[DataValue::Text(key.to_string())])
            .await?;
        match stream.next().await {
            Some(Ok(_)) => Ok(true),
            Some(Err(e)) => Err(e),
            None => Ok(false),
        }
    }

    async fn list_keys(&self, prefix: Option<&str>) -> StorageResult<AsyncListStream> {
        let (sql, params) = match prefix {
            Some(p) => (
                format!(
                    "SELECT key FROM {} WHERE key LIKE ? ORDER BY key",
                    self.table
                ),
                vec![DataValue::Text(format!("{p}%"))],
            ),
            None => (format!("SELECT key FROM {} ORDER BY key", self.table), vec![]),
        };
        let mut stream = self.query_store.query(&sql, &params).await?;
        let mut keys = Vec::new();
        while let Some(row) = stream.next().await {
            let row = row?;
            let key: String = row.get_by_name("key")?;
            keys.push(key);
        }
        Ok(AsyncListStream::new(futures_lite::stream::iter(
            keys.into_iter().map(Ok),
        )))
    }

    async fn insert_if_absent_async<V: Serialize + Send + 'static>(
        &self,
        key: &str,
        value: V,
    ) -> StorageResult<bool> {
        let encoded = serde_json::to_string(&value)
            .map_err(|e| StorageError::Serialization(e.to_string()))?;
        let sql = format!(
            "INSERT INTO {} (key, value, updated_at) \
             VALUES (?, ?, strftime('%s', 'now') * 1000) \
             ON CONFLICT(key) DO NOTHING",
            self.table
        );
        let changed = self
            .query_store
            .execute(
                &sql,
                &[DataValue::Text(key.to_string()), DataValue::Text(encoded)],
            )
            .await?;
        Ok(changed > 0)
    }
}
