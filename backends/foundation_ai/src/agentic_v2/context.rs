//! Host-supplied runtime context bundle injected into Valtron `Ctx`.

use crate::agentic_v2::descriptor::ToolActionRegistry;
use crate::agentic_v2::error::AgenticV2Error;
use crate::types::ProviderRouter;
use core::future::Future;
use core::pin::Pin;
use foundation_auth::authorization::Authorizer;
use foundation_context::Ctx;
use foundation_core::durable::promises::shared::{ClientConfig, PromiseTransport};
use foundation_core::durable::streams::shared::{
    AppendOutcome, AppendRequest, CreateOutcome, CreateSpec, ReadPage, ReadRequest, StoreError,
    StreamHead, StreamName,
};
use foundation_db::KeyValueStore;
use serde_json::Value as JsonValue;
use std::sync::Arc;

/// Boxed future returned by [`AgenticStreamStore`] methods.
pub type StreamStoreFuture<'a, T> =
    Pin<Box<dyn Future<Output = Result<T, StoreError>> + Send + 'a>>;

/// Boxed future returned by [`AgenticKvStore`] and [`ScopedVfs`] methods.
pub type AgenticIoFuture<'a, T> =
    Pin<Box<dyn Future<Output = Result<T, AgenticV2Error>> + Send + 'a>>;

/// Object-safe durable stream storage boundary used by [`AgenticContext`].
pub trait AgenticStreamStore: Send + Sync {
    /// Creates a durable stream idempotently.
    fn create(&self, name: StreamName, spec: CreateSpec) -> StreamStoreFuture<'_, CreateOutcome>;

    /// Returns durable stream metadata including current end offset.
    fn head<'a>(&'a self, name: &'a StreamName) -> StreamStoreFuture<'a, StreamHead>;

    /// Appends a chunk atomically to the durable stream.
    fn append<'a>(
        &'a self,
        name: &'a StreamName,
        req: AppendRequest,
    ) -> StreamStoreFuture<'a, AppendOutcome>;

    /// Reads a bounded page from the durable stream.
    fn read<'a>(
        &'a self,
        name: &'a StreamName,
        req: ReadRequest,
    ) -> StreamStoreFuture<'a, ReadPage>;
}

/// Object-safe key-value storage boundary backing persisted sessions and conversations.
pub trait AgenticKvStore: Send + Sync {
    /// Reads a JSON value by key, returning `Ok(None)` when absent.
    fn get_json<'a>(&'a self, key: &'a str) -> AgenticIoFuture<'a, Option<JsonValue>>;

    /// Stores a JSON value under `key`.
    fn set_json<'a>(&'a self, key: &'a str, value: JsonValue) -> AgenticIoFuture<'a, ()>;

    /// Deletes a key if present.
    fn delete_key<'a>(&'a self, key: &'a str) -> AgenticIoFuture<'a, ()>;
}

impl<K: KeyValueStore + Send + Sync> AgenticKvStore for K {
    fn get_json<'a>(&'a self, key: &'a str) -> AgenticIoFuture<'a, Option<JsonValue>> {
        Box::pin(async move {
            KeyValueStore::get::<JsonValue>(self, key)
                .await
                .map_err(|err| AgenticV2Error::Storage {
                    reason: err.to_string(),
                })
        })
    }

    fn set_json<'a>(&'a self, key: &'a str, value: JsonValue) -> AgenticIoFuture<'a, ()> {
        Box::pin(async move {
            KeyValueStore::set(self, key, value)
                .await
                .map_err(|err| AgenticV2Error::Storage {
                    reason: err.to_string(),
                })
        })
    }

    fn delete_key<'a>(&'a self, key: &'a str) -> AgenticIoFuture<'a, ()> {
        Box::pin(async move {
            KeyValueStore::delete(self, key)
                .await
                .map_err(|err| AgenticV2Error::Storage {
                    reason: err.to_string(),
                })
        })
    }
}

/// Object-safe scoped virtual file system boundary used by durable VFS tools.
pub trait ScopedVfs: Send + Sync {
    /// Reads a UTF-8 file relative to the scoped root.
    fn read_file<'a>(&'a self, path: &'a str) -> AgenticIoFuture<'a, String>;

    /// Writes a UTF-8 file relative to the scoped root.
    fn write_file<'a>(&'a self, path: &'a str, content: String) -> AgenticIoFuture<'a, ()>;
}

/// Factory creating scope-isolated VFS handles for durable VFS tool actions.
pub trait ScopedVfsFactory: Send + Sync {
    /// Opens a [`ScopedVfs`] restricted strictly to `scope`.
    ///
    /// # Errors
    ///
    /// Returns [`AgenticV2Error::ScopeDenied`] if `scope` is invalid or unavailable.
    fn open_scoped(&self, scope: &str) -> Result<Arc<dyn ScopedVfs>, AgenticV2Error>;
}

/// Host-supplied runtime services injected into Valtron [`Ctx`].
///
/// Never persisted to storage; attached locally whenever any host opens or
/// resurrects a durable conversation.
#[derive(Clone)]
pub struct AgenticContext {
    /// Durable promise transport backing task scheduling, ancestry, and approvals.
    pub promise_transport: Arc<dyn PromiseTransport>,
    /// Client configuration (limits, routing, defaults) paired with `promise_transport`.
    pub client_config: ClientConfig,
    /// Durable stream store backing conversation message streams and `approval-requests`.
    pub streams: Arc<dyn AgenticStreamStore>,
    /// Model provider router for `RunModelStep` and `DistillMemory`.
    pub router: Arc<ProviderRouter>,
    /// Key-value store persisting session records and conversation state.
    pub kv: Arc<dyn AgenticKvStore>,
    /// Live authorizer evaluated right before every tool call and stream operation.
    pub authorizer: Arc<dyn Authorizer>,
    /// Registry of durable tool actions (`ToolActionDescriptor` + durable action runners).
    pub tools: Arc<ToolActionRegistry>,
    /// Optional scoped VFS factory for durable VFS tools.
    pub vfs_factory: Option<Arc<dyn ScopedVfsFactory>>,
}

impl AgenticContext {
    /// Extracts the injected [`AgenticContext`] from `ctx`.
    ///
    /// # Errors
    ///
    /// Returns [`AgenticV2Error::MissingContext`] if no [`AgenticContext`] is registered.
    pub fn from_ctx(ctx: &Ctx) -> Result<Arc<Self>, AgenticV2Error> {
        ctx.get::<Self>()
            .ok_or_else(|| AgenticV2Error::MissingContext {
                reason: String::from("AgenticContext is not registered in Ctx"),
            })
    }
}
