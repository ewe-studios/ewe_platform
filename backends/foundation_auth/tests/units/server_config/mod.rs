//! `IdpConfig` and `PasswordPolicy` tests.

use foundation_auth::server::config::{IdpConfig, PasswordPolicy};
use foundation_context::{Ctx, MonotonicClock};
use std::sync::Arc;
use std::time::Duration;

fn ctx() -> Ctx {
    let ctx = Ctx::fixed(Arc::new(MonotonicClock::new()));
    ctx.store(foundation_testing::dst::simulated_env(&ctx, 1));
    ctx
}

#[test]
fn test_default_config() {
    let config = IdpConfig::new("https://auth.example.com".into(), &ctx()).expect("env");
    assert_eq!(config.issuer_url, "https://auth.example.com");
    assert_eq!(config.access_token_ttl, Duration::from_mins(15));
    assert_eq!(config.refresh_token_ttl, Duration::from_hours(168));
    assert!(config.require_pkce);
}

#[test]
fn test_config_builder() {
    let config = IdpConfig::new("https://auth.example.com".into(), &ctx())
        .expect("env")
        .with_access_token_ttl(Duration::from_mins(30))
        .with_require_pkce(false);
    assert_eq!(config.access_token_ttl, Duration::from_mins(30));
    assert!(!config.require_pkce);
}

#[test]
fn test_password_policy_defaults() {
    let policy = PasswordPolicy::default();
    assert_eq!(policy.min_length, 12);
    assert!(policy.require_uppercase);
    assert_eq!(policy.max_failed_attempts, 5);
}

#[test]
fn test_config_debug() {
    let config = IdpConfig::new("https://auth.example.com".into(), &ctx()).expect("env");
    let debug = format!("{config:?}");
    assert!(debug.contains("IdpConfig"));
}
