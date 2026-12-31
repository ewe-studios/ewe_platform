//! Actor signing traits, signature types, and 32-byte cryptographic hashers.
//!
//! The signing types and traits carry no cryptographic backend dependency.
//! Feature-gated hashers provide BLAKE3 and Secure Hash Algorithm 256-bit (SHA-256) digests.

use core::error::Error;
use core::fmt;

/// Public key bytes for an actor identity.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ActorPublicKey(Vec<u8>);

impl ActorPublicKey {
    /// Creates an actor public key from raw bytes.
    #[must_use]
    pub fn new(bytes: impl Into<Vec<u8>>) -> Self {
        Self(bytes.into())
    }

    /// Returns the raw public key bytes as a slice.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }

    /// Consumes this key and returns the owned byte vector.
    #[must_use]
    pub fn into_bytes(self) -> Vec<u8> {
        self.0
    }
}

impl fmt::Display for ActorPublicKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for byte in &self.0 {
            write!(f, "{byte:02x}")?;
        }
        Ok(())
    }
}

/// Cryptographic signature bytes attached to a request.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct RequestSignature(Vec<u8>);

impl RequestSignature {
    /// Creates a request signature from raw bytes.
    #[must_use]
    pub fn new(bytes: impl Into<Vec<u8>>) -> Self {
        Self(bytes.into())
    }

    /// Returns the raw signature bytes as a slice.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }

    /// Consumes this signature and returns the owned byte vector.
    #[must_use]
    pub fn into_bytes(self) -> Vec<u8> {
        self.0
    }
}

/// Errors returned by signing and signature verification operations.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SigningError {
    /// The signature does not match the public key and message.
    InvalidSignature,
    /// The public key or signing key is invalid.
    InvalidKey,
    /// The signing backend fails with a reason message.
    SigningFailed(String),
}

impl fmt::Display for SigningError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidSignature => f.write_str("invalid signature"),
            Self::InvalidKey => f.write_str("invalid key"),
            Self::SigningFailed(reason) => write!(f, "signing failed: {reason}"),
        }
    }
}

impl Error for SigningError {}

/// Signs request payloads on behalf of an actor.
pub trait ActorSigner: Send + Sync {
    /// Returns the public key for this signer.
    fn public_key(&self) -> &ActorPublicKey;

    /// Signs a message and returns the request signature.
    ///
    /// # Errors
    ///
    /// Returns [`SigningError`] when signing fails.
    fn sign(&self, message: &[u8]) -> Result<RequestSignature, SigningError>;
}

/// Verifies request signatures against an actor public key.
pub trait SignatureVerifier: Send + Sync {
    /// Verifies that a signature matches a public key and message.
    ///
    /// # Errors
    ///
    /// Returns [`SigningError::InvalidKey`] for a malformed key.
    /// Returns [`SigningError::InvalidSignature`] when verification fails.
    fn verify(
        &self,
        public_key: &ActorPublicKey,
        message: &[u8],
        signature: &RequestSignature,
    ) -> Result<(), SigningError>;
}

/// Computes a 32-byte digest for an input byte slice.
pub trait ByteHasher: Send + Sync {
    /// Returns the 32-byte digest of `input`.
    fn hash(&self, input: &[u8]) -> [u8; 32];
}

/// BLAKE3 32-byte cryptographic hasher.
#[cfg(feature = "crypto-blake3")]
#[derive(Clone, Copy, Debug, Default)]
pub struct Blake3Hasher;

#[cfg(feature = "crypto-blake3")]
impl Blake3Hasher {
    /// Computes the 32-byte BLAKE3 digest of `input`.
    #[must_use]
    pub fn hash_bytes(input: &[u8]) -> [u8; 32] {
        *blake3::hash(input).as_bytes()
    }

    /// Fills `out` with variable-length BLAKE3 extensible-output function (XOF) bytes from `input`.
    pub fn hash_xof(input: &[u8], out: &mut [u8]) {
        blake3::Hasher::new().update(input).finalize_xof().fill(out);
    }
}

#[cfg(feature = "crypto-blake3")]
impl ByteHasher for Blake3Hasher {
    fn hash(&self, input: &[u8]) -> [u8; 32] {
        Self::hash_bytes(input)
    }
}

/// Streaming BLAKE3 32-byte cryptographic hasher.
#[cfg(feature = "crypto-blake3")]
#[derive(Clone, Debug)]
pub struct Blake3StreamHasher {
    inner: blake3::Hasher,
}

#[cfg(feature = "crypto-blake3")]
impl Default for Blake3StreamHasher {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(feature = "crypto-blake3")]
impl Blake3StreamHasher {
    /// Creates a new streaming BLAKE3 hasher.
    #[must_use]
    pub fn new() -> Self {
        Self {
            inner: blake3::Hasher::new(),
        }
    }

    /// Feeds `bytes` into the streaming hasher.
    pub fn update(&mut self, bytes: &[u8]) {
        self.inner.update(bytes);
    }

    /// Finalizes the streaming hasher and returns the 32-byte digest.
    #[must_use]
    pub fn finalize(&self) -> [u8; 32] {
        *self.inner.finalize().as_bytes()
    }
}

/// Secure Hash Algorithm 256-bit (SHA-256) 32-byte cryptographic hasher.
#[cfg(feature = "crypto-sha2")]
#[derive(Clone, Copy, Debug, Default)]
pub struct Sha256Hasher;

#[cfg(feature = "crypto-sha2")]
impl Sha256Hasher {
    /// Computes the 32-byte SHA-256 digest of `input`.
    #[must_use]
    pub fn hash_bytes(input: &[u8]) -> [u8; 32] {
        use sha2::Digest;
        sha2::Sha256::digest(input).into()
    }
}

#[cfg(feature = "crypto-sha2")]
impl ByteHasher for Sha256Hasher {
    fn hash(&self, input: &[u8]) -> [u8; 32] {
        Self::hash_bytes(input)
    }
}

/// Ed25519 [`ActorSigner`] backed by `ed25519-compact`.
#[cfg(feature = "crypto-ed25519")]
#[derive(Clone)]
pub struct Ed25519ActorSigner {
    key_pair: ed25519_compact::KeyPair,
    public_key: ActorPublicKey,
}

#[cfg(feature = "crypto-ed25519")]
impl Ed25519ActorSigner {
    /// Creates an Ed25519 actor signer from a 32-byte seed.
    #[must_use]
    pub fn from_seed(seed: [u8; 32]) -> Self {
        let key_pair = ed25519_compact::KeyPair::from_seed(ed25519_compact::Seed::new(seed));
        let public_key = ActorPublicKey::new(key_pair.pk.as_ref().to_vec());
        Self {
            key_pair,
            public_key,
        }
    }

    /// Creates an Ed25519 actor signer from a caller-supplied entropy source.
    ///
    /// # Errors
    ///
    /// Returns the error produced by `fill`.
    pub fn from_entropy<E>(fill: impl FnOnce(&mut [u8]) -> Result<(), E>) -> Result<Self, E> {
        let mut seed = [0_u8; 32];
        fill(&mut seed)?;
        Ok(Self::from_seed(seed))
    }

    /// Derives a deterministic Ed25519 actor signer from `name`.
    ///
    /// Hashes `"ewe:ed25519:actor:v1:"` and `name` bytes with BLAKE3 to create the seed.
    #[cfg(feature = "crypto-blake3")]
    #[must_use]
    pub fn from_name(name: &str) -> Self {
        const DOMAIN: &[u8] = b"ewe:ed25519:actor:v1:";
        let mut input =
            zeroize::Zeroizing::new(Vec::with_capacity(DOMAIN.len().saturating_add(name.len())));
        input.extend_from_slice(DOMAIN);
        input.extend_from_slice(name.as_bytes());
        Self::from_seed(Blake3Hasher::hash_bytes(&input))
    }

    /// Derives a deterministic Ed25519 actor signer from `name` and `secret`.
    ///
    /// Hashes `"ewe:ed25519:actor-keyed:v1:"`, a 64-bit little-endian `name` length, `name`, and
    /// `secret` with BLAKE3.
    #[cfg(feature = "crypto-blake3")]
    #[must_use]
    pub fn from_name_with_secret(name: &str, secret: &[u8]) -> Self {
        const DOMAIN: &[u8] = b"ewe:ed25519:actor-keyed:v1:";
        let name_bytes = name.as_bytes();
        let name_len = u64::try_from(name_bytes.len()).unwrap_or(u64::MAX);
        let capacity = DOMAIN
            .len()
            .saturating_add(8)
            .saturating_add(name_bytes.len())
            .saturating_add(secret.len());
        let mut input = zeroize::Zeroizing::new(Vec::with_capacity(capacity));
        input.extend_from_slice(DOMAIN);
        input.extend_from_slice(&name_len.to_le_bytes());
        input.extend_from_slice(name_bytes);
        input.extend_from_slice(secret);
        Self::from_seed(Blake3Hasher::hash_bytes(&input))
    }
}

#[cfg(feature = "crypto-ed25519")]
impl fmt::Debug for Ed25519ActorSigner {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Ed25519ActorSigner")
            .field("public_key", &self.public_key)
            .finish_non_exhaustive()
    }
}

#[cfg(feature = "crypto-ed25519")]
impl ActorSigner for Ed25519ActorSigner {
    fn public_key(&self) -> &ActorPublicKey {
        &self.public_key
    }

    fn sign(&self, message: &[u8]) -> Result<RequestSignature, SigningError> {
        let signature = self.key_pair.sk.sign(message, None);
        Ok(RequestSignature::new(signature.as_ref().to_vec()))
    }
}

/// Stateless Ed25519 [`SignatureVerifier`] backed by `ed25519-compact`.
#[cfg(feature = "crypto-ed25519")]
#[derive(Clone, Copy, Debug, Default)]
pub struct Ed25519SignatureVerifier;

#[cfg(feature = "crypto-ed25519")]
impl Ed25519SignatureVerifier {
    /// Creates an [`Ed25519SignatureVerifier`].
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

#[cfg(feature = "crypto-ed25519")]
impl SignatureVerifier for Ed25519SignatureVerifier {
    fn verify(
        &self,
        public_key: &ActorPublicKey,
        message: &[u8],
        signature: &RequestSignature,
    ) -> Result<(), SigningError> {
        let pk = ed25519_compact::PublicKey::from_slice(public_key.as_bytes())
            .map_err(|_| SigningError::InvalidKey)?;
        let sig = ed25519_compact::Signature::from_slice(signature.as_bytes())
            .map_err(|_| SigningError::InvalidSignature)?;
        pk.verify(message, &sig)
            .map_err(|_| SigningError::InvalidSignature)
    }
}
