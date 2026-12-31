//! Cryptographic key generation and encryption primitives.
//!
//! Provides a generic `EncryptionKey<N>` backed by vendored entropy
//! (wasm-safe, no getrandom dependency) plus algorithm-specific modules.
//! Sensitive buffers use [`zeroize`] to clear memory on drop.

mod key;
pub mod signing;

#[cfg(feature = "crypto-chacha")]
pub mod chacha;

pub use key::{EncryptionKey, SecureBytes, SecureString};
#[cfg(feature = "crypto-sha2")]
pub use signing::Sha256Hasher;
pub use signing::{
    ActorPublicKey, ActorSigner, ByteHasher, RequestSignature, SignatureVerifier, SigningError,
};
#[cfg(feature = "crypto-blake3")]
pub use signing::{Blake3Hasher, Blake3StreamHasher};
#[cfg(feature = "crypto-ed25519")]
pub use signing::{Ed25519ActorSigner, Ed25519SignatureVerifier};
