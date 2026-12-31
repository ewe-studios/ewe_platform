//! Portable sealed key store traits, records, and backend implementations.
//!
//! Private key records stay encrypted as [`SealedBlob`] values at rest. Every
//! writable store refuses [`StoredPrivateKey::Plaintext`] before persisting.

pub mod db;
pub mod env;
pub mod memory;

pub use db::DbKeyStore;
pub use env::EnvKeyStore;
pub use memory::MemoryKeyStore;

use core::future::Future;
use core::pin::Pin;

use serde::{Deserialize, Serialize};

use crate::fingerprint::public_fingerprint_hex;
use crate::sealing::{record_aad, SealedBlob};

/// Boxed future returned by every [`KeyStore`] method.
pub type KeyFuture<'a, T> = Pin<Box<dyn Future<Output = Result<T, KeyStoreError>> + Send + 'a>>;

/// Validated key store record name: 1 to 64 characters of `[a-z0-9._-]`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct KeyId(String);

impl KeyId {
    /// Record name for the certificate authority (CA) key.
    pub const CA: &'static str = "ca";
    /// Record name for the secret-signing key.
    pub const SECRET_SIGNING: &'static str = "secret-signing";
    /// Record name for the server identity key.
    pub const SERVER_IDENTITY: &'static str = "server-identity";

    /// Validate and build a record name.
    ///
    /// # Errors
    /// Returns [`KeyStoreError::BadId`] when `id` is empty, exceeds 64 bytes,
    /// or contains characters outside `[a-z0-9._-]`.
    pub fn new(id: &str) -> Result<Self, KeyStoreError> {
        let valid = !id.is_empty()
            && id.len() <= 64
            && id.bytes().all(|b| {
                b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'.' | b'_' | b'-')
            });
        if !valid {
            return Err(KeyStoreError::BadId(id.to_string()));
        }
        Ok(Self(id.to_string()))
    }

    /// Borrow the record name as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Build a derived record name by appending `-<suffix>` within the 64-byte cap.
    ///
    /// # Errors
    /// Returns [`KeyStoreError::BadId`] when the derived name contains invalid characters.
    pub fn with_suffix(&self, suffix: &str) -> Result<Self, KeyStoreError> {
        let mut base = self.0.clone();
        base.push('-');
        let room = 64_usize.saturating_sub(base.len());
        base.extend(suffix.chars().take(room));
        Self::new(&base)
    }
}

impl core::fmt::Display for KeyId {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(&self.0)
    }
}

/// Classification of key material held in a [`KeyRecord`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum KeyKind {
    /// Certificate authority (CA) key pair.
    CertificateAuthority,
    /// Secret-signing key pair.
    SecretSigning,
    /// Server Transport Layer Security (TLS) identity key pair.
    ServerIdentity,
}

impl KeyKind {
    /// Return the stable kebab-case identifier for associated data and logs.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::CertificateAuthority => "certificate-authority",
            Self::SecretSigning => "secret-signing",
            Self::ServerIdentity => "server-identity",
        }
    }
}

/// Public portion of a key record.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PublicMaterial {
    /// Algorithm name (`ed25519`, `ecdsa-p256`, or `rsa-pss-sha256`).
    pub algorithm: String,
    /// Unpadded base64url encoding of the public key bytes.
    pub public_key_b64url: String,
    /// Optional Privacy-Enhanced Mail (PEM) certificate for CA or server keys.
    pub cert_pem: Option<String>,
    /// Subject Domain Name System (DNS) names or Internet Protocol (IP) literals.
    pub subject_names: Vec<String>,
}

/// Zeroizing string wrapper whose `Debug` output is always redacted.
#[derive(Clone)]
pub struct SecretText(zeroize::Zeroizing<String>);

impl SecretText {
    /// Wrap secret text so memory clears on drop.
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self(zeroize::Zeroizing::new(text.into()))
    }

    /// Expose the inner secret string slice.
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl core::fmt::Debug for SecretText {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("<redacted>")
    }
}

impl Serialize for SecretText {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for SecretText {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        Ok(Self::new(text))
    }
}

/// Storage protection mode for the private part of a [`KeyRecord`].
#[derive(Clone, Serialize, Deserialize)]
#[serde(tag = "protection", rename_all = "kebab-case")]
pub enum StoredPrivateKey {
    /// Private key encrypted with a key encryption key (KEK).
    Sealed(SealedBlob),
    /// Legacy clear-text PKCS#8 PEM key. Writable stores always refuse this variant.
    Plaintext {
        /// Clear-text key material loaded only for legacy migration.
        pkcs8_pem: SecretText,
    },
    /// Reference to key material held outside this store.
    External {
        /// External binding or variable name.
        reference: String,
    },
    /// Public verify-only record with no private key.
    Absent,
}

/// Stored key record combining public metadata and protected private material.
#[derive(Clone, Serialize, Deserialize)]
pub struct KeyRecord {
    /// Unique record name.
    pub id: KeyId,
    /// Kind of key stored in this record.
    pub kind: KeyKind,
    /// Monotonic revision number starting at 1.
    pub revision: u64,
    /// Creation timestamp in seconds since the UNIX epoch.
    pub created_at_unix: u64,
    /// Optional certificate expiry timestamp in seconds since the UNIX epoch.
    pub not_after_unix: Option<u64>,
    /// Public metadata.
    pub public: PublicMaterial,
    /// Protected private key payload.
    pub private: StoredPrivateKey,
}

impl KeyRecord {
    /// Compute the 16-hex-character key identifier (`kid`) from the public key.
    #[must_use]
    pub fn kid(&self) -> String {
        let digest = public_fingerprint_hex(&self.public_key_bytes());
        digest.chars().take(16).collect()
    }

    /// Decode the base64url public key bytes, returning empty bytes if corrupt.
    #[must_use]
    pub fn public_key_bytes(&self) -> Vec<u8> {
        use base64::Engine as _;
        base64::engine::general_purpose::URL_SAFE_NO_PAD
            .decode(self.public.public_key_b64url.trim())
            .unwrap_or_default()
    }

    /// Build the associated data that authenticates this record's sealed blob.
    #[must_use]
    pub fn aad(&self) -> Vec<u8> {
        record_aad(&self.id, self.kind, self.revision)
    }
}

/// Refuse any attempt to persist a clear-text private key.
///
/// # Errors
/// Returns [`KeyStoreError::PlaintextRefused`] when `record.private` is
/// [`StoredPrivateKey::Plaintext`].
pub fn ensure_sealed(record: &KeyRecord, store: &'static str) -> Result<(), KeyStoreError> {
    match &record.private {
        StoredPrivateKey::Plaintext { .. } => Err(KeyStoreError::PlaintextRefused(store)),
        StoredPrivateKey::Sealed(_)
        | StoredPrivateKey::External { .. }
        | StoredPrivateKey::Absent => Ok(()),
    }
}

/// Outcome of an atomic [`KeyStore::create`] call.
#[allow(clippy::large_enum_variant)]
#[derive(Clone)]
pub enum CreateOutcome {
    /// This writer inserted the record.
    Created,
    /// Another writer inserted the record first; callers adopt the winner.
    AlreadyExists(KeyRecord),
}

impl core::fmt::Debug for CreateOutcome {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Created => f.write_str("Created"),
            Self::AlreadyExists(record) => {
                f.debug_tuple("AlreadyExists").field(&record.id).finish()
            }
        }
    }
}

/// Capabilities reported by a [`KeyStore`] implementation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyStoreInfo {
    /// Store label for diagnostics.
    pub name: &'static str,
    /// True when `create` enforces atomic first-writer-wins semantics.
    pub atomic_create: bool,
    /// True when multiple processes can access the same store concurrently.
    pub shared: bool,
    /// True when the store accepts writes.
    pub writable: bool,
}

/// Backend trait for loading and storing sealed key records.
pub trait KeyStore: Send + Sync + 'static {
    /// Load a record by identifier, or return `None` when absent.
    fn get<'a>(&'a self, id: &'a KeyId) -> KeyFuture<'a, Option<KeyRecord>>;

    /// Insert `record` only when no record with its identifier exists.
    fn create<'a>(&'a self, record: &'a KeyRecord) -> KeyFuture<'a, CreateOutcome>;

    /// Replace an existing record when its stored revision equals `expected_revision`.
    fn replace<'a>(&'a self, record: &'a KeyRecord, expected_revision: u64) -> KeyFuture<'a, ()>;

    /// List every record matching `kind`.
    fn list(&self, kind: KeyKind) -> KeyFuture<'_, Vec<KeyRecord>> {
        let _ = kind;
        Box::pin(async {
            Err(KeyStoreError::Unsupported(
                "the store cannot list records".to_string(),
            ))
        })
    }

    /// Return capability metadata for this store.
    fn info(&self) -> KeyStoreInfo;
}

/// Error modes for key store, KEK source, sealing, and KMS operations.
#[derive(Debug, Clone, PartialEq, Eq, derive_more::Display, derive_more::Error)]
pub enum KeyStoreError {
    /// The record name violates identifier syntax rules.
    #[display("bad key id {_0:?}")]
    BadId(#[error(not(source))] String),
    /// No record exists under the requested name.
    #[display("no key material named {_0}")]
    NotFound(#[error(not(source))] String),
    /// The stored record is malformed and must not be overwritten.
    #[display("the stored record {_0} is corrupt; it is not overwritten")]
    Corrupt(#[error(not(source))] String),
    /// The store rejects all write operations.
    #[display("the store is read-only")]
    ReadOnly,
    /// A shared backend lacks atomic create semantics.
    #[display("this backend cannot create records atomically")]
    NotAtomic,
    /// Optimistic concurrency revision check failed.
    #[display("revision conflict for {_0}")]
    Conflict(#[error(not(source))] String),
    /// Writing a clear-text private key is forbidden.
    #[display("plain-text private keys are not allowed in {_0}")]
    PlaintextRefused(#[error(not(source))] &'static str),
    /// Authenticated encryption or decryption failed.
    #[display("sealing failed: {_0}")]
    Seal(#[error(not(source))] String),
    /// Underlying storage or remote service failed.
    #[display("storage error: {_0}")]
    Storage(#[error(not(source))] String),
    /// This store does not implement the requested operation.
    #[display("unsupported key store operation: {_0}")]
    Unsupported(#[error(not(source))] String),
    /// The configured key encryption key (KEK) is unavailable.
    #[display("the key encryption key (KEK) is unavailable: {_0}")]
    KekUnavailable(#[error(not(source))] String),
    /// Backend configuration is incomplete or invalid.
    #[display("key store configuration error: {_0}")]
    Config(#[error(not(source))] String),
}
