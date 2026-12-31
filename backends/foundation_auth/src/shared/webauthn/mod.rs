//! Pure-Rust Web Authentication (`WebAuthn`) Level 2/3 verifier.
//!
//! WHY: Server and WebAssembly (`wasm32-unknown-unknown`) hosts must verify
//! passkey registration and authentication without OpenSSL.
//!
//! WHAT: Ceremony builders and verifiers for `ES256` and `EdDSA` credentials,
//! typed errors, configuration limits, and CBOR/COSE parsers.
//!
//! HOW: Uses `p256`, `ed25519-compact`, `serde_cbor`, `sha2`, `base64`, and
//! `url`. Reads entropy and wall time only from `foundation_context::Ctx`.
//!
//! Glossary:
//! - Authenticator data (`authData`): Binary structure signed by an authenticator.
//! - Concise Binary Object Representation (CBOR): Compact binary serialization format.
//! - CBOR Object Signing and Encryption (COSE): Key and algorithm encoding standard.
//! - Relying party (RP): Application server that verifies user credentials.
//! - Relying party identifier (RP ID): Domain name scoped to a credential.
//! - User presence (UP): Bit flag proving a user interacted with the authenticator.
//! - User verification (UV): Bit flag proving the authenticator verified the user.
//! - Web Authentication (`WebAuthn`): World Wide Web Consortium (W3C) passkey standard.

pub mod ceremony;
pub mod cose;
pub mod errors;
pub mod types;

pub use ceremony::{
    finish_authentication, finish_registration, start_authentication, start_registration,
};
pub use cose::{
    parse_attestation_object, parse_authenticator_data, parse_cose_public_key, AttestationObject,
    AttestedCredentialData, AuthenticatorData, CoseAlgorithm, CosePublicKey,
};
pub use errors::WebAuthnError;
pub use types::{
    AuthenticationAuthenticatorResponse, AuthenticationOptions, AuthenticationResponse,
    AuthenticatorSelectionCriteria, PendingAuthentication, PendingRegistration,
    PublicKeyCredentialDescriptor, PublicKeyCredentialParameters, PublicKeyCredentialUserEntity,
    RegisteredCredential, RegistrationAuthenticatorResponse, RegistrationOptions,
    RegistrationResponse, RelyingPartyEntity, StoredCredential, VerifiedAssertion, WebAuthnConfig,
    WebAuthnUser,
};
