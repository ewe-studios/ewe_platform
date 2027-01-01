//! Error types for the encrypted secret vault, policies, manifests, and service.

use derive_more::{Display, Error};

use crate::keystore::KeyStoreError;

/// Failure modes for secret vault, migration, audit, policy, and manifest calls.
#[derive(Debug, Clone, PartialEq, Eq, Display, Error)]
pub enum SecretsError {
    /// A scope name, secret name, tag, or identifier fails validation.
    #[display("invalid secret identifier: {_0}")]
    InvalidIdentifier(#[error(not(source))] String),

    /// A vault name fails validation.
    #[display("invalid vault name: {_0}")]
    InvalidVaultName(#[error(not(source))] String),

    /// A manifest environment does not define a target vault name.
    #[display("missing vault name: {_0}")]
    MissingVaultName(#[error(not(source))] String),

    /// The requested named vault does not exist.
    #[display("vault not found: {_0}")]
    VaultNotFound(#[error(not(source))] String),

    /// A vault with the same name or table name already exists.
    #[display("vault already exists: {_0}")]
    VaultAlreadyExists(#[error(not(source))] String),

    /// The requested environment conflicts with the vault environment lock.
    #[display(
        "environment mismatch for vault {vault}: locked to {locked_env:?}, requested {requested_env:?}"
    )]
    EnvironmentMismatch {
        /// Target vault name.
        vault: String,
        /// Environment locked on the vault record.
        locked_env: String,
        /// Environment requested by the caller.
        requested_env: String,
    },

    /// The requested secret does not exist in the vault.
    #[display("secret not found: {vault}/{scope}/{name}")]
    NotFound {
        /// Vault that owns the secret.
        vault: String,
        /// Scope that owns the secret.
        scope: String,
        /// Name of the missing secret.
        name: String,
    },

    /// The caller does not supply valid, active authentication credentials.
    #[display("unauthorized: {_0}")]
    Unauthorized(#[error(not(source))] String),

    /// The authenticated caller lacks permission for the requested action, vault, or scope.
    #[display("forbidden: {_0}")]
    Forbidden(#[error(not(source))] String),

    /// A mapped manifest variable refers to a secret that does not exist.
    #[display("missing mapped secret for variable {env_var}: {vault}/{scope}/{name}")]
    MissingMappedSecret {
        /// Target vault name.
        vault: String,
        /// Target environment variable name.
        env_var: String,
        /// Secret scope from the manifest.
        scope: String,
        /// Secret name from the manifest.
        name: String,
    },

    /// A manifest file is malformed or requests an unknown environment.
    #[display("manifest error: {_0}")]
    Manifest(#[error(not(source))] String),

    /// A key-rotation migration fails or receives invalid configuration.
    #[display("migration error: {_0}")]
    Migration(#[error(not(source))] String),

    /// Sealing, opening, or Associated Data (AAD) verification fails.
    #[display("sealing error: {_0}")]
    Seal(#[error(not(source))] String),

    /// The backing storage engine returns an error.
    #[display("storage error: {_0}")]
    Storage(#[error(not(source))] String),

    /// The service receives a malformed request payload or path.
    #[display("invalid request: {_0}")]
    InvalidRequest(#[error(not(source))] String),

    /// Serializing or deserializing a vault record fails.
    #[display("serialization error: {_0}")]
    Serialization(#[error(not(source))] String),

    /// An underlying key store operation fails.
    #[display("key store error: {_0}")]
    KeyStore(KeyStoreError),
}

impl From<KeyStoreError> for SecretsError {
    fn from(value: KeyStoreError) -> Self {
        Self::KeyStore(value)
    }
}
