//! Query SQLite through an isolated browser worker.

mod protocol;
#[cfg(feature = "rusqlite-worker")]
pub(crate) mod worker;

use std::{fmt, sync::Arc, time::Duration};

use foundation_compact::SendWrapper;
use foundation_context::Ctx;
use futures_util::stream;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::spawn_local;

use crate::{
    AsyncQueryStream, DataValue, LockMode, QueryStore, RusqliteConfig, RusqliteLocation,
    StorageError, StorageResult,
};
use protocol::{encode, Options, Request};

use super::worker_owner::{connect, Reply, WorkerOwner};

/// A local handle to a browser SQLite connection. Clones share the same lifetime.
#[derive(Clone)]
pub struct RusqliteStore {
    owner: Arc<Handle>,
    timeout: Duration,
    max_batch_len: usize,
}

impl fmt::Debug for RusqliteStore {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RusqliteStore").finish_non_exhaustive()
    }
}

impl RusqliteStore {
    /// Open a private memory store or a shared database on this origin.
    ///
    /// # Errors
    /// Return an error for invalid settings, missing host effects or browser access failure.
    pub async fn open(config: RusqliteConfig, ctx: Ctx) -> StorageResult<Self> {
        config.validate()?;
        SendWrapper::new(async move {
            let env = ctx
                .env()
                .ok_or_else(|| StorageError::Connection("Missing browser host effects.".into()))?;
            let id = env
                .entropy()
                .uuid_v4()
                .map_err(|err| StorageError::Connection(err.to_string()))?;
            let options = Options {
                name: match config.location() {
                    RusqliteLocation::Opfs(name) => Some(name.clone()),
                    RusqliteLocation::Memory => None,
                    RusqliteLocation::File(_) => {
                        return Err(StorageError::Unsupported("Native file".into()))
                    }
                },
                max_batch_len: config.max_batch_len(),
                capacity: config.pool_capacity() as usize,
                idle_ms: milliseconds(config.idle_timeout())?,
                lock_ms: milliseconds(config.lock_timeout())?,
                startup_ms: milliseconds(config.startup_timeout())?,
            };
            let owner = connect(
                config.worker_module(),
                "SqliteWorker",
                encode(&options).map_err(|err| encoding(&err))?,
                &id.to_string(),
                options.lock_ms,
                options.idle_ms,
                config.queue_capacity(),
            )
            .await
            .map_err(|err| StorageError::Connection(message(&err)))?;
            let store = Self {
                owner: Arc::new(Handle(SendWrapper::new(owner))),
                timeout: config.lock_timeout(),
                max_batch_len: config.max_batch_len(),
            };
            store.call(Request::Open).await?;
            Ok(store)
        })
        .await
    }

    /// Close this handle and all clones. Other tabs can elect a successor.
    ///
    /// # Errors
    /// Return an error if SQLite or the browser cannot release its resources.
    pub async fn close(&self) -> StorageResult<()> {
        SendWrapper::new(self.owner.0.close())
            .await
            .map_err(|err| StorageError::Connection(message(&err)))
    }

    fn request(&self, operation: &Request) -> StorageResult<SendWrapper<Reply>> {
        self.owner
            .0
            .request(encode(operation).map_err(|err| encoding(&err))?)
            .map(SendWrapper::new)
            .map_err(|err| StorageError::Connection(message(&err)))
    }

    async fn call(&self, operation: Request) -> StorageResult<JsValue> {
        let reply = self.request(&operation)?;
        SendWrapper::new(reply.next())
            .await
            .map_err(|err| failure(&err, self.timeout))
    }
}

struct Handle(SendWrapper<WorkerOwner>);

impl Drop for Handle {
    fn drop(&mut self) {
        let owner = self.0.clone();
        spawn_local(async move {
            if let Err(err) = owner.close().await {
                tracing::warn!(error = %message(&err), "Close the SQLite worker");
            }
        });
    }
}

struct Cursor {
    handle: RusqliteStore,
    reply: SendWrapper<Reply>,
}

#[async_trait::async_trait]
impl QueryStore for RusqliteStore {
    async fn query(&self, sql: &str, params: &[DataValue]) -> StorageResult<AsyncQueryStream> {
        let cursor = Cursor {
            handle: self.clone(),
            reply: self.request(&Request::Query(sql.to_owned(), params.to_vec()))?,
        };
        Ok(AsyncQueryStream::new(stream::try_unfold(
            cursor,
            |cursor| async move {
                let value = SendWrapper::new(cursor.reply.next())
                    .await
                    .map_err(|err| failure(&err, cursor.handle.timeout))?;
                if value.is_undefined() {
                    return Ok(None);
                }
                let row = serde_wasm_bindgen::from_value(value)
                    .map_err(|err| StorageError::Deserialization(err.to_string()))?;
                Ok(Some((row, cursor)))
            },
        )))
    }

    async fn execute(&self, sql: &str, params: &[DataValue]) -> StorageResult<u64> {
        let result = self
            .call(Request::Execute(sql.to_owned(), params.to_vec()))
            .await?;
        serde_wasm_bindgen::from_value(result)
            .map_err(|err| StorageError::Deserialization(err.to_string()))
    }

    async fn execute_batch(&self, sql: &str) -> StorageResult<()> {
        self.call(Request::Batch(sql.to_owned())).await.map(drop)
    }

    async fn execute_batch_statements(
        &self,
        statements: &[(String, Vec<DataValue>)],
    ) -> StorageResult<()> {
        crate::core::rusqlite::check_batch_len(statements.len(), self.max_batch_len)?;
        self.call(Request::Transaction(statements.to_vec()))
            .await
            .map(drop)
    }

    fn batch_is_transactional(&self) -> bool {
        true
    }
}

fn failure(error: &JsValue, timeout: Duration) -> StorageError {
    match message(error).as_str() {
        "queue-full" => StorageError::RusqliteQueueFull,
        "expired" => StorageError::RusqliteCursorExpired,
        "timeout" => StorageError::LockTimeout {
            mode: LockMode::Write,
            waited: timeout,
        },
        "uncertain" => StorageError::RusqliteOutcomeUnknown,
        reason => StorageError::Backend(reason.to_owned()),
    }
}

fn milliseconds(value: Duration) -> StorageResult<u32> {
    u32::try_from(value.as_millis())
        .ok()
        .filter(|n| *n > 0 && i32::try_from(*n).is_ok())
        .ok_or_else(|| {
            StorageError::RusqliteConfig(
                "Use a positive browser timeout in signed 32-bit milliseconds.".into(),
            )
        })
}

fn encoding(error: &serde_wasm_bindgen::Error) -> StorageError {
    StorageError::Serialization(error.to_string())
}

fn message(value: &JsValue) -> String {
    value.as_string().unwrap_or_else(|| format!("{value:?}"))
}
