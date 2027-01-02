//! Local Miniflare cluster harness for Cloudflare Worker tests.
//!
//! This module starts one or more Workers inside a local Miniflare process.
//! Tests configure bindings, persistence, timeouts, and Hypertext Transfer
//! Protocol (HTTP) behavior in Rust without JavaScript test scripts.

pub mod client;
pub mod config;
pub mod runtime;

use std::path::PathBuf;
use std::time::Duration;

pub use client::{HttpResponse, WorkerHttpClient};
pub use config::{
    D1Binding, DurableObjectBinding, LocalHarnessConfig, ServiceBinding, WorkerModule,
    WorkerModuleType, WorkerSpec,
};
pub use runtime::{RunningWorker, WorkerCluster};

/// Errors produced by the local Worker test harness.
#[derive(Debug, derive_more::Display, derive_more::Error)]
pub enum LocalHarnessError {
    /// The cluster or Worker configuration is invalid.
    #[display("invalid local harness configuration: {message}")]
    InvalidConfig {
        /// Reason the configuration is invalid.
        message: String,
    },
    /// The harness could not locate a `miniflare` package installation.
    #[display("miniflare package not found (searched: {searched:?})")]
    MiniflareNotFound {
        /// Candidate directories checked by the resolver.
        searched: Vec<PathBuf>,
    },
    /// The harness failed to spawn the Node.js runtime process.
    #[display("failed to spawn node binary {binary:?}: {message}")]
    NodeSpawnFailed {
        /// Path or command name passed to the process spawner.
        binary: PathBuf,
        /// Underlying operating system error text.
        message: String,
    },
    /// The Node.js / Miniflare process exited before signaling readiness.
    #[display("miniflare exited early ({status}): {log_tail}")]
    WorkerExitedEarly {
        /// Process exit status description.
        status: String,
        /// Bounded tail of captured process logs.
        log_tail: String,
    },
    /// The cluster did not become ready within `startup_timeout`.
    #[display("miniflare startup timed out after {timeout:?}: {log_tail}")]
    StartupTimeout {
        /// Configured startup deadline.
        timeout: Duration,
        /// Bounded tail of captured process logs.
        log_tail: String,
    },
    /// A Worker failed its configured readiness health check.
    #[display("health check failed for worker {worker} at {url}: {message}\n{log_tail}")]
    HealthCheckFailed {
        /// Worker name that failed readiness.
        worker: String,
        /// Probed HTTP endpoint URL.
        url: String,
        /// Failure detail.
        message: String,
        /// Bounded tail of captured process logs.
        log_tail: String,
    },
    /// The boot shim emitted invalid or unexpected readiness output.
    #[display("invalid readiness protocol message: {message}")]
    Protocol {
        /// Reason parsing failed.
        message: String,
    },
    /// The caller asked for a Worker name that does not exist in the cluster.
    #[display("unknown worker in local harness cluster: {name}")]
    UnknownWorker {
        /// Requested Worker name.
        name: String,
    },
    /// The operation requires a running cluster, but the cluster is stopped.
    #[display("local harness cluster is stopped")]
    ClusterStopped,
    /// A filesystem or process input/output (I/O) call failed.
    #[display("local harness I/O failed during {op}: {message}")]
    Io {
        /// Operation label.
        op: String,
        /// Error detail.
        message: String,
    },
    /// An HTTP request through [`WorkerHttpClient`] failed.
    #[display("worker HTTP request failed: {message}")]
    Http {
        /// Error detail.
        message: String,
    },
    /// A non-error response body exceeded `max_body_bytes`.
    #[display("response body exceeded configured limit of {limit} bytes")]
    ResponseTooLarge {
        /// Configured byte cap.
        limit: usize,
    },
    /// A response body or request payload failed JavaScript Object Notation (JSON) coding.
    #[display("JSON serialization or parsing failed: {message}")]
    Json {
        /// Error detail.
        message: String,
    },
    /// A response body was not valid Universal Character Set Transformation Format - 8-bit (UTF-8).
    #[display("response body is not valid UTF-8: {message}")]
    InvalidUtf8 {
        /// Error detail.
        message: String,
    },
}
