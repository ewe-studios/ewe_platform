//! Sealing: encrypt and decrypt secret material with a key encryption key (KEK).
//!
//! Secret material must never sit in a store in clear text. Sealing applies
//! authenticated encryption with associated data (AEAD) under a KEK. The
//! associated data binds each ciphertext to its record identity so a blob
//! cannot move to another record.

use std::future::Future;
use std::pin::Pin;

use base64::Engine as _;
use foundation_compact::crypto::chacha::{open_with, seal_with, ChaChaKey};
use foundation_compact::crypto::SecureBytes;
use foundation_context::env::{EntropySourceExt as _, Env};
use serde::{Deserialize, Serialize};
#[cfg(not(target_family = "wasm"))]
use zeroize::Zeroizing;

use crate::keystore::{KeyId, KeyKind, KeyStoreError};

/// Boxed future that every [`KeySealer`] call returns.
pub type SealFuture<'a, T> = Pin<Box<dyn Future<Output = Result<T, KeyStoreError>> + Send + 'a>>;

const B64: base64::engine::GeneralPurpose = base64::engine::general_purpose::URL_SAFE_NO_PAD;

/// Encrypt and decrypt secret payloads with one key encryption key (KEK).
pub trait KeySealer: Send + Sync + 'static {
    /// Return the identifier of this KEK.
    ///
    /// Each sealed blob stores this identifier so rotation can pick the right
    /// sealer when opening older records.
    fn kek_id(&self) -> &str;

    /// Check whether this sealer can open blobs tagged with `kek_id`.
    fn accepts_kek_id(&self, kek_id: &str) -> bool {
        self.kek_id() == kek_id
    }

    /// Encrypt `plaintext` and authenticate `aad`.
    ///
    /// The AEAD algorithm authenticates `aad` without storing it, so opening
    /// requires the exact same `aad`.
    fn seal<'a>(&'a self, aad: &'a [u8], plaintext: &'a [u8]) -> SealFuture<'a, SealedBlob>;

    /// Decrypt `sealed` and verify `aad`.
    ///
    /// Returns an error if the KEK, the `aad`, or the ciphertext is wrong.
    fn open<'a>(&'a self, aad: &'a [u8], sealed: &'a SealedBlob) -> SealFuture<'a, SecureBytes>;
}

/// Stored representation of an encrypted secret payload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SealedBlob {
    /// Format version (currently 1).
    pub v: u32,
    /// Cipher suite name (`chacha20poly1305`, `argon2id+chacha20poly1305`,
    /// `aes256gcm`, or `kms-envelope+chacha20poly1305`).
    pub alg: String,
    /// Identifier of the KEK that opens this blob.
    pub kek_id: String,
    /// Twelve-byte nonce encoded as unpadded base64url.
    pub nonce_b64url: String,
    /// Ciphertext and authentication tag encoded as unpadded base64url.
    pub ciphertext_b64url: String,
    /// Sixteen-byte Argon2id salt encoded as unpadded base64url when used.
    pub salt_b64url: Option<String>,
    /// Argon2id derivation parameters when used.
    pub argon2: Option<Argon2Params>,
    /// Wrapped data encryption key (DEK) from a key management service (KMS).
    pub wrapped_dek_b64url: Option<String>,
}

impl SealedBlob {
    /// Decode the 12-byte nonce from base64url.
    fn nonce(&self) -> Result<[u8; 12], KeyStoreError> {
        let bytes = B64
            .decode(self.nonce_b64url.trim())
            .map_err(|e| KeyStoreError::Seal(format!("stored nonce is not base64url: {e}")))?;
        bytes
            .try_into()
            .map_err(|_| KeyStoreError::Seal("the stored nonce is not 12 bytes".to_string()))
    }

    /// Decode the ciphertext bytes from base64url.
    fn ciphertext(&self) -> Result<Vec<u8>, KeyStoreError> {
        B64.decode(self.ciphertext_b64url.trim()).map_err(|e| {
            KeyStoreError::Seal(format!("the stored ciphertext is not base64url: {e}"))
        })
    }
}

/// Sealer backed by a 32-byte key encryption key (KEK) in memory.
pub struct KekSealer {
    kek_id: String,
    key: ChaChaKey,
    env: Env,
    accept_relative_file_ids: bool,
}

impl std::fmt::Debug for KekSealer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("KekSealer")
            .field("kek_id", &self.kek_id)
            .finish_non_exhaustive()
    }
}

impl KekSealer {
    /// Build a sealer over a 32-byte key and injected effect environment.
    #[must_use]
    pub fn new(kek_id: impl Into<String>, key: [u8; 32], env: Env) -> Self {
        Self {
            kek_id: kek_id.into(),
            key: ChaChaKey::from_bytes(key),
            env,
            accept_relative_file_ids: false,
        }
    }

    #[cfg(not(target_family = "wasm"))]
    pub(crate) fn with_relative_file_ids(mut self) -> Self {
        self.accept_relative_file_ids = true;
        self
    }

    /// Draw a 12-byte random nonce from the injected entropy source.
    fn nonce(&self) -> Result<[u8; 12], KeyStoreError> {
        self.env
            .entropy()
            .fill_new::<12>()
            .map_err(|e| KeyStoreError::Seal(format!("entropy source: {e}")))
    }
}

impl KeySealer for KekSealer {
    fn kek_id(&self) -> &str {
        &self.kek_id
    }

    fn accepts_kek_id(&self, kek_id: &str) -> bool {
        self.kek_id == kek_id
            || self.accept_relative_file_ids
                && kek_id.strip_prefix("secret-file:").is_some_and(|path| {
                    !path.is_empty() && std::path::Path::new(path).is_relative()
                })
    }

    fn seal<'a>(&'a self, aad: &'a [u8], plaintext: &'a [u8]) -> SealFuture<'a, SealedBlob> {
        Box::pin(async move {
            let nonce = self.nonce()?;
            let sealed =
                seal_with(&self.key, nonce, aad, plaintext).map_err(KeyStoreError::Seal)?;
            Ok(SealedBlob {
                v: 1,
                alg: "chacha20poly1305".to_string(),
                kek_id: self.kek_id.clone(),
                nonce_b64url: B64.encode(nonce),
                ciphertext_b64url: B64.encode(&sealed[12..]),
                salt_b64url: None,
                argon2: None,
                wrapped_dek_b64url: None,
            })
        })
    }

    fn open<'a>(&'a self, aad: &'a [u8], sealed: &'a SealedBlob) -> SealFuture<'a, SecureBytes> {
        Box::pin(async move {
            require_alg(sealed, "chacha20poly1305")?;
            if !self.accepts_kek_id(&sealed.kek_id) {
                return Err(KeyStoreError::Seal(format!(
                    "the blob names KEK {} but this sealer is {}",
                    sealed.kek_id, self.kek_id
                )));
            }
            let nonce = sealed.nonce()?;
            let ciphertext = sealed.ciphertext()?;
            open_with(&self.key, &nonce, aad, &ciphertext).map_err(KeyStoreError::Seal)
        })
    }
}

/// Argon2id key-derivation cost parameters.
///
/// The default matches the Open Worldwide Application Security Project (OWASP)
/// Password Storage Cheat Sheet minimum: 19 MiB memory, 2 passes, and 1 lane.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Argon2Params {
    /// Memory cost in kibibytes.
    pub memory_kib: u32,
    /// Number of iterations.
    pub iterations: u32,
    /// Parallelism count in lanes.
    pub lanes: u32,
}

impl Default for Argon2Params {
    fn default() -> Self {
        Self {
            memory_kib: 19 * 1024,
            iterations: 2,
            lanes: 1,
        }
    }
}

/// Sealer that derives a key encryption key (KEK) from a passphrase via Argon2id.
#[cfg(not(target_family = "wasm"))]
pub struct PassphraseSealer {
    kek_id: String,
    passphrase: Zeroizing<String>,
    params: Argon2Params,
    env: Env,
}

#[cfg(not(target_family = "wasm"))]
impl std::fmt::Debug for PassphraseSealer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PassphraseSealer")
            .field("kek_id", &self.kek_id)
            .finish_non_exhaustive()
    }
}

#[cfg(not(target_family = "wasm"))]
impl PassphraseSealer {
    /// Build a passphrase sealer with explicit Argon2id parameters and entropy.
    #[must_use]
    pub fn new(
        kek_id: impl Into<String>,
        passphrase: Zeroizing<String>,
        params: Argon2Params,
        env: Env,
    ) -> Self {
        Self {
            kek_id: kek_id.into(),
            passphrase,
            params,
            env,
        }
    }

    /// Draw a random 16-byte salt.
    fn salt(&self) -> Result<[u8; 16], KeyStoreError> {
        self.env
            .entropy()
            .fill_new::<16>()
            .map_err(|e| KeyStoreError::Seal(format!("entropy source: {e}")))
    }

    /// Draw a random 12-byte nonce.
    fn nonce(&self) -> Result<[u8; 12], KeyStoreError> {
        self.env
            .entropy()
            .fill_new::<12>()
            .map_err(|e| KeyStoreError::Seal(format!("entropy source: {e}")))
    }
}

#[cfg(not(target_family = "wasm"))]
impl KeySealer for PassphraseSealer {
    fn kek_id(&self) -> &str {
        &self.kek_id
    }

    fn seal<'a>(&'a self, aad: &'a [u8], plaintext: &'a [u8]) -> SealFuture<'a, SealedBlob> {
        Box::pin(async move {
            let salt = self.salt()?;
            let key = derive_key(&self.passphrase, &salt, self.params)?;
            let nonce = self.nonce()?;
            let sealed = seal_with(&key, nonce, aad, plaintext).map_err(KeyStoreError::Seal)?;
            Ok(SealedBlob {
                v: 1,
                alg: "argon2id+chacha20poly1305".to_string(),
                kek_id: self.kek_id.clone(),
                nonce_b64url: B64.encode(nonce),
                ciphertext_b64url: B64.encode(&sealed[12..]),
                salt_b64url: Some(B64.encode(salt)),
                argon2: Some(self.params),
                wrapped_dek_b64url: None,
            })
        })
    }

    fn open<'a>(&'a self, aad: &'a [u8], sealed: &'a SealedBlob) -> SealFuture<'a, SecureBytes> {
        Box::pin(async move {
            require_alg(sealed, "argon2id+chacha20poly1305")?;
            if sealed.kek_id != self.kek_id {
                return Err(KeyStoreError::Seal(format!(
                    "the blob names KEK {} but this sealer is {}",
                    sealed.kek_id, self.kek_id
                )));
            }
            let salt = sealed
                .salt_b64url
                .as_deref()
                .ok_or_else(|| KeyStoreError::Seal("the blob has no Argon2 salt".to_string()))?;
            let salt: [u8; 16] = B64
                .decode(salt.trim())
                .map_err(|e| KeyStoreError::Seal(format!("stored salt is not base64url: {e}")))?
                .try_into()
                .map_err(|_| KeyStoreError::Seal("the stored salt is not 16 bytes".to_string()))?;
            let params = sealed
                .argon2
                .ok_or_else(|| KeyStoreError::Seal("the blob has no Argon2 cost".to_string()))?;
            let key = derive_key(&self.passphrase, &salt, params)?;
            let nonce = sealed.nonce()?;
            let ciphertext = sealed.ciphertext()?;
            open_with(&key, &nonce, aad, &ciphertext).map_err(KeyStoreError::Seal)
        })
    }
}

/// Derive a 32-byte key from `passphrase` and `salt` with Argon2id.
///
/// This function is central processing unit (CPU) and memory heavy, so callers
/// run it only at host startup or during operator commands.
#[cfg(not(target_family = "wasm"))]
fn derive_key(
    passphrase: &str,
    salt: &[u8; 16],
    params: Argon2Params,
) -> Result<ChaChaKey, KeyStoreError> {
    use argon2::{Algorithm, Argon2, Params, Version};

    let params = Params::new(params.memory_kib, params.iterations, params.lanes, Some(32))
        .map_err(|e| KeyStoreError::Seal(format!("Argon2 cost: {e}")))?;
    let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
    let mut key = Zeroizing::new([0u8; 32]);
    argon2
        .hash_password_into(passphrase.as_bytes(), salt, &mut *key)
        .map_err(|e| KeyStoreError::Seal(format!("Argon2id: {e}")))?;
    Ok(ChaChaKey::from_bytes(*key))
}

/// Verify that `sealed` uses format version 1 and the expected algorithm.
fn require_alg(sealed: &SealedBlob, alg: &str) -> Result<(), KeyStoreError> {
    if sealed.alg != alg {
        return Err(KeyStoreError::Seal(format!(
            "this sealer opens {alg} blobs, not {}",
            sealed.alg
        )));
    }
    if sealed.v != 1 {
        return Err(KeyStoreError::Seal(format!(
            "unknown sealed blob version {}",
            sealed.v
        )));
    }
    Ok(())
}

/// Build the associated data for one key store record.
///
/// The associated data binds a sealed blob to its record ID, kind, and
/// revision.
#[must_use]
pub fn record_aad(id: &KeyId, kind: KeyKind, revision: u64) -> Vec<u8> {
    let mut aad = b"ewe.keystore.v1\0".to_vec();
    aad.extend_from_slice(id.as_str().as_bytes());
    aad.push(0);
    aad.extend_from_slice(kind.as_str().as_bytes());
    aad.push(0);
    aad.extend_from_slice(&revision.to_be_bytes());
    aad
}
