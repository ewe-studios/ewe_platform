//! The shared library code: value types and interfaces for every target.
//!
//! Nothing in this module starts a sandbox, reads a clock or touches a file.
//! The control plane (feature 02), the slave (feature 01) and the drivers
//! (features 05, 07, 09 and 10) add the behaviour.

pub mod command;
pub mod container;
pub mod control;
pub mod driver;
/// The drivers of the portable control plane (feature 11).
#[cfg(feature = "control")]
pub mod drivers;
pub mod error;
/// Compatibility checks for a custom guest deployment.
pub mod guest_deploy;
pub mod handles;
pub mod host;
pub mod ids;
/// Container image references with Docker registry defaults.
pub mod image_reference;
pub mod images;
pub mod krun_config;
pub mod limits;
pub mod listen;
/// Shared Cloudflare Access OAuth protocol.
#[cfg(feature = "managed-oauth")]
pub mod managed_oauth;
/// Identity of a personal Cloudflare host and its authenticated client.
pub mod personal_host;
pub mod platform;
pub use foundation_sandbox_release as release_catalog;
pub use foundation_sandbox_release::release_name;
/// Verify an authored preset service manifest before starting its executable.
pub mod preset_startup;
pub mod rpc;
/// The portable sandbox build recipe grammar.
pub mod sandboxfile;
pub mod sequence;
pub mod serde_helpers;
pub mod services;
pub mod spec;
/// The durable operation history contract.
pub mod task_history;
pub mod unpack;
pub mod user;
/// Publish verified modules through an authenticated project authority.
#[cfg(all(not(target_family = "wasm"), feature = "worker-publication-service"))]
pub mod worker_publication_client;
pub mod worker_workload;
/// The formats supported by a named cloud deployment.
pub mod workload_capabilities;

/// The Cloudflare part of the platform. Feature 07 fills this module.
#[cfg(feature = "cloudflare")]
pub mod cloudflare;

/// The root image selector of the default Cloudflare sandbox control plane.
pub const CLOUDFLARE_SANDBOX_IMAGE: &str = "sandbox";

use std::pin::Pin;

use futures::Stream;

use crate::shared::error::SandboxResult;
use crate::shared::rpc::messages::{ExecEventMsg, FileChunk};

/// A boxed future that is `Send`.
pub type BoxFuture<'a, T> = Pin<Box<dyn std::future::Future<Output = T> + Send + 'a>>;

/// A stream of byte chunks.
pub type BoxByteStream = Pin<Box<dyn Stream<Item = SandboxResult<Vec<u8>>> + Send>>;

/// A stream of execution events from the slave.
pub type ExecEventStream = Pin<Box<dyn Stream<Item = SandboxResult<ExecEventMsg>> + Send>>;

/// Chunks and the outcome of an accepted background command.
pub type ExecResultStream =
    Pin<Box<dyn Stream<Item = SandboxResult<rpc::messages::ExecResultEvent>> + Send>>;

/// A stream of file chunks from the slave.
pub type FileChunkStream = Pin<Box<dyn Stream<Item = SandboxResult<FileChunk>> + Send>>;

/// Any byte stream that a caller gives to a write call.
///
/// A signature that says `impl ByteStream` accepts any
/// `futures::Stream<Item = SandboxResult<Vec<u8>>> + Send + 'static`.
pub trait ByteStream: Stream<Item = SandboxResult<Vec<u8>>> + Send + 'static {}

impl<T> ByteStream for T where T: Stream<Item = SandboxResult<Vec<u8>>> + Send + 'static {}

/// `Secret` and `extract_bearer_token` from spec 86.
///
/// This crate never defines a second secret type. Later features read the
/// re-export here.
pub use foundation_auth::server_credential::{extract_bearer_token, Secret};
