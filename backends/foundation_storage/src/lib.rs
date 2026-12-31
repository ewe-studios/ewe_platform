//! Storage contracts for a deployment with a verified identity.
//!
//! A service resolves a saved selection before it calls a provider.
//! The provider owns the storage root and opens both handles for one role.
//! Each service keeps its own keys, authorization and deployment sequence.

use core::future::Future;
use foundation_vfs::AsyncVfsFileSystem;

pub mod cas;

/// A repository and virtual filesystem for the same verified deployment.
///
/// Keep the pair intact. Never substitute a global store if either handle fails.
pub trait DeploymentStore {
    /// The service's verified deployment identity.
    type Key: Eq;

    /// The service's typed record store.
    type Repository;

    /// The filesystem restricted to this deployment and provider role.
    type Files: AsyncVfsFileSystem;

    /// Return the binding that the provider verified for both handles.
    fn key(&self) -> &Self::Key;

    /// Borrow the scoped record store.
    fn repository(&self) -> &Self::Repository;

    /// Borrow the scoped filesystem.
    fn files(&self) -> &Self::Files;
}

/// Open paired stores for one service and role.
///
/// Use separate provider instances for the client and the control plane.
/// A local alias or caller-supplied path cannot replace a verified key.
pub trait DeploymentStoreProvider {
    /// The verified key that selects a single deployment.
    type Key: Eq;

    /// The pair whose key matches the requested identity.
    type Store: DeploymentStore<Key = Self::Key>;

    /// A service error that preserves the failed identity or storage check.
    type Error;

    /// Open the pair only after checking both bindings against `key`.
    ///
    /// # Errors
    ///
    /// Reject missing, revoked, ambiguous or mismatched bindings.
    /// Release partially opened handles on failure. Never try another identity.
    fn open(&self, key: Self::Key) -> impl Future<Output = Result<Self::Store, Self::Error>>;
}
