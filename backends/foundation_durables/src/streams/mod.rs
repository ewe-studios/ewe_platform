//! Durable Streams hosts, Cloudflare Worker runtime, and unified client.
//!
//! This module composes the transport-neutral protocol core in `foundation_core`,
//! native servers in `foundation_http`, `ConnectRPC` adapters in `foundation_connectrpc`,
//! and Cloudflare Workers bindings into one reusable surface.

pub mod client;
pub mod core;

#[cfg(all(feature = "multi", not(target_family = "wasm")))]
pub mod native;

#[cfg(all(target_family = "wasm", feature = "worker"))]
pub mod worker;

pub use client::StreamClientBuilder;
#[cfg(all(target_family = "wasm", feature = "worker"))]
pub use client::StubStreamTransport;
#[cfg(all(target_family = "wasm", feature = "wasm-client"))]
pub use client::WasmFetchStreamTransport;

pub use core::{
    handle_stream_http_request, handle_stream_http_request_with_authz,
    InMemoryStreamGuardAuditRecorder, StreamAuditFuture, StreamBackendKind,
    StreamGuardAuditRecorder, StreamHostError, StreamHttpAdapter, StreamHttpRequest,
    StreamHttpResponse, StreamServerConfig, DEFAULT_STREAM_ROUTE_PREFIX, DEFAULT_STREAM_WS_PATH,
};

#[cfg(all(feature = "multi", not(target_family = "wasm")))]
pub use native::{
    NativeProtocolMode, NativeStreamServer, NativeStreamServerBuilder, NativeStreamServerConfig,
    NativeStreamServerHandle,
};

#[cfg(all(target_family = "wasm", feature = "worker"))]
pub use worker::{
    DurableStreamDo, StreamEdgeRouter, StreamEdgeRouting, StreamWorkerHost, StreamWorkerLimits,
    DEFAULT_STREAM_BINDING, DEFAULT_STREAM_OBJECT_NAME,
};
