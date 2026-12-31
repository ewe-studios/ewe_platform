//! Typed error definitions for the pure-Rust Web Authentication (`WebAuthn`) verifier.
//!
//! WHY: Callers must handle configuration, replay, encoding, and cryptographic
//! failures distinctly without string matching.
//!
//! WHAT: Defines [`WebAuthnError`] covering every ceremony and parsing failure.
//!
//! HOW: Uses `derive_more::{Display, Error}` with concise messages that never
//! expose raw challenges, signatures, or private credential material.

use derive_more::{Display, Error};

/// Error returned by `WebAuthn` configuration validation, parsing, and verification.
#[derive(Debug, Clone, PartialEq, Eq, Display, Error)]
pub enum WebAuthnError {
    /// Relying party configuration is invalid or incomplete.
    #[display("invalid WebAuthn configuration: {_0}")]
    InvalidConfig(#[error(not(source))] String),

    /// The injected context is missing an entropy source or wall clock.
    #[display("missing injected context dependency: {_0}")]
    MissingContext(#[error(not(source))] String),

    /// The ceremony challenge has expired according to the injected clock.
    #[display("WebAuthn challenge expired")]
    ChallengeExpired,

    /// A base64url-encoded ceremony field could not be decoded.
    #[display("invalid base64url encoding: {_0}")]
    InvalidBase64(#[error(not(source))] String),

    /// The `clientDataJSON` payload is malformed or missing required fields.
    #[display("invalid clientDataJSON: {_0}")]
    InvalidClientData(#[error(not(source))] String),

    /// The returned challenge does not match the pending ceremony challenge.
    #[display("WebAuthn challenge mismatch")]
    ChallengeMismatch,

    /// The `clientDataJSON` origin is not in the configured allow list.
    #[display("origin not allowed: {_0}")]
    OriginMismatch(#[error(not(source))] String),

    /// The assertion or registration came from a cross-origin frame when disallowed.
    #[display("cross-origin WebAuthn ceremony is disallowed")]
    CrossOriginDisallowed,

    /// The `clientDataJSON` ceremony type does not match the expected operation.
    #[display("wrong WebAuthn ceremony type: expected {expected}, got {actual}")]
    WrongCeremonyType {
        /// Expected ceremony type (`"webauthn.create"` or `"webauthn.get"`).
        expected: &'static str,
        /// Ceremony type received from the client.
        actual: String,
    },

    /// The CBOR `attestationObject` could not be decoded or violates structure rules.
    #[display("invalid attestation object: {_0}")]
    InvalidAttestation(#[error(not(source))] String),

    /// The binary `authenticatorData` payload is truncated or malformed.
    #[display("invalid authenticator data: {_0}")]
    InvalidAuthenticatorData(#[error(not(source))] String),

    /// The relying party identifier hash does not match `SHA-256(rp_id)`.
    #[display("relying party ID hash mismatch")]
    RpIdHashMismatch,

    /// The authenticator did not assert the user presence (`UP`) flag.
    #[display("user presence flag is not set")]
    UserNotPresent,

    /// The authenticator did not assert the required user verification (`UV`) flag.
    #[display("user verification flag is not set")]
    UserNotVerified,

    /// Registration `authenticatorData` omitted attested credential data (`AT` flag).
    #[display("attested credential data is missing")]
    MissingAttestedCredentialData,

    /// The COSE key or algorithm identifier is not supported.
    #[display("unsupported COSE algorithm: {_0}")]
    UnsupportedAlgorithm(#[error(not(source))] i128),

    /// The COSE public key structure or curve point is invalid.
    #[display("invalid COSE public key: {_0}")]
    InvalidPublicKey(#[error(not(source))] String),

    /// The response credential identifier does not match the expected identifier.
    #[display("credential ID mismatch")]
    CredentialIdMismatch,

    /// Cryptographic verification of the assertion signature failed.
    #[display("signature verification failed")]
    SignatureVerificationFailed,

    /// The authenticator signature counter did not advance as required.
    #[display("signature counter replay detected: stored {stored}, received {received}")]
    SignCountReplay {
        /// Previously stored signature counter.
        stored: u32,
        /// Signature counter reported by the authenticator.
        received: u32,
    },

    /// A decoded or encoded payload exceeded the configured byte limit.
    #[display("payload too large for {field}: {actual} bytes exceeds max {max} bytes")]
    PayloadTooLarge {
        /// Logical field name that violated its limit.
        field: &'static str,
        /// Observed size in bytes.
        actual: usize,
        /// Configured maximum size in bytes.
        max: usize,
    },
}
