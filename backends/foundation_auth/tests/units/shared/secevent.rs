//! RFC 8417 Security Event Token (SET) and revocation middleware tests.

use std::sync::Arc;

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use foundation_auth::shared::auth_token::AuthToken;
use foundation_auth::shared::jwt::{
    JwtAlgorithm, JwtSigningKey, JwtVerifier, JwtVerifierConfig, PublicKeySource,
    SecurityEventKind, SecurityEventSubject, SecurityEventToken, SECEVENT_TYP,
};
use foundation_auth::shared::middleware::{
    require_auth_async, require_auth_with_revocation, AuthContext, GuardResult,
    InMemoryRevocationList,
};
use foundation_auth::shared::types::ConfidentialText;
use foundation_context::{Ctx, MonotonicClock};
use foundation_core::valtron::BlockingFutureExt;

fn test_ctx() -> Ctx {
    let ctx = Ctx::fixed(Arc::new(MonotonicClock::new()));
    ctx.store(foundation_core::env::simulated(&ctx, 1).expect("simulated env"));
    ctx
}

fn verifier_for(key: &JwtSigningKey, iss: &str, aud: &str) -> JwtVerifier {
    JwtVerifier::from_config(JwtVerifierConfig {
        allowed_algorithms: vec![JwtAlgorithm::EdDSA],
        issuer: Some(iss.to_string()),
        audience: Some(aud.to_string()),
        key_id: Some("k1".to_string()),
        public_key: PublicKeySource::Pem(key.public_key_pem().expect("public pem")),
    })
    .expect("verifier")
}

#[test]
fn set_sign_and_verify_roundtrip_without_exp() {
    let key = JwtSigningKey::generate_ed25519();
    let event = SecurityEventToken::new(
        "https://auth.example.com",
        "https://app.example.com",
        "evt-1",
        1_700_000_000,
        Some(SecurityEventSubject::iss_sub(
            "https://auth.example.com",
            "user-1",
        )),
        &SecurityEventKind::AccountDisabled,
    );

    let jwt = key.sign_security_event(&event, Some("k1")).expect("sign");
    let parts: Vec<&str> = jwt.split('.').collect();
    assert_eq!(parts.len(), 3);

    let header: serde_json::Value =
        serde_json::from_slice(&URL_SAFE_NO_PAD.decode(parts[0]).expect("header b64"))
            .expect("header json");
    let payload: serde_json::Value =
        serde_json::from_slice(&URL_SAFE_NO_PAD.decode(parts[1]).expect("payload b64"))
            .expect("payload json");
    assert_eq!(header["typ"], SECEVENT_TYP);
    assert_eq!(header["kid"], "k1");
    assert!(payload.get("exp").is_none(), "SET must not contain exp");

    let verifier = verifier_for(&key, "https://auth.example.com", "https://app.example.com");
    let verified = verifier
        .verify_security_event(&jwt, 1_700_000_010)
        .expect("verify SET");
    assert_eq!(verified.jti, "evt-1");
    assert_eq!(verified.subject_sub(), Some("user-1"));
    assert_eq!(
        verified.event_kinds(),
        vec![SecurityEventKind::AccountDisabled]
    );
}

#[test]
fn set_verifier_rejects_regular_jwt_and_exp_claim() {
    let ctx = test_ctx();
    let key = JwtSigningKey::generate_ed25519();
    let verifier = verifier_for(&key, "https://auth.example.com", "https://app.example.com");

    // A regular access JWT has typ="JWT" and exp.
    let regular = key
        .sign_claims(
            &serde_json::json!({
                "iss": "https://auth.example.com",
                "aud": "https://app.example.com",
                "sub": "user-1",
                "exp": 1_700_000_600u64,
            }),
            &ctx,
        )
        .expect("sign regular jwt");
    assert!(verifier
        .verify_security_event(&regular, 1_700_000_010)
        .is_err());

    // Even with typ="secevent+jwt", a token containing exp must be rejected.
    let mut with_exp = jwt_simple::claims::JWTClaims {
        issued_at: Some(jwt_simple::prelude::UnixTimeStamp::from_secs(1_700_000_000)),
        expires_at: Some(jwt_simple::prelude::UnixTimeStamp::from_secs(1_700_000_600)),
        invalid_before: None,
        audiences: Some(jwt_simple::claims::Audiences::AsString(
            "https://app.example.com".into(),
        )),
        issuer: Some("https://auth.example.com".into()),
        jwt_id: Some("evt-exp".into()),
        subject: None,
        nonce: None,
        custom: serde_json::json!({
            "events": {
                "https://schemas.openid.net/secevent/risc/event-type/account-disabled": {}
            }
        }),
    };
    with_exp.expires_at = Some(jwt_simple::prelude::UnixTimeStamp::from_secs(1_700_000_600));
    let JwtSigningKey::Ed25519(ref kp) = key else {
        panic!("expected Ed25519");
    };
    use jwt_simple::prelude::EdDSAKeyPairLike;
    let bad = kp
        .clone()
        .with_key_id("k1")
        .sign_with_options(
            with_exp,
            &jwt_simple::common::HeaderOptions {
                signature_type: Some(SECEVENT_TYP.into()),
                ..Default::default()
            },
        )
        .expect("sign bad set");
    assert!(verifier.verify_security_event(&bad, 1_700_000_010).is_err());
}

#[test]
fn set_verifier_rejects_wrong_issuer_audience_and_tampered_signature() {
    let key = JwtSigningKey::generate_ed25519();
    let event = SecurityEventToken::new(
        "https://auth.example.com",
        "https://app.example.com",
        "evt-2",
        1_700_000_000,
        Some(SecurityEventSubject::iss_sub(
            "https://auth.example.com",
            "user-2",
        )),
        &SecurityEventKind::IdentityMerged {
            primary_sub: "user-1".into(),
            merged_sub: "user-2".into(),
        },
    );
    let jwt = key.sign_security_event(&event, Some("k1")).expect("sign");

    let wrong_iss = verifier_for(&key, "https://other.example.com", "https://app.example.com");
    assert!(wrong_iss
        .verify_security_event(&jwt, 1_700_000_010)
        .is_err());

    let wrong_aud = verifier_for(
        &key,
        "https://auth.example.com",
        "https://other.example.com",
    );
    assert!(wrong_aud
        .verify_security_event(&jwt, 1_700_000_010)
        .is_err());

    let mut tampered = jwt.clone();
    tampered.push('A');
    let ok_verifier = verifier_for(&key, "https://auth.example.com", "https://app.example.com");
    assert!(ok_verifier
        .verify_security_event(&tampered, 1_700_000_010)
        .is_err());

    let decoded = ok_verifier
        .verify_security_event(&jwt, 1_700_000_010)
        .expect("valid");
    assert_eq!(
        decoded.event_kinds(),
        vec![SecurityEventKind::IdentityMerged {
            primary_sub: "user-1".into(),
            merged_sub: "user-2".into(),
        }]
    );
}

#[test]
fn set_identifier_changed_roundtrip() {
    let key = JwtSigningKey::generate_ed25519();
    let event = SecurityEventToken::new(
        "https://auth.example.com",
        "https://app.example.com",
        "evt-id",
        1_700_000_000,
        Some(SecurityEventSubject::iss_sub(
            "https://auth.example.com",
            "user-9",
        )),
        &SecurityEventKind::IdentifierChanged {
            new_value: Some("new-name".into()),
        },
    );
    let jwt = key.sign_security_event(&event, Some("k1")).expect("sign");
    let verifier = verifier_for(&key, "https://auth.example.com", "https://app.example.com");
    let decoded = verifier
        .verify_security_event(&jwt, 1_700_000_005)
        .expect("verify");
    assert_eq!(
        decoded.event_kinds(),
        vec![SecurityEventKind::IdentifierChanged {
            new_value: Some("new-name".into()),
        }]
    );
}

#[test]
fn revocation_list_rejects_tokens_at_or_before_set_iat() {
    let ctx = test_ctx();
    let now = foundation_compact::time::unix_seconds(ctx.clock().wall_now());
    let list = InMemoryRevocationList::new();
    let disabled = SecurityEventToken::new(
        "https://auth.example.com",
        "https://app.example.com",
        "evt-disable",
        u64::try_from(now).unwrap_or(0),
        Some(SecurityEventSubject::iss_sub(
            "https://auth.example.com",
            "user-1",
        )),
        &SecurityEventKind::AccountDisabled,
    );
    list.ingest_security_event(&disabled);

    let make_auth = move |iat: i64| {
        AuthContext::new("/api".into(), None, None)
            .with_sub("user-1")
            .with_issued_at(iat)
            .with_token(AuthToken::OAuth {
                access_token: ConfidentialText::new("tok"),
                refresh_token: None,
                token_type: "Bearer".into(),
                expires_at: now + 3600,
                scope: Some("openid".into()),
            })
    };

    assert!(matches!(
        require_auth_with_revocation(make_auth(now), &ctx, &list),
        GuardResult::Revoked
    ));
    assert!(matches!(
        require_auth_with_revocation(make_auth(now - 10), &ctx, &list),
        GuardResult::Revoked
    ));
    assert!(matches!(
        require_auth_with_revocation(make_auth(now + 1), &ctx, &list),
        GuardResult::Authorized(_)
    ));

    let auth_revoked = make_auth(now);
    let ctx_c = ctx.clone();
    let list_c = list.clone();
    let async_res = async move { require_auth_async(auth_revoked, &ctx_c, &list_c).await }.block();
    assert!(matches!(async_res, GuardResult::Revoked));

    let reenabled = SecurityEventToken::new(
        "https://auth.example.com",
        "https://app.example.com",
        "evt-enable",
        u64::try_from(now + 5).unwrap_or(0),
        Some(SecurityEventSubject::iss_sub(
            "https://auth.example.com",
            "user-1",
        )),
        &SecurityEventKind::AccountEnabled,
    );
    list.ingest_security_event(&reenabled);
    let auth_enabled = make_auth(now);
    let after_enable = async move { require_auth_async(auth_enabled, &ctx, &list).await }.block();
    assert!(matches!(after_enable, GuardResult::Authorized(_)));
}
