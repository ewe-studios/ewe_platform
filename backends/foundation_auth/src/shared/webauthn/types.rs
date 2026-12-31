//! Configuration, ceremony option, pending state, and credential types for `WebAuthn`.
//!
//! WHY: Callers need strongly typed World Wide Web Consortium (W3C) Web
//! Authentication (`WebAuthn`) payloads that serialize cleanly to browser JSON
//! and persist across stateless server nodes.
//!
//! WHAT: Defines [`WebAuthnConfig`], [`WebAuthnUser`], creation and request
//! option structs, serializable pending states, browser responses, and output
//! credential records.
//!
//! HOW: Uses `serde` camelCase naming for browser JSON structs and redacts
//! ceremony challenges from `Debug` output.

use std::fmt;

use serde::{Deserialize, Serialize};
use url::Url;

use crate::shared::webauthn::cose::CoseAlgorithm;
use crate::shared::webauthn::errors::WebAuthnError;

/// Minimum challenge length required by W3C `WebAuthn` Level 2/3 Section 13.4.3.
///
/// This is a cryptographic security floor, not an operational limit.
const MIN_CHALLENGE_BYTES: usize = 16;

/// Default relying party ceremony timeout in milliseconds.
///
/// Matches the 60 second default widely used by relying-party libraries.
const DEFAULT_TIMEOUT_MS: u32 = 60_000;

/// Default challenge entropy size in bytes (256 bits).
const DEFAULT_CHALLENGE_BYTES: usize = 32;

/// Default challenge time-to-live in seconds (5 minutes).
const DEFAULT_CHALLENGE_TTL_SECS: u64 = 300;

/// Default maximum credential identifier length in bytes.
///
/// Matches W3C `WebAuthn` Level 2/3 Section 6.5.1.
const DEFAULT_MAX_CREDENTIAL_ID_BYTES: usize = 1023;

/// Default maximum decoded `clientDataJSON` size in bytes.
///
/// Matches common relying-party JSON body limits for small ceremony payloads.
const DEFAULT_MAX_CLIENT_DATA_BYTES: usize = 4096;

/// Default maximum decoded `attestationObject`, `authenticatorData`, or
/// signature size in bytes (64 KiB).
///
/// Matches nginx default proxy buffer size and `shared::body::DEFAULT_MAX_ERROR_BODY`.
const DEFAULT_MAX_ATTESTATION_BYTES: usize = crate::shared::body::DEFAULT_MAX_ERROR_BODY;

/// Configuration and limits for one `WebAuthn` relying party.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WebAuthnConfig {
    /// Relying party identifier (domain name, without scheme or port).
    pub rp_id: String,
    /// Human-readable relying party display name.
    pub rp_name: String,
    /// Allowed exact origin strings (for example, `https://auth.example.com`).
    pub expected_origins: Vec<String>,
    /// Suggested browser ceremony timeout in milliseconds.
    pub timeout_ms: u32,
    /// Number of random bytes generated for each ceremony challenge.
    pub challenge_bytes: usize,
    /// Challenge lifetime in seconds measured from the injected clock.
    pub challenge_ttl_secs: u64,
    /// Maximum allowed credential identifier length in bytes.
    pub max_credential_id_bytes: usize,
    /// Maximum allowed decoded `clientDataJSON` payload size in bytes.
    pub max_client_data_bytes: usize,
    /// Maximum allowed decoded `attestationObject` or assertion binary size in bytes.
    pub max_attestation_bytes: usize,
    /// Requires the authenticator user verification (`UV`) flag when `true`.
    pub require_user_verification: bool,
    /// Permits `crossOrigin: true` inside `clientDataJSON` when `true`.
    pub allow_cross_origin: bool,
}

impl fmt::Display for WebAuthnConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "WebAuthnConfig(rp_id={}, origins={}, uv_required={}, cross_origin={})",
            self.rp_id,
            self.expected_origins.len(),
            self.require_user_verification,
            self.allow_cross_origin
        )
    }
}

impl WebAuthnConfig {
    /// Creates a configuration with documented W3C `WebAuthn` defaults.
    ///
    /// WHY: Callers configure relying party identity while inheriting safe limits.
    ///
    /// WHAT: Builds a [`WebAuthnConfig`] with empty `expected_origins` and
    /// default limits.
    ///
    /// HOW: Populates every limit field from documented defaults; add at least
    /// one origin with [`Self::with_origin`] or [`Self::with_origins`] before
    /// running ceremonies.
    ///
    /// # Panics
    ///
    /// Never panics.
    #[must_use]
    pub fn new(rp_id: impl Into<String>, rp_name: impl Into<String>) -> Self {
        Self {
            rp_id: rp_id.into(),
            rp_name: rp_name.into(),
            expected_origins: Vec::new(),
            timeout_ms: DEFAULT_TIMEOUT_MS,
            challenge_bytes: DEFAULT_CHALLENGE_BYTES,
            challenge_ttl_secs: DEFAULT_CHALLENGE_TTL_SECS,
            max_credential_id_bytes: DEFAULT_MAX_CREDENTIAL_ID_BYTES,
            max_client_data_bytes: DEFAULT_MAX_CLIENT_DATA_BYTES,
            max_attestation_bytes: DEFAULT_MAX_ATTESTATION_BYTES,
            require_user_verification: false,
            allow_cross_origin: false,
        }
    }

    /// Adds one exact allowed origin string.
    #[must_use]
    pub fn with_origin(mut self, origin: impl Into<String>) -> Self {
        self.expected_origins.push(origin.into());
        self
    }

    /// Replaces the allowed origin list.
    #[must_use]
    pub fn with_origins<I, S>(mut self, origins: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.expected_origins = origins.into_iter().map(Into::into).collect();
        self
    }

    /// Sets the suggested ceremony timeout in milliseconds.
    #[must_use]
    pub fn with_timeout_ms(mut self, timeout_ms: u32) -> Self {
        self.timeout_ms = timeout_ms;
        self
    }

    /// Sets the generated challenge size in bytes (minimum 16 bytes).
    #[must_use]
    pub fn with_challenge_bytes(mut self, bytes: usize) -> Self {
        self.challenge_bytes = bytes;
        self
    }

    /// Sets the challenge lifetime in seconds.
    #[must_use]
    pub fn with_challenge_ttl_secs(mut self, secs: u64) -> Self {
        self.challenge_ttl_secs = secs;
        self
    }

    /// Sets the maximum allowed credential identifier length in bytes.
    #[must_use]
    pub fn with_max_credential_id_bytes(mut self, bytes: usize) -> Self {
        self.max_credential_id_bytes = bytes;
        self
    }

    /// Sets the maximum allowed decoded `clientDataJSON` size in bytes.
    #[must_use]
    pub fn with_max_client_data_bytes(mut self, bytes: usize) -> Self {
        self.max_client_data_bytes = bytes;
        self
    }

    /// Sets the maximum allowed decoded attestation or assertion binary size in bytes.
    #[must_use]
    pub fn with_max_attestation_bytes(mut self, bytes: usize) -> Self {
        self.max_attestation_bytes = bytes;
        self
    }

    /// Configures whether the authenticator must assert user verification (`UV`).
    #[must_use]
    pub fn with_require_user_verification(mut self, required: bool) -> Self {
        self.require_user_verification = required;
        self
    }

    /// Configures whether `crossOrigin: true` is accepted in `clientDataJSON`.
    #[must_use]
    pub fn with_allow_cross_origin(mut self, allow: bool) -> Self {
        self.allow_cross_origin = allow;
        self
    }

    /// Returns the W3C `userVerification` requirement string.
    #[must_use]
    pub const fn user_verification_requirement(&self) -> &'static str {
        if self.require_user_verification {
            "required"
        } else {
            "preferred"
        }
    }

    /// Validates all configuration fields and limits.
    ///
    /// WHY: Fails fast on unsafe or malformed relying-party settings before
    /// generating challenges or verifying credentials.
    ///
    /// WHAT: Checks `rp_id`, `rp_name`, `expected_origins`, and numeric limits.
    ///
    /// HOW: Parses `rp_id` as a bare host and each origin as a canonical
    /// `http` or `https` URL origin with no path, query, or fragment.
    ///
    /// # Errors
    ///
    /// Returns [`WebAuthnError::InvalidConfig`] if any field is empty,
    /// malformed, below the 16-byte challenge floor, or zero.
    ///
    /// # Panics
    ///
    /// Never panics.
    pub fn validate(&self) -> Result<(), WebAuthnError> {
        validate_rp_id(&self.rp_id)?;
        if self.rp_name.trim().is_empty() {
            return Err(WebAuthnError::InvalidConfig(
                "rp_name must not be empty".to_string(),
            ));
        }
        if self.expected_origins.is_empty() {
            return Err(WebAuthnError::InvalidConfig(
                "expected_origins must contain at least one origin".to_string(),
            ));
        }
        for origin in &self.expected_origins {
            validate_origin(origin)?;
        }
        if self.timeout_ms == 0 {
            return Err(WebAuthnError::InvalidConfig(
                "timeout_ms must be greater than zero".to_string(),
            ));
        }
        if self.challenge_bytes < MIN_CHALLENGE_BYTES {
            return Err(WebAuthnError::InvalidConfig(format!(
                "challenge_bytes must be at least {MIN_CHALLENGE_BYTES}"
            )));
        }
        if self.challenge_ttl_secs == 0 {
            return Err(WebAuthnError::InvalidConfig(
                "challenge_ttl_secs must be greater than zero".to_string(),
            ));
        }
        if self.max_credential_id_bytes == 0 {
            return Err(WebAuthnError::InvalidConfig(
                "max_credential_id_bytes must be greater than zero".to_string(),
            ));
        }
        if self.max_client_data_bytes == 0 {
            return Err(WebAuthnError::InvalidConfig(
                "max_client_data_bytes must be greater than zero".to_string(),
            ));
        }
        if self.max_attestation_bytes == 0 {
            return Err(WebAuthnError::InvalidConfig(
                "max_attestation_bytes must be greater than zero".to_string(),
            ));
        }
        Ok(())
    }
}

/// Validates that `rp_id` is a bare domain or host without scheme, port, or path.
fn validate_rp_id(rp_id: &str) -> Result<(), WebAuthnError> {
    if rp_id.trim().is_empty() || rp_id != rp_id.trim() {
        return Err(WebAuthnError::InvalidConfig(
            "rp_id must be a non-empty trimmed host".to_string(),
        ));
    }
    if rp_id.contains(char::is_whitespace)
        || rp_id.contains('/')
        || rp_id.contains('\\')
        || rp_id.contains(':')
        || rp_id.contains('?')
        || rp_id.contains('#')
    {
        return Err(WebAuthnError::InvalidConfig(
            "rp_id must not include scheme, port, path, or whitespace".to_string(),
        ));
    }
    let candidate = format!("https://{rp_id}");
    let parsed = Url::parse(&candidate)
        .map_err(|error| WebAuthnError::InvalidConfig(format!("invalid rp_id: {error}")))?;
    if parsed.host_str().is_none()
        || !parsed.username().is_empty()
        || parsed.password().is_some()
        || parsed.port().is_some()
        || parsed.path() != "/"
        || parsed.query().is_some()
        || parsed.fragment().is_some()
    {
        return Err(WebAuthnError::InvalidConfig(
            "rp_id must be a bare host string".to_string(),
        ));
    }
    Ok(())
}

/// Validates that `origin` is a canonical `http` or `https` origin string.
fn validate_origin(origin: &str) -> Result<(), WebAuthnError> {
    let parsed = Url::parse(origin)
        .map_err(|error| WebAuthnError::InvalidConfig(format!("invalid origin: {error}")))?;
    if !matches!(parsed.scheme(), "https" | "http") {
        return Err(WebAuthnError::InvalidConfig(
            "origin scheme must be http or https".to_string(),
        ));
    }
    if parsed.origin().ascii_serialization() != origin {
        return Err(WebAuthnError::InvalidConfig(
            "origin must match canonical scheme://host[:port] serialization".to_string(),
        ));
    }
    Ok(())
}

/// User metadata supplied when starting a registration ceremony.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WebAuthnUser {
    /// Opaque stable user handle bytes (never a secret, never an email when avoidable).
    pub id: Vec<u8>,
    /// Account identifier shown to the user (for example, email or username).
    pub name: String,
    /// Friendly human display name.
    pub display_name: String,
}

impl fmt::Display for WebAuthnUser {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "WebAuthnUser(id_len={}, name={})",
            self.id.len(),
            self.name
        )
    }
}

/// W3C `PublicKeyCredentialRpEntity`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RelyingPartyEntity {
    /// Relying party identifier.
    pub id: String,
    /// Human-readable relying party name.
    pub name: String,
}

/// W3C `PublicKeyCredentialUserEntity` serialized for the browser.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PublicKeyCredentialUserEntity {
    /// URL-safe base64 user handle without padding.
    pub id: String,
    /// Account identifier name.
    pub name: String,
    /// Human-readable display name.
    pub display_name: String,
}

/// W3C `PublicKeyCredentialParameters`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PublicKeyCredentialParameters {
    /// Credential type (always `"public-key"`).
    #[serde(rename = "type")]
    pub cred_type: String,
    /// COSE algorithm identifier (`-7` for `ES256`, `-8` for `EdDSA`).
    pub alg: i64,
}

/// W3C `PublicKeyCredentialDescriptor`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PublicKeyCredentialDescriptor {
    /// Credential type (always `"public-key"`).
    #[serde(rename = "type")]
    pub cred_type: String,
    /// URL-safe base64 credential identifier without padding.
    pub id: String,
}

/// W3C `AuthenticatorSelectionCriteria`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthenticatorSelectionCriteria {
    /// Discoverable credential preference (`"preferred"`).
    pub resident_key: String,
    /// User verification requirement (`"preferred"` or `"required"`).
    pub user_verification: String,
}

/// W3C `PublicKeyCredentialCreationOptions` returned to the browser.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RegistrationOptions {
    /// Relying party metadata.
    pub rp: RelyingPartyEntity,
    /// User metadata with base64url-encoded `id`.
    pub user: PublicKeyCredentialUserEntity,
    /// URL-safe base64 challenge without padding.
    pub challenge: String,
    /// Supported credential algorithm parameters (`ES256` and `EdDSA`).
    pub pub_key_cred_params: Vec<PublicKeyCredentialParameters>,
    /// Suggested ceremony timeout in milliseconds.
    pub timeout: u32,
    /// Attestation conveyance preference (`"none"`).
    pub attestation: String,
    /// Authenticator selection preferences.
    pub authenticator_selection: AuthenticatorSelectionCriteria,
    /// Existing credentials excluded from re-registration.
    pub exclude_credentials: Vec<PublicKeyCredentialDescriptor>,
}

/// Serializable server-side state stored between registration start and finish.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PendingRegistration {
    /// Random challenge bytes generated during registration start.
    pub challenge: Vec<u8>,
    /// User handle bytes bound to this registration ceremony.
    pub user_id: Vec<u8>,
    /// Relying party identifier bound to this ceremony.
    pub rp_id: String,
    /// Challenge expiry timestamp in UNIX milliseconds.
    pub expires_at_ms: i64,
}

impl fmt::Debug for PendingRegistration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PendingRegistration")
            .field("challenge", &"[REDACTED]")
            .field("user_id_len", &self.user_id.len())
            .field("rp_id", &self.rp_id)
            .field("expires_at_ms", &self.expires_at_ms)
            .finish()
    }
}

/// Nested `response` object of a browser registration credential payload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RegistrationAuthenticatorResponse {
    /// URL-safe base64 `clientDataJSON` bytes without padding.
    #[serde(rename = "clientDataJSON")]
    pub client_data_json: String,
    /// URL-safe base64 CBOR `attestationObject` bytes without padding.
    pub attestation_object: String,
}

/// Browser JSON payload produced by `navigator.credentials.create()`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RegistrationResponse {
    /// URL-safe base64 credential identifier without padding.
    pub id: String,
    /// Optional URL-safe base64 raw credential identifier without padding.
    #[serde(default)]
    pub raw_id: Option<String>,
    /// Optional credential type (`"public-key"` when present).
    #[serde(rename = "type", default)]
    pub cred_type: Option<String>,
    /// Authenticator attestation response.
    pub response: RegistrationAuthenticatorResponse,
}

/// Verified credential returned by registration completion.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegisteredCredential {
    /// Raw credential identifier bytes.
    pub credential_id: Vec<u8>,
    /// Raw CBOR-encoded COSE public key bytes.
    pub public_key_cose: Vec<u8>,
    /// Parsed signature algorithm.
    pub algorithm: CoseAlgorithm,
    /// Initial signature counter reported at registration.
    pub sign_count: u32,
    /// Authenticator Attestation Globally Unique Identifier (AAGUID).
    pub aaguid: [u8; 16],
    /// Backup eligibility (`BE`) flag from authenticator data.
    pub backup_eligible: bool,
    /// Backup state (`BS`) flag from authenticator data.
    pub backup_state: bool,
}

impl fmt::Display for RegisteredCredential {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "RegisteredCredential(alg={}, cred_id_len={}, sign_count={}, be={}, bs={})",
            self.algorithm,
            self.credential_id.len(),
            self.sign_count,
            self.backup_eligible,
            self.backup_state
        )
    }
}

/// W3C `PublicKeyCredentialRequestOptions` returned to the browser.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthenticationOptions {
    /// URL-safe base64 challenge without padding.
    pub challenge: String,
    /// Relying party identifier.
    pub rp_id: String,
    /// Suggested ceremony timeout in milliseconds.
    pub timeout: u32,
    /// User verification requirement (`"preferred"` or `"required"`).
    pub user_verification: String,
    /// Allowed credential descriptors; empty allows discoverable passkeys.
    pub allow_credentials: Vec<PublicKeyCredentialDescriptor>,
}

/// Serializable server-side state stored between authentication start and finish.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PendingAuthentication {
    /// Random challenge bytes generated during authentication start.
    pub challenge: Vec<u8>,
    /// Relying party identifier bound to this ceremony.
    pub rp_id: String,
    /// Challenge expiry timestamp in UNIX milliseconds.
    pub expires_at_ms: i64,
}

impl fmt::Debug for PendingAuthentication {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PendingAuthentication")
            .field("challenge", &"[REDACTED]")
            .field("rp_id", &self.rp_id)
            .field("expires_at_ms", &self.expires_at_ms)
            .finish()
    }
}

/// Nested `response` object of a browser authentication assertion payload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthenticationAuthenticatorResponse {
    /// URL-safe base64 `clientDataJSON` bytes without padding.
    #[serde(rename = "clientDataJSON")]
    pub client_data_json: String,
    /// URL-safe base64 `authenticatorData` bytes without padding.
    pub authenticator_data: String,
    /// URL-safe base64 signature bytes without padding.
    pub signature: String,
    /// Optional URL-safe base64 user handle without padding.
    #[serde(default)]
    pub user_handle: Option<String>,
}

/// Browser JSON payload produced by `navigator.credentials.get()`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthenticationResponse {
    /// URL-safe base64 credential identifier without padding.
    pub id: String,
    /// Optional URL-safe base64 raw credential identifier without padding.
    #[serde(default)]
    pub raw_id: Option<String>,
    /// Optional credential type (`"public-key"` when present).
    #[serde(rename = "type", default)]
    pub cred_type: Option<String>,
    /// Authenticator assertion response.
    pub response: AuthenticationAuthenticatorResponse,
}

/// Persisted credential data loaded when verifying an assertion.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredCredential {
    /// Raw credential identifier bytes.
    pub credential_id: Vec<u8>,
    /// Raw CBOR-encoded COSE public key bytes.
    pub public_key_cose: Vec<u8>,
    /// Signature algorithm recorded at registration.
    pub algorithm: CoseAlgorithm,
    /// Last accepted signature counter value.
    pub sign_count: u32,
}

impl From<RegisteredCredential> for StoredCredential {
    fn from(value: RegisteredCredential) -> Self {
        Self {
            credential_id: value.credential_id,
            public_key_cose: value.public_key_cose,
            algorithm: value.algorithm,
            sign_count: value.sign_count,
        }
    }
}

impl From<&RegisteredCredential> for StoredCredential {
    fn from(value: &RegisteredCredential) -> Self {
        Self {
            credential_id: value.credential_id.clone(),
            public_key_cose: value.public_key_cose.clone(),
            algorithm: value.algorithm,
            sign_count: value.sign_count,
        }
    }
}

/// Result returned when an authentication assertion verifies successfully.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VerifiedAssertion {
    /// Raw credential identifier bytes that produced the assertion.
    pub credential_id: Vec<u8>,
    /// New signature counter to persist for clone detection.
    pub sign_count: u32,
    /// Indicates whether the authenticator asserted user verification (`UV`).
    pub user_verified: bool,
    /// Backup eligibility (`BE`) flag from authenticator data.
    pub backup_eligible: bool,
    /// Backup state (`BS`) flag from authenticator data.
    pub backup_state: bool,
}

impl fmt::Display for VerifiedAssertion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "VerifiedAssertion(cred_id_len={}, sign_count={}, uv={}, be={}, bs={})",
            self.credential_id.len(),
            self.sign_count,
            self.user_verified,
            self.backup_eligible,
            self.backup_state
        )
    }
}
