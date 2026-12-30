//! Pure-Rust CBOR, COSE key, and `authenticatorData` parsing for `WebAuthn`.
//!
//! WHY: `WebAuthn` attestation objects and public keys use Concise Binary
//! Object Representation (CBOR) and CBOR Object Signing and Encryption (COSE),
//! which must parse safely without OpenSSL on native and WebAssembly targets.
//!
//! WHAT: Parses `attestationObject`, `authenticatorData`, and `ES256`/`EdDSA`
//! COSE public keys, and verifies assertion signatures.
//!
//! HOW: Uses `serde_cbor::Deserializer::from_slice` so trailing extension maps
//! after a COSE key never fail parsing, and validates keys with `p256` and
//! `ed25519-compact`.

use std::collections::BTreeMap;

use derive_more::Display;
use p256::ecdsa::signature::Verifier as _;
use p256::ecdsa::{Signature as P256Signature, VerifyingKey as P256VerifyingKey};
use serde::{Deserialize, Serialize};
use serde_cbor::{Deserializer, Value};
use sha2::{Digest, Sha256};

use crate::shared::webauthn::errors::WebAuthnError;

/// Authenticator data header length: 32-byte hash + 1-byte flags + 4-byte counter.
const AUTH_DATA_HEADER_LEN: usize = 37;
/// Length of an Authenticator Attestation Globally Unique Identifier (AAGUID).
const AAGUID_LEN: usize = 16;
/// Length of an uncompressed P-256 coordinate (`x` or `y`) in bytes.
const P256_COORD_LEN: usize = 32;
/// Length of an Ed25519 public key (`x`) in bytes.
const ED25519_KEY_LEN: usize = 32;
/// COSE key parameter labels defined in RFC 9052 and RFC 9053.
const COSE_LABEL_KTY: i128 = 1;
const COSE_LABEL_ALG: i128 = 3;
const COSE_LABEL_CRV: i128 = -1;
const COSE_LABEL_X: i128 = -2;
const COSE_LABEL_Y: i128 = -3;
/// COSE key types and curve identifiers.
const COSE_KTY_OKP: i128 = 1;
const COSE_KTY_EC2: i128 = 2;
const COSE_CRV_P256: i128 = 1;
const COSE_CRV_ED25519: i128 = 6;
/// COSE algorithm identifiers.
const COSE_ALG_ES256: i64 = -7;
const COSE_ALG_EDDSA: i64 = -8;

/// Authenticator data flag bit: user present (`UP`).
pub const FLAG_USER_PRESENT: u8 = 0x01;
/// Authenticator data flag bit: user verified (`UV`).
pub const FLAG_USER_VERIFIED: u8 = 0x04;
/// Authenticator data flag bit: backup eligible (`BE`).
pub const FLAG_BACKUP_ELIGIBLE: u8 = 0x08;
/// Authenticator data flag bit: backup state (`BS`).
pub const FLAG_BACKUP_STATE: u8 = 0x10;
/// Authenticator data flag bit: attested credential data included (`AT`).
pub const FLAG_ATTESTED_CREDENTIAL_DATA: u8 = 0x40;
/// Authenticator data flag bit: extension data included (`ED`).
pub const FLAG_EXTENSIONS_INCLUDED: u8 = 0x80;

/// Supported COSE signature algorithms.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Display)]
pub enum CoseAlgorithm {
    /// ECDSA over NIST P-256 with SHA-256 (`alg = -7`).
    #[display("ES256")]
    Es256,
    /// `EdDSA` over Curve25519 (`Ed25519`, `alg = -8`).
    #[display("EdDSA")]
    EdDsa,
}

impl CoseAlgorithm {
    /// Returns the registered COSE numeric algorithm identifier.
    #[must_use]
    pub const fn cose_id(self) -> i64 {
        match self {
            Self::Es256 => COSE_ALG_ES256,
            Self::EdDsa => COSE_ALG_EDDSA,
        }
    }

    /// Converts a COSE numeric algorithm identifier into [`CoseAlgorithm`].
    ///
    /// # Errors
    ///
    /// Returns [`WebAuthnError::UnsupportedAlgorithm`] for any identifier other
    /// than `-7` (`ES256`) or `-8` (`EdDSA`).
    pub fn from_cose_id(id: i128) -> Result<Self, WebAuthnError> {
        match id {
            x if x == i128::from(COSE_ALG_ES256) => Ok(Self::Es256),
            x if x == i128::from(COSE_ALG_EDDSA) => Ok(Self::EdDsa),
            other => Err(WebAuthnError::UnsupportedAlgorithm(other)),
        }
    }
}

/// Validated pure-Rust COSE public key.
#[derive(Debug, Clone)]
pub enum CosePublicKey {
    /// NIST P-256 ECDSA verifying key.
    Es256(P256VerifyingKey),
    /// Ed25519 verifying key.
    EdDsa(ed25519_compact::PublicKey),
}

impl CosePublicKey {
    /// Returns the COSE algorithm matching this key.
    #[must_use]
    pub const fn algorithm(&self) -> CoseAlgorithm {
        match self {
            Self::Es256(_) => CoseAlgorithm::Es256,
            Self::EdDsa(_) => CoseAlgorithm::EdDsa,
        }
    }

    /// Verifies a `WebAuthn` signature over `signed_data`.
    ///
    /// WHY: Assertion verification binds the authenticator data and client data
    /// hash to the registered credential key.
    ///
    /// WHAT: Checks an `ES256` or `EdDSA` signature against `signed_data`.
    ///
    /// HOW: For `ES256`, parses ASN.1 DER first per the `WebAuthn`
    /// specification and falls back to raw 64-byte `r || s`. For `EdDSA`,
    /// verifies the 64-byte Ed25519 signature directly.
    ///
    /// # Errors
    ///
    /// Returns [`WebAuthnError::SignatureVerificationFailed`] if decoding or
    /// cryptographic verification fails.
    ///
    /// # Panics
    ///
    /// Never panics.
    pub fn verify(&self, signed_data: &[u8], signature: &[u8]) -> Result<(), WebAuthnError> {
        match self {
            Self::Es256(key) => {
                let parsed = P256Signature::from_der(signature)
                    .or_else(|_| P256Signature::from_slice(signature))
                    .map_err(|_| WebAuthnError::SignatureVerificationFailed)?;
                key.verify(signed_data, &parsed)
                    .map_err(|_| WebAuthnError::SignatureVerificationFailed)
            }
            Self::EdDsa(key) => {
                let parsed = ed25519_compact::Signature::from_slice(signature)
                    .map_err(|_| WebAuthnError::SignatureVerificationFailed)?;
                key.verify(signed_data, &parsed)
                    .map_err(|_| WebAuthnError::SignatureVerificationFailed)
            }
        }
    }
}

/// Decoded CBOR `attestationObject` payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttestationObject {
    /// Attestation statement format identifier (for example, `"none"` or `"packed"`).
    pub fmt: String,
    /// Raw `authData` byte string extracted from the attestation map.
    pub auth_data: Vec<u8>,
}

/// Parsed attested credential data from registration `authenticatorData`.
#[derive(Debug, Clone)]
pub struct AttestedCredentialData {
    /// 16-byte Authenticator Attestation Globally Unique Identifier (AAGUID).
    pub aaguid: [u8; AAGUID_LEN],
    /// Raw credential identifier bytes.
    pub credential_id: Vec<u8>,
    /// Exact CBOR-encoded bytes of the COSE public key.
    pub public_key_cose: Vec<u8>,
    /// Validated public key.
    pub public_key: CosePublicKey,
}

/// Parsed `authenticatorData` structure.
#[derive(Debug, Clone)]
pub struct AuthenticatorData {
    /// SHA-256 hash of the relying party identifier.
    pub rp_id_hash: [u8; 32],
    /// Authenticator flag byte.
    pub flags: u8,
    /// Big-endian 32-bit signature counter.
    pub sign_count: u32,
    /// Present when attested credential data was parsed from registration data.
    pub attested_credential_data: Option<AttestedCredentialData>,
}

impl AuthenticatorData {
    /// Returns `true` when the user presence (`UP`) bit is set.
    #[must_use]
    pub const fn user_present(&self) -> bool {
        (self.flags & FLAG_USER_PRESENT) != 0
    }

    /// Returns `true` when the user verification (`UV`) bit is set.
    #[must_use]
    pub const fn user_verified(&self) -> bool {
        (self.flags & FLAG_USER_VERIFIED) != 0
    }

    /// Returns `true` when the backup eligible (`BE`) bit is set.
    #[must_use]
    pub const fn backup_eligible(&self) -> bool {
        (self.flags & FLAG_BACKUP_ELIGIBLE) != 0
    }

    /// Returns `true` when the backup state (`BS`) bit is set.
    #[must_use]
    pub const fn backup_state(&self) -> bool {
        (self.flags & FLAG_BACKUP_STATE) != 0
    }

    /// Returns `true` when the attested credential data (`AT`) bit is set.
    #[must_use]
    pub const fn attested_credential_data_included(&self) -> bool {
        (self.flags & FLAG_ATTESTED_CREDENTIAL_DATA) != 0
    }

    /// Returns `true` when the extensions (`ED`) bit is set.
    #[must_use]
    pub const fn extensions_included(&self) -> bool {
        (self.flags & FLAG_EXTENSIONS_INCLUDED) != 0
    }
}

/// Computes the SHA-256 digest of `data` as a 32-byte array.
#[must_use]
pub(crate) fn sha256(data: &[u8]) -> [u8; 32] {
    let digest = Sha256::digest(data);
    let mut out = [0u8; 32];
    out.copy_from_slice(&digest);
    out
}

/// Parses a CBOR `attestationObject` map without assuming key order.
///
/// WHY: Browsers return `attestationObject` as a CBOR map containing `fmt`,
/// `authData`, and `attStmt` in any map order.
///
/// WHAT: Decodes and validates those three required entries and returns
/// [`AttestationObject`].
///
/// HOW: Decodes with `serde_cbor::from_slice` so trailing bytes after the map
/// are rejected, then validates each entry's CBOR type.
///
/// # Errors
///
/// Returns [`WebAuthnError::InvalidAttestation`] if CBOR decoding fails, the
/// root value is not a map, or a required entry is missing or has the wrong type.
///
/// # Panics
///
/// Never panics.
pub fn parse_attestation_object(bytes: &[u8]) -> Result<AttestationObject, WebAuthnError> {
    let value: Value = serde_cbor::from_slice(bytes).map_err(|error| {
        WebAuthnError::InvalidAttestation(format!("CBOR decode failed: {error}"))
    })?;
    let Value::Map(map) = value else {
        return Err(WebAuthnError::InvalidAttestation(
            "attestationObject must be a CBOR map".to_string(),
        ));
    };

    let fmt = match map.get(&Value::Text("fmt".to_string())) {
        Some(Value::Text(value)) if !value.is_empty() => value.clone(),
        _ => {
            return Err(WebAuthnError::InvalidAttestation(
                "missing or invalid fmt field".to_string(),
            ));
        }
    };

    let auth_data = match map.get(&Value::Text("authData".to_string())) {
        Some(Value::Bytes(value)) => value.clone(),
        _ => {
            return Err(WebAuthnError::InvalidAttestation(
                "missing or invalid authData field".to_string(),
            ));
        }
    };

    if !matches!(
        map.get(&Value::Text("attStmt".to_string())),
        Some(Value::Map(_))
    ) {
        return Err(WebAuthnError::InvalidAttestation(
            "missing or invalid attStmt field".to_string(),
        ));
    }

    Ok(AttestationObject { fmt, auth_data })
}

/// Parses binary `authenticatorData` and optional attested credential data.
///
/// WHY: Both registration and authentication verify the relying party hash,
/// flags, and signature counter; registration also extracts the COSE key.
///
/// WHAT: Decodes the 37-byte header and, when `parse_attested` is `true`,
/// decodes the attested credential data and optional trailing CBOR extensions.
///
/// HOW: Reads the COSE key with `serde_cbor::Deserializer::from_slice` so
/// trailing extension bytes when `ED` is set do not fail key decoding.
///
/// # Errors
///
/// Returns [`WebAuthnError::InvalidAuthenticatorData`],
/// [`WebAuthnError::MissingAttestedCredentialData`],
/// [`WebAuthnError::PayloadTooLarge`], [`WebAuthnError::UnsupportedAlgorithm`],
/// or [`WebAuthnError::InvalidPublicKey`].
///
/// # Panics
///
/// Never panics.
pub fn parse_authenticator_data(
    bytes: &[u8],
    parse_attested: bool,
    max_credential_id_bytes: usize,
) -> Result<AuthenticatorData, WebAuthnError> {
    if bytes.len() < AUTH_DATA_HEADER_LEN {
        return Err(WebAuthnError::InvalidAuthenticatorData(format!(
            "expected at least {AUTH_DATA_HEADER_LEN} bytes, got {}",
            bytes.len()
        )));
    }

    let mut rp_id_hash = [0u8; 32];
    rp_id_hash.copy_from_slice(&bytes[0..32]);
    let flags = bytes[32];
    let sign_count = u32::from_be_bytes([bytes[33], bytes[34], bytes[35], bytes[36]]);
    let remainder = &bytes[AUTH_DATA_HEADER_LEN..];

    let at_flag = (flags & FLAG_ATTESTED_CREDENTIAL_DATA) != 0;
    let ed_flag = (flags & FLAG_EXTENSIONS_INCLUDED) != 0;

    let attested_credential_data = if parse_attested {
        if !at_flag {
            return Err(WebAuthnError::MissingAttestedCredentialData);
        }
        let (attested, trailing) =
            parse_attested_credential_data(remainder, max_credential_id_bytes)?;
        validate_trailing_extensions(trailing, ed_flag)?;
        Some(attested)
    } else {
        if !at_flag {
            validate_trailing_extensions(remainder, ed_flag)?;
        }
        None
    };

    Ok(AuthenticatorData {
        rp_id_hash,
        flags,
        sign_count,
        attested_credential_data,
    })
}

/// Parses the attested credential block starting immediately after byte 36.
fn parse_attested_credential_data(
    bytes: &[u8],
    max_credential_id_bytes: usize,
) -> Result<(AttestedCredentialData, &[u8]), WebAuthnError> {
    let min_prefix = AAGUID_LEN + 2;
    if bytes.len() < min_prefix {
        return Err(WebAuthnError::InvalidAuthenticatorData(
            "attested credential data is truncated before credentialIdLength".to_string(),
        ));
    }

    let mut aaguid = [0u8; AAGUID_LEN];
    aaguid.copy_from_slice(&bytes[0..AAGUID_LEN]);
    let cred_id_len = usize::from(u16::from_be_bytes([
        bytes[AAGUID_LEN],
        bytes[AAGUID_LEN + 1],
    ]));
    if cred_id_len == 0 {
        return Err(WebAuthnError::InvalidAuthenticatorData(
            "credentialIdLength must be greater than zero".to_string(),
        ));
    }
    if cred_id_len > max_credential_id_bytes {
        return Err(WebAuthnError::PayloadTooLarge {
            field: "credential_id",
            actual: cred_id_len,
            max: max_credential_id_bytes,
        });
    }

    let cred_id_end = min_prefix + cred_id_len;
    if bytes.len() < cred_id_end {
        return Err(WebAuthnError::InvalidAuthenticatorData(
            "attested credential data is truncated inside credentialId".to_string(),
        ));
    }
    let credential_id = bytes[min_prefix..cred_id_end].to_vec();

    let key_and_extensions = &bytes[cred_id_end..];
    if key_and_extensions.is_empty() {
        return Err(WebAuthnError::InvalidPublicKey(
            "missing COSE public key bytes".to_string(),
        ));
    }

    let mut deserializer = Deserializer::from_slice(key_and_extensions);
    let key_value = Value::deserialize(&mut deserializer).map_err(|error| {
        WebAuthnError::InvalidPublicKey(format!("COSE CBOR decode failed: {error}"))
    })?;
    let consumed = deserializer.byte_offset();
    let public_key = cose_value_to_public_key(&key_value)?;
    let public_key_cose = key_and_extensions[..consumed].to_vec();
    let trailing = &key_and_extensions[consumed..];

    Ok((
        AttestedCredentialData {
            aaguid,
            credential_id,
            public_key_cose,
            public_key,
        },
        trailing,
    ))
}

/// Checks trailing bytes according to the authenticator extension (`ED`) flag.
fn validate_trailing_extensions(trailing: &[u8], ed_flag: bool) -> Result<(), WebAuthnError> {
    if !ed_flag {
        if trailing.is_empty() {
            return Ok(());
        }
        return Err(WebAuthnError::InvalidAuthenticatorData(
            "unexpected trailing bytes without ED flag".to_string(),
        ));
    }

    if trailing.is_empty() {
        return Err(WebAuthnError::InvalidAuthenticatorData(
            "ED flag is set but extension bytes are empty".to_string(),
        ));
    }
    let ext_value: Value = serde_cbor::from_slice(trailing).map_err(|error| {
        WebAuthnError::InvalidAuthenticatorData(format!("invalid extension CBOR: {error}"))
    })?;
    if !matches!(ext_value, Value::Map(_)) {
        return Err(WebAuthnError::InvalidAuthenticatorData(
            "extension data must be a CBOR map".to_string(),
        ));
    }
    Ok(())
}

/// Parses and validates a standalone CBOR-encoded COSE public key.
///
/// WHY: Authentication loads stored COSE key bytes and must re-validate the
/// key before checking the assertion signature.
///
/// WHAT: Decodes a CBOR map into a [`CosePublicKey`] supporting `ES256` and
/// `EdDSA`.
///
/// HOW: Uses `serde_cbor::from_slice` so trailing garbage is rejected, then
/// validates curve coordinates with `p256` or `ed25519-compact`.
///
/// # Errors
///
/// Returns [`WebAuthnError::UnsupportedAlgorithm`] or
/// [`WebAuthnError::InvalidPublicKey`].
///
/// # Panics
///
/// Never panics.
pub fn parse_cose_public_key(bytes: &[u8]) -> Result<CosePublicKey, WebAuthnError> {
    let value: Value = serde_cbor::from_slice(bytes).map_err(|error| {
        WebAuthnError::InvalidPublicKey(format!("COSE CBOR decode failed: {error}"))
    })?;
    cose_value_to_public_key(&value)
}

/// Converts a decoded CBOR [`Value`] into a validated [`CosePublicKey`].
fn cose_value_to_public_key(value: &Value) -> Result<CosePublicKey, WebAuthnError> {
    let Value::Map(map) = value else {
        return Err(WebAuthnError::InvalidPublicKey(
            "COSE key must be a CBOR map".to_string(),
        ));
    };

    let alg = require_int(map, COSE_LABEL_ALG, "alg")?;
    let algorithm = CoseAlgorithm::from_cose_id(alg)?;
    let kty = require_int(map, COSE_LABEL_KTY, "kty")?;
    let crv = require_int(map, COSE_LABEL_CRV, "crv")?;

    match algorithm {
        CoseAlgorithm::Es256 => parse_es256_key(map, kty, crv),
        CoseAlgorithm::EdDsa => parse_eddsa_key(map, kty, crv),
    }
}

/// Validates and builds an `ES256` (`EC2`, P-256) verifying key.
fn parse_es256_key(
    map: &BTreeMap<Value, Value>,
    kty: i128,
    crv: i128,
) -> Result<CosePublicKey, WebAuthnError> {
    if kty != COSE_KTY_EC2 || crv != COSE_CRV_P256 {
        return Err(WebAuthnError::InvalidPublicKey(
            "ES256 key requires kty=2 (EC2) and crv=1 (P-256)".to_string(),
        ));
    }
    let x = require_bytes(map, COSE_LABEL_X, "x")?;
    let y = require_bytes(map, COSE_LABEL_Y, "y")?;
    if x.len() != P256_COORD_LEN || y.len() != P256_COORD_LEN {
        return Err(WebAuthnError::InvalidPublicKey(
            "ES256 coordinates x and y must each be 32 bytes".to_string(),
        ));
    }

    let mut sec1 = [0u8; 1 + P256_COORD_LEN + P256_COORD_LEN];
    sec1[0] = 0x04;
    sec1[1..=P256_COORD_LEN].copy_from_slice(x);
    sec1[(1 + P256_COORD_LEN)..].copy_from_slice(y);
    let key = P256VerifyingKey::from_sec1_bytes(&sec1).map_err(|error| {
        WebAuthnError::InvalidPublicKey(format!("invalid P-256 curve point: {error}"))
    })?;
    Ok(CosePublicKey::Es256(key))
}

/// Validates and builds an `EdDSA` (`OKP`, Ed25519) verifying key.
fn parse_eddsa_key(
    map: &BTreeMap<Value, Value>,
    kty: i128,
    crv: i128,
) -> Result<CosePublicKey, WebAuthnError> {
    if kty != COSE_KTY_OKP || crv != COSE_CRV_ED25519 {
        return Err(WebAuthnError::InvalidPublicKey(
            "EdDSA key requires kty=1 (OKP) and crv=6 (Ed25519)".to_string(),
        ));
    }
    let x = require_bytes(map, COSE_LABEL_X, "x")?;
    if x.len() != ED25519_KEY_LEN {
        return Err(WebAuthnError::InvalidPublicKey(
            "Ed25519 key x parameter must be 32 bytes".to_string(),
        ));
    }
    let key = ed25519_compact::PublicKey::from_slice(x).map_err(|error| {
        WebAuthnError::InvalidPublicKey(format!("invalid Ed25519 public key: {error}"))
    })?;
    Ok(CosePublicKey::EdDsa(key))
}

/// Extracts a required integer parameter from a COSE key map.
fn require_int(
    map: &BTreeMap<Value, Value>,
    label: i128,
    name: &'static str,
) -> Result<i128, WebAuthnError> {
    match map.get(&Value::Integer(label)) {
        Some(Value::Integer(value)) => Ok(*value),
        _ => Err(WebAuthnError::InvalidPublicKey(format!(
            "missing or non-integer COSE parameter {name}"
        ))),
    }
}

/// Extracts a required byte-string parameter from a COSE key map.
fn require_bytes<'a>(
    map: &'a BTreeMap<Value, Value>,
    label: i128,
    name: &'static str,
) -> Result<&'a [u8], WebAuthnError> {
    match map.get(&Value::Integer(label)) {
        Some(Value::Bytes(bytes)) => Ok(bytes.as_slice()),
        _ => Err(WebAuthnError::InvalidPublicKey(format!(
            "missing or non-bytes COSE parameter {name}"
        ))),
    }
}
