//! `StorageProvider` — unified runtime backend selector (both native + wasm).
//!
//! This is the central export of `foundation_db`. It wraps all available
//! backends behind feature gates and implements the `Async*` storage traits
//! over whichever one is selected.

use foundation_context::Ctx;
use serde::{de::DeserializeOwned, Serialize};

// Core backends (shared — both targets)
use crate::core::backends::memory::MemoryStorage;
use crate::core::backends::memory_json::MemoryJsonStore;

#[cfg(all(feature = "d1", not(target_family = "wasm")))]
use crate::native::d1_kvstore::D1Store;

#[cfg(all(feature = "r2", not(target_family = "wasm")))]
use crate::native::r2_blobstore::R2Store;

// Native-only backends
#[cfg(all(feature = "turso", not(target_family = "wasm")))]
use crate::native::turso_backend::TursoStorage;

#[cfg(all(feature = "libsql-local", not(target_family = "wasm")))]
use crate::native::libsql_store::LibsqlStore;

#[cfg(json_file_backend)]
use crate::native::json_file::JsonFileStorage;

// Wasm-bindgen storage backends (wasm32 only)
#[cfg(all(target_family = "wasm", feature = "wasm-bindgen-storage"))]
use crate::wasm::wasm_storage::{D1WasmStorage, KVWasmStorage, R2WasmStorage};

#[allow(unused_imports)] // used only in R2 match arms
use crate::core::errors::StorageError;
use crate::core::errors::StorageResult;
use crate::core::storage_provider::{
    AsyncListStream, AsyncQueryStream, BlobStore, DataValue, KeyValueStore, QueryStore,
    RateLimiterStore,
};

/// The [`Ctx`] a SQL backend reads its clock from, with a `Debug` impl.
///
/// WHY: `Ctx` has no `Debug` impl, and `StorageBackend` derives it.
#[derive(Clone)]
pub struct BackendCtx(pub Ctx);

impl std::fmt::Debug for BackendCtx {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("BackendCtx(..)")
    }
}

impl From<Ctx> for BackendCtx {
    fn from(ctx: Ctx) -> Self {
        Self(ctx)
    }
}

/// Storage backend enumeration for runtime selection.
#[derive(Debug, Clone)]
pub enum StorageBackend {
    /// Turso backend with database URL (native only). `ctx` times the lock wait.
    #[cfg(all(feature = "turso", not(target_family = "wasm")))]
    Turso { url: String, ctx: BackendCtx },
    /// libsql backend with database URL (native only). `ctx` times the lock wait.
    #[cfg(all(feature = "libsql-local", not(target_family = "wasm")))]
    Libsql { url: String, ctx: BackendCtx },
    #[cfg(all(feature = "d1", not(target_family = "wasm")))]
    D1,
    /// Cloudflare R2 backend with bucket configuration (native only).
    #[cfg(all(feature = "r2", not(target_family = "wasm")))]
    R2 { bucket: String },
    /// JSON file backend with file path.
    ///
    /// The backend needs filesystem access. A wasm target with the WebAssembly
    /// System Interface (WASI) has this access, so `JsonFile` stays there.
    /// `wasm32-unknown-unknown` has no filesystem access, so `JsonFile` is
    /// absent there. The `json_file_backend` cfg in `build.rs` holds this rule
    /// in one place.
    #[cfg(json_file_backend)]
    JsonFile { path: String },
    /// In-memory byte-buffer backend (both targets).
    Memory,
    /// In-memory JSON backend — values as JSON strings, inspectable (both targets).
    MemoryJson,
    /// D1 via wasm-bindgen — calls Cloudflare D1 JS API directly (wasm32 only).
    #[cfg(all(target_family = "wasm", feature = "wasm-bindgen-storage"))]
    D1Wasm {
        db: std::sync::Arc<crate::wasm::bindgen::D1Database>,
        table_prefix: String,
    },
    /// R2 via wasm-bindgen — calls Cloudflare R2 JS API directly (wasm32 only).
    #[cfg(all(target_family = "wasm", feature = "wasm-bindgen-storage"))]
    R2Wasm {
        bucket: crate::wasm::bindgen::R2Bucket,
        prefix: String,
    },
    /// KV via wasm-bindgen — calls Cloudflare Workers KV JS API directly (wasm32 only).
    #[cfg(all(target_family = "wasm", feature = "wasm-bindgen-storage"))]
    KVWasm {
        kv: crate::wasm::bindgen::KVNamespace,
        prefix: String,
    },
}

/// Unified storage provider that wraps all backends.
pub struct StorageProvider {
    inner: StorageProviderInner,
}

enum StorageProviderInner {
    #[cfg(all(feature = "turso", not(target_family = "wasm")))]
    Turso(Box<TursoStorage>),
    #[cfg(all(feature = "libsql-local", not(target_family = "wasm")))]
    Libsql(Box<LibsqlStore>),
    #[cfg(json_file_backend)]
    JsonFile(JsonFileStorage),
    Memory(MemoryStorage),
    MemoryJson(MemoryJsonStore),
    #[cfg(all(feature = "d1", not(target_family = "wasm")))]
    D1(D1Store),
    #[cfg(all(feature = "r2", not(target_family = "wasm")))]
    R2(R2Store),
    #[cfg(all(target_family = "wasm", feature = "wasm-bindgen-storage"))]
    D1Wasm(D1WasmStorage),
    #[cfg(all(target_family = "wasm", feature = "wasm-bindgen-storage"))]
    R2Wasm(R2WasmStorage),
    #[cfg(all(target_family = "wasm", feature = "wasm-bindgen-storage"))]
    KVWasm(KVWasmStorage),
}

/// The in-memory byte-buffer backend, same as [`StorageProvider::memory`].
impl Default for StorageProvider {
    fn default() -> Self {
        Self::memory()
    }
}

impl StorageProvider {
    /// Create a new storage provider with the specified backend.
    ///
    /// # Errors
    ///
    /// Returns an error if the backend initialization fails.
    #[cfg_attr(
        any(
            target_family = "wasm",
            not(any(feature = "turso", feature = "libsql-local"))
        ),
        expect(
            clippy::unused_async,
            clippy::unused_async_trait_impl,
            reason = "Only the Turso and LibSQL backends wait, and wasm never waits. All targets share one async constructor."
        )
    )]
    pub async fn new(backend: StorageBackend) -> StorageResult<Self> {
        match backend {
            #[cfg(all(feature = "turso", not(target_family = "wasm")))]
            StorageBackend::Turso { url, ctx } => {
                let storage = TursoStorage::new(&url, ctx.0).await?;
                storage.init_schema().await?;
                Ok(Self {
                    inner: StorageProviderInner::Turso(Box::new(storage)),
                })
            }
            #[cfg(all(feature = "libsql-local", not(target_family = "wasm")))]
            StorageBackend::Libsql { url, ctx } => {
                let storage = LibsqlStore::new_kv(&url, None, ctx.0).await?;
                storage.init_kv().await?;
                Ok(Self {
                    inner: StorageProviderInner::Libsql(Box::new(storage)),
                })
            }
            #[cfg(all(feature = "d1", not(target_family = "wasm")))]
            StorageBackend::D1 => {
                let storage = D1Store::from_env()?;
                Ok(Self {
                    inner: StorageProviderInner::D1(storage),
                })
            }
            #[cfg(all(feature = "r2", not(target_family = "wasm")))]
            StorageBackend::R2 { bucket } => {
                let storage = if bucket.is_empty() {
                    R2Store::from_env()?
                } else {
                    R2Store::new_blob(
                        &std::env::var("CLOUDFLARE_API_TOKEN").unwrap_or_default(),
                        &std::env::var("CLOUDFLARE_ACCOUNT_ID").unwrap_or_default(),
                        &bucket,
                        "blobs",
                    )
                };
                Ok(Self {
                    inner: StorageProviderInner::R2(storage),
                })
            }
            #[cfg(json_file_backend)]
            StorageBackend::JsonFile { path } => {
                let storage = JsonFileStorage::new(&path)?;
                Ok(Self {
                    inner: StorageProviderInner::JsonFile(storage),
                })
            }
            StorageBackend::Memory => {
                let storage = MemoryStorage::new();
                Ok(Self {
                    inner: StorageProviderInner::Memory(storage),
                })
            }
            StorageBackend::MemoryJson => {
                let storage = MemoryJsonStore::new();
                Ok(Self {
                    inner: StorageProviderInner::MemoryJson(storage),
                })
            }
            #[cfg(all(target_family = "wasm", feature = "wasm-bindgen-storage"))]
            StorageBackend::D1Wasm { db, table_prefix } => {
                let storage = D1WasmStorage::new(db, &table_prefix);
                // Schema init is the caller's responsibility — the Workers
                // entry point drives `init_schema_async` with `.await`.
                Ok(Self {
                    inner: StorageProviderInner::D1Wasm(storage),
                })
            }
            #[cfg(all(target_family = "wasm", feature = "wasm-bindgen-storage"))]
            StorageBackend::R2Wasm { bucket, prefix } => {
                let storage = R2WasmStorage::new(bucket, &prefix);
                Ok(Self {
                    inner: StorageProviderInner::R2Wasm(storage),
                })
            }
            #[cfg(all(target_family = "wasm", feature = "wasm-bindgen-storage"))]
            StorageBackend::KVWasm { kv, prefix } => {
                let storage = KVWasmStorage::new(kv, &prefix);
                Ok(Self {
                    inner: StorageProviderInner::KVWasm(storage),
                })
            }
        }
    }

    /// Create an in-memory byte-buffer storage provider.
    #[must_use]
    pub fn memory() -> Self {
        Self {
            inner: StorageProviderInner::Memory(MemoryStorage::new()),
        }
    }

    /// Create an in-memory JSON storage provider (inspectable).
    #[must_use]
    pub fn memory_json() -> Self {
        Self {
            inner: StorageProviderInner::MemoryJson(MemoryJsonStore::new()),
        }
    }

    /// Create a JSON file storage provider (native and WASI targets).
    ///
    /// # Errors
    ///
    /// Returns an error if the file cannot be read or parsed.
    #[cfg(json_file_backend)]
    pub fn json_file<P: AsRef<std::path::Path>>(path: P) -> StorageResult<Self> {
        let storage = JsonFileStorage::new(path)?;
        Ok(Self {
            inner: StorageProviderInner::JsonFile(storage),
        })
    }
    /// Initialize the D1-backed key-value schema (creates the `kv_store`
    /// table if it does not exist). Must be called once before any
    /// key-value operations on wasm Workers, where the constructor can't
    /// block.
    ///
    /// # Errors
    ///
    /// Returns `StorageError::Backend` if the D1 statement fails.
    #[cfg(all(target_family = "wasm", feature = "wasm-bindgen-storage"))]
    pub async fn init_schema_async(&self) -> StorageResult<()> {
        match &self.inner {
            StorageProviderInner::D1Wasm(storage) => storage.init_schema_async().await,
            _ => Ok(()),
        }
    }
}

#[async_trait::async_trait]
impl KeyValueStore for StorageProvider {
    async fn get<V: DeserializeOwned + Send + 'static>(
        &self,
        key: &str,
    ) -> StorageResult<Option<V>> {
        match &self.inner {
            #[cfg(all(feature = "turso", not(target_family = "wasm")))]
            StorageProviderInner::Turso(storage) => storage.get(key).await,
            #[cfg(all(feature = "libsql-local", not(target_family = "wasm")))]
            StorageProviderInner::Libsql(storage) => storage.get(key).await,
            #[cfg(json_file_backend)]
            StorageProviderInner::JsonFile(storage) => storage.get(key).await,
            StorageProviderInner::Memory(storage) => storage.get(key).await,
            StorageProviderInner::MemoryJson(storage) => storage.get(key).await,
            #[cfg(all(feature = "d1", not(target_family = "wasm")))]
            StorageProviderInner::D1(storage) => storage.get(key).await,
            #[cfg(all(feature = "r2", not(target_family = "wasm")))]
            StorageProviderInner::R2(_) => Err(StorageError::Generic(
                "R2 does not support KeyValueStore".to_string(),
            )),
            #[cfg(all(target_family = "wasm", feature = "wasm-bindgen-storage"))]
            StorageProviderInner::D1Wasm(storage) => storage.get(key).await,
            #[cfg(all(target_family = "wasm", feature = "wasm-bindgen-storage"))]
            StorageProviderInner::R2Wasm(_) => Err(StorageError::Generic(
                "R2 does not support KeyValueStore".to_string(),
            )),
            #[cfg(all(target_family = "wasm", feature = "wasm-bindgen-storage"))]
            StorageProviderInner::KVWasm(storage) => storage.get(key).await,
        }
    }

    async fn set<V: Serialize + Send + 'static>(&self, key: &str, value: V) -> StorageResult<()> {
        match &self.inner {
            #[cfg(all(feature = "turso", not(target_family = "wasm")))]
            StorageProviderInner::Turso(storage) => storage.set(key, value).await,
            #[cfg(all(feature = "libsql-local", not(target_family = "wasm")))]
            StorageProviderInner::Libsql(storage) => storage.set(key, value).await,
            #[cfg(json_file_backend)]
            StorageProviderInner::JsonFile(storage) => storage.set(key, value).await,
            StorageProviderInner::Memory(storage) => storage.set(key, value).await,
            StorageProviderInner::MemoryJson(storage) => storage.set(key, value).await,
            #[cfg(all(feature = "d1", not(target_family = "wasm")))]
            StorageProviderInner::D1(storage) => storage.set(key, value).await,
            #[cfg(all(feature = "r2", not(target_family = "wasm")))]
            StorageProviderInner::R2(_) => Err(StorageError::Generic(
                "R2 does not support KeyValueStore".to_string(),
            )),
            #[cfg(all(target_family = "wasm", feature = "wasm-bindgen-storage"))]
            StorageProviderInner::D1Wasm(storage) => storage.set(key, value).await,
            #[cfg(all(target_family = "wasm", feature = "wasm-bindgen-storage"))]
            StorageProviderInner::R2Wasm(_) => Err(StorageError::Generic(
                "R2 does not support KeyValueStore".to_string(),
            )),
            #[cfg(all(target_family = "wasm", feature = "wasm-bindgen-storage"))]
            StorageProviderInner::KVWasm(storage) => storage.set(key, value).await,
        }
    }

    async fn delete(&self, key: &str) -> StorageResult<()> {
        match &self.inner {
            #[cfg(all(feature = "turso", not(target_family = "wasm")))]
            StorageProviderInner::Turso(storage) => storage.delete(key).await,
            #[cfg(all(feature = "libsql-local", not(target_family = "wasm")))]
            StorageProviderInner::Libsql(storage) => storage.delete(key).await,
            #[cfg(json_file_backend)]
            StorageProviderInner::JsonFile(storage) => storage.delete(key).await,
            StorageProviderInner::Memory(storage) => storage.delete(key).await,
            StorageProviderInner::MemoryJson(storage) => storage.delete(key).await,
            #[cfg(all(feature = "d1", not(target_family = "wasm")))]
            StorageProviderInner::D1(storage) => storage.delete(key).await,
            #[cfg(all(feature = "r2", not(target_family = "wasm")))]
            StorageProviderInner::R2(_) => Err(StorageError::Generic(
                "R2 does not support KeyValueStore".to_string(),
            )),
            #[cfg(all(target_family = "wasm", feature = "wasm-bindgen-storage"))]
            StorageProviderInner::D1Wasm(storage) => storage.delete(key).await,
            #[cfg(all(target_family = "wasm", feature = "wasm-bindgen-storage"))]
            StorageProviderInner::R2Wasm(_) => Err(StorageError::Generic(
                "R2 does not support KeyValueStore".to_string(),
            )),
            #[cfg(all(target_family = "wasm", feature = "wasm-bindgen-storage"))]
            StorageProviderInner::KVWasm(storage) => storage.delete(key).await,
        }
    }

    async fn insert_if_absent_async<V: Serialize + Send + 'static>(
        &self,
        key: &str,
        value: V,
    ) -> StorageResult<bool> {
        match &self.inner {
            #[cfg(all(feature = "turso", not(target_family = "wasm")))]
            StorageProviderInner::Turso(storage) => {
                storage.insert_if_absent_async(key, value).await
            }
            #[cfg(all(feature = "libsql-local", not(target_family = "wasm")))]
            StorageProviderInner::Libsql(storage) => {
                storage.insert_if_absent_async(key, value).await
            }
            #[cfg(json_file_backend)]
            StorageProviderInner::JsonFile(storage) => {
                storage.insert_if_absent_async(key, value).await
            }
            StorageProviderInner::Memory(storage) => {
                storage.insert_if_absent_async(key, value).await
            }
            StorageProviderInner::MemoryJson(storage) => {
                storage.insert_if_absent_async(key, value).await
            }
            #[cfg(all(feature = "d1", not(target_family = "wasm")))]
            StorageProviderInner::D1(storage) => storage.insert_if_absent_async(key, value).await,
            #[cfg(all(feature = "r2", not(target_family = "wasm")))]
            StorageProviderInner::R2(_) => Err(StorageError::Unsupported(
                "insert_if_absent_async on R2".to_string(),
            )),
            #[cfg(all(target_family = "wasm", feature = "wasm-bindgen-storage"))]
            StorageProviderInner::D1Wasm(storage) => {
                storage.insert_if_absent_async(key, value).await
            }
            #[cfg(all(target_family = "wasm", feature = "wasm-bindgen-storage"))]
            StorageProviderInner::R2Wasm(_) => Err(StorageError::Unsupported(
                "insert_if_absent_async on R2".to_string(),
            )),
            #[cfg(all(target_family = "wasm", feature = "wasm-bindgen-storage"))]
            StorageProviderInner::KVWasm(_) => Err(StorageError::Unsupported(
                "insert_if_absent_async on Workers KV".to_string(),
            )),
        }
    }

    fn take_is_atomic(&self) -> bool {
        match &self.inner {
            #[cfg(all(feature = "turso", not(target_family = "wasm")))]
            StorageProviderInner::Turso(storage) => storage.take_is_atomic(),
            #[cfg(all(feature = "libsql-local", not(target_family = "wasm")))]
            StorageProviderInner::Libsql(storage) => storage.take_is_atomic(),
            #[cfg(json_file_backend)]
            StorageProviderInner::JsonFile(storage) => storage.take_is_atomic(),
            StorageProviderInner::Memory(storage) => storage.take_is_atomic(),
            StorageProviderInner::MemoryJson(storage) => storage.take_is_atomic(),
            #[cfg(all(feature = "d1", not(target_family = "wasm")))]
            StorageProviderInner::D1(storage) => storage.take_is_atomic(),
            #[cfg(all(feature = "r2", not(target_family = "wasm")))]
            StorageProviderInner::R2(_) => false,
            #[cfg(all(target_family = "wasm", feature = "wasm-bindgen-storage"))]
            StorageProviderInner::D1Wasm(storage) => storage.take_is_atomic(),
            #[cfg(all(target_family = "wasm", feature = "wasm-bindgen-storage"))]
            StorageProviderInner::R2Wasm(_) => false,
            #[cfg(all(target_family = "wasm", feature = "wasm-bindgen-storage"))]
            StorageProviderInner::KVWasm(storage) => storage.take_is_atomic(),
        }
    }

    async fn take<V: DeserializeOwned + Send + 'static>(
        &self,
        key: &str,
    ) -> StorageResult<Option<V>> {
        match &self.inner {
            #[cfg(all(feature = "turso", not(target_family = "wasm")))]
            StorageProviderInner::Turso(storage) => storage.take(key).await,
            #[cfg(all(feature = "libsql-local", not(target_family = "wasm")))]
            StorageProviderInner::Libsql(storage) => storage.take(key).await,
            #[cfg(json_file_backend)]
            StorageProviderInner::JsonFile(storage) => storage.take(key).await,
            StorageProviderInner::Memory(storage) => storage.take(key).await,
            StorageProviderInner::MemoryJson(storage) => storage.take(key).await,
            #[cfg(all(feature = "d1", not(target_family = "wasm")))]
            StorageProviderInner::D1(storage) => storage.take(key).await,
            #[cfg(all(feature = "r2", not(target_family = "wasm")))]
            StorageProviderInner::R2(_) => Err(StorageError::Generic(
                "R2 does not support KeyValueStore".to_string(),
            )),
            #[cfg(all(target_family = "wasm", feature = "wasm-bindgen-storage"))]
            StorageProviderInner::D1Wasm(storage) => storage.take(key).await,
            #[cfg(all(target_family = "wasm", feature = "wasm-bindgen-storage"))]
            StorageProviderInner::R2Wasm(_) => Err(StorageError::Generic(
                "R2 does not support KeyValueStore".to_string(),
            )),
            // Workers KV has no conditional delete: this is the non-atomic default.
            #[cfg(all(target_family = "wasm", feature = "wasm-bindgen-storage"))]
            StorageProviderInner::KVWasm(storage) => storage.take(key).await,
        }
    }

    async fn exists(&self, key: &str) -> StorageResult<bool> {
        match &self.inner {
            #[cfg(all(feature = "turso", not(target_family = "wasm")))]
            StorageProviderInner::Turso(storage) => storage.exists(key).await,
            #[cfg(all(feature = "libsql-local", not(target_family = "wasm")))]
            StorageProviderInner::Libsql(storage) => storage.exists(key).await,
            #[cfg(json_file_backend)]
            StorageProviderInner::JsonFile(storage) => storage.exists(key).await,
            StorageProviderInner::Memory(storage) => storage.exists(key).await,
            StorageProviderInner::MemoryJson(storage) => storage.exists(key).await,
            #[cfg(all(feature = "d1", not(target_family = "wasm")))]
            StorageProviderInner::D1(storage) => storage.exists(key).await,
            #[cfg(all(feature = "r2", not(target_family = "wasm")))]
            StorageProviderInner::R2(_) => Err(StorageError::Generic(
                "R2 does not support KeyValueStore".to_string(),
            )),
            #[cfg(all(target_family = "wasm", feature = "wasm-bindgen-storage"))]
            StorageProviderInner::D1Wasm(storage) => storage.exists(key).await,
            #[cfg(all(target_family = "wasm", feature = "wasm-bindgen-storage"))]
            StorageProviderInner::R2Wasm(_) => Err(StorageError::Generic(
                "R2 does not support KeyValueStore".to_string(),
            )),
            #[cfg(all(target_family = "wasm", feature = "wasm-bindgen-storage"))]
            StorageProviderInner::KVWasm(storage) => storage.exists(key).await,
        }
    }

    async fn list_keys(&self, prefix: Option<&str>) -> StorageResult<AsyncListStream> {
        match &self.inner {
            #[cfg(all(feature = "turso", not(target_family = "wasm")))]
            StorageProviderInner::Turso(storage) => storage.list_keys(prefix).await,
            #[cfg(all(feature = "libsql-local", not(target_family = "wasm")))]
            StorageProviderInner::Libsql(storage) => storage.list_keys(prefix).await,
            #[cfg(json_file_backend)]
            StorageProviderInner::JsonFile(storage) => storage.list_keys(prefix).await,
            StorageProviderInner::Memory(storage) => storage.list_keys(prefix).await,
            StorageProviderInner::MemoryJson(storage) => storage.list_keys(prefix).await,
            #[cfg(all(feature = "d1", not(target_family = "wasm")))]
            StorageProviderInner::D1(storage) => storage.list_keys(prefix).await,
            #[cfg(all(feature = "r2", not(target_family = "wasm")))]
            StorageProviderInner::R2(_) => Err(StorageError::Generic(
                "R2 does not support KeyValueStore".to_string(),
            )),
            #[cfg(all(target_family = "wasm", feature = "wasm-bindgen-storage"))]
            StorageProviderInner::D1Wasm(storage) => storage.list_keys(prefix).await,
            #[cfg(all(target_family = "wasm", feature = "wasm-bindgen-storage"))]
            StorageProviderInner::R2Wasm(_) => Err(StorageError::Generic(
                "R2 does not support KeyValueStore".to_string(),
            )),
            #[cfg(all(target_family = "wasm", feature = "wasm-bindgen-storage"))]
            StorageProviderInner::KVWasm(storage) => storage.list_keys(prefix).await,
        }
    }
}

#[async_trait::async_trait]
impl QueryStore for StorageProvider {
    async fn query(&self, _sql: &str, _params: &[DataValue]) -> StorageResult<AsyncQueryStream> {
        match &self.inner {
            #[cfg(all(feature = "turso", not(target_family = "wasm")))]
            StorageProviderInner::Turso(storage) => storage.query(_sql, _params).await,
            #[cfg(all(feature = "libsql-local", not(target_family = "wasm")))]
            StorageProviderInner::Libsql(storage) => storage.query(_sql, _params).await,
            #[cfg(json_file_backend)]
            StorageProviderInner::JsonFile(_) => Err(StorageError::Generic(
                "QueryStore not supported for JsonFileStorage".to_string(),
            )),
            StorageProviderInner::Memory(_) => Err(StorageError::Generic(
                "QueryStore not supported for MemoryStorage".to_string(),
            )),
            StorageProviderInner::MemoryJson(_) => Err(StorageError::Generic(
                "QueryStore not supported for MemoryJsonStore".to_string(),
            )),
            #[cfg(all(feature = "d1", not(target_family = "wasm")))]
            StorageProviderInner::D1(storage) => storage.query(_sql, _params).await,
            #[cfg(all(feature = "r2", not(target_family = "wasm")))]
            StorageProviderInner::R2(_) => Err(StorageError::Generic(
                "R2 does not support QueryStore".to_string(),
            )),
            #[cfg(all(target_family = "wasm", feature = "wasm-bindgen-storage"))]
            StorageProviderInner::D1Wasm(storage) => storage.query(_sql, _params).await,
            #[cfg(all(target_family = "wasm", feature = "wasm-bindgen-storage"))]
            StorageProviderInner::R2Wasm(_) => Err(StorageError::Generic(
                "R2 does not support QueryStore".to_string(),
            )),
            #[cfg(all(target_family = "wasm", feature = "wasm-bindgen-storage"))]
            StorageProviderInner::KVWasm(_) => Err(StorageError::Generic(
                "KV does not support QueryStore".to_string(),
            )),
        }
    }

    async fn execute(&self, _sql: &str, _params: &[DataValue]) -> StorageResult<u64> {
        match &self.inner {
            #[cfg(all(feature = "turso", not(target_family = "wasm")))]
            StorageProviderInner::Turso(storage) => storage.execute(_sql, _params).await,
            #[cfg(all(feature = "libsql-local", not(target_family = "wasm")))]
            StorageProviderInner::Libsql(storage) => storage.execute(_sql, _params).await,
            #[cfg(json_file_backend)]
            StorageProviderInner::JsonFile(_) => Err(StorageError::Generic(
                "QueryStore not supported for JsonFileStorage".to_string(),
            )),
            StorageProviderInner::Memory(_) => Err(StorageError::Generic(
                "QueryStore not supported for MemoryStorage".to_string(),
            )),
            StorageProviderInner::MemoryJson(_) => Err(StorageError::Generic(
                "QueryStore not supported for MemoryJsonStore".to_string(),
            )),
            #[cfg(all(feature = "d1", not(target_family = "wasm")))]
            StorageProviderInner::D1(storage) => storage.execute(_sql, _params).await,
            #[cfg(all(feature = "r2", not(target_family = "wasm")))]
            StorageProviderInner::R2(_) => Err(StorageError::Generic(
                "R2 does not support QueryStore".to_string(),
            )),
            #[cfg(all(target_family = "wasm", feature = "wasm-bindgen-storage"))]
            StorageProviderInner::D1Wasm(storage) => storage.execute(_sql, _params).await,
            #[cfg(all(target_family = "wasm", feature = "wasm-bindgen-storage"))]
            StorageProviderInner::R2Wasm(_) => Err(StorageError::Generic(
                "R2 does not support QueryStore".to_string(),
            )),
            #[cfg(all(target_family = "wasm", feature = "wasm-bindgen-storage"))]
            StorageProviderInner::KVWasm(_) => Err(StorageError::Generic(
                "KV does not support QueryStore".to_string(),
            )),
        }
    }

    async fn execute_batch(&self, _sql: &str) -> StorageResult<()> {
        match &self.inner {
            #[cfg(all(feature = "turso", not(target_family = "wasm")))]
            StorageProviderInner::Turso(storage) => storage.execute_batch(_sql).await,
            #[cfg(all(feature = "libsql-local", not(target_family = "wasm")))]
            StorageProviderInner::Libsql(storage) => storage.execute_batch(_sql).await,
            #[cfg(json_file_backend)]
            StorageProviderInner::JsonFile(_) => Err(StorageError::Generic(
                "QueryStore not supported for JsonFileStorage".to_string(),
            )),
            StorageProviderInner::Memory(_) => Err(StorageError::Generic(
                "QueryStore not supported for MemoryStorage".to_string(),
            )),
            StorageProviderInner::MemoryJson(_) => Err(StorageError::Generic(
                "QueryStore not supported for MemoryJsonStore".to_string(),
            )),
            #[cfg(all(feature = "d1", not(target_family = "wasm")))]
            StorageProviderInner::D1(storage) => storage.execute_batch(_sql).await,
            #[cfg(all(feature = "r2", not(target_family = "wasm")))]
            StorageProviderInner::R2(_) => Err(StorageError::Generic(
                "R2 does not support QueryStore".to_string(),
            )),
            #[cfg(all(target_family = "wasm", feature = "wasm-bindgen-storage"))]
            StorageProviderInner::D1Wasm(storage) => storage.execute_batch(_sql).await,
            #[cfg(all(target_family = "wasm", feature = "wasm-bindgen-storage"))]
            StorageProviderInner::R2Wasm(_) => Err(StorageError::Generic(
                "R2 does not support QueryStore".to_string(),
            )),
            #[cfg(all(target_family = "wasm", feature = "wasm-bindgen-storage"))]
            StorageProviderInner::KVWasm(_) => Err(StorageError::Generic(
                "KV does not support QueryStore".to_string(),
            )),
        }
    }

    fn batch_is_transactional(&self) -> bool {
        match &self.inner {
            #[cfg(all(feature = "turso", not(target_family = "wasm")))]
            StorageProviderInner::Turso(storage) => storage.batch_is_transactional(),
            #[cfg(all(feature = "libsql-local", not(target_family = "wasm")))]
            StorageProviderInner::Libsql(storage) => storage.batch_is_transactional(),
            #[cfg(all(feature = "d1", not(target_family = "wasm")))]
            StorageProviderInner::D1(storage) => storage.batch_is_transactional(),
            _ => false,
        }
    }
}

#[async_trait::async_trait]
impl RateLimiterStore for StorageProvider {
    async fn check_rate_limit(
        &self,
        ctx: &Ctx,
        key: &str,
        max_count: u32,
        window_seconds: u64,
    ) -> StorageResult<bool> {
        match &self.inner {
            #[cfg(all(feature = "turso", not(target_family = "wasm")))]
            StorageProviderInner::Turso(storage) => {
                storage
                    .check_rate_limit(ctx, key, max_count, window_seconds)
                    .await
            }
            #[cfg(all(feature = "libsql-local", not(target_family = "wasm")))]
            StorageProviderInner::Libsql(storage) => {
                storage
                    .check_rate_limit(ctx, key, max_count, window_seconds)
                    .await
            }
            #[cfg(json_file_backend)]
            StorageProviderInner::JsonFile(_) => Err(StorageError::Generic(
                "RateLimiterStore not supported for JsonFileStorage".to_string(),
            )),
            StorageProviderInner::Memory(storage) => {
                storage
                    .check_rate_limit(ctx, key, max_count, window_seconds)
                    .await
            }
            StorageProviderInner::MemoryJson(storage) => {
                storage
                    .check_rate_limit(ctx, key, max_count, window_seconds)
                    .await
            }
            #[cfg(all(feature = "d1", not(target_family = "wasm")))]
            StorageProviderInner::D1(storage) => {
                storage
                    .check_rate_limit(ctx, key, max_count, window_seconds)
                    .await
            }
            #[cfg(all(feature = "r2", not(target_family = "wasm")))]
            StorageProviderInner::R2(_) => Err(StorageError::Generic(
                "R2 does not support RateLimiterStore".to_string(),
            )),
            #[cfg(all(target_family = "wasm", feature = "wasm-bindgen-storage"))]
            StorageProviderInner::D1Wasm(storage) => {
                storage
                    .check_rate_limit(ctx, key, max_count, window_seconds)
                    .await
            }
            #[cfg(all(target_family = "wasm", feature = "wasm-bindgen-storage"))]
            StorageProviderInner::R2Wasm(_) => Err(StorageError::Generic(
                "R2 does not support RateLimiterStore".to_string(),
            )),
            #[cfg(all(target_family = "wasm", feature = "wasm-bindgen-storage"))]
            StorageProviderInner::KVWasm(storage) => {
                storage
                    .check_rate_limit(ctx, key, max_count, window_seconds)
                    .await
            }
        }
    }

    async fn record_rate_limit(
        &self,
        ctx: &Ctx,
        key: &str,
        window_seconds: u64,
    ) -> StorageResult<u32> {
        match &self.inner {
            #[cfg(all(feature = "turso", not(target_family = "wasm")))]
            StorageProviderInner::Turso(storage) => {
                storage.record_rate_limit(ctx, key, window_seconds).await
            }
            #[cfg(all(feature = "libsql-local", not(target_family = "wasm")))]
            StorageProviderInner::Libsql(storage) => {
                storage.record_rate_limit(ctx, key, window_seconds).await
            }
            #[cfg(json_file_backend)]
            StorageProviderInner::JsonFile(_) => Err(StorageError::Generic(
                "RateLimiterStore not supported for JsonFileStorage".to_string(),
            )),
            StorageProviderInner::Memory(storage) => {
                storage.record_rate_limit(ctx, key, window_seconds).await
            }
            StorageProviderInner::MemoryJson(storage) => {
                storage.record_rate_limit(ctx, key, window_seconds).await
            }
            #[cfg(all(feature = "d1", not(target_family = "wasm")))]
            StorageProviderInner::D1(storage) => {
                storage.record_rate_limit(ctx, key, window_seconds).await
            }
            #[cfg(all(feature = "r2", not(target_family = "wasm")))]
            StorageProviderInner::R2(_) => Err(StorageError::Generic(
                "R2 does not support RateLimiterStore".to_string(),
            )),
            #[cfg(all(target_family = "wasm", feature = "wasm-bindgen-storage"))]
            StorageProviderInner::D1Wasm(storage) => {
                storage.record_rate_limit(ctx, key, window_seconds).await
            }
            #[cfg(all(target_family = "wasm", feature = "wasm-bindgen-storage"))]
            StorageProviderInner::R2Wasm(_) => Err(StorageError::Generic(
                "R2 does not support RateLimiterStore".to_string(),
            )),
            #[cfg(all(target_family = "wasm", feature = "wasm-bindgen-storage"))]
            StorageProviderInner::KVWasm(storage) => {
                storage.record_rate_limit(ctx, key, window_seconds).await
            }
        }
    }

    async fn reset_rate_limit(&self, key: &str) -> StorageResult<()> {
        match &self.inner {
            #[cfg(all(feature = "turso", not(target_family = "wasm")))]
            StorageProviderInner::Turso(storage) => storage.reset_rate_limit(key).await,
            #[cfg(all(feature = "libsql-local", not(target_family = "wasm")))]
            StorageProviderInner::Libsql(storage) => storage.reset_rate_limit(key).await,
            #[cfg(json_file_backend)]
            StorageProviderInner::JsonFile(_) => Err(StorageError::Generic(
                "RateLimiterStore not supported for JsonFileStorage".to_string(),
            )),
            StorageProviderInner::Memory(storage) => storage.reset_rate_limit(key).await,
            StorageProviderInner::MemoryJson(storage) => storage.reset_rate_limit(key).await,
            #[cfg(all(feature = "d1", not(target_family = "wasm")))]
            StorageProviderInner::D1(storage) => storage.reset_rate_limit(key).await,
            #[cfg(all(feature = "r2", not(target_family = "wasm")))]
            StorageProviderInner::R2(_) => Err(StorageError::Generic(
                "R2 does not support RateLimiterStore".to_string(),
            )),
            #[cfg(all(target_family = "wasm", feature = "wasm-bindgen-storage"))]
            StorageProviderInner::D1Wasm(storage) => storage.reset_rate_limit(key).await,
            #[cfg(all(target_family = "wasm", feature = "wasm-bindgen-storage"))]
            StorageProviderInner::R2Wasm(_) => Err(StorageError::Generic(
                "R2 does not support RateLimiterStore".to_string(),
            )),
            #[cfg(all(target_family = "wasm", feature = "wasm-bindgen-storage"))]
            StorageProviderInner::KVWasm(storage) => storage.reset_rate_limit(key).await,
        }
    }
}

#[async_trait::async_trait]
impl BlobStore for StorageProvider {
    async fn put_blob(&self, key: &str, data: &[u8]) -> StorageResult<()> {
        match &self.inner {
            #[cfg(all(feature = "turso", not(target_family = "wasm")))]
            StorageProviderInner::Turso(storage) => storage.put_blob(key, data).await,
            #[cfg(all(feature = "libsql-local", not(target_family = "wasm")))]
            StorageProviderInner::Libsql(storage) => storage.put_blob(key, data).await,
            #[cfg(json_file_backend)]
            StorageProviderInner::JsonFile(storage) => storage.put_blob(key, data).await,
            StorageProviderInner::Memory(storage) => storage.put_blob(key, data).await,
            StorageProviderInner::MemoryJson(storage) => storage.put_blob(key, data).await,
            #[cfg(all(feature = "d1", not(target_family = "wasm")))]
            StorageProviderInner::D1(storage) => storage.put_blob(key, data).await,
            #[cfg(all(feature = "r2", not(target_family = "wasm")))]
            StorageProviderInner::R2(storage) => storage.put_blob(key, data).await,
            #[cfg(all(target_family = "wasm", feature = "wasm-bindgen-storage"))]
            StorageProviderInner::D1Wasm(storage) => storage.put_blob(key, data).await,
            #[cfg(all(target_family = "wasm", feature = "wasm-bindgen-storage"))]
            StorageProviderInner::R2Wasm(storage) => storage.put_blob(key, data).await,
            #[cfg(all(target_family = "wasm", feature = "wasm-bindgen-storage"))]
            StorageProviderInner::KVWasm(storage) => storage.put_blob(key, data).await,
        }
    }

    async fn get_blob(&self, key: &str) -> StorageResult<Option<Vec<u8>>> {
        match &self.inner {
            #[cfg(all(feature = "turso", not(target_family = "wasm")))]
            StorageProviderInner::Turso(storage) => storage.get_blob(key).await,
            #[cfg(all(feature = "libsql-local", not(target_family = "wasm")))]
            StorageProviderInner::Libsql(storage) => storage.get_blob(key).await,
            #[cfg(json_file_backend)]
            StorageProviderInner::JsonFile(storage) => storage.get_blob(key).await,
            StorageProviderInner::Memory(storage) => storage.get_blob(key).await,
            StorageProviderInner::MemoryJson(storage) => storage.get_blob(key).await,
            #[cfg(all(feature = "d1", not(target_family = "wasm")))]
            StorageProviderInner::D1(storage) => storage.get_blob(key).await,
            #[cfg(all(feature = "r2", not(target_family = "wasm")))]
            StorageProviderInner::R2(storage) => storage.get_blob(key).await,
            #[cfg(all(target_family = "wasm", feature = "wasm-bindgen-storage"))]
            StorageProviderInner::D1Wasm(storage) => storage.get_blob(key).await,
            #[cfg(all(target_family = "wasm", feature = "wasm-bindgen-storage"))]
            StorageProviderInner::R2Wasm(storage) => storage.get_blob(key).await,
            #[cfg(all(target_family = "wasm", feature = "wasm-bindgen-storage"))]
            StorageProviderInner::KVWasm(storage) => storage.get_blob(key).await,
        }
    }

    async fn delete_blob(&self, key: &str) -> StorageResult<()> {
        match &self.inner {
            #[cfg(all(feature = "turso", not(target_family = "wasm")))]
            StorageProviderInner::Turso(storage) => storage.delete_blob(key).await,
            #[cfg(all(feature = "libsql-local", not(target_family = "wasm")))]
            StorageProviderInner::Libsql(storage) => storage.delete_blob(key).await,
            #[cfg(json_file_backend)]
            StorageProviderInner::JsonFile(storage) => storage.delete_blob(key).await,
            StorageProviderInner::Memory(storage) => storage.delete_blob(key).await,
            StorageProviderInner::MemoryJson(storage) => storage.delete_blob(key).await,
            #[cfg(all(feature = "d1", not(target_family = "wasm")))]
            StorageProviderInner::D1(storage) => storage.delete_blob(key).await,
            #[cfg(all(feature = "r2", not(target_family = "wasm")))]
            StorageProviderInner::R2(storage) => storage.delete_blob(key).await,
            #[cfg(all(target_family = "wasm", feature = "wasm-bindgen-storage"))]
            StorageProviderInner::D1Wasm(storage) => storage.delete_blob(key).await,
            #[cfg(all(target_family = "wasm", feature = "wasm-bindgen-storage"))]
            StorageProviderInner::R2Wasm(storage) => storage.delete_blob(key).await,
            #[cfg(all(target_family = "wasm", feature = "wasm-bindgen-storage"))]
            StorageProviderInner::KVWasm(storage) => storage.delete_blob(key).await,
        }
    }

    async fn blob_exists(&self, key: &str) -> StorageResult<bool> {
        match &self.inner {
            #[cfg(all(feature = "turso", not(target_family = "wasm")))]
            StorageProviderInner::Turso(storage) => storage.blob_exists(key).await,
            #[cfg(all(feature = "libsql-local", not(target_family = "wasm")))]
            StorageProviderInner::Libsql(storage) => storage.blob_exists(key).await,
            #[cfg(json_file_backend)]
            StorageProviderInner::JsonFile(storage) => storage.blob_exists(key).await,
            StorageProviderInner::Memory(storage) => storage.blob_exists(key).await,
            StorageProviderInner::MemoryJson(storage) => storage.blob_exists(key).await,
            #[cfg(all(feature = "d1", not(target_family = "wasm")))]
            StorageProviderInner::D1(storage) => storage.blob_exists(key).await,
            #[cfg(all(feature = "r2", not(target_family = "wasm")))]
            StorageProviderInner::R2(storage) => storage.blob_exists(key).await,
            #[cfg(all(target_family = "wasm", feature = "wasm-bindgen-storage"))]
            StorageProviderInner::D1Wasm(storage) => storage.blob_exists(key).await,
            #[cfg(all(target_family = "wasm", feature = "wasm-bindgen-storage"))]
            StorageProviderInner::R2Wasm(storage) => storage.blob_exists(key).await,
            #[cfg(all(target_family = "wasm", feature = "wasm-bindgen-storage"))]
            StorageProviderInner::KVWasm(storage) => storage.blob_exists(key).await,
        }
    }
}
