//! Lowercase hexadecimal Secure Hash Algorithm 256-bit (SHA-256) digests.
//!
//! This module computes deterministic digests for public key identifiers and
//! high-entropy bearer token hashes. Never use this module to hash user
//! passwords or passphrases; use Argon2id in [`crate::sealing::PassphraseSealer`].

use sha2::{Digest, Sha256};

/// Compute the Secure Hash Algorithm 256-bit (SHA-256) digest of `bytes`.
#[must_use]
pub fn public_fingerprint(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

/// Compute the lowercase hexadecimal SHA-256 digest of `bytes`.
#[must_use]
pub fn public_fingerprint_hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;

    public_fingerprint(bytes)
        .iter()
        .fold(String::with_capacity(64), |mut out, byte| {
            let _ = write!(out, "{byte:02x}");
            out
        })
}
