use std::sync::Arc;

use foundation_auth::{
    JwtAlgorithm, JwtSigningKey, JwtVerifier, JwtVerifierConfig, PublicKeySource,
};
use foundation_context::{Ctx, MonotonicClock};
use jwt_simple::prelude::{ES256KeyPair, RS256KeyPair};
use serde_json::json;

#[test]
fn prior_signing_keys_verify_old_and_current_tokens() {
    let ctx = Ctx::fixed(Arc::new(MonotonicClock::new()));
    ctx.store(foundation_core::env::simulated(&ctx, 1).expect("simulated environment"));

    let cases = [
        (
            JwtAlgorithm::EdDSA,
            JwtSigningKey::from_pem(include_str!("../../fixtures/test-only-ed25519-key.pem"))
                .expect("load stored Ed25519 key"),
            include_str!("../../fixtures/jwt-012-ed25519.txt"),
        ),
        (
            JwtAlgorithm::RS256,
            JwtSigningKey::RS256(
                RS256KeyPair::from_pem(include_str!("../../fixtures/rsa-pkcs8-key.pem"))
                    .expect("load RSA test key"),
            ),
            include_str!("../../fixtures/jwt-012-rs256.txt"),
        ),
        (
            JwtAlgorithm::ES256,
            JwtSigningKey::ES256(
                ES256KeyPair::from_pem(include_str!("../../fixtures/p256-pkcs8-key.pem"))
                    .expect("load P-256 test key"),
            ),
            include_str!("../../fixtures/jwt-012-es256.txt"),
        ),
    ];

    for (algorithm, key, prior) in cases {
        let verifier = JwtVerifier::from_config(JwtVerifierConfig {
            allowed_algorithms: vec![algorithm],
            issuer: None,
            audience: None,
            key_id: None,
            public_key: PublicKeySource::Pem(
                key.public_key_pem().expect("encode verification key"),
            ),
        })
        .expect("load verification key");
        // Version 0.12.14 generates these fixtures with a fixed issue time.
        let prior = verifier.verify_at(prior.trim(), 1_700_000_100);
        assert_eq!(prior.expect("verify prior token").sub, "legacy-fixture");

        let current = key
            .sign_claims(&json!({ "sub": "current", "scope": "read" }), &ctx)
            .expect("sign current token");
        let claims = verifier.verify(&current).expect("verify current token");
        assert_eq!(claims.sub, "current");
        assert_eq!(claims.scope.as_deref(), Some("read"));
    }
}
