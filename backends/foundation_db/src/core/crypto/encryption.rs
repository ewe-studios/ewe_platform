//! ChaCha20-Poly1305 encryption — delegates to `foundation_compact::crypto::chacha`.

use foundation_context::Ctx;

use crate::core::errors::{StorageError, StorageResult};

pub use foundation_compact::crypto::chacha::ChaChaKey as EncryptionKey;
pub use foundation_compact::crypto::{SecureBytes, SecureString};

/// Encrypt data using ChaCha20-Poly1305.
///
/// The nonce comes from the entropy source of `ctx`.
///
/// Returns: `nonce (12 bytes) || ciphertext || tag (16 bytes)`.
///
/// # Errors
///
/// Returns `StorageError::Encryption` on cipher or entropy failure.
pub fn encrypt(key: &EncryptionKey, plaintext: &[u8], ctx: &Ctx) -> StorageResult<Vec<u8>> {
    let env = ctx
        .require_env()
        .map_err(|e| StorageError::Encryption(e.to_string()))?;
    let mut nonce = [0u8; 12];
    env.entropy()
        .fill(&mut nonce)
        .map_err(|e| StorageError::Encryption(e.to_string()))?;
    foundation_compact::crypto::chacha::encrypt_with_nonce(key, nonce, plaintext)
        .map_err(StorageError::Encryption)
}

/// Decrypt data produced by [`encrypt`].
///
/// Returns [`SecureBytes`] — the plaintext is zeroed when dropped.
///
/// # Errors
///
/// Returns `StorageError::Encryption` if data is too short, key is wrong,
/// or data was tampered with.
pub fn decrypt(key: &EncryptionKey, encrypted: &[u8]) -> StorageResult<SecureBytes> {
    foundation_compact::crypto::chacha::decrypt(key, encrypted).map_err(StorageError::Encryption)
}
