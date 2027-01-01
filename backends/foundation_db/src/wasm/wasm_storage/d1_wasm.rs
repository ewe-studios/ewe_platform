//! D1 storage via wasm-bindgen — calls Cloudflare D1 JS API directly.
//!
//! Wraps `D1Database` and implements the `Async*` storage traits using D1's SQL
//! engine. There are no sync impls: on Workers a sync call would have to block
//! the isolate's only thread waiting on a JS Promise that can then never
//! resolve. Callers `.await` the async methods.

use std::sync::Arc;

use crate::core::errors::{StorageError, StorageResult};
use crate::core::rate_limit;
use crate::core::storage_provider::{
    AsyncListStream, AsyncQueryStream, BlobStore, DataValue, KeyValueStore, QueryStore,
    RateLimiterStore, SqlRow,
};
pub use crate::split_sql_statements;
use crate::wasm::bindgen::{D1Database, D1DatabaseSession, D1PreparedStatement};
use base64::{engine::general_purpose::STANDARD, Engine};
use foundation_compact::SendWrapper;
use foundation_context::Ctx;
use js_sys::{Array, Uint8Array};
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;

// ===========================================================================
// D1WasmStorage
// ===========================================================================

#[derive(Clone)]
enum D1Target {
    Database(Arc<D1Database>),
    Session {
        db: Arc<D1Database>,
        session: Arc<D1DatabaseSession>,
    },
}

impl D1Target {
    fn db(&self) -> &Arc<D1Database> {
        match self {
            Self::Database(db) | Self::Session { db, .. } => db,
        }
    }

    fn prepare(&self, sql: &str) -> D1PreparedStatement {
        match self {
            Self::Database(db) => db.prepare(sql),
            Self::Session { session, .. } => session.prepare(sql),
        }
    }

    fn bookmark(&self) -> Option<String> {
        match self {
            Self::Database(_) => None,
            Self::Session { session, .. } => session.get_bookmark(),
        }
    }
}

/// D1 storage backend using wasm-bindgen JS bindings.
///
/// # Safety: `Send` and `Sync` on wasm32
/// `D1WasmStorage` wraps a `D1Database` or `D1DatabaseSession` (a JS type)
/// which is `!Send` by default. On the `wasm32-unknown-unknown` target, all
/// code runs on a single thread with no shared memory, so it is safe to mark
/// this type `Send + Sync`. This allows it to be used with APIs that require
/// `Send + Sync` bounds (e.g. `SessionManager`).
#[derive(Clone)]
pub struct D1WasmStorage {
    target: D1Target,
    table_prefix: String,
}

// Safety: wasm32-unknown-unknown is single-threaded with no shared memory.
// All JS objects live in the same isolate and cannot race across threads.
unsafe impl Send for D1WasmStorage {}
unsafe impl Sync for D1WasmStorage {}

impl D1WasmStorage {
    /// Create a new D1 storage instance.
    #[must_use]
    pub fn new(db: Arc<D1Database>, table_prefix: &str) -> Self {
        Self {
            target: D1Target::Database(db),
            table_prefix: table_prefix.to_string(),
        }
    }

    /// Start a D1 database session with an optional constraint or bookmark token.
    ///
    /// Pass `Some("first-primary")` or a bookmark token from [`Self::get_bookmark`]
    /// to enforce read-your-writes consistency. Pass `None` or
    /// `Some("first-unconstrained")` to allow replica reads.
    #[must_use]
    pub fn with_session(&self, constraint_or_bookmark: Option<&str>) -> Self {
        tracing::debug!(
            table_prefix = %self.table_prefix,
            has_constraint = constraint_or_bookmark.is_some(),
            "starting D1 database session"
        );
        let db = Arc::clone(self.target.db());
        let session = Arc::new(db.with_session(constraint_or_bookmark));
        Self {
            target: D1Target::Session { db, session },
            table_prefix: self.table_prefix.clone(),
        }
    }

    /// Return the latest bookmark token for this session, or `None` outside a session.
    #[must_use]
    pub fn get_bookmark(&self) -> Option<String> {
        let bookmark = self.target.bookmark();
        tracing::debug!(
            table_prefix = %self.table_prefix,
            has_bookmark = bookmark.is_some(),
            "reading D1 session bookmark"
        );
        bookmark
    }

    fn table_name(&self) -> String {
        format!("{}_kv", self.table_prefix)
    }

    /// Initialize the KV table schema.
    pub(crate) async fn init_schema_async(&self) -> Result<(), StorageError> {
        let sql = format!(
            "CREATE TABLE IF NOT EXISTS {} (key TEXT PRIMARY KEY, value TEXT NOT NULL, created_at INTEGER DEFAULT (strftime('%s', 'now') * 1000), updated_at INTEGER DEFAULT (strftime('%s', 'now') * 1000))",
            self.table_name()
        );
        self.do_execute_sql_async(&sql, &[]).await?;
        Ok(())
    }

    /// Execute a raw SQL statement (no results).
    async fn do_execute_sql_async(
        &self,
        sql: &str,
        params: &[DataValue],
    ) -> Result<(), StorageError> {
        let stmt = prepared_statement(&self.target, sql, params)?;
        let promise = stmt.run();
        SendWrapper::new(JsFuture::from(promise))
            .await
            .map_err(|e| StorageError::Backend(format!("D1 run failed: {e:?}")))?;
        Ok(())
    }

    /// Execute SQL and return the first row as `JsValue` (object or null).
    #[allow(dead_code)]
    async fn do_query_first_async(
        &self,
        sql: &str,
        params: &[DataValue],
    ) -> Result<Option<js_sys::Object>, StorageError> {
        let stmt = prepared_statement(&self.target, sql, params)?;
        let first_result = stmt.first(None);
        let result = SendWrapper::new(JsFuture::from(first_result))
            .await
            .map_err(|e| StorageError::Backend(format!("D1 first failed: {e:?}")))?;

        if result.is_null() || result.is_undefined() {
            Ok(None)
        } else {
            let obj = result
                .dyn_into::<js_sys::Object>()
                .map_err(|_| StorageError::Backend("D1 first returned non-object".to_string()))?;
            Ok(Some(obj))
        }
    }

    /// Execute SQL and return all rows as `Vec<JsValue>` (objects).
    #[allow(dead_code)]
    async fn do_query_all_async(
        &self,
        sql: &str,
        params: &[DataValue],
    ) -> Result<Vec<js_sys::Object>, StorageError> {
        let stmt = prepared_statement(&self.target, sql, params)?;
        let all_result = stmt.all();
        let result = SendWrapper::new(JsFuture::from(all_result))
            .await
            .map_err(|e| StorageError::Backend(format!("D1 all failed: {e:?}")))?;

        let arr = if result.is_array() {
            result.unchecked_into::<Array>()
        } else {
            let obj = result
                .dyn_into::<js_sys::Object>()
                .map_err(|_| StorageError::Backend("D1 all returned non-object".to_string()))?;
            js_sys::Reflect::get(&obj, &"results".into())
                .ok()
                .and_then(|v| v.dyn_into::<Array>().ok())
                .unwrap_or_default()
        };

        let mut rows = Vec::new();
        for i in 0..arr.length() {
            let val = arr.get(i);
            if let Ok(obj) = val.dyn_into::<js_sys::Object>() {
                rows.push(obj);
            }
        }
        Ok(rows)
    }

    /// Execute SQL and return changes count from a D1 run result.
    #[allow(dead_code)]
    async fn do_execute_with_changes_async(
        &self,
        sql: &str,
        params: &[DataValue],
    ) -> Result<u64, StorageError> {
        let stmt = prepared_statement(&self.target, sql, params)?;
        let run_result = stmt.run();
        let result = SendWrapper::new(JsFuture::from(run_result))
            .await
            .map_err(|e| StorageError::Backend(format!("D1 run failed: {e:?}")))?;

        let obj = result
            .dyn_into::<js_sys::Object>()
            .map_err(|_| StorageError::Backend("D1 run returned non-object".to_string()))?;

        let changes = js_sys::Reflect::get(&obj, &"meta".into())
            .ok()
            .and_then(|meta| {
                let meta_obj = meta.dyn_into::<js_sys::Object>().ok()?;
                js_sys::Reflect::get(&meta_obj, &"changes".into())
                    .ok()
                    .and_then(|v| v.as_f64().map(|f| f as u64))
            })
            .unwrap_or(0);

        Ok(changes)
    }

    /// Extract a string field from a JS object.
    fn get_str_field(obj: &js_sys::Object, field: &str) -> Option<String> {
        js_sys::Reflect::get(obj, &field.into())
            .ok()
            .and_then(|v| v.as_string())
    }
}

// ===========================================================================
// KeyValueStore
// ===========================================================================

impl D1WasmStorage {
    /// Get a value by key from D1.
    async fn get_async<V: serde::de::DeserializeOwned + Send + 'static>(
        &self,
        key: &str,
    ) -> Result<Option<V>, StorageError> {
        Self::do_get_async(&self.target, &self.table_prefix, key).await
    }

    async fn do_get_async<V: serde::de::DeserializeOwned + Send + 'static>(
        target: &D1Target,
        table_prefix: &str,
        key: &str,
    ) -> Result<Option<V>, StorageError> {
        let table = format!("{table_prefix}_kv");
        let sql = format!("SELECT value FROM {table} WHERE key = ?");
        let row = do_query_first(target, &sql, &[DataValue::Text(key.to_string())]).await?;

        match row {
            Some(obj) => {
                let value = Self::get_str_field(&obj, "value").ok_or_else(|| {
                    StorageError::SqlConversion("missing or invalid value field".to_string())
                })?;
                let deserialized: V = serde_json::from_str(&value)
                    .map_err(|e| StorageError::Serialization(e.to_string()))?;
                Ok(Some(deserialized))
            }
            None => Ok(None),
        }
    }

    /// Set a key-value pair in D1.
    async fn set_async<V: serde::Serialize>(
        &self,
        key: &str,
        value: V,
    ) -> Result<(), StorageError> {
        Self::do_set_async(&self.target, &self.table_prefix, key, value).await
    }

    async fn do_set_async<V: serde::Serialize>(
        target: &D1Target,
        table_prefix: &str,
        key: &str,
        value: V,
    ) -> Result<(), StorageError> {
        let table = format!("{table_prefix}_kv");
        let json_value = serde_json::to_string(&value)
            .map_err(|e| StorageError::Serialization(e.to_string()))?;

        let sql = format!(
            "INSERT INTO {table} (key, value, updated_at) VALUES (?, ?, strftime('%s', 'now') * 1000) ON CONFLICT(key) DO UPDATE SET value = ?, updated_at = strftime('%s', 'now') * 1000"
        );

        do_execute_sql(
            target,
            &sql,
            &[
                DataValue::Text(key.to_string()),
                DataValue::Text(json_value.clone()),
                DataValue::Text(json_value),
            ],
        )
        .await
    }

    /// Delete a key from D1.
    async fn delete_async(&self, key: &str) -> Result<(), StorageError> {
        Self::do_delete_async(&self.target, &self.table_prefix, key).await
    }

    async fn do_delete_async(
        target: &D1Target,
        table_prefix: &str,
        key: &str,
    ) -> Result<(), StorageError> {
        let table = format!("{table_prefix}_kv");
        let sql = format!("DELETE FROM {table} WHERE key = ?");
        do_execute_sql(target, &sql, &[DataValue::Text(key.to_string())]).await
    }

    /// Check if a key exists in D1.
    async fn exists_async(&self, key: &str) -> Result<bool, StorageError> {
        Self::do_exists_async(&self.target, &self.table_prefix, key).await
    }

    async fn do_exists_async(
        target: &D1Target,
        table_prefix: &str,
        key: &str,
    ) -> Result<bool, StorageError> {
        let table = format!("{table_prefix}_kv");
        let sql = format!("SELECT 1 FROM {table} WHERE key = ? LIMIT 1");
        let row = do_query_first(target, &sql, &[DataValue::Text(key.to_string())]).await?;
        Ok(row.is_some())
    }

    /// List all keys with optional prefix filter.
    async fn list_keys_async(&self, prefix: Option<&str>) -> Result<Vec<String>, StorageError> {
        Self::do_list_keys_async(&self.target, &self.table_prefix, prefix).await
    }

    async fn do_list_keys_async(
        target: &D1Target,
        table_prefix: &str,
        prefix: Option<&str>,
    ) -> Result<Vec<String>, StorageError> {
        let table = format!("{table_prefix}_kv");
        let (sql, params) = match prefix {
            Some(p) => (
                format!("SELECT key FROM {table} WHERE key LIKE ? ORDER BY key"),
                vec![DataValue::Text(format!("{p}%"))],
            ),
            None => (format!("SELECT key FROM {table} ORDER BY key"), vec![]),
        };

        let rows = do_query_all(target, &sql, &params).await?;
        let keys: Result<Vec<String>, StorageError> = rows
            .iter()
            .map(|obj| {
                Self::get_str_field(obj, "key").ok_or_else(|| {
                    StorageError::SqlConversion("missing or invalid key field".to_string())
                })
            })
            .collect();
        keys
    }
}

#[async_trait::async_trait]
impl KeyValueStore for D1WasmStorage {
    async fn get<V: serde::de::DeserializeOwned + Send + 'static>(
        &self,
        key: &str,
    ) -> StorageResult<Option<V>> {
        foundation_compact::SendWrapper::new(async move { self.get_async(key).await }).await
    }

    async fn set<V: serde::Serialize + Send + 'static>(
        &self,
        key: &str,
        value: V,
    ) -> StorageResult<()> {
        foundation_compact::SendWrapper::new(async move { self.set_async(key, value).await }).await
    }

    async fn delete(&self, key: &str) -> StorageResult<()> {
        foundation_compact::SendWrapper::new(async move { self.delete_async(key).await }).await
    }

    async fn insert_if_absent_async<V: serde::Serialize + Send + 'static>(
        &self,
        key: &str,
        value: V,
    ) -> StorageResult<bool> {
        foundation_compact::SendWrapper::new(async move {
            let table = format!("{}_kv", self.table_prefix);
            let json_value = serde_json::to_string(&value)
                .map_err(|e| StorageError::Serialization(e.to_string()))?;
            // One statement: D1 runs it atomically, and the row count says
            // whether this call inserted the row.
            let sql = format!(
                "INSERT INTO {table} (key, value, updated_at) VALUES (?, ?, strftime('%s', 'now') * 1000) ON CONFLICT(key) DO NOTHING"
            );
            let changed = self
                .execute_async(
                    &sql,
                    &[
                        DataValue::Text(key.to_string()),
                        DataValue::Text(json_value),
                    ],
                )
                .await?;
            Ok(changed > 0)
        })
        .await
    }

    fn take_is_atomic(&self) -> bool {
        true
    }

    async fn take<V: serde::de::DeserializeOwned + Send + 'static>(
        &self,
        key: &str,
    ) -> StorageResult<Option<V>> {
        // One statement: D1 runs it atomically, so only one caller gets the row.
        foundation_compact::SendWrapper::new(async move {
            let table = format!("{}_kv", self.table_prefix);
            let sql = format!("DELETE FROM {table} WHERE key = ? RETURNING value");
            let row =
                do_query_first(&self.target, &sql, &[DataValue::Text(key.to_string())]).await?;
            match row {
                Some(obj) => {
                    let value = Self::get_str_field(&obj, "value").ok_or_else(|| {
                        StorageError::SqlConversion("missing or invalid value field".to_string())
                    })?;
                    let deserialized: V = serde_json::from_str(&value)
                        .map_err(|e| StorageError::Serialization(e.to_string()))?;
                    Ok(Some(deserialized))
                }
                None => Ok(None),
            }
        })
        .await
    }

    async fn exists(&self, key: &str) -> StorageResult<bool> {
        foundation_compact::SendWrapper::new(async move { self.exists_async(key).await }).await
    }

    async fn list_keys(&self, prefix: Option<&str>) -> StorageResult<AsyncListStream> {
        let keys =
            foundation_compact::SendWrapper::new(async move { self.list_keys_async(prefix).await })
                .await?;
        Ok(AsyncListStream::new(futures_lite::stream::iter(
            keys.into_iter().map(Ok),
        )))
    }
}

// ===========================================================================
// QueryStore
// ===========================================================================

impl D1WasmStorage {
    /// Execute a SQL query and return rows as `Vec<SqlRow>`.
    async fn query_async(
        &self,
        sql: &str,
        params: &[DataValue],
    ) -> Result<Vec<SqlRow>, StorageError> {
        Self::do_query_rows_async(&self.target, sql, params).await
    }

    async fn do_query_rows_async(
        target: &D1Target,
        sql: &str,
        params: &[DataValue],
    ) -> Result<Vec<SqlRow>, StorageError> {
        let rows = do_query_all(target, sql, params).await?;

        let results: Vec<SqlRow> = rows
            .iter()
            .map(|obj| {
                let columns: Vec<(String, DataValue)> = js_object_to_columns(obj);
                SqlRow::new(columns)
            })
            .collect();

        Ok(results)
    }

    /// Execute a SQL statement and return the number of rows affected.
    async fn execute_async(&self, sql: &str, params: &[DataValue]) -> Result<u64, StorageError> {
        Self::do_execute_async(&self.target, sql, params).await
    }

    async fn do_execute_async(
        target: &D1Target,
        sql: &str,
        params: &[DataValue],
    ) -> Result<u64, StorageError> {
        do_execute_with_changes(target, sql, params).await
    }

    /// Execute a batch of SQL statements.
    async fn execute_batch_async(&self, sql: &str) -> Result<(), StorageError> {
        Self::do_execute_batch_async(&self.target, sql).await
    }

    async fn do_execute_batch_async(target: &D1Target, sql: &str) -> Result<(), StorageError> {
        // `D1Database::exec` splits its argument on newlines, so a formatted
        // `CREATE TABLE` fails with an incomplete statement. Strip SQL
        // comments and split statements outside quoted literals, then run each
        // non-empty statement through a prepared statement.
        let statements = split_sql_statements(sql);
        tracing::debug!(statement_count = statements.len(), "executing D1 SQL batch");
        if statements.is_empty() {
            return Ok(());
        }
        if let D1Target::Session { session, .. } = target {
            let batch = Array::new();
            for statement in statements {
                let stmt = prepared_statement(target, &statement, &[])?;
                batch.push(&stmt.into());
            }
            let result = SendWrapper::new(JsFuture::from(session.batch(batch)))
                .await
                .map_err(|e| StorageError::Backend(format!("D1 session batch failed: {e:?}")))?;
            if let Some(results) = result.dyn_ref::<Array>() {
                for index in 0..results.length() {
                    let item = results.get(index);
                    if let Some(obj) = item.dyn_ref::<js_sys::Object>() {
                        if let Ok(success) = js_sys::Reflect::get(obj, &"success".into()) {
                            if success.as_bool() == Some(false) {
                                return Err(StorageError::Backend(
                                    "D1 session batch statement failed".to_string(),
                                ));
                            }
                        }
                    }
                }
            }
            return Ok(());
        }
        for statement in statements {
            do_execute_sql(target, &statement, &[]).await?;
        }
        Ok(())
    }
}

#[async_trait::async_trait]
impl QueryStore for D1WasmStorage {
    async fn query(&self, sql: &str, params: &[DataValue]) -> StorageResult<AsyncQueryStream> {
        let rows =
            foundation_compact::SendWrapper::new(
                async move { self.query_async(sql, params).await },
            )
            .await?;
        Ok(AsyncQueryStream::new(futures_lite::stream::iter(
            rows.into_iter().map(Ok),
        )))
    }

    async fn execute(&self, sql: &str, params: &[DataValue]) -> StorageResult<u64> {
        foundation_compact::SendWrapper::new(async move { self.execute_async(sql, params).await })
            .await
    }

    async fn execute_batch(&self, sql: &str) -> StorageResult<()> {
        foundation_compact::SendWrapper::new(async move { self.execute_batch_async(sql).await })
            .await
    }
}

// ===========================================================================
// RateLimiterStore
// ===========================================================================

#[async_trait::async_trait]
impl RateLimiterStore for D1WasmStorage {
    async fn check_rate_limit(
        &self,
        ctx: &Ctx,
        key: &str,
        max_count: u32,
        window_seconds: u64,
    ) -> StorageResult<bool> {
        foundation_compact::SendWrapper::new(rate_limit::sql_check(
            self,
            ctx,
            key,
            max_count,
            window_seconds,
        ))
        .await
    }

    async fn record_rate_limit(
        &self,
        ctx: &Ctx,
        key: &str,
        window_seconds: u64,
    ) -> StorageResult<u32> {
        foundation_compact::SendWrapper::new(rate_limit::sql_record(self, ctx, key, window_seconds))
            .await
    }

    async fn reset_rate_limit(&self, key: &str) -> StorageResult<()> {
        foundation_compact::SendWrapper::new(rate_limit::sql_reset(self, key)).await
    }
}

// ===========================================================================
// BlobStore
// ===========================================================================

impl D1WasmStorage {
    /// Put a blob into D1 (base64-encoded in the KV table).
    async fn put_blob_async(&self, key: &str, data: &[u8]) -> Result<(), StorageError> {
        Self::do_put_blob_async(&self.target, &self.table_prefix, key, data).await
    }

    async fn do_put_blob_async(
        target: &D1Target,
        table_prefix: &str,
        key: &str,
        data: &[u8],
    ) -> Result<(), StorageError> {
        let table = format!("{table_prefix}_kv");
        let encoded = STANDARD.encode(data);
        let json = serde_json::json!({
            "type": "blob",
            "encoding": "base64",
            "data": encoded
        })
        .to_string();

        let sql = format!(
            "INSERT INTO {table} (key, value, updated_at) VALUES (?, ?, strftime('%s', 'now') * 1000) ON CONFLICT(key) DO UPDATE SET value = ?, updated_at = strftime('%s', 'now') * 1000"
        );

        do_execute_sql(
            target,
            &sql,
            &[
                DataValue::Text(key.to_string()),
                DataValue::Text(json.clone()),
                DataValue::Text(json),
            ],
        )
        .await
    }

    /// Get a blob from D1 (base64-decoded).
    async fn get_blob_async(&self, key: &str) -> Result<Option<Vec<u8>>, StorageError> {
        Self::do_get_blob_async(&self.target, &self.table_prefix, key).await
    }

    async fn do_get_blob_async(
        target: &D1Target,
        table_prefix: &str,
        key: &str,
    ) -> Result<Option<Vec<u8>>, StorageError> {
        let table = format!("{table_prefix}_kv");
        let sql = format!("SELECT value FROM {table} WHERE key = ?");
        let row = do_query_first(target, &sql, &[DataValue::Text(key.to_string())]).await?;

        match row {
            Some(obj) => {
                let value = Self::get_str_field(&obj, "value").ok_or_else(|| {
                    StorageError::SqlConversion("missing or invalid value field".to_string())
                })?;

                let wrapper: serde_json::Value = serde_json::from_str(&value)
                    .map_err(|e| StorageError::Serialization(e.to_string()))?;

                let is_blob = wrapper.get("type").and_then(|v| v.as_str()) == Some("blob");
                if !is_blob {
                    return Ok(None);
                }

                let encoded = wrapper
                    .get("data")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| {
                        StorageError::Serialization(
                            "missing data field in blob wrapper".to_string(),
                        )
                    })?;

                let decoded = STANDARD
                    .decode(encoded)
                    .map_err(|e| StorageError::Backend(format!("Base64 decode failed: {e}")))?;

                Ok(Some(decoded))
            }
            None => Ok(None),
        }
    }

    /// Delete a blob from D1.
    async fn delete_blob_async(&self, key: &str) -> Result<(), StorageError> {
        Self::do_delete_blob_async(&self.target, &self.table_prefix, key).await
    }

    async fn do_delete_blob_async(
        target: &D1Target,
        table_prefix: &str,
        key: &str,
    ) -> Result<(), StorageError> {
        let table = format!("{table_prefix}_kv");
        let sql = format!("DELETE FROM {table} WHERE key = ?");
        do_execute_sql(target, &sql, &[DataValue::Text(key.to_string())]).await
    }

    /// Check if a blob exists in D1.
    async fn blob_exists_async(&self, key: &str) -> Result<bool, StorageError> {
        Self::do_blob_exists_async(&self.target, &self.table_prefix, key).await
    }

    async fn do_blob_exists_async(
        target: &D1Target,
        table_prefix: &str,
        key: &str,
    ) -> Result<bool, StorageError> {
        let table = format!("{table_prefix}_kv");
        let sql = format!("SELECT 1 FROM {table} WHERE key = ? LIMIT 1");
        let row = do_query_first(target, &sql, &[DataValue::Text(key.to_string())]).await?;
        Ok(row.is_some())
    }
}

#[async_trait::async_trait]
impl BlobStore for D1WasmStorage {
    async fn put_blob(&self, key: &str, data: &[u8]) -> StorageResult<()> {
        foundation_compact::SendWrapper::new(async move { self.put_blob_async(key, data).await })
            .await
    }

    async fn get_blob(&self, key: &str) -> StorageResult<Option<Vec<u8>>> {
        foundation_compact::SendWrapper::new(async move { self.get_blob_async(key).await }).await
    }

    async fn delete_blob(&self, key: &str) -> StorageResult<()> {
        foundation_compact::SendWrapper::new(async move { self.delete_blob_async(key).await }).await
    }

    async fn blob_exists(&self, key: &str) -> StorageResult<bool> {
        foundation_compact::SendWrapper::new(async move { self.blob_exists_async(key).await }).await
    }
}

// ===========================================================================
// Helpers
// ===========================================================================

/// One [`DataValue`] as the JS value the D1 binding takes.
fn data_value_to_js(value: &DataValue) -> wasm_bindgen::JsValue {
    match value {
        DataValue::Null => wasm_bindgen::JsValue::null(),
        // Integers bind as decimal text; `typed_sql` wraps the placeholder
        // in `CAST(? AS INTEGER)` so the value lands as an exact INTEGER.
        // A JS Number is always a double and loses precision past 2^53.
        DataValue::Integer(i) => wasm_bindgen::JsValue::from_str(&i.to_string()),
        DataValue::Real(f) => wasm_bindgen::JsValue::from_f64(*f),
        DataValue::Text(s) => wasm_bindgen::JsValue::from_str(s),
        DataValue::Blob(b) => {
            // Use Uint8Array for binary data
            let buf = Uint8Array::new_with_length(b.len() as u32);
            buf.copy_from(b);
            buf.into()
        }
    }
}

/// Convert a slice of `DataValue` into a `js_sys::Array` for D1 bind().
fn data_values_to_js_array(values: &[DataValue]) -> Array {
    let array = Array::new();
    for value in values {
        array.push(&data_value_to_js(value));
    }
    array
}

/// Rewrite the SQL placeholders for the D1 binding and return the values to
/// bind, in order.
///
/// WHY: the D1 binding takes a JS Number for a numeric parameter, and a Number
/// is always a double: `i64::MAX` and 2^53+1 lose precision, and in an untyped
/// column the value is stored as REAL. D1 rejects BigInt with `D1_TYPE_ERROR`.
/// WHAT:
///
/// - `DataValue::Integer(i)`: the value binds as decimal text and the
///   placeholder becomes `CAST(? AS INTEGER)`, so the stored value is an exact
///   INTEGER.
/// - `DataValue::Null`: the `NULL` literal replaces the placeholder, so no
///   parameter is bound (a JS `null` parameter reaches the binding as an
///   object in workerd).
/// - the other types bind as their JS value.
///
/// Only `?` and `?N` placeholders outside string literals, quoted names and
/// comments are rewritten. A dropped `NULL` parameter renumbers later `?N`
/// placeholders to their place among the values that stay.
///
/// # Errors
///
/// Returns [`StorageError::SqlConversion`] when the placeholders do not name
/// exactly the given parameters.
fn typed_sql(sql: &str, params: &[DataValue]) -> Result<(String, Array), StorageError> {
    let rewrite = params
        .iter()
        .any(|value| matches!(value, DataValue::Null | DataValue::Integer(_)));
    if !rewrite {
        return Ok((sql.to_string(), data_values_to_js_array(params)));
    }

    // The 1-based place of each kept parameter among the bound values.
    let mut slots = Vec::with_capacity(params.len());
    let bound = Array::new();
    let mut count = 0usize;
    for value in params {
        if !matches!(value, DataValue::Null) {
            count += 1;
            bound.push(&data_value_to_js(value));
        }
        slots.push(count);
    }

    let mismatch = || {
        StorageError::SqlConversion(format!(
            "the SQL has a different number of `?` placeholders than the {} parameters",
            params.len()
        ))
    };
    let mut out = String::with_capacity(sql.len() + params.len() * 16);
    let mut next_anonymous = 0usize;
    let mut used = 0usize;
    let mut chars = sql.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            // Quoted text and names: copy to the closing quote (doubled quote = escaped).
            '\'' | '"' | '`' => {
                out.push(c);
                while let Some(q) = chars.next() {
                    out.push(q);
                    if q == c {
                        if chars.peek() == Some(&c) {
                            out.extend(chars.next());
                        } else {
                            break;
                        }
                    }
                }
            }
            '[' => {
                out.push(c);
                for q in chars.by_ref() {
                    out.push(q);
                    if q == ']' {
                        break;
                    }
                }
            }
            '-' if chars.peek() == Some(&'-') => {
                out.push(c);
                for q in chars.by_ref() {
                    out.push(q);
                    if q == '\n' {
                        break;
                    }
                }
            }
            '/' if chars.peek() == Some(&'*') => {
                out.push(c);
                out.extend(chars.next());
                let mut prev = '\0';
                for q in chars.by_ref() {
                    out.push(q);
                    if prev == '*' && q == '/' {
                        break;
                    }
                    prev = q;
                }
            }
            '?' => {
                let mut digits = String::new();
                while let Some(d) = chars.peek().copied().filter(char::is_ascii_digit) {
                    digits.push(d);
                    chars.next();
                }
                let index = if digits.is_empty() {
                    let index = next_anonymous;
                    next_anonymous += 1;
                    index
                } else {
                    digits
                        .parse::<usize>()
                        .ok()
                        .and_then(|n| n.checked_sub(1))
                        .ok_or_else(mismatch)?
                };
                let Some(value) = params.get(index) else {
                    return Err(mismatch());
                };
                used = used.max(index + 1);
                match value {
                    DataValue::Null => out.push_str("NULL"),
                    DataValue::Integer(_) => {
                        out.push_str("CAST(?");
                        if !digits.is_empty() {
                            out.push_str(&slots[index].to_string());
                        }
                        out.push_str(" AS INTEGER)");
                    }
                    _ => {
                        out.push('?');
                        if !digits.is_empty() {
                            out.push_str(&slots[index].to_string());
                        }
                    }
                }
            }
            other => out.push(other),
        }
    }
    if used != params.len() {
        return Err(mismatch());
    }
    Ok((out, bound))
}

fn prepared_statement(
    target: &D1Target,
    sql: &str,
    params: &[DataValue],
) -> Result<D1PreparedStatement, StorageError> {
    let (sql, bound) = typed_sql(sql, params)?;
    let statement = target.prepare(&sql);
    if bound.length() == 0 {
        Ok(statement)
    } else {
        Ok(statement.bind(bound))
    }
}

/// Convert a JavaScript array of byte integers (`0..=255`) into `Vec<u8>`.
///
/// Returns `None` when any element is not an integer in `0..=255`.
fn try_js_array_to_bytes(arr: &Array) -> Option<Vec<u8>> {
    let len = usize::try_from(arr.length()).ok()?;
    let mut bytes = Vec::with_capacity(len);
    for i in 0..arr.length() {
        let f = arr.get(i).as_f64()?;
        if !f.is_finite() || f.fract() != 0.0 || !(0.0..=255.0).contains(&f) {
            return None;
        }
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        bytes.push(f as u8);
    }
    Some(bytes)
}

/// Extract columns from a JS object (row from D1).
fn js_object_to_columns(obj: &js_sys::Object) -> Vec<(String, DataValue)> {
    let keys = js_sys::Object::keys(obj);
    let mut columns = Vec::new();

    for key in keys.iter() {
        let key_str = key.as_string().unwrap_or_default();
        let val = js_sys::Reflect::get(obj, &key)
            .ok()
            .unwrap_or(wasm_bindgen::JsValue::undefined());

        let dv = if val.is_null() || val.is_undefined() {
            DataValue::Null
        } else if let Some(f) = val.as_f64() {
            // Check if it's an integer
            if f.fract() == 0.0 && f >= (i64::MIN as f64) && f <= (i64::MAX as f64) {
                DataValue::Integer(f as i64)
            } else {
                DataValue::Real(f)
            }
        } else if let Some(s) = val.as_string() {
            DataValue::Text(s)
        } else if let Some(b) = val.dyn_ref::<js_sys::ArrayBuffer>() {
            let u8 = Uint8Array::new(b);
            DataValue::Blob(u8.to_vec())
        } else if let Some(b) = val.dyn_ref::<Uint8Array>() {
            DataValue::Blob(b.to_vec())
        } else if Array::is_array(&val) {
            let arr = val.unchecked_ref::<Array>();
            if let Some(bytes) = try_js_array_to_bytes(arr) {
                tracing::trace!(column = %key_str, len = bytes.len(), "decoded D1 byte array as Blob");
                DataValue::Blob(bytes)
            } else {
                DataValue::Text(
                    js_sys::JSON::stringify(&val)
                        .map(|s| s.as_string().unwrap_or_default())
                        .unwrap_or_else(|_| String::new()),
                )
            }
        } else {
            // Fallback: serialize to JSON string
            DataValue::Text(
                js_sys::JSON::stringify(&val)
                    .map(|s| s.as_string().unwrap_or_default())
                    .unwrap_or_else(|_| String::new()),
            )
        };

        columns.push((key_str, dv));
    }

    columns
}

// ============================================================================
// Inline helper functions for the `do_*` static methods — avoids needing
// `&self` when we just need `target` + params.
// ============================================================================

async fn do_execute_sql(
    target: &D1Target,
    sql: &str,
    params: &[DataValue],
) -> Result<(), StorageError> {
    let stmt = prepared_statement(target, sql, params)?;
    let promise = stmt.run();
    SendWrapper::new(JsFuture::from(promise))
        .await
        .map_err(|e| StorageError::Backend(format!("D1 run failed: {e:?}")))?;
    Ok(())
}

async fn do_query_first(
    target: &D1Target,
    sql: &str,
    params: &[DataValue],
) -> Result<Option<js_sys::Object>, StorageError> {
    let stmt = prepared_statement(target, sql, params)?;
    let first_result = stmt.first(None);
    let result = SendWrapper::new(JsFuture::from(first_result))
        .await
        .map_err(|e| StorageError::Backend(format!("D1 first failed: {e:?}")))?;

    if result.is_null() || result.is_undefined() {
        Ok(None)
    } else {
        let obj = result
            .dyn_into::<js_sys::Object>()
            .map_err(|_| StorageError::Backend("D1 first returned non-object".to_string()))?;
        Ok(Some(obj))
    }
}

async fn do_query_all(
    target: &D1Target,
    sql: &str,
    params: &[DataValue],
) -> Result<Vec<js_sys::Object>, StorageError> {
    let stmt = prepared_statement(target, sql, params)?;
    let all_result = stmt.all();
    let result = SendWrapper::new(JsFuture::from(all_result))
        .await
        .map_err(|e| StorageError::Backend(format!("D1 all failed: {e:?}")))?;

    let arr = if result.is_array() {
        result.unchecked_into::<Array>()
    } else {
        let obj = result
            .dyn_into::<js_sys::Object>()
            .map_err(|_| StorageError::Backend("D1 all returned non-object".to_string()))?;
        js_sys::Reflect::get(&obj, &"results".into())
            .ok()
            .and_then(|v| v.dyn_into::<Array>().ok())
            .unwrap_or_default()
    };

    let mut rows = Vec::new();
    for i in 0..arr.length() {
        let val = arr.get(i);
        if let Ok(obj) = val.dyn_into::<js_sys::Object>() {
            rows.push(obj);
        }
    }
    Ok(rows)
}

async fn do_execute_with_changes(
    target: &D1Target,
    sql: &str,
    params: &[DataValue],
) -> Result<u64, StorageError> {
    let stmt = prepared_statement(target, sql, params)?;
    let run_result = stmt.run();
    let result = SendWrapper::new(JsFuture::from(run_result))
        .await
        .map_err(|e| StorageError::Backend(format!("D1 run failed: {e:?}")))?;

    let obj = result
        .dyn_into::<js_sys::Object>()
        .map_err(|_| StorageError::Backend("D1 run returned non-object".to_string()))?;

    let changes = js_sys::Reflect::get(&obj, &"meta".into())
        .ok()
        .and_then(|meta| {
            let meta_obj = meta.dyn_into::<js_sys::Object>().ok()?;
            js_sys::Reflect::get(&meta_obj, &"changes".into())
                .ok()
                .and_then(|v| v.as_f64().map(|f| f as u64))
        })
        .unwrap_or(0);

    Ok(changes)
}
