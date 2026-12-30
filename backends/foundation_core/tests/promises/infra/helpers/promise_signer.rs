//! Deterministic BLAKE3 keyed test signer and verifier for durable promise tests.

#![allow(dead_code)]

use foundation_compact::crypto::{
    ActorPublicKey, ActorSigner, Blake3Hasher, RequestSignature, SignatureVerifier, SigningError,
};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

/// Deterministic test signer backed by BLAKE3 keyed hashing.
#[derive(Clone, Debug)]
pub struct TestActorSigner {
    actor_name: String,
    public_key: ActorPublicKey,
    secret_key: [u8; 32],
}

impl TestActorSigner {
    /// Builds a deterministic signer derived from `actor_name`.
    #[must_use]
    pub fn from_name(actor_name: impl Into<String>) -> Self {
        let actor_name = actor_name.into();
        let secret_key = Blake3Hasher::hash_bytes(format!("test-secret::{actor_name}").as_bytes());
        let public_bytes =
            Blake3Hasher::hash_bytes(format!("test-public::{actor_name}").as_bytes());
        Self {
            actor_name,
            public_key: ActorPublicKey::new(public_bytes.to_vec()),
            secret_key,
        }
    }

    /// Returns the human-readable actor label.
    #[must_use]
    pub fn actor_name(&self) -> &str {
        &self.actor_name
    }

    #[must_use]
    fn secret_key(&self) -> [u8; 32] {
        self.secret_key
    }

    #[must_use]
    fn mac(secret_key: [u8; 32], message: &[u8]) -> [u8; 32] {
        let mut combined = Vec::with_capacity(32 + message.len());
        combined.extend_from_slice(&secret_key);
        combined.extend_from_slice(message);
        Blake3Hasher::hash_bytes(&combined)
    }
}

impl ActorSigner for TestActorSigner {
    fn public_key(&self) -> &ActorPublicKey {
        &self.public_key
    }

    fn sign(&self, message: &[u8]) -> Result<RequestSignature, SigningError> {
        let mac = Self::mac(self.secret_key, message);
        Ok(RequestSignature::new(mac.to_vec()))
    }
}

/// Deterministic test verifier matching [`TestActorSigner`] keys.
#[derive(Clone, Debug, Default)]
pub struct TestSignatureVerifier {
    keys: Arc<Mutex<BTreeMap<Vec<u8>, [u8; 32]>>>,
}

impl TestSignatureVerifier {
    /// Builds an empty test verifier.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers `signer` so requests signed by it pass verification.
    ///
    /// # Panics
    ///
    /// Panics when the internal mutex is poisoned.
    pub fn register(&self, signer: &TestActorSigner) {
        let mut guard = self.keys.lock().expect("verifier lock poisoned");
        guard.insert(signer.public_key().as_bytes().to_vec(), signer.secret_key());
    }
}

impl SignatureVerifier for TestSignatureVerifier {
    fn verify(
        &self,
        public_key: &ActorPublicKey,
        message: &[u8],
        signature: &RequestSignature,
    ) -> Result<(), SigningError> {
        let secret_key = {
            let guard = self.keys.lock().expect("verifier lock poisoned");
            *guard
                .get(public_key.as_bytes())
                .ok_or(SigningError::InvalidKey)?
        };
        let expected = TestActorSigner::mac(secret_key, message);
        if signature.as_bytes() == expected {
            Ok(())
        } else {
            Err(SigningError::InvalidSignature)
        }
    }
}
