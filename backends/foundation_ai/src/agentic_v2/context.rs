//! Host-supplied runtime context bundle injected into Valtron `Ctx`.

use crate::agentic_v2::descriptor::ToolActionRegistry;
use crate::agentic_v2::error::AgenticV2Error;
use crate::types::{DecisionRouter, ProviderRouter};
use core::future::Future;
use core::pin::Pin;
use foundation_auth::authorization::Authorizer;
use foundation_compact::crypto::{ActorSigner, Blake3Hasher, Ed25519ActorSigner};
use foundation_compact::rng::Rng;
use foundation_compact::time::unix_millis;
use foundation_context::Ctx;
use foundation_core::durable::promises::shared::{ClientConfig, PromiseTransport};
use foundation_core::durable::streams::shared::{
    AppendOutcome, AppendRequest, CreateOutcome, CreateSpec, DurableStream, DurableStreamStore,
    ReadPage, ReadRequest, StoreError, StreamHead, StreamName,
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

impl AgenticStreamStore for DurableStream {
    fn create(&self, name: StreamName, spec: CreateSpec) -> StreamStoreFuture<'_, CreateOutcome> {
        Box::pin(async move { DurableStreamStore::create(self, name, spec).await })
    }

    fn head<'a>(&'a self, name: &'a StreamName) -> StreamStoreFuture<'a, StreamHead> {
        Box::pin(async move { DurableStreamStore::head(self, name).await })
    }

    fn append<'a>(
        &'a self,
        name: &'a StreamName,
        req: AppendRequest,
    ) -> StreamStoreFuture<'a, AppendOutcome> {
        Box::pin(async move { DurableStreamStore::append(self, name, req).await })
    }

    fn read<'a>(
        &'a self,
        name: &'a StreamName,
        req: ReadRequest,
    ) -> StreamStoreFuture<'a, ReadPage> {
        Box::pin(async move { DurableStreamStore::read(self, name, req).await })
    }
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
    /// Optional decision provider router for `RunDecisionStep` and `AgenticHandle::decide`.
    pub decision_router: Option<Arc<DecisionRouter>>,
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
    /// Creates an [`AgenticContextBuilder`] with default client configuration and no VFS factory.
    #[must_use]
    pub fn builder(
        promise_transport: Arc<dyn PromiseTransport>,
        streams: Arc<dyn AgenticStreamStore>,
        router: Arc<ProviderRouter>,
        kv: Arc<dyn AgenticKvStore>,
        authorizer: Arc<dyn Authorizer>,
        tools: Arc<ToolActionRegistry>,
    ) -> AgenticContextBuilder {
        AgenticContextBuilder {
            promise_transport,
            client_config: ClientConfig::default(),
            streams,
            router,
            decision_router: None,
            kv,
            authorizer,
            tools,
            vfs_factory: None,
        }
    }

    /// Returns the configured [`DecisionRouter`] when present.
    #[must_use]
    pub fn decision_router(&self) -> Option<&Arc<DecisionRouter>> {
        self.decision_router.as_ref()
    }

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

/// Fluent builder for [`AgenticContext`].
#[derive(Clone)]
pub struct AgenticContextBuilder {
    promise_transport: Arc<dyn PromiseTransport>,
    client_config: ClientConfig,
    streams: Arc<dyn AgenticStreamStore>,
    router: Arc<ProviderRouter>,
    decision_router: Option<Arc<DecisionRouter>>,
    kv: Arc<dyn AgenticKvStore>,
    authorizer: Arc<dyn Authorizer>,
    tools: Arc<ToolActionRegistry>,
    vfs_factory: Option<Arc<dyn ScopedVfsFactory>>,
}

impl AgenticContextBuilder {
    /// Overrides the [`ClientConfig`] paired with `promise_transport`.
    #[must_use]
    pub const fn with_client_config(mut self, client_config: ClientConfig) -> Self {
        self.client_config = client_config;
        self
    }

    /// Attaches a [`DecisionRouter`] for System One decision model evaluation.
    #[must_use]
    pub fn with_decision_router(mut self, router: Arc<DecisionRouter>) -> Self {
        self.decision_router = Some(router);
        self
    }

    /// Attaches a [`ScopedVfsFactory`] for durable virtual file system tool actions.
    #[must_use]
    pub fn with_vfs_factory(mut self, vfs_factory: Arc<dyn ScopedVfsFactory>) -> Self {
        self.vfs_factory = Some(vfs_factory);
        self
    }

    /// Consumes this builder and returns the finished [`AgenticContext`].
    #[must_use]
    pub fn build(self) -> AgenticContext {
        AgenticContext {
            promise_transport: self.promise_transport,
            client_config: self.client_config,
            streams: self.streams,
            router: self.router,
            decision_router: self.decision_router,
            kv: self.kv,
            authorizer: self.authorizer,
            tools: self.tools,
            vfs_factory: self.vfs_factory,
        }
    }
}

/// Returns the current wall-clock timestamp in Coordinated Universal Time (UTC)
/// Unix milliseconds from the injected clock in `ctx`.
pub(crate) fn now_ms(ctx: &Ctx) -> u64 {
    u64::try_from(unix_millis(ctx.clock().wall_now())).unwrap_or(0)
}

/// Generates a deterministic lowercase identifier from the injected RNG in `ctx`.
pub(crate) fn next_id(ctx: &Ctx, prefix: &str) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut bytes = [0_u8; 16];
    {
        let rng_lock = ctx.rng();
        #[allow(clippy::redundant_closure_for_method_calls)]
        let mut rng = rng_lock.lock().unwrap_or_else(|err| err.into_inner());
        rng.fill_bytes(&mut bytes);
    }
    let mut out = String::with_capacity(prefix.len() + 1 + 32);
    out.push_str(prefix);
    out.push('-');
    for byte in bytes {
        out.push(HEX[(byte >> 4) as usize] as char);
        out.push(HEX[(byte & 0x0f) as usize] as char);
    }
    out
}

/// Builds a deterministic Ed25519 [`ActorSigner`] derived from `subject`.
pub(crate) fn signer_for_subject(subject: &str) -> Arc<dyn ActorSigner> {
    let seed = Blake3Hasher::hash_bytes(subject.as_bytes());
    Arc::new(Ed25519ActorSigner::from_seed(seed))
}
