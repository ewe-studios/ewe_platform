//! The key store: load and keep key material in any backend.
//!
//! Generic sealing, key encryption key (KEK) sources, key management service
//! (KMS) envelope encryption, `WebCrypto` sealing, and portable key stores live
//! in `foundation_secrets` and are re-exported here without breaking existing
//! callers. Auth-specific key material loading, file-system legacy migration,
//! and passphrase-source bindings stay in this module.

#[cfg(not(target_family = "wasm"))]
pub mod fs;
pub mod material;
#[cfg(not(target_family = "wasm"))]
pub mod migrate;

pub use foundation_secrets::kek;
pub use foundation_secrets::keystore::db;
pub use foundation_secrets::keystore::env;
pub use foundation_secrets::keystore::memory;
pub use foundation_secrets::kms;
pub use foundation_secrets::sealing;
#[cfg(all(target_family = "wasm", feature = "wasm-kek"))]
pub use foundation_secrets::webcrypto;

#[cfg(not(target_family = "wasm"))]
pub use fs::FsKeyStore;
#[cfg(feature = "testing")]
pub use kek::FixedKek;
#[cfg(not(target_family = "wasm"))]
pub use kek::{
    take_kek_variable, EnvironmentVariableKek, PassphrasePromptKek, SecretFileKek,
    SystemdCredentialKek,
};
pub use kek::{KekSource, KekSourceInfo};
#[cfg(feature = "testing")]
pub use kms::FakeKms;
#[cfg(not(target_family = "wasm"))]
pub use kms::{build_backend, AwsKmsBackend, GcpKmsBackend, RemoteKmsKek, VaultTransitBackend};
pub use kms::{
    AwsKmsCredentialSource, EnvelopeSealer, GcpKmsCredentialSource, KmsBackend, KmsConfig,
    SecretRef,
};
pub use material::{KeyMaterial, KeyProtection};
#[cfg(not(target_family = "wasm"))]
pub use migrate::{migrate_legacy_keys, MigrationReport};
#[cfg(not(target_family = "wasm"))]
pub use sealing::PassphraseSealer;
pub use sealing::{record_aad, Argon2Params, KekSealer, KeySealer, SealFuture, SealedBlob};

pub use foundation_secrets::keystore::{
    ensure_sealed, CreateOutcome, DbKeyStore, EnvKeyStore, KeyFuture, KeyId, KeyKind, KeyRecord,
    KeyStore, KeyStoreError, KeyStoreInfo, MemoryKeyStore, PublicMaterial, SecretText,
    StoredPrivateKey,
};

#[cfg(not(target_family = "wasm"))]
use zeroize::Zeroizing;

/// Prompt the operator terminal for the passphrase of an encrypted key file.
#[cfg(not(target_family = "wasm"))]
impl crate::keys::PassphraseSource for PassphrasePromptKek {
    fn passphrase(&self) -> Result<Zeroizing<String>, crate::keys::KeyLoadError> {
        use crate::keys::KeyLoadError;
        use std::io::IsTerminal as _;
        if !std::io::stdin().is_terminal() {
            return Err(KeyLoadError::PassphraseUnavailable(
                "standard input is not a terminal".to_string(),
            ));
        }
        rpassword::prompt_password("agent-rpc key passphrase: ")
            .map(Zeroizing::new)
            .map_err(|e| {
                KeyLoadError::PassphraseUnavailable(format!("reading the passphrase: {e}"))
            })
    }
}

/// Read the passphrase of an encrypted key file from an explicitly allowed
/// environment variable without clearing it.
#[cfg(not(target_family = "wasm"))]
impl crate::keys::PassphraseSource for EnvironmentVariableKek {
    fn passphrase(&self) -> Result<Zeroizing<String>, crate::keys::KeyLoadError> {
        use crate::keys::KeyLoadError;
        if !self.allow_environment_variable {
            return Err(KeyLoadError::PassphraseUnavailable(format!(
                "environment variable {} needs allow_environment_variable = true",
                self.name
            )));
        }
        std::env::var(&self.name).map(Zeroizing::new).map_err(|_| {
            KeyLoadError::PassphraseUnavailable(format!(
                "environment variable {} is not set",
                self.name
            ))
        })
    }
}
