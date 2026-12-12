//! Native OAuth client tests.

// The native OAuth client is absent on wasm32.
#![cfg(not(target_arch = "wasm32"))]

use std::sync::Arc;

use foundation_auth::native::oauth::NativeOAuth;
use foundation_auth::shared::oauth::{OAuthConfig, OAuthManager, PkceChallenge};
use foundation_auth::shared::oauth_token::OAuthToken;
use foundation_context::{Ctx, MonotonicClock};

fn test_clock() -> Ctx {
    let ctx = Ctx::fixed(Arc::new(MonotonicClock::new()));
    ctx.store(foundation_core::env::simulated(&ctx, 1).expect("simulated env"));
    ctx
}

fn entropy() -> foundation_context::env::SeededEntropy {
    foundation_context::env::SeededEntropy::new(7)
}

#[test]
fn test_oauth_config_builder() {
    let config = OAuthConfig::builder()
        .client_id("test_client_id")
        .client_secret("test_client_secret")
        .authorization_url("https://auth.example.com/oauth/authorize")
        .token_url("https://auth.example.com/oauth/token")
        .redirect_uri("https://app.example.com/callback")
        .scope("openid")
        .scope("profile")
        .scope("email")
        .pkce_enabled(true)
        .build();

    assert_eq!(config.client_id, "test_client_id");
    assert_eq!(config.client_secret, Some("test_client_secret".to_string()));
    assert_eq!(config.scopes.len(), 3);
    assert!(config.pkce_enabled);
}

#[test]
fn test_oauth_config_validation() {
    let config = OAuthConfig::default();
    assert!(config.validate().is_err());

    let config = OAuthConfig::builder()
        .client_id("test")
        .authorization_url("https://auth.example.com")
        .token_url("https://auth.example.com/token")
        .redirect_uri("https://app.example.com/callback")
        .build();
    assert!(config.validate().is_ok());
}

#[test]
fn test_pkce_challenge_generation() {
    let challenge = PkceChallenge::generate(&entropy()).expect("seeded");
    assert_eq!(challenge.code_verifier.len(), 43);
    assert_eq!(challenge.code_challenge.len(), 43);
    assert_eq!(challenge.challenge_method, "S256");
}

#[test]
fn test_state_generation() {
    let entropy = entropy();
    let state1 = OAuthManager::generate_state(&entropy).expect("seeded");
    let state2 = OAuthManager::generate_state(&entropy).expect("seeded");
    assert_ne!(state1, state2);
    assert!(state1.len() > 30);
}

#[test]
fn test_state_validation() {
    let state = "test_state_value";
    assert!(OAuthManager::validate_state(state, state));
    assert!(!OAuthManager::validate_state(state, "different_state"));
}

#[test]
fn test_authorization_url_generation() {
    let config = OAuthConfig::builder()
        .client_id("test_client")
        .authorization_url("https://auth.example.com/oauth/authorize")
        .token_url("https://auth.example.com/oauth/token")
        .redirect_uri("https://app.example.com/callback")
        .scope("openid profile")
        .pkce_enabled(true)
        .build();

    let manager = NativeOAuth::new(config);
    let entropy = entropy();
    let state = OAuthManager::generate_state(&entropy).expect("seeded");
    let (url, pkce) = manager
        .manager()
        .get_authorization_url(&state, &entropy)
        .unwrap();

    assert!(url.contains("response_type=code"));
    assert!(url.contains("client_id=test_client"));
    assert!(url.contains("redirect_uri=https%3A%2F%2Fapp.example.com%2Fcallback"));
    assert!(url.contains(&format!("state={state}")));
    assert!(url.contains("scope=openid+profile"));
    assert!(pkce.is_some());
    assert!(url.contains("code_challenge="));
    assert!(url.contains("code_challenge_method=S256"));
}

#[test]
fn test_oauth_token_conversion() {
    let oauth_token = OAuthToken {
        access_token: "access_123".to_string(),
        token_type: "Bearer".to_string(),
        expires_in: Some(3600),
        refresh_token: Some("refresh_456".to_string()),
        scope: Some("openid profile".to_string()),
        id_token: None,
    };

    let ctx = test_clock();
    let jwt_token = oauth_token.into_jwt_token(&ctx).unwrap();
    assert_eq!(jwt_token.access_token(), "access_123");
    assert_eq!(jwt_token.refresh_token(), Some("refresh_456".to_string()));
    assert!(!jwt_token.is_expired(&ctx));
}
