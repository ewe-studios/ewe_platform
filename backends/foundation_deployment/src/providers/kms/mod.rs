//! Key management service (KMS) test-resource deployments (spec 92 feature 13).
//!
//! WHY: The Amazon Web Services (AWS) and Google Cloud Platform (GCP) KMS
//! backends need a repeatable proof. A test must not start an emulator, make a
//! key or remove a key by hand.
//!
//! WHAT: [`AwsKmsDeployment`] and [`GcpKmsDeployment`] implement
//! [`Deployable`](crate::traits::Deployable). `deploy` starts moto or localgcp
//! (the emulator layer) or reaches the real account (the live layer), makes two
//! keys and returns a typed deployment. `destroy` removes the keys and the
//! service again.
//!
//! HOW: The service lifecycle and the key lifecycle live here, in the
//! deployment crate. A test only consumes the typed deployment.
//!
//! The module is native only: it runs processes and reads the file system.

#[cfg(not(target_family = "wasm"))]
use foundation_db::core::state::FileStateStore;

#[cfg(not(target_family = "wasm"))]
use crate::provider_client::ProviderClient;

#[cfg(not(target_family = "wasm"))]
mod amazon;
#[cfg(not(target_family = "wasm"))]
mod google;
#[cfg(not(target_family = "wasm"))]
mod util;

#[cfg(not(target_family = "wasm"))]
pub use amazon::{AwsKmsDeployment, AwsKmsTestResource};
#[cfg(not(target_family = "wasm"))]
pub use google::{GcpKmsDeployment, GcpKmsTestResource};

/// A provider client over a file state store under `directory`.
///
/// A consumer's test calls this helper, so it need not name the state store or
/// build an HTTP client. The client records what a deploy made under
/// `directory`, so a later destroy can read it back.
#[cfg(not(target_family = "wasm"))]
#[must_use]
pub fn test_client(directory: &std::path::Path) -> ProviderClient<FileStateStore> {
    let store = FileStateStore::with_root(directory.join("kms-state"));
    ProviderClient::with_client(
        foundation_netio::HttpClientBuilder::new().build(),
        "foundation-deployment-kms-tests",
        "test",
        store,
        foundation_context::Ctx::host(),
    )
}

/// The layer that a KMS deployment targets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KmsLayer {
    /// A local emulator: moto for AWS, localgcp for GCP.
    Emulator,
    /// The real cloud account.
    Live,
}
