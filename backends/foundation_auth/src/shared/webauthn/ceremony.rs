//! Registration and authentication ceremonies for the pure-Rust `WebAuthn` verifier.
//!
//! WHY: Relying parties must run World Wide Web Consortium (W3C) Web
//! Authentication (`WebAuthn`) Level 2/3 ceremonies deterministically from an
//! injected context on native and WebAssembly hosts.
//!
//! WHAT: Provides [`start_registration`], [`finish_registration`],
//! [`start_authentication`], and [`finish_authentication`].
//!
//! HOW: Reads entropy and wall clock exclusively from `foundation_context::Ctx`,
//! validates limits and `clientDataJSON`, compares challenges and hashes in
//! constant time, enforces clone counters, and verifies `ES256`/`EdDSA` signatures.

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine as _;
use foundation_context::Ctx;
use serde::Deserialize;
use tracing::{debug, info, instrument, warn};

use crate::shared::clock::try_now_millis;
use crate::shared::constant_time_eq;
use crate::shared::webauthn::cose::{
    parse_attestation_object, parse_authenticator_data, parse_cose_public_key, sha256,
    CoseAlgorithm,
};
use crate::shared::webauthn::errors::WebAuthnError;
use crate::shared::webauthn::types::{
    AuthenticationOptions, AuthenticationResponse, AuthenticatorSelectionCriteria,
    PendingAuthentication, PendingRegistration, PublicKeyCredentialDescriptor,
    PublicKeyCredentialParameters, PublicKeyCredentialUserEntity, RegisteredCredential,
    RegistrationOptions, RegistrationResponse, RelyingPartyEntity, StoredCredential,
    VerifiedAssertion, WebAuthnConfig, WebAuthnUser,
};

const CEREMONY_CREATE: &str = "webauthn.create";
const CEREMONY_GET: &str = "webauthn.get";
const CREDENTIAL_TYPE_PUBLIC_KEY: &str = "public-key";

/// Minimal subset of W3C `CollectedClientData` parsed from `clientDataJSON`.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CollectedClientData {
    #[serde(rename = "type")]
    ceremony_type: String,
    challenge: String,
    origin: String,
    #[serde(default)]
    cross_origin: Option<bool>,
}

/// Starts a `WebAuthn` registration ceremony.
///
/// WHY: Creates fresh challenge state bound to the user and relying party so
/// browsers can invoke `navigator.credentials.create()`.
///
/// WHAT: Returns browser [`RegistrationOptions`] and serializable
/// [`PendingRegistration`] state.
///
/// HOW: Validates config and user fields, reads entropy and wall time from
/// `ctx`, encodes fields with URL-safe base64 without padding, and offers
/// `ES256` (`-7`) and `EdDSA` (`-8`).
///
/// # Errors
///
/// Returns [`WebAuthnError::InvalidConfig`], [`WebAuthnError::PayloadTooLarge`],
/// or [`WebAuthnError::MissingContext`].
///
/// # Panics
///
/// Never panics.
#[instrument(skip_all, fields(rp_id = %config.rp_id))]
pub fn start_registration(
    config: &WebAuthnConfig,
    user: &WebAuthnUser,
    exclude_credentials: &[Vec<u8>],
    ctx: &Ctx,
) -> Result<(RegistrationOptions, PendingRegistration), WebAuthnError> {
    config.validate()?;
    if user.id.is_empty() {
        return Err(WebAuthnError::InvalidConfig(
            "user.id must not be empty".to_string(),
        ));
    }
    if user.name.trim().is_empty() {
        return Err(WebAuthnError::InvalidConfig(
            "user.name must not be empty".to_string(),
        ));
    }

    let exclude_descriptors = build_descriptors(exclude_credentials, config.max_credential_id_bytes)?;
    let (challenge, expires_at_ms) = issue_challenge(config, ctx)?;
    let options = RegistrationOptions {
        rp: RelyingPartyEntity {
            id: config.rp_id.clone(),
            name: config.rp_name.clone(),
        },
        user: PublicKeyCredentialUserEntity {
            id: URL_SAFE_NO_PAD.encode(&user.id),
            name: user.name.clone(),
            display_name: user.display_name.clone(),
        },
        challenge: URL_SAFE_NO_PAD.encode(&challenge),
        pub_key_cred_params: vec![
            PublicKeyCredentialParameters {
                cred_type: CREDENTIAL_TYPE_PUBLIC_KEY.to_string(),
                alg: CoseAlgorithm::Es256.cose_id(),
            },
            PublicKeyCredentialParameters {
                cred_type: CREDENTIAL_TYPE_PUBLIC_KEY.to_string(),
                alg: CoseAlgorithm::EdDsa.cose_id(),
            },
        ],
        timeout: config.timeout_ms,
        attestation: "none".to_string(),
        authenticator_selection: AuthenticatorSelectionCriteria {
            resident_key: "preferred".to_string(),
            user_verification: config.user_verification_requirement().to_string(),
        },
        exclude_credentials: exclude_descriptors,
    };
    let pending = PendingRegistration {
        challenge,
        user_id: user.id.clone(),
        rp_id: config.rp_id.clone(),
        expires_at_ms,
    };

    info!(
        rp_id = %config.rp_id,
        exclude_count = exclude_credentials.len(),
        "started WebAuthn registration ceremony"
    );
    Ok((options, pending))
}

/// Verifies a browser registration response and extracts the stored credential.
///
/// WHY: Ensures the attested public key matches the pending challenge, origin,
/// relying party identifier, and user presence/verification policy.
///
/// WHAT: Validates `response` against `pending` and `config`, returning a
/// [`RegisteredCredential`].
///
/// HOW: Checks expiry using the injected clock, enforces payload limits,
/// verifies `clientDataJSON`, parses CBOR `attestationObject` and `authData`,
/// validates the COSE key, and compares `raw_id` when supplied.
///
/// # Errors
///
/// Returns a typed [`WebAuthnError`] on any configuration, context, expiry,
/// limit, encoding, flag, key, or credential mismatch failure.
///
/// # Panics
///
/// Never panics.
#[instrument(skip_all, fields(rp_id = %config.rp_id))]
pub fn finish_registration(
    config: &WebAuthnConfig,
    pending: &PendingRegistration,
    response: &RegistrationResponse,
    ctx: &Ctx,
) -> Result<RegisteredCredential, WebAuthnError> {
    config.validate()?;
    check_pending_state(config, &pending.rp_id, pending.expires_at_ms, ctx)?;
    if let Some(ref cred_type) = response.cred_type {
        if cred_type != CREDENTIAL_TYPE_PUBLIC_KEY {
            return Err(WebAuthnError::InvalidAttestation(format!(
                "expected credential type {CREDENTIAL_TYPE_PUBLIC_KEY}, got {cred_type}"
            )));
        }
    }

    let _client_data_bytes = verify_client_data(
        config,
        &response.response.client_data_json,
        &pending.challenge,
        CEREMONY_CREATE,
    )?;

    let attestation_bytes = decode_base64_bounded(
        &response.response.attestation_object,
        "attestationObject",
        config.max_attestation_bytes,
    )?;
    let attestation = parse_attestation_object(&attestation_bytes)?;
    debug!(
        rp_id = %config.rp_id,
        fmt = %attestation.fmt,
        "parsed WebAuthn attestationObject"
    );

    let auth_data = parse_authenticator_data(
        &attestation.auth_data,
        true,
        config.max_credential_id_bytes,
    )?;
    verify_auth_data_checks(config, &auth_data)?;

    let sign_count = auth_data.sign_count;
    let backup_eligible = auth_data.backup_eligible();
    let backup_state = auth_data.backup_state();
    let attested = auth_data
        .attested_credential_data
        .ok_or(WebAuthnError::MissingAttestedCredentialData)?;

    if let Some(ref raw_id_b64) = response.raw_id {
        let raw_id = decode_base64_bounded(raw_id_b64, "rawId", config.max_credential_id_bytes)?;
        if !constant_time_eq(&raw_id, &attested.credential_id) {
            warn!(rp_id = %config.rp_id, "registration rawId did not match attested credential ID");
            return Err(WebAuthnError::CredentialIdMismatch);
        }
    }

    let algorithm = attested.public_key.algorithm();
    info!(
        rp_id = %config.rp_id,
        alg = %algorithm,
        sign_count,
        backup_eligible,
        backup_state,
        "finished WebAuthn registration ceremony"
    );

    Ok(RegisteredCredential {
        credential_id: attested.credential_id,
        public_key_cose: attested.public_key_cose,
        algorithm,
        sign_count,
        aaguid: attested.aaguid,
        backup_eligible,
        backup_state,
    })
}

/// Starts a `WebAuthn` authentication ceremony.
///
/// WHY: Creates fresh challenge state so browsers can invoke
/// `navigator.credentials.get()` to prove possession of a registered passkey.
///
/// WHAT: Returns browser [`AuthenticationOptions`] and serializable
/// [`PendingAuthentication`] state.
///
/// HOW: Validates config and descriptor limits, draws challenge entropy and
/// wall time from `ctx`, and encodes binary fields with URL-safe base64.
///
/// # Errors
///
/// Returns [`WebAuthnError::InvalidConfig`], [`WebAuthnError::PayloadTooLarge`],
/// or [`WebAuthnError::MissingContext`].
///
/// # Panics
///
/// Never panics.
#[instrument(skip_all, fields(rp_id = %config.rp_id))]
pub fn start_authentication(
    config: &WebAuthnConfig,
    allow_credentials: &[Vec<u8>],
    ctx: &Ctx,
) -> Result<(AuthenticationOptions, PendingAuthentication), WebAuthnError> {
    config.validate()?;
    let allow_descriptors = build_descriptors(allow_credentials, config.max_credential_id_bytes)?;
    let (challenge, expires_at_ms) = issue_challenge(config, ctx)?;
    let options = AuthenticationOptions {
        challenge: URL_SAFE_NO_PAD.encode(&challenge),
        rp_id: config.rp_id.clone(),
        timeout: config.timeout_ms,
        user_verification: config.user_verification_requirement().to_string(),
        allow_credentials: allow_descriptors,
    };
    let pending = PendingAuthentication {
        challenge,
        rp_id: config.rp_id.clone(),
        expires_at_ms,
    };

    info!(
        rp_id = %config.rp_id,
        allow_count = allow_credentials.len(),
        "started WebAuthn authentication ceremony"
    );
    Ok((options, pending))
}

/// Verifies a browser authentication assertion against a stored credential.
///
/// WHY: Confirms possession of the registered private key, rejects replayed
/// challenges or cloned signature counters, and verifies relying party checks.
///
/// WHAT: Validates `response` against `pending`, `stored`, and `config`,
/// returning a [`VerifiedAssertion`].
///
/// HOW: Checks expiry, matches credential ID in constant time, verifies
/// `clientDataJSON` and `authenticatorData`, enforces W3C clone counter rules,
/// computes `authenticatorData || SHA-256(clientDataJSON)`, and verifies the
/// signature with the stored COSE public key.
///
/// # Errors
///
/// Returns a typed [`WebAuthnError`] on any validation, expiry, replay, limit,
/// key, or signature failure.
///
/// # Panics
///
/// Never panics.
#[instrument(skip_all, fields(rp_id = %config.rp_id))]
pub fn finish_authentication(
    config: &WebAuthnConfig,
    pending: &PendingAuthentication,
    stored: &StoredCredential,
    response: &AuthenticationResponse,
    ctx: &Ctx,
) -> Result<VerifiedAssertion, WebAuthnError> {
    config.validate()?;
    check_pending_state(config, &pending.rp_id, pending.expires_at_ms, ctx)?;
    if let Some(ref cred_type) = response.cred_type {
        if cred_type != CREDENTIAL_TYPE_PUBLIC_KEY {
            return Err(WebAuthnError::InvalidAuthenticatorData(format!(
                "expected credential type {CREDENTIAL_TYPE_PUBLIC_KEY}, got {cred_type}"
            )));
        }
    }

    let raw_id_b64 = response.raw_id.as_deref().unwrap_or(&response.id);
    let received_cred_id =
        decode_base64_bounded(raw_id_b64, "rawId", config.max_credential_id_bytes)?;
    if !constant_time_eq(&received_cred_id, &stored.credential_id) {
        warn!(rp_id = %config.rp_id, "assertion credential ID did not match stored credential");
        return Err(WebAuthnError::CredentialIdMismatch);
    }

    let client_data_bytes = verify_client_data(
        config,
        &response.response.client_data_json,
        &pending.challenge,
        CEREMONY_GET,
    )?;

    let auth_data_bytes = decode_base64_bounded(
        &response.response.authenticator_data,
        "authenticatorData",
        config.max_attestation_bytes,
    )?;
    let auth_data =
        parse_authenticator_data(&auth_data_bytes, false, config.max_credential_id_bytes)?;
    verify_auth_data_checks(config, &auth_data)?;

    if (stored.sign_count > 0 || auth_data.sign_count > 0)
        && auth_data.sign_count <= stored.sign_count
    {
        warn!(
            rp_id = %config.rp_id,
            stored_count = stored.sign_count,
            received_count = auth_data.sign_count,
            "detected signature counter replay"
        );
        return Err(WebAuthnError::SignCountReplay {
            stored: stored.sign_count,
            received: auth_data.sign_count,
        });
    }

    let signature_bytes = decode_base64_bounded(
        &response.response.signature,
        "signature",
        config.max_attestation_bytes,
    )?;
    let public_key = parse_cose_public_key(&stored.public_key_cose)?;
    if public_key.algorithm() != stored.algorithm {
        return Err(WebAuthnError::InvalidPublicKey(
            "stored COSE key algorithm does not match stored metadata".to_string(),
        ));
    }

    let client_data_hash = sha256(&client_data_bytes);
    let mut signed_data = Vec::with_capacity(auth_data_bytes.len() + client_data_hash.len());
    signed_data.extend_from_slice(&auth_data_bytes);
    signed_data.extend_from_slice(&client_data_hash);
    public_key.verify(&signed_data, &signature_bytes).inspect_err(|_| {
        warn!(rp_id = %config.rp_id, alg = %stored.algorithm, "assertion signature verification failed");
    })?;

    info!(
        rp_id = %config.rp_id,
        alg = %stored.algorithm,
        sign_count = auth_data.sign_count,
        user_verified = auth_data.user_verified(),
        "finished WebAuthn authentication ceremony"
    );

    Ok(VerifiedAssertion {
        credential_id: stored.credential_id.clone(),
        sign_count: auth_data.sign_count,
        user_verified: auth_data.user_verified(),
        backup_eligible: auth_data.backup_eligible(),
        backup_state: auth_data.backup_state(),
    })
}

/// Converts raw credential IDs into W3C descriptors after checking length limits.
fn build_descriptors(
    credentials: &[Vec<u8>],
    max_credential_id_bytes: usize,
) -> Result<Vec<PublicKeyCredentialDescriptor>, WebAuthnError> {
    let mut out = Vec::with_capacity(credentials.len());
    for credential_id in credentials {
        if credential_id.len() > max_credential_id_bytes {
            return Err(WebAuthnError::PayloadTooLarge {
                field: "credential_id",
                actual: credential_id.len(),
                max: max_credential_id_bytes,
            });
        }
        out.push(PublicKeyCredentialDescriptor {
            cred_type: CREDENTIAL_TYPE_PUBLIC_KEY.to_string(),
            id: URL_SAFE_NO_PAD.encode(credential_id),
        });
    }
    Ok(out)
}

/// Draws random challenge bytes and computes the expiry timestamp from `ctx`.
fn issue_challenge(config: &WebAuthnConfig, ctx: &Ctx) -> Result<(Vec<u8>, i64), WebAuthnError> {
    let now_ms = try_now_millis(ctx)
        .ok_or_else(|| WebAuthnError::MissingContext("wall clock".to_string()))?;
    let env = ctx
        .require_env()
        .map_err(|_| WebAuthnError::MissingContext("entropy environment".to_string()))?;
    let mut challenge = vec![0u8; config.challenge_bytes];
    env.entropy()
        .fill(&mut challenge)
        .map_err(|error| WebAuthnError::MissingContext(format!("entropy fill failed: {error}")))?;

    let ttl_ms = i64::try_from(config.challenge_ttl_secs)
        .ok()
        .and_then(|secs| secs.checked_mul(1000))
        .ok_or_else(|| {
            WebAuthnError::InvalidConfig("challenge_ttl_secs overflows milliseconds".to_string())
        })?;
    let expires_at_ms = now_ms
        .checked_add(ttl_ms)
        .ok_or_else(|| WebAuthnError::InvalidConfig("challenge expiry overflows i64".to_string()))?;

    Ok((challenge, expires_at_ms))
}

/// Verifies pending ceremony RP binding and challenge expiration.
fn check_pending_state(
    config: &WebAuthnConfig,
    pending_rp_id: &str,
    expires_at_ms: i64,
    ctx: &Ctx,
) -> Result<(), WebAuthnError> {
    let now_ms = try_now_millis(ctx)
        .ok_or_else(|| WebAuthnError::MissingContext("wall clock".to_string()))?;
    if now_ms >= expires_at_ms {
        warn!(rp_id = %config.rp_id, "WebAuthn challenge expired");
        return Err(WebAuthnError::ChallengeExpired);
    }
    if pending_rp_id != config.rp_id {
        warn!(rp_id = %config.rp_id, "pending ceremony RP ID did not match config");
        return Err(WebAuthnError::RpIdHashMismatch);
    }
    Ok(())
}

/// Verifies `clientDataJSON` size, type, challenge, origin, and cross-origin flag.
fn verify_client_data(
    config: &WebAuthnConfig,
    encoded: &str,
    expected_challenge: &[u8],
    expected_type: &'static str,
) -> Result<Vec<u8>, WebAuthnError> {
    let raw_bytes = decode_base64_bounded(encoded, "clientDataJSON", config.max_client_data_bytes)?;
    let client_data: CollectedClientData = serde_json::from_slice(&raw_bytes).map_err(|error| {
        WebAuthnError::InvalidClientData(format!("JSON decode failed: {error}"))
    })?;

    if client_data.ceremony_type != expected_type {
        return Err(WebAuthnError::WrongCeremonyType {
            expected: expected_type,
            actual: client_data.ceremony_type,
        });
    }

    let decoded_challenge = URL_SAFE_NO_PAD
        .decode(&client_data.challenge)
        .map_err(|error| WebAuthnError::InvalidBase64(format!("challenge: {error}")))?;
    if expected_challenge.is_empty() || !constant_time_eq(&decoded_challenge, expected_challenge) {
        return Err(WebAuthnError::ChallengeMismatch);
    }

    if !config
        .expected_origins
        .iter()
        .any(|allowed| allowed == &client_data.origin)
    {
        return Err(WebAuthnError::OriginMismatch(client_data.origin));
    }

    if client_data.cross_origin == Some(true) && !config.allow_cross_origin {
        return Err(WebAuthnError::CrossOriginDisallowed);
    }

    Ok(raw_bytes)
}

/// Verifies relying party hash, user presence (`UP`), and optional user verification (`UV`).
fn verify_auth_data_checks(
    config: &WebAuthnConfig,
    auth_data: &crate::shared::webauthn::cose::AuthenticatorData,
) -> Result<(), WebAuthnError> {
    let expected_hash = sha256(config.rp_id.as_bytes());
    if !constant_time_eq(&auth_data.rp_id_hash, &expected_hash) {
        return Err(WebAuthnError::RpIdHashMismatch);
    }
    if !auth_data.user_present() {
        return Err(WebAuthnError::UserNotPresent);
    }
    if config.require_user_verification && !auth_data.user_verified() {
        return Err(WebAuthnError::UserNotVerified);
    }
    Ok(())
}

/// Decodes unpadded URL-safe base64 while enforcing a decoded byte limit.
fn decode_base64_bounded(
    encoded: &str,
    field: &'static str,
    max_bytes: usize,
) -> Result<Vec<u8>, WebAuthnError> {
    let max_encoded_len = max_bytes.div_ceil(3).saturating_mul(4);
    if encoded.len() > max_encoded_len {
        return Err(WebAuthnError::PayloadTooLarge {
            field,
            actual: encoded.len(),
            max: max_encoded_len,
        });
    }
    let decoded = URL_SAFE_NO_PAD
        .decode(encoded)
        .map_err(|error| WebAuthnError::InvalidBase64(format!("{field}: {error}")))?;
    if decoded.len() > max_bytes {
        return Err(WebAuthnError::PayloadTooLarge {
            field,
            actual: decoded.len(),
            max: max_bytes,
        });
    }
    Ok(decoded)
}
