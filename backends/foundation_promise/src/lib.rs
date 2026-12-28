//! Authoritative durable promise server, remote `ConnectRPC` transport, plain HTTP/JSON router,
//! native server host, and Cloudflare Worker host.

pub mod client;
pub mod core;
pub mod http;
pub mod proto;

#[cfg(all(feature = "multi", not(target_family = "wasm")))]
pub mod native;

#[cfg(all(feature = "worker", target_family = "wasm"))]
pub mod worker;

pub use client::{RemotePromiseTransport, RemotePromiseTransportConfig};
pub use core::{
    promise_router, PromiseRpcService, PromiseServer, PromiseServerConfig, PromiseServerError,
    RegisterWorkerPayload, WorkerRegistration,
};
pub use http::{HttpJsonResponse, PromiseJsonRouter};

#[cfg(all(feature = "multi", not(target_family = "wasm")))]
pub use native::{
    NativeProtocolMode, PromiseNativeServer, PromiseNativeServerConfig, PromiseNativeServerHandle,
};
