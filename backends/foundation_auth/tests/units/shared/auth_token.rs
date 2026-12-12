//! Shared `auth_token` tests.

use chrono::Utc;
use foundation_auth::shared::auth_token::AuthToken;
use foundation_auth::shared::types::ConfidentialText;
use foundation_context::{Ctx, MonotonicClock};
use std::sync::Arc;

fn test_clock() -> Ctx {
    let ctx = Ctx::fixed(Arc::new(MonotonicClock::new()));
    ctx.store(foundation_core::env::simulated(&ctx, 1).expect("simulated env"));
    ctx
}

#[test]
fn test_oauth_token_not_expired() {
    let future = Utc::now().timestamp() + 3600;
    let token = AuthToken::OAuth {
        access_token: ConfidentialText::new("tok".to_string()),
        refresh_token: None,
        token_type: "Bearer".to_string(),
        expires_at: future,
        scope: None,
    };
    assert!(!token.is_expired(&test_clock()));
}

#[test]
fn test_oauth_token_expired() {
    let past = Utc::now().timestamp() - 3600;
    let token = AuthToken::OAuth {
        access_token: ConfidentialText::new("tok".to_string()),
        refresh_token: None,
        token_type: "Bearer".to_string(),
        expires_at: past,
        scope: None,
    };
    assert!(token.is_expired(&test_clock()));
}

#[test]
fn test_api_key_never_expires() {
    let token = AuthToken::ApiKey {
        key: ConfidentialText::new("key123".to_string()),
    };
    assert!(!token.is_expired(&test_clock()));
}

#[test]
fn test_bearer_token_format() {
    let token = AuthToken::OAuth {
        access_token: ConfidentialText::new("abc".to_string()),
        refresh_token: None,
        token_type: "Bearer".to_string(),
        expires_at: Utc::now().timestamp() + 3600,
        scope: None,
    };
    assert_eq!(token.bearer_token(), Some("Bearer abc".to_string()));
}

#[test]
fn test_session_no_bearer() {
    let token = AuthToken::Session {
        session_id: "s1".to_string(),
        token: ConfidentialText::new("tok".to_string()),
        expires_at: Utc::now().timestamp() + 3600,
        cookie: None,
    };
    assert!(token.bearer_token().is_none());
}
