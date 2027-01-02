//! Cloudflare API v4 client — DNS records, zones, certificates.
//!
//! Hand-written domain logic (`client`, `types`, `dns_ops`).
//! Auto-generated API client functions live in `generated/` (run
//! `cargo run --bin genapi -- generate cloudflare` to regenerate).
//!
//! Workers runtime support (gated: `workers` feature):
//! Durable Objects, WebSocket, Env bindings for crates targeting
//! the Cloudflare Workers platform.

/// Update one application-owned Cloudflare Access policy through an injected client.
#[cfg(feature = "cloudflare_access")]
pub mod personal_policy;

// Native-only: REST API client + generated API functions.
// The workers module uses `worker::Fetch` / `wasm-fetch` instead.
#[cfg(not(target_family = "wasm"))]
pub mod client;
/// The deployment plan and the two deploy adapters (spec 77 feature 08).
#[cfg(not(target_family = "wasm"))]
pub mod deploy;
#[cfg(all(
    not(target_family = "wasm"),
    feature = "cloudflare_shared",
    feature = "cloudflare_zones"
))]
pub mod dns_ops;
#[cfg(not(target_family = "wasm"))]
pub mod generated;
/// Local Miniflare cluster harness for Worker integration tests.
#[cfg(all(feature = "local-harness", not(target_family = "wasm")))]
pub mod local_harness;
#[cfg(not(target_family = "wasm"))]
pub mod types;

#[cfg(all(target_family = "wasm", feature = "workers"))]
pub mod workers;

#[cfg(not(target_family = "wasm"))]
pub use client::CloudflareClient;
#[cfg(all(
    not(target_family = "wasm"),
    feature = "cloudflare_shared",
    feature = "cloudflare_workers"
))]
pub use deploy::GeneratedCloudflareApi;
#[cfg(not(target_family = "wasm"))]
pub use deploy::{
    default_deployer, validate, validate_plans, Binding, CloudflareDeployHost, CloudflareDeployer,
    CommandOutput, CommandRunner, CommandSpec, ContainerDeployment, ContainerImage, DeployError,
    DeploymentApi, DeploymentId, DeploymentOutcome, DeploymentPlan, DeploymentStatus, DoMigration,
    FoundationCloudflareDeployer, ImageBuilder, PreparedWorkerBundle, PreparedWorkerModule,
    Promotion, Route, SecretRef, SecretSource, SecretStore, WorkerDeployment, WorkerModuleKind,
    WranglerCloudflareDeployer,
};
#[cfg(not(target_family = "wasm"))]
pub use types::{
    cf_err, CloudflareApiError, CloudflareError, CloudflareResponse, DnsRecord, DnsRecordInput,
    DnsRecordPatch, DnsRecordType, ResultInfo, Zone, ZoneStatus,
};
