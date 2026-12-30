//! Authoritative durable promise server, remote `ConnectRPC` transport, plain HTTP/JSON router,
//! native server host, and Cloudflare Worker host.

pub mod client;
pub mod core;
pub mod hooks;
pub mod http;
pub mod proto;

#[cfg(all(feature = "multi", not(target_family = "wasm")))]
pub mod native;

#[cfg(all(feature = "worker", target_family = "wasm"))]
pub mod worker;

#[cfg(not(target_family = "wasm"))]
pub use client::{PromiseClientBuilder, PromiseClientProtocol};
pub use client::{RemotePromiseTransport, RemotePromiseTransportConfig};
pub use core::{
    promise_router, PromiseRpcService, PromiseServer, PromiseServerConfig, PromiseServerError,
    RegisterWorkerPayload, TriggerInboxBatchReport, TriggerInboxConfig, TriggerStreamHandle,
    TriggerStreamMessage, TriggerStreamReader, WorkerNotifier, WorkerRegistration,
};
pub use hooks::{
    normalize_and_validate_prefix, AuditPageStream, DurableEventStreams, HookConfig, HookError,
    HookNotification, HookRuntimeHandle, HookSignal, HookSubscription, PrefixRouter,
    PromiseLifecycleEvent, PromisePageStream, PromiseServerHandle, QuarantineAlertBridge,
    QuarantineAlertDrainer, QuarantinePageStream, ServerEvent, ServerHook, ServerHookContext,
    StreamEventHook, StreamEventHookDriver,
};
pub use http::{HttpJsonResponse, PromiseJsonRouter};

#[cfg(all(feature = "multi", not(target_family = "wasm")))]
pub use native::{
    NativeProtocolMode, PromiseNativeServer, PromiseNativeServerConfig, PromiseNativeServerHandle,
    PromiseSchedulerTask, RunningScheduler, DEFAULT_SCHEDULER_FALLBACK_POLL_MS,
};

#[cfg(all(feature = "worker", target_family = "wasm"))]
pub use worker::{
    PromiseEdgeRouter, PromiseServerDo, PromiseWorkerDo, PromiseWorkerHost, StubTransport,
    StubWorkerNotifier, WorkerServeLimits, DEFAULT_RECOVERY_ALARM_INTERVAL_MS,
};
