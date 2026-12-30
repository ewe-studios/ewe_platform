//! Cloudflare Workers and Durable Objects host for Durable Streams (`wasm32` only).
//!
//! Library code in this module never calls `valtron::initialize_pool`.

use crate::streams::core::{
    BlockStore, DurableService, DurableStream, SqlVfsConfig, StreamHostError, StreamServerConfig,
    DEFAULT_STREAM_ROUTE_PREFIX,
};
use foundation_compact::crypto::Blake3Hasher;
use foundation_context::Ctx;
use std::sync::Arc;

/// Default Cloudflare binding name for the Durable Streams Durable Object (DO) namespace.
pub const DEFAULT_STREAM_BINDING: &str = "DURABLE_STREAMS";

/// Default singleton Durable Object instance name.
pub const DEFAULT_STREAM_OBJECT_NAME: &str = "streams";

/// Default maximum incoming request body size in bytes (8 MiB, matching `DurableLimits::max_body_bytes`).
pub const DEFAULT_WORKER_MAX_REQUEST_BYTES: usize = 8 * 1024 * 1024;

/// Default bounded queue depth for streaming response chunks.
pub const DEFAULT_WORKER_RESPONSE_QUEUE: usize = 32;

/// Configurable limits for [`StreamWorkerHost`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StreamWorkerLimits {
    /// Maximum incoming request body size in bytes.
    pub max_request_bytes: usize,
    /// Bounded queue depth for streaming response chunks.
    pub response_queue: usize,
}

impl Default for StreamWorkerLimits {
    fn default() -> Self {
        Self {
            max_request_bytes: DEFAULT_WORKER_MAX_REQUEST_BYTES,
            response_queue: DEFAULT_WORKER_RESPONSE_QUEUE,
        }
    }
}

impl StreamWorkerLimits {
    /// Replaces the maximum incoming request body size in bytes.
    #[must_use]
    pub const fn with_max_request_bytes(mut self, bytes: usize) -> Self {
        self.max_request_bytes = bytes;
        self
    }

    /// Replaces the bounded response queue depth.
    #[must_use]
    pub const fn with_response_queue(mut self, depth: usize) -> Self {
        self.response_queue = depth;
        self
    }
}

/// Cloudflare Worker host serving Durable Streams REST, Server-Sent Events (SSE), and `ConnectRPC`.
pub struct StreamWorkerHost {
    service: Arc<DurableService<DurableStream>>,
    ctx: Ctx,
    config: StreamServerConfig,
    limits: StreamWorkerLimits,
}

impl StreamWorkerHost {
    /// Creates a [`StreamWorkerHost`] backed by `service`, `ctx`, `config`, and `limits`.
    #[must_use]
    pub fn new(
        service: Arc<DurableService<DurableStream>>,
        ctx: Ctx,
        config: StreamServerConfig,
        limits: StreamWorkerLimits,
    ) -> Self {
        Self {
            service,
            ctx,
            config,
            limits,
        }
    }

    /// Builds a [`StreamWorkerHost`] backed by Cloudflare D1 (`D1Executor`) and [`crate::streams::core::SqlVfs`].
    ///
    /// # Errors
    ///
    /// Returns [`StreamHostError`] when the D1 binding cannot be opened or configuration is invalid.
    pub fn from_d1(
        _env: &wasm_bindgen::JsValue,
        _binding: &str,
        _blocks: Arc<dyn BlockStore>,
        _ctx: Ctx,
        _sql_config: SqlVfsConfig,
        _server_config: StreamServerConfig,
        _limits: StreamWorkerLimits,
    ) -> Result<Self, StreamHostError> {
        todo!("Story 11 Step 2")
    }

    /// Returns the underlying [`DurableService`].
    #[must_use]
    pub const fn service(&self) -> &Arc<DurableService<DurableStream>> {
        &self.service
    }

    /// Returns the host [`StreamServerConfig`].
    #[must_use]
    pub const fn config(&self) -> &StreamServerConfig {
        &self.config
    }

    /// Returns the active [`StreamWorkerLimits`].
    #[must_use]
    pub const fn limits(&self) -> &StreamWorkerLimits {
        &self.limits
    }

    /// Handles one incoming Cloudflare Worker request.
    ///
    /// # Errors
    ///
    /// Returns `worker::Error` when request translation or response construction fails.
    #[allow(clippy::unused_async)]
    pub async fn fetch(&self, _req: worker::Request) -> worker::Result<worker::Response> {
        let _ = &self.ctx;
        todo!("Story 11 Step 2")
    }
}

/// Reusable Cloudflare Durable Object host backed by `DoSqlExecutor` and `SqlVfs`.
pub struct DurableStreamDo {
    state: worker::State,
    env: worker::Env,
    ctx: Ctx,
    blocks: Option<Arc<dyn BlockStore>>,
    #[cfg(feature = "worker-r2")]
    r2_binding: Option<(String, String)>,
    sql_config: SqlVfsConfig,
    server_config: StreamServerConfig,
    limits: StreamWorkerLimits,
}

impl DurableStreamDo {
    /// Builds a [`DurableStreamDo`] with default configuration and an in-memory fallback block store.
    #[must_use]
    pub fn new(state: worker::State, env: worker::Env, ctx: Ctx) -> Self {
        Self {
            state,
            env,
            ctx,
            blocks: None,
            #[cfg(feature = "worker-r2")]
            r2_binding: None,
            sql_config: SqlVfsConfig::default(),
            server_config: StreamServerConfig::default(),
            limits: StreamWorkerLimits::default(),
        }
    }

    /// Attaches a custom cold-tier [`BlockStore`].
    #[must_use]
    pub fn with_block_store(mut self, blocks: Arc<dyn BlockStore>) -> Self {
        self.blocks = Some(blocks);
        self
    }

    /// Attaches a Cloudflare R2 cold-tier `R2BlockStore` resolved from `bucket_binding` and `prefix`.
    #[cfg(feature = "worker-r2")]
    #[must_use]
    pub fn with_r2_bucket(
        mut self,
        bucket_binding: impl Into<String>,
        prefix: impl Into<String>,
    ) -> Self {
        self.r2_binding = Some((bucket_binding.into(), prefix.into()));
        self
    }

    /// Replaces the [`SqlVfsConfig`].
    #[must_use]
    pub fn with_sql_config(mut self, config: SqlVfsConfig) -> Self {
        self.sql_config = config;
        self
    }

    /// Replaces the [`StreamServerConfig`].
    #[must_use]
    pub fn with_server_config(mut self, config: StreamServerConfig) -> Self {
        self.server_config = config;
        self
    }

    /// Replaces the [`StreamWorkerLimits`].
    #[must_use]
    pub const fn with_limits(mut self, limits: StreamWorkerLimits) -> Self {
        self.limits = limits;
        self
    }

    /// Lazily initializes `DoSqlExecutor` and `SqlVfs` and handles one incoming Worker request.
    ///
    /// # Errors
    ///
    /// Returns `worker::Error` when initialization or request handling fails.
    #[allow(clippy::unused_async)]
    pub async fn fetch(&self, _req: worker::Request) -> worker::Result<worker::Response> {
        let _ = (
            &self.state,
            &self.env,
            &self.ctx,
            &self.blocks,
            &self.sql_config,
            &self.server_config,
            &self.limits,
        );
        #[cfg(feature = "worker-r2")]
        let _ = &self.r2_binding;
        todo!("Story 11 Step 2")
    }

    /// Runs cold-tier `SqlVfs::flush` and `SqlVfs::vacuum` maintenance during a Durable Object alarm.
    ///
    /// # Errors
    ///
    /// Returns `worker::Error` when maintenance or alarm rescheduling fails.
    #[allow(clippy::unused_async)]
    pub async fn alarm(&self) -> worker::Result<worker::Response> {
        todo!("Story 11 Step 2")
    }
}

/// Strategy for mapping a stream name to a Cloudflare Durable Object instance.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StreamEdgeRouting {
    /// Routes every stream to one singleton Durable Object instance.
    Singleton {
        /// Logical Durable Object instance name.
        object_name: String,
    },
    /// Routes `/v1/streams/<name>` to the Durable Object instance named `<name>`.
    PerStream,
    /// Hashes `<name>` with BLAKE3 modulo `shard_count` into `shard-<index>`.
    Sharded {
        /// Number of shards. Values of zero map to shard 0.
        shard_count: u32,
    },
}

/// Edge Worker router forwarding Durable Streams traffic to Durable Object stubs.
#[derive(Clone, Debug)]
pub struct StreamEdgeRouter {
    binding: String,
    route_prefix: String,
    routing: StreamEdgeRouting,
}

impl Default for StreamEdgeRouter {
    fn default() -> Self {
        Self::new()
    }
}

impl StreamEdgeRouter {
    /// Creates a router with default binding, route prefix, and per-stream routing.
    #[must_use]
    pub fn new() -> Self {
        Self {
            binding: String::from(DEFAULT_STREAM_BINDING),
            route_prefix: String::from(DEFAULT_STREAM_ROUTE_PREFIX),
            routing: StreamEdgeRouting::PerStream,
        }
    }

    /// Replaces the Durable Object namespace binding name.
    #[must_use]
    pub fn with_binding(mut self, binding: impl Into<String>) -> Self {
        self.binding = binding.into();
        self
    }

    /// Replaces the URL route prefix stripped before extracting stream names.
    #[must_use]
    pub fn with_route_prefix(mut self, prefix: impl Into<String>) -> Self {
        self.route_prefix = prefix.into();
        self
    }

    /// Replaces the Durable Object routing strategy.
    #[must_use]
    pub fn with_routing(mut self, routing: StreamEdgeRouting) -> Self {
        self.routing = routing;
        self
    }

    /// Resolves the target Durable Object instance name for `stream_name`.
    #[must_use]
    pub fn object_name_for(&self, stream_name: &str) -> String {
        match &self.routing {
            StreamEdgeRouting::Singleton { object_name } => object_name.clone(),
            StreamEdgeRouting::PerStream => stream_name.to_owned(),
            StreamEdgeRouting::Sharded { shard_count } => {
                if *shard_count == 0 {
                    return String::from("shard-0");
                }
                let digest = Blake3Hasher::hash_bytes(stream_name.as_bytes());
                let raw = u32::from_le_bytes([digest[0], digest[1], digest[2], digest[3]]);
                let index = raw % *shard_count;
                format!("shard-{index}")
            }
        }
    }

    /// Forwards one incoming request to the resolved Durable Object stub.
    ///
    /// # Errors
    ///
    /// Returns `worker::Error` when the namespace binding or stub fetch fails.
    #[allow(clippy::unused_async)]
    pub async fn fetch(
        &self,
        _env: &worker::Env,
        _req: worker::Request,
    ) -> worker::Result<worker::Response> {
        let _ = (&self.binding, &self.route_prefix);
        todo!("Story 11 Step 2")
    }
}
