//! Pure-Rust Web Authentication (`WebAuthn`) Level 2/3 verifier tests.
//!
//! Run with: `cargo test -p foundation_auth --features webauthn --test webauthn_tests`

#![cfg(not(target_arch = "wasm32"))]

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine as _;
use ed25519_compact::{KeyPair as EdKeyPair, Seed as EdSeed};
use foundation_auth::webauthn::{
    finish_authentication, finish_registration, start_authentication, start_registration,
    AuthenticationAuthenticatorResponse, AuthenticationResponse, CoseAlgorithm,
    PendingAuthentication, PendingRegistration, RegisteredCredential,
    RegistrationAuthenticatorResponse, RegistrationResponse, StoredCredential, WebAuthnConfig,
    WebAuthnError, WebAuthnUser,
};
use foundation_context::{Clock, Ctx};
use foundation_core::valtron::SimulatedClock;
use foundation_testing::dst::simulated_env;
use p256::ecdsa::signature::Signer as _;
use p256::ecdsa::{Signature as P256Signature, SigningKey as P256SigningKey};
use serde_cbor::Value;
use sha2::{Digest, Sha256};

const RP_ID: &str = "auth.example.com";
const RP_NAME: &str = "Example Auth";
const ORIGIN: &str = "https://auth.example.com";
const FLAG_UP: u8 = 0x01;
const FLAG_UV: u8 = 0x04;
const FLAG_BE: u8 = 0x08;
const FLAG_BS: u8 = 0x10;
const FLAG_AT: u8 = 0x40;
const FLAG_ED: u8 = 0x80;

fn ctx_at(secs: u64) -> (Ctx, Arc<SimulatedClock>) {
    let clock = Arc::new(SimulatedClock::new(Duration::ZERO));
    clock.advance_wall(Duration::from_secs(secs));
    let ctx = Ctx::fixed(Arc::clone(&clock) as Arc<dyn Clock>);
    ctx.store(simulated_env(&ctx, 97));
    (ctx, clock)
}

fn default_config() -> WebAuthnConfig {
    WebAuthnConfig::new(RP_ID, RP_NAME).with_origin(ORIGIN)
}

fn test_user() -> WebAuthnUser {
    WebAuthnUser {
        id: b"user-handle-001".to_vec(),
        name: "alice@example.com".to_string(),
        display_name: "Alice".to_string(),
    }
}

fn sha256(data: &[u8]) -> [u8; 32] {
    let digest = Sha256::digest(data);
    let mut out = [0u8; 32];
    out.copy_from_slice(&digest);
    out
}

fn p256_signing_key(seed_byte: u8) -> P256SigningKey {
    let bytes = [seed_byte; 32];
    P256SigningKey::from_bytes((&bytes).into()).expect("valid P-256 test scalar")
}

fn ed25519_key_pair(seed_byte: u8) -> EdKeyPair {
    EdKeyPair::from_seed(EdSeed::new([seed_byte; 32]))
}

fn cose_es256_key(signing_key: &P256SigningKey) -> Vec<u8> {
    let point = signing_key.verifying_key().to_sec1_point(false);
    let bytes = point.as_bytes();
    assert_eq!(bytes.len(), 65);
    assert_eq!(bytes[0], 0x04);
    let x = bytes[1..33].to_vec();
    let y = bytes[33..65].to_vec();

    let mut map = BTreeMap::new();
    map.insert(Value::Integer(1), Value::Integer(2)); // kty: EC2
    map.insert(Value::Integer(3), Value::Integer(-7)); // alg: ES256
    map.insert(Value::Integer(-1), Value::Integer(1)); // crv: P-256
    map.insert(Value::Integer(-2), Value::Bytes(x));
    map.insert(Value::Integer(-3), Value::Bytes(y));
    serde_cbor::to_vec(&Value::Map(map)).expect("encode ES256 COSE key")
}

fn cose_eddsa_key(key_pair: &EdKeyPair) -> Vec<u8> {
    let mut map = BTreeMap::new();
    map.insert(Value::Integer(1), Value::Integer(1)); // kty: OKP
    map.insert(Value::Integer(3), Value::Integer(-8)); // alg: EdDSA
    map.insert(Value::Integer(-1), Value::Integer(6)); // crv: Ed25519
    map.insert(
        Value::Integer(-2),
        Value::Bytes(key_pair.pk.as_slice().to_vec()),
    );
    serde_cbor::to_vec(&Value::Map(map)).expect("encode EdDSA COSE key")
}

fn build_auth_data_registration(
    rp_id: &str,
    flags: u8,
    sign_count: u32,
    aaguid: [u8; 16],
    credential_id: &[u8],
    cose_key: &[u8],
    extensions: Option<&[u8]>,
) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&sha256(rp_id.as_bytes()));
    out.push(flags);
    out.extend_from_slice(&sign_count.to_be_bytes());
    if (flags & FLAG_AT) != 0 {
        out.extend_from_slice(&aaguid);
        let len = u16::try_from(credential_id.len()).expect("cred id fits in u16");
        out.extend_from_slice(&len.to_be_bytes());
        out.extend_from_slice(credential_id);
        out.extend_from_slice(cose_key);
    }
    if let Some(ext) = extensions {
        out.extend_from_slice(ext);
    }
    out
}

fn build_auth_data_assertion(rp_id: &str, flags: u8, sign_count: u32) -> Vec<u8> {
    let mut out = Vec::with_capacity(37);
    out.extend_from_slice(&sha256(rp_id.as_bytes()));
    out.push(flags);
    out.extend_from_slice(&sign_count.to_be_bytes());
    out
}

fn build_attestation_object(fmt: &str, auth_data: Vec<u8>) -> Vec<u8> {
    let mut map = BTreeMap::new();
    map.insert(Value::Text("fmt".to_string()), Value::Text(fmt.to_string()));
    map.insert(
        Value::Text("attStmt".to_string()),
        Value::Map(BTreeMap::new()),
    );
    map.insert(Value::Text("authData".to_string()), Value::Bytes(auth_data));
    serde_cbor::to_vec(&Value::Map(map)).expect("encode attestationObject")
}

fn encode_client_data(
    ceremony_type: &str,
    challenge: &str,
    origin: &str,
    cross_origin: Option<bool>,
) -> Vec<u8> {
    let mut obj = serde_json::json!({
        "type": ceremony_type,
        "challenge": challenge,
        "origin": origin,
    });
    if let Some(flag) = cross_origin {
        obj["crossOrigin"] = serde_json::Value::Bool(flag);
    }
    serde_json::to_vec(&obj).expect("serialize clientDataJSON")
}

fn build_registration_response(
    credential_id: &[u8],
    raw_id: Option<&[u8]>,
    client_data_json: &[u8],
    attestation_object: &[u8],
) -> RegistrationResponse {
    RegistrationResponse {
        id: URL_SAFE_NO_PAD.encode(credential_id),
        raw_id: raw_id.map(|bytes| URL_SAFE_NO_PAD.encode(bytes)),
        cred_type: Some("public-key".to_string()),
        response: RegistrationAuthenticatorResponse {
            client_data_json: URL_SAFE_NO_PAD.encode(client_data_json),
            attestation_object: URL_SAFE_NO_PAD.encode(attestation_object),
        },
    }
}

fn signed_assertion_payload(auth_data: &[u8], client_data_json: &[u8]) -> Vec<u8> {
    let mut payload = Vec::with_capacity(auth_data.len() + 32);
    payload.extend_from_slice(auth_data);
    payload.extend_from_slice(&sha256(client_data_json));
    payload
}

fn build_es256_auth_response(
    signing_key: &P256SigningKey,
    credential_id: &[u8],
    challenge: &str,
    origin: &str,
    rp_id: &str,
    flags: u8,
    sign_count: u32,
) -> AuthenticationResponse {
    let client_data = encode_client_data("webauthn.get", challenge, origin, Some(false));
    let auth_data = build_auth_data_assertion(rp_id, flags, sign_count);
    let signed_data = signed_assertion_payload(&auth_data, &client_data);
    let signature: P256Signature = signing_key.sign(&signed_data);
    let der = signature.to_der().as_bytes().to_vec();
    AuthenticationResponse {
        id: URL_SAFE_NO_PAD.encode(credential_id),
        raw_id: Some(URL_SAFE_NO_PAD.encode(credential_id)),
        cred_type: Some("public-key".to_string()),
        response: AuthenticationAuthenticatorResponse {
            client_data_json: URL_SAFE_NO_PAD.encode(&client_data),
            authenticator_data: URL_SAFE_NO_PAD.encode(&auth_data),
            signature: URL_SAFE_NO_PAD.encode(&der),
            user_handle: None,
        },
    }
}

fn register_es256_fixture(
    config: &WebAuthnConfig,
    ctx: &Ctx,
    signing_key: &P256SigningKey,
    credential_id: &[u8],
    flags: u8,
    sign_count: u32,
) -> RegisteredCredential {
    let (options, pending) =
        start_registration(config, &test_user(), &[], ctx).expect("start registration");
    let client_data =
        encode_client_data("webauthn.create", &options.challenge, ORIGIN, Some(false));
    let auth_data = build_auth_data_registration(
        RP_ID,
        flags,
        sign_count,
        [0x11; 16],
        credential_id,
        &cose_es256_key(signing_key),
        None,
    );
    let attestation = build_attestation_object("none", auth_data);
    let response = build_registration_response(
        credential_id,
        Some(credential_id),
        &client_data,
        &attestation,
    );
    finish_registration(config, &pending, &response, ctx).expect("finish registration")
}

#[test]
fn es256_registration_and_authentication_round_trip() {
    let config = default_config().with_require_user_verification(true);
    let (ctx, clock) = ctx_at(1_700_000_000);
    let signing_key = p256_signing_key(0x42);
    let cred_id = b"es256-credential-01";
    let exclude = vec![b"existing-cred".to_vec()];

    let (reg_options, pending_reg) =
        start_registration(&config, &test_user(), &exclude, &ctx).expect("start registration");

    let reg_json = serde_json::to_value(&reg_options).expect("serialize registration options");
    assert_eq!(reg_json["rp"]["id"], RP_ID);
    assert_eq!(reg_json["attestation"], "none");
    assert_eq!(
        reg_json["authenticatorSelection"]["userVerification"],
        "required"
    );
    assert_eq!(
        reg_json["authenticatorSelection"]["residentKey"],
        "preferred"
    );
    assert_eq!(reg_json["pubKeyCredParams"][0]["alg"], -7);
    assert_eq!(reg_json["pubKeyCredParams"][1]["alg"], -8);
    assert_eq!(reg_json["excludeCredentials"].as_array().unwrap().len(), 1);
    assert!(!format!("{pending_reg:?}").contains(&reg_options.challenge));

    let pending_reg_roundtrip: PendingRegistration =
        serde_json::from_str(&serde_json::to_string(&pending_reg).unwrap()).unwrap();

    let client_data = encode_client_data("webauthn.create", &reg_options.challenge, ORIGIN, None);
    let auth_data = build_auth_data_registration(
        RP_ID,
        FLAG_UP | FLAG_UV | FLAG_BE | FLAG_BS | FLAG_AT,
        0,
        [0xAA; 16],
        cred_id,
        &cose_es256_key(&signing_key),
        None,
    );
    let attestation = build_attestation_object("none", auth_data);
    let reg_response =
        build_registration_response(cred_id, Some(cred_id), &client_data, &attestation);

    let registered = finish_registration(&config, &pending_reg_roundtrip, &reg_response, &ctx)
        .expect("finish ES256 registration");
    assert_eq!(registered.credential_id, cred_id);
    assert_eq!(registered.algorithm, CoseAlgorithm::Es256);
    assert_eq!(registered.sign_count, 0);
    assert_eq!(registered.aaguid, [0xAA; 16]);
    assert!(registered.backup_eligible);
    assert!(registered.backup_state);

    clock.advance_wall(Duration::from_secs(30));
    let (auth_options, pending_auth) =
        start_authentication(&config, &[cred_id.to_vec()], &ctx).expect("start authentication");
    let auth_json = serde_json::to_value(&auth_options).expect("serialize auth options");
    assert_eq!(auth_json["rpId"], RP_ID);
    assert_eq!(auth_json["userVerification"], "required");
    assert_eq!(auth_json["allowCredentials"].as_array().unwrap().len(), 1);

    let pending_auth_roundtrip: PendingAuthentication =
        serde_json::from_str(&serde_json::to_string(&pending_auth).unwrap()).unwrap();

    let stored: StoredCredential = registered.into();
    let auth_response = build_es256_auth_response(
        &signing_key,
        cred_id,
        &auth_options.challenge,
        ORIGIN,
        RP_ID,
        FLAG_UP | FLAG_UV | FLAG_BE,
        1,
    );

    let verified = finish_authentication(
        &config,
        &pending_auth_roundtrip,
        &stored,
        &auth_response,
        &ctx,
    )
    .expect("finish ES256 authentication");
    assert_eq!(verified.credential_id, cred_id);
    assert_eq!(verified.sign_count, 1);
    assert!(verified.user_verified);
    assert!(verified.backup_eligible);
    assert!(!verified.backup_state);
}

#[test]
fn eddsa_registration_and_authentication_round_trip() {
    let config = default_config();
    let (ctx, _) = ctx_at(1_700_000_000);
    let key_pair = ed25519_key_pair(0x33);
    let cred_id = b"eddsa-credential-01";

    let (reg_options, pending_reg) =
        start_registration(&config, &test_user(), &[], &ctx).expect("start registration");
    let client_data = encode_client_data("webauthn.create", &reg_options.challenge, ORIGIN, None);
    let auth_data = build_auth_data_registration(
        RP_ID,
        FLAG_UP | FLAG_AT,
        0,
        [0x22; 16],
        cred_id,
        &cose_eddsa_key(&key_pair),
        None,
    );
    let attestation = build_attestation_object("none", auth_data);
    let reg_response =
        build_registration_response(cred_id, Some(cred_id), &client_data, &attestation);

    let registered = finish_registration(&config, &pending_reg, &reg_response, &ctx)
        .expect("finish EdDSA registration");
    assert_eq!(registered.algorithm, CoseAlgorithm::EdDsa);

    let (auth_options, pending_auth) =
        start_authentication(&config, &[], &ctx).expect("start authentication");
    let auth_client_data =
        encode_client_data("webauthn.get", &auth_options.challenge, ORIGIN, None);
    let auth_data = build_auth_data_assertion(RP_ID, FLAG_UP | FLAG_UV, 0);
    let signed_data = signed_assertion_payload(&auth_data, &auth_client_data);
    let signature = key_pair.sk.sign(&signed_data, None);

    let auth_response = AuthenticationResponse {
        id: URL_SAFE_NO_PAD.encode(cred_id),
        raw_id: None,
        cred_type: None,
        response: AuthenticationAuthenticatorResponse {
            client_data_json: URL_SAFE_NO_PAD.encode(&auth_client_data),
            authenticator_data: URL_SAFE_NO_PAD.encode(&auth_data),
            signature: URL_SAFE_NO_PAD.encode(signature.as_slice()),
            user_handle: Some(URL_SAFE_NO_PAD.encode(b"user-handle-001")),
        },
    };

    let stored: StoredCredential = registered.into();
    let verified = finish_authentication(&config, &pending_auth, &stored, &auth_response, &ctx)
        .expect("finish EdDSA authentication");
    assert_eq!(verified.sign_count, 0);
    assert!(verified.user_verified);
}

#[test]
fn registration_with_trailing_cbor_extensions_succeeds() {
    let config = default_config();
    let (ctx, _) = ctx_at(1_700_000_000);
    let signing_key = p256_signing_key(0x55);
    let cred_id = b"ext-cred-01";

    let mut ext_map = BTreeMap::new();
    ext_map.insert(
        Value::Text("credProps".to_string()),
        Value::Map({
            let mut inner = BTreeMap::new();
            inner.insert(Value::Text("rk".to_string()), Value::Bool(true));
            inner
        }),
    );
    let ext_bytes = serde_cbor::to_vec(&Value::Map(ext_map)).unwrap();

    let (options, pending) =
        start_registration(&config, &test_user(), &[], &ctx).expect("start registration");
    let client_data = encode_client_data("webauthn.create", &options.challenge, ORIGIN, None);
    let auth_data = build_auth_data_registration(
        RP_ID,
        FLAG_UP | FLAG_AT | FLAG_ED,
        0,
        [0x00; 16],
        cred_id,
        &cose_es256_key(&signing_key),
        Some(&ext_bytes),
    );
    let attestation = build_attestation_object("none", auth_data);
    let response = build_registration_response(cred_id, Some(cred_id), &client_data, &attestation);

    let registered = finish_registration(&config, &pending, &response, &ctx)
        .expect("registration with ED succeeds");
    assert_eq!(registered.credential_id, cred_id);
}

#[test]
fn sign_count_synced_and_hardware_replay_rules() {
    let config = default_config();
    let (ctx, _) = ctx_at(1_700_000_000);
    let signing_key = p256_signing_key(0x77);
    let cred_id = b"counter-cred";
    let registered =
        register_es256_fixture(&config, &ctx, &signing_key, cred_id, FLAG_UP | FLAG_AT, 0);
    let mut stored: StoredCredential = registered.into();

    // Synced passkey: 0 -> 0 succeeds.
    let (opts, pending) = start_authentication(&config, &[], &ctx).unwrap();
    let resp = build_es256_auth_response(
        &signing_key,
        cred_id,
        &opts.challenge,
        ORIGIN,
        RP_ID,
        FLAG_UP,
        0,
    );
    let verified = finish_authentication(&config, &pending, &stored, &resp, &ctx).unwrap();
    assert_eq!(verified.sign_count, 0);

    // Hardware counter: 0 -> 1 -> 2 succeeds.
    let (opts, pending) = start_authentication(&config, &[], &ctx).unwrap();
    let resp = build_es256_auth_response(
        &signing_key,
        cred_id,
        &opts.challenge,
        ORIGIN,
        RP_ID,
        FLAG_UP,
        1,
    );
    let verified = finish_authentication(&config, &pending, &stored, &resp, &ctx).unwrap();
    stored.sign_count = verified.sign_count;
    assert_eq!(stored.sign_count, 1);

    let (opts, pending) = start_authentication(&config, &[], &ctx).unwrap();
    let resp = build_es256_auth_response(
        &signing_key,
        cred_id,
        &opts.challenge,
        ORIGIN,
        RP_ID,
        FLAG_UP,
        2,
    );
    let verified = finish_authentication(&config, &pending, &stored, &resp, &ctx).unwrap();
    stored.sign_count = verified.sign_count;
    assert_eq!(stored.sign_count, 2);

    // Replay: 2 -> 2 fails.
    let (opts, pending) = start_authentication(&config, &[], &ctx).unwrap();
    let resp = build_es256_auth_response(
        &signing_key,
        cred_id,
        &opts.challenge,
        ORIGIN,
        RP_ID,
        FLAG_UP,
        2,
    );
    assert_eq!(
        finish_authentication(&config, &pending, &stored, &resp, &ctx),
        Err(WebAuthnError::SignCountReplay {
            stored: 2,
            received: 2
        })
    );

    // Replay: 2 -> 1 fails.
    let (opts, pending) = start_authentication(&config, &[], &ctx).unwrap();
    let resp = build_es256_auth_response(
        &signing_key,
        cred_id,
        &opts.challenge,
        ORIGIN,
        RP_ID,
        FLAG_UP,
        1,
    );
    assert_eq!(
        finish_authentication(&config, &pending, &stored, &resp, &ctx),
        Err(WebAuthnError::SignCountReplay {
            stored: 2,
            received: 1
        })
    );
}

#[test]
fn rejects_expired_challenge_and_missing_entropy() {
    let config = default_config().with_challenge_ttl_secs(60);
    let (ctx, clock) = ctx_at(1_700_000_000);
    let signing_key = p256_signing_key(0x12);
    let cred_id = b"expiry-cred";

    let (reg_opts, pending_reg) = start_registration(&config, &test_user(), &[], &ctx).unwrap();
    let client_data = encode_client_data("webauthn.create", &reg_opts.challenge, ORIGIN, None);
    let auth_data = build_auth_data_registration(
        RP_ID,
        FLAG_UP | FLAG_AT,
        0,
        [0; 16],
        cred_id,
        &cose_es256_key(&signing_key),
        None,
    );
    let reg_resp = build_registration_response(
        cred_id,
        Some(cred_id),
        &client_data,
        &build_attestation_object("none", auth_data),
    );
    clock.advance_wall(Duration::from_secs(60));
    assert_eq!(
        finish_registration(&config, &pending_reg, &reg_resp, &ctx),
        Err(WebAuthnError::ChallengeExpired)
    );

    let ctx_no_env = Ctx::fixed(Arc::clone(&clock) as Arc<dyn Clock>);
    let _ = ctx_no_env.remove::<foundation_context::env::Env>();
    assert!(matches!(
        start_registration(&config, &test_user(), &[], &ctx_no_env),
        Err(WebAuthnError::MissingContext(_))
    ));
}

#[test]
fn rejects_invalid_client_data_checks() {
    let config = default_config();
    let (ctx, _) = ctx_at(1_700_000_000);
    let signing_key = p256_signing_key(0x21);
    let cred_id = b"client-data-cred";
    let stored: StoredCredential =
        register_es256_fixture(&config, &ctx, &signing_key, cred_id, FLAG_UP | FLAG_AT, 0).into();

    // Wrong challenge.
    let (_opts, pending) = start_authentication(&config, &[], &ctx).unwrap();
    let wrong_challenge = URL_SAFE_NO_PAD.encode([0xFFu8; 32]);
    let resp = build_es256_auth_response(
        &signing_key,
        cred_id,
        &wrong_challenge,
        ORIGIN,
        RP_ID,
        FLAG_UP,
        0,
    );
    assert_eq!(
        finish_authentication(&config, &pending, &stored, &resp, &ctx),
        Err(WebAuthnError::ChallengeMismatch)
    );

    // Wrong origin.
    let (opts, pending) = start_authentication(&config, &[], &ctx).unwrap();
    let resp = build_es256_auth_response(
        &signing_key,
        cred_id,
        &opts.challenge,
        "https://evil.example",
        RP_ID,
        FLAG_UP,
        0,
    );
    assert_eq!(
        finish_authentication(&config, &pending, &stored, &resp, &ctx),
        Err(WebAuthnError::OriginMismatch(
            "https://evil.example".to_string()
        ))
    );

    // crossOrigin: true disallowed by default, allowed when configured.
    let (opts, pending) = start_authentication(&config, &[], &ctx).unwrap();
    let client_data = encode_client_data("webauthn.get", &opts.challenge, ORIGIN, Some(true));
    let auth_data = build_auth_data_assertion(RP_ID, FLAG_UP, 0);
    let sig: P256Signature = signing_key.sign(&signed_assertion_payload(&auth_data, &client_data));
    let cross_resp = AuthenticationResponse {
        id: URL_SAFE_NO_PAD.encode(cred_id),
        raw_id: Some(URL_SAFE_NO_PAD.encode(cred_id)),
        cred_type: Some("public-key".to_string()),
        response: AuthenticationAuthenticatorResponse {
            client_data_json: URL_SAFE_NO_PAD.encode(&client_data),
            authenticator_data: URL_SAFE_NO_PAD.encode(&auth_data),
            signature: URL_SAFE_NO_PAD.encode(sig.to_der().as_bytes()),
            user_handle: None,
        },
    };
    assert_eq!(
        finish_authentication(&config, &pending, &stored, &cross_resp, &ctx),
        Err(WebAuthnError::CrossOriginDisallowed)
    );
    let cross_config = config.clone().with_allow_cross_origin(true);
    assert!(finish_authentication(&cross_config, &pending, &stored, &cross_resp, &ctx).is_ok());

    // Wrong ceremony type.
    let (opts, pending) = start_authentication(&config, &[], &ctx).unwrap();
    let bad_type_cd = encode_client_data("webauthn.create", &opts.challenge, ORIGIN, None);
    let sig: P256Signature = signing_key.sign(&signed_assertion_payload(&auth_data, &bad_type_cd));
    let bad_type_resp = AuthenticationResponse {
        id: URL_SAFE_NO_PAD.encode(cred_id),
        raw_id: Some(URL_SAFE_NO_PAD.encode(cred_id)),
        cred_type: Some("public-key".to_string()),
        response: AuthenticationAuthenticatorResponse {
            client_data_json: URL_SAFE_NO_PAD.encode(&bad_type_cd),
            authenticator_data: URL_SAFE_NO_PAD.encode(&auth_data),
            signature: URL_SAFE_NO_PAD.encode(sig.to_der().as_bytes()),
            user_handle: None,
        },
    };
    assert_eq!(
        finish_authentication(&config, &pending, &stored, &bad_type_resp, &ctx),
        Err(WebAuthnError::WrongCeremonyType {
            expected: "webauthn.get",
            actual: "webauthn.create".to_string(),
        })
    );
}

#[test]
fn rejects_bad_auth_data_flags_and_rp_id_hash() {
    let config = default_config().with_require_user_verification(true);
    let (ctx, _) = ctx_at(1_700_000_000);
    let signing_key = p256_signing_key(0x61);
    let cred_id = b"flags-cred";
    let stored: StoredCredential = register_es256_fixture(
        &config,
        &ctx,
        &signing_key,
        cred_id,
        FLAG_UP | FLAG_UV | FLAG_AT,
        0,
    )
    .into();

    // Wrong rpIdHash.
    let (opts, pending) = start_authentication(&config, &[], &ctx).unwrap();
    let resp = build_es256_auth_response(
        &signing_key,
        cred_id,
        &opts.challenge,
        ORIGIN,
        "other.example.com",
        FLAG_UP | FLAG_UV,
        0,
    );
    assert_eq!(
        finish_authentication(&config, &pending, &stored, &resp, &ctx),
        Err(WebAuthnError::RpIdHashMismatch)
    );

    // Missing UP flag.
    let (opts, pending) = start_authentication(&config, &[], &ctx).unwrap();
    let resp = build_es256_auth_response(
        &signing_key,
        cred_id,
        &opts.challenge,
        ORIGIN,
        RP_ID,
        FLAG_UV,
        0,
    );
    assert_eq!(
        finish_authentication(&config, &pending, &stored, &resp, &ctx),
        Err(WebAuthnError::UserNotPresent)
    );

    // Missing UV flag when required.
    let (opts, pending) = start_authentication(&config, &[], &ctx).unwrap();
    let resp = build_es256_auth_response(
        &signing_key,
        cred_id,
        &opts.challenge,
        ORIGIN,
        RP_ID,
        FLAG_UP,
        0,
    );
    assert_eq!(
        finish_authentication(&config, &pending, &stored, &resp, &ctx),
        Err(WebAuthnError::UserNotVerified)
    );
}

#[test]
fn rejects_tampered_signature_wrong_key_and_credential_mismatch() {
    let config = default_config();
    let (ctx, _) = ctx_at(1_700_000_000);
    let signing_key = p256_signing_key(0x44);
    let wrong_key = p256_signing_key(0x99);
    let cred_id = b"sig-cred";
    let stored: StoredCredential =
        register_es256_fixture(&config, &ctx, &signing_key, cred_id, FLAG_UP | FLAG_AT, 0).into();

    // Tampered signature.
    let (opts, pending) = start_authentication(&config, &[], &ctx).unwrap();
    let mut resp = build_es256_auth_response(
        &signing_key,
        cred_id,
        &opts.challenge,
        ORIGIN,
        RP_ID,
        FLAG_UP,
        0,
    );
    let mut sig_bytes = URL_SAFE_NO_PAD.decode(&resp.response.signature).unwrap();
    let last = sig_bytes.len() - 1;
    sig_bytes[last] ^= 0x01;
    resp.response.signature = URL_SAFE_NO_PAD.encode(&sig_bytes);
    assert_eq!(
        finish_authentication(&config, &pending, &stored, &resp, &ctx),
        Err(WebAuthnError::SignatureVerificationFailed)
    );

    // Wrong signing key.
    let (opts, pending) = start_authentication(&config, &[], &ctx).unwrap();
    let resp = build_es256_auth_response(
        &wrong_key,
        cred_id,
        &opts.challenge,
        ORIGIN,
        RP_ID,
        FLAG_UP,
        0,
    );
    assert_eq!(
        finish_authentication(&config, &pending, &stored, &resp, &ctx),
        Err(WebAuthnError::SignatureVerificationFailed)
    );

    // Mismatched credential ID on authentication.
    let (opts, pending) = start_authentication(&config, &[], &ctx).unwrap();
    let resp = build_es256_auth_response(
        &signing_key,
        b"other-cred",
        &opts.challenge,
        ORIGIN,
        RP_ID,
        FLAG_UP,
        0,
    );
    assert_eq!(
        finish_authentication(&config, &pending, &stored, &resp, &ctx),
        Err(WebAuthnError::CredentialIdMismatch)
    );

    // Mismatched raw_id on registration.
    let (opts, pending) = start_registration(&config, &test_user(), &[], &ctx).unwrap();
    let client_data = encode_client_data("webauthn.create", &opts.challenge, ORIGIN, None);
    let auth_data = build_auth_data_registration(
        RP_ID,
        FLAG_UP | FLAG_AT,
        0,
        [0; 16],
        cred_id,
        &cose_es256_key(&signing_key),
        None,
    );
    let reg_resp = build_registration_response(
        cred_id,
        Some(b"wrong-raw-id"),
        &client_data,
        &build_attestation_object("none", auth_data),
    );
    assert_eq!(
        finish_registration(&config, &pending, &reg_resp, &ctx),
        Err(WebAuthnError::CredentialIdMismatch)
    );
}

#[test]
fn rejects_oversized_payloads_malformed_cbor_and_invalid_config() {
    let config = default_config().with_max_client_data_bytes(64);
    let (ctx, _) = ctx_at(1_700_000_000);
    let (opts, pending) = start_registration(&config, &test_user(), &[], &ctx).unwrap();
    let oversized_client_data = vec![b'a'; 65];
    let resp = build_registration_response(
        b"cred",
        Some(b"cred"),
        &oversized_client_data,
        &build_attestation_object("none", build_auth_data_assertion(RP_ID, FLAG_UP, 0)),
    );
    assert!(matches!(
        finish_registration(&config, &pending, &resp, &ctx),
        Err(WebAuthnError::PayloadTooLarge {
            field: "clientDataJSON",
            ..
        })
    ));

    // Malformed CBOR attestationObject.
    let normal = default_config();
    let client_data = encode_client_data("webauthn.create", &opts.challenge, ORIGIN, None);
    let bad_cbor = build_registration_response(b"cred", Some(b"cred"), &client_data, &[0xFF, 0xFE]);
    assert!(matches!(
        finish_registration(&normal, &pending, &bad_cbor, &ctx),
        Err(WebAuthnError::InvalidAttestation(_))
    ));

    // Unsupported COSE algorithm (-257 RS256).
    let mut rs256_map = BTreeMap::new();
    rs256_map.insert(Value::Integer(1), Value::Integer(3));
    rs256_map.insert(Value::Integer(3), Value::Integer(-257));
    rs256_map.insert(Value::Integer(-1), Value::Bytes(vec![0u8; 32]));
    let rs256_cose = serde_cbor::to_vec(&Value::Map(rs256_map)).unwrap();
    let auth_data = build_auth_data_registration(
        RP_ID,
        FLAG_UP | FLAG_AT,
        0,
        [0; 16],
        b"rs-cred",
        &rs256_cose,
        None,
    );
    let rs_resp = build_registration_response(
        b"rs-cred",
        Some(b"rs-cred"),
        &client_data,
        &build_attestation_object("none", auth_data),
    );
    assert_eq!(
        finish_registration(&normal, &pending, &rs_resp, &ctx),
        Err(WebAuthnError::UnsupportedAlgorithm(-257))
    );

    // Invalid configuration cases.
    assert!(matches!(
        WebAuthnConfig::new(RP_ID, RP_NAME)
            .with_origin(ORIGIN)
            .with_challenge_bytes(15)
            .validate(),
        Err(WebAuthnError::InvalidConfig(_))
    ));
    assert!(matches!(
        WebAuthnConfig::new("https://auth.example.com", RP_NAME)
            .with_origin(ORIGIN)
            .validate(),
        Err(WebAuthnError::InvalidConfig(_))
    ));
    assert!(matches!(
        WebAuthnConfig::new(RP_ID, RP_NAME)
            .with_origin("https://auth.example.com/")
            .validate(),
        Err(WebAuthnError::InvalidConfig(_))
    ));
}

#[test]
fn rejects_missing_at_flag_and_bad_extension_framing() {
    let config = default_config();
    let (ctx, _) = ctx_at(1_700_000_000);
    let signing_key = p256_signing_key(0x31);
    let cred_id = b"framing-cred";
    let (opts, pending) = start_registration(&config, &test_user(), &[], &ctx).unwrap();
    let client_data = encode_client_data("webauthn.create", &opts.challenge, ORIGIN, None);

    // Missing AT flag on registration.
    let no_at = build_auth_data_assertion(RP_ID, FLAG_UP, 0);
    let resp = build_registration_response(
        cred_id,
        Some(cred_id),
        &client_data,
        &build_attestation_object("none", no_at),
    );
    assert_eq!(
        finish_registration(&config, &pending, &resp, &ctx),
        Err(WebAuthnError::MissingAttestedCredentialData)
    );

    // Unexpected trailing bytes when ED flag is clear.
    let trailing_no_ed = build_auth_data_registration(
        RP_ID,
        FLAG_UP | FLAG_AT,
        0,
        [0; 16],
        cred_id,
        &cose_es256_key(&signing_key),
        Some(&[0xA0]),
    );
    let resp = build_registration_response(
        cred_id,
        Some(cred_id),
        &client_data,
        &build_attestation_object("none", trailing_no_ed),
    );
    assert!(matches!(
        finish_registration(&config, &pending, &resp, &ctx),
        Err(WebAuthnError::InvalidAuthenticatorData(_))
    ));

    // ED flag set with empty extensions.
    let ed_empty = build_auth_data_registration(
        RP_ID,
        FLAG_UP | FLAG_AT | FLAG_ED,
        0,
        [0; 16],
        cred_id,
        &cose_es256_key(&signing_key),
        None,
    );
    let resp = build_registration_response(
        cred_id,
        Some(cred_id),
        &client_data,
        &build_attestation_object("none", ed_empty),
    );
    assert!(matches!(
        finish_registration(&config, &pending, &resp, &ctx),
        Err(WebAuthnError::InvalidAuthenticatorData(_))
    ));

    // ED flag set with non-map extension payload.
    let non_map = serde_cbor::to_vec(&Value::Text("not-a-map".to_string())).unwrap();
    let ed_non_map = build_auth_data_registration(
        RP_ID,
        FLAG_UP | FLAG_AT | FLAG_ED,
        0,
        [0; 16],
        cred_id,
        &cose_es256_key(&signing_key),
        Some(&non_map),
    );
    let resp = build_registration_response(
        cred_id,
        Some(cred_id),
        &client_data,
        &build_attestation_object("none", ed_non_map),
    );
    assert!(matches!(
        finish_registration(&config, &pending, &resp, &ctx),
        Err(WebAuthnError::InvalidAuthenticatorData(_))
    ));
}

#[test]
fn rejects_invalid_cose_key_coordinates() {
    let config = default_config();
    let (ctx, _) = ctx_at(1_700_000_000);
    let cred_id = b"bad-cose-cred";
    let (opts, pending) = start_registration(&config, &test_user(), &[], &ctx).unwrap();
    let client_data = encode_client_data("webauthn.create", &opts.challenge, ORIGIN, None);

    // Invalid COSE key with truncated x coordinate.
    let mut bad_cose_map = BTreeMap::new();
    bad_cose_map.insert(Value::Integer(1), Value::Integer(2));
    bad_cose_map.insert(Value::Integer(3), Value::Integer(-7));
    bad_cose_map.insert(Value::Integer(-1), Value::Integer(1));
    bad_cose_map.insert(Value::Integer(-2), Value::Bytes(vec![1, 2, 3]));
    bad_cose_map.insert(Value::Integer(-3), Value::Bytes(vec![0u8; 32]));
    let bad_cose = serde_cbor::to_vec(&Value::Map(bad_cose_map)).unwrap();
    let bad_key_auth_data = build_auth_data_registration(
        RP_ID,
        FLAG_UP | FLAG_AT,
        0,
        [0; 16],
        cred_id,
        &bad_cose,
        None,
    );
    let resp = build_registration_response(
        cred_id,
        Some(cred_id),
        &client_data,
        &build_attestation_object("none", bad_key_auth_data),
    );
    assert!(matches!(
        finish_registration(&config, &pending, &resp, &ctx),
        Err(WebAuthnError::InvalidPublicKey(_))
    ));
}

#[test]
fn rejects_oversized_credential_id_and_pending_rp_mismatch() {
    let config = default_config().with_max_credential_id_bytes(8);
    let (ctx, _) = ctx_at(1_700_000_000);
    assert!(matches!(
        start_authentication(&config, &[vec![0u8; 9]], &ctx),
        Err(WebAuthnError::PayloadTooLarge {
            field: "credential_id",
            actual: 9,
            max: 8
        })
    ));

    let normal = default_config();
    let signing_key = p256_signing_key(0x73);
    let cred_id = b"rp-mismatch";
    let (opts, mut pending) = start_registration(&normal, &test_user(), &[], &ctx).unwrap();
    pending.rp_id = "other.example.com".to_string();
    let client_data = encode_client_data("webauthn.create", &opts.challenge, ORIGIN, None);
    let auth_data = build_auth_data_registration(
        RP_ID,
        FLAG_UP | FLAG_AT,
        0,
        [0; 16],
        cred_id,
        &cose_es256_key(&signing_key),
        None,
    );
    let resp = build_registration_response(
        cred_id,
        Some(cred_id),
        &client_data,
        &build_attestation_object("none", auth_data),
    );
    assert_eq!(
        finish_registration(&normal, &pending, &resp, &ctx),
        Err(WebAuthnError::RpIdHashMismatch)
    );
}
