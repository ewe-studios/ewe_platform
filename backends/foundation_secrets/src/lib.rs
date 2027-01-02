//! Portable encrypted secret vault, key custody, sealing, and output redaction.
//!
//! `foundation_secrets` compiles on native hosts and WebAssembly (`wasm32`)
//! targets such as Cloudflare Workers. It provides:
//!
//! - Authenticated key sealing ([`sealing`]), Key Encryption Key (KEK) sources
//!   ([`kek`]), remote Key Management Service (KMS) envelope encryption
//!   ([`kms`]), non-extractable `WebCrypto` sealing (behind `wasm-kek`), and
//!   portable key stores ([`keystore`]).
//! - Isolated named secret vaults ([`vault`]) with one dedicated Structured
//!   Query Language (SQL) table per vault, Associated Data (AAD) bound to
//!   vault, scope, name, and version, and crash-resumable KEK rotation
//!   ([`migration`]).
//! - Append-only owner-only audit stream ([`audit_stream`]) and vault-scoped
//!   access policies with empty-allowlist revocation ([`access`]).
//! - Secret-free YAML Ain't Markup Language (YAML) and Tom's Obvious, Minimal
//!   Language (TOML) manifest resolution into zeroizing memory ([`manifest`]),
//!   bounded-memory streaming output redaction ([`redactor`]), and a portable
//!   multi-vault internal Service-Binding dispatcher ([`service`]).

pub mod access;
pub mod audit_stream;
pub mod bag;
#[cfg(all(not(target_family = "wasm"), feature = "cli"))]
pub mod cli;
pub mod error;
pub mod fingerprint;
pub mod kek;
pub mod keystore;
pub mod kms;
pub mod manifest;
pub mod migration;
pub mod redactor;
pub mod sealing;
pub mod service;
pub mod vault;
#[cfg(all(target_family = "wasm", feature = "wasm-kek"))]
pub mod webcrypto;
#[cfg(all(target_family = "wasm", feature = "worker"))]
pub mod worker;

pub use access::{
    hash_token, mint_token, on_scope_deleted_with_audit, remove_scope_with_audit,
    AccessTokenRecord, IssuedToken, MemoryTokenPolicyStore, ScopeAccess, SqlTokenPolicyStore,
    TokenPolicyConfig, TokenPolicyStore, EMPTY_ALLOWLIST_REVOKED_REASON,
};
pub use audit_stream::{
    new_audit_event, AuditReaderRole, AuditStreamConfig, MemoryAuditStream, SecretAuditEvent,
    SecretAuditStream, SqlAuditStream,
};
#[cfg(not(target_family = "wasm"))]
pub use bag::NativeHttpSecretTransport;
pub use bag::{
    SecretBag, SecretBagConfig, SecretBagError, SecretBagSource, SecretBagTransport,
    SecretResolveHttpRequest, SecretResolveHttpResponse,
};
pub use error::SecretsError;
#[cfg(feature = "testing")]
pub use kek::FixedKek;
#[cfg(not(target_family = "wasm"))]
pub use kek::{
    take_kek_variable, EnvironmentVariableKek, PassphrasePromptKek, SecretFileKek,
    SystemdCredentialKek,
};
pub use kek::{KekSource, KekSourceInfo};
pub use keystore::{
    ensure_sealed, CreateOutcome, DbKeyStore, EnvKeyStore, KeyFuture, KeyId, KeyKind, KeyRecord,
    KeyStore, KeyStoreError, KeyStoreInfo, MemoryKeyStore, PublicMaterial, SecretText,
    StoredPrivateKey,
};
#[cfg(feature = "testing")]
pub use kms::FakeKms;
#[cfg(not(target_family = "wasm"))]
pub use kms::{build_backend, AwsKmsBackend, GcpKmsBackend, RemoteKmsKek, VaultTransitBackend};
pub use kms::{
    AwsKmsCredentialSource, EnvelopeSealer, GcpKmsCredentialSource, KmsBackend, KmsConfig,
    SecretRef,
};
#[cfg(not(target_family = "wasm"))]
pub use manifest::{apply_to_command, spawn_command_with_injected_env};
pub use manifest::{
    build_resolve_request_json, parse_resolve_response_json, resolve_env_in_memory,
    resolve_env_in_memory_as_owner, resolve_route_path, EnvironmentManifest, ManifestFormat,
    ResolvedEnv, ResolvedManifestPlan, SecretManifest, SecretRefPath,
};
pub use migration::{MigrationState, MigrationStatus, VaultMigration, VaultMigrationConfig};
pub use redactor::{shannon_entropy, RedactorConfig, StreamingRedactor};
#[cfg(not(target_family = "wasm"))]
pub use sealing::PassphraseSealer;
pub use sealing::{record_aad, Argon2Params, KekSealer, KeySealer, SealFuture, SealedBlob};
pub use service::{SecretsServiceHandler, ServiceResponse};
pub use vault::{
    create_vault_table_sql, record_cursor_key, secret_aad, MemorySecretVaultStore,
    SealedSecretRecord, SecretEntryMeta, SecretName, SecretScope, SecretValue, SecretVault,
    SecretVaultManager, SecretVaultStore, SqlSecretVaultStore, VaultConfig, VaultName, VaultRecord,
    VaultSealerSet, CREATE_SECRETS_TABLES_SQL,
};
