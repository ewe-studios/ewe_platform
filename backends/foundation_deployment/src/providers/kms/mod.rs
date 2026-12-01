//! Shared types for the key management service (KMS) test-resource providers.
//!
//! WHY: Two platform crates provide a KMS test resource, and their consumers
//! need one definition of the layer and one way to build the test client.
//!
//! WHAT: [`KmsLayer`] selects the emulator or the real account.
//! [`test_client`] builds a provider client over a file state store.
//!
//! HOW: The providers live in `foundation_deployment_aws` and
//! `foundation_deployment_gcp`. This central crate names no cloud.

use foundation_db::core::state::FileStateStore;

use crate::provider_client::ProviderClient;

/// The layer that a KMS deployment targets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KmsLayer {
    /// A local emulator.
    Emulator,
    /// The real cloud account.
    Live,
}

/// A provider client over a file state store under `directory`.
///
/// A consumer's test calls this helper, so it need not name the state store or
/// build an HTTP client. The client records what a deploy made under
/// `directory`, so a later destroy can read it back.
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
