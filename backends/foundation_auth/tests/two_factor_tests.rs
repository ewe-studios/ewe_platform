// The native test suite reads the operating system clock.
#![cfg(not(target_arch = "wasm32"))]

use std::sync::Arc;

use foundation_auth::{BackupCodeSet, TOTPSecret, TwoFactorChallenge};
use foundation_context::env::SeededEntropy;
use foundation_context::{Ctx, MonotonicClock};

fn test_clock() -> Ctx {
    let ctx = Ctx::fixed(Arc::new(MonotonicClock::new()));
    ctx.store(foundation_core::env::simulated(&ctx, 1).expect("simulated env"));
    ctx
}

fn entropy() -> SeededEntropy {
    SeededEntropy::new(7)
}

#[test]
fn test_totp_secret_generation() {
    let ctx = test_clock();
    let secret = TOTPSecret::generate(&entropy()).expect("seeded");
    let code = secret.now(&ctx);
    assert_eq!(code.len(), 6);
    assert!(code.chars().all(char::is_numeric));
}

#[test]
fn test_totp_verify_current_code() {
    let ctx = test_clock();
    let secret = TOTPSecret::generate(&entropy()).expect("seeded");
    let code = secret.now(&ctx);
    assert!(secret.verify(&code, 1, &ctx));
}

#[test]
fn test_totp_verify_wrong_code() {
    let ctx = test_clock();
    let secret = TOTPSecret::generate(&entropy()).expect("seeded");
    assert!(!secret.verify("000000", 1, &ctx));
}

#[test]
fn test_totp_deterministic() {
    let secret = TOTPSecret::from_bytes(vec![0xAB; 32]);
    let ts = 1_700_000_000;
    let code1 = secret.code_at(ts);
    let code2 = secret.code_at(ts);
    assert_eq!(code1, code2);
}

#[test]
fn test_totp_base32() {
    let secret = TOTPSecret::generate(&entropy()).expect("seeded");
    let b32 = secret.to_base32();
    assert_ne!(b32, "");
    assert!(b32.chars().all(|c| c.is_ascii_alphanumeric()));
}

#[test]
fn test_totp_debug_redacted() {
    let secret = TOTPSecret::generate(&entropy()).expect("seeded");
    let debug = format!("{secret:?}");
    assert!(debug.contains("redacted"));
    assert!(!debug.contains("secret: ["));
}

#[test]
fn test_backup_code_generation() {
    let (codes, stored) = BackupCodeSet::generate(10, 8, &entropy()).expect("seeded");
    assert_eq!(codes.len(), 10);
    assert_eq!(stored.remaining(), 10);
}

#[test]
fn test_backup_code_validation() {
    let (codes, mut stored) = BackupCodeSet::generate(5, 8, &entropy()).expect("seeded");
    let first = &codes[0];
    stored.validate(first).unwrap();
    assert_eq!(stored.remaining(), 4);
}

#[test]
fn test_backup_code_single_use() {
    let (codes, mut stored) = BackupCodeSet::generate(5, 8, &entropy()).expect("seeded");
    let first = &codes[0];
    stored.validate(first).unwrap();
    assert!(stored.validate(first).is_err());
}

#[test]
fn test_backup_code_invalid() {
    let (_, mut stored) = BackupCodeSet::generate(5, 8, &entropy()).expect("seeded");
    assert!(stored.validate("invalidcode").is_err());
}

#[test]
fn test_two_factor_challenge_attempts() {
    let mut challenge = TwoFactorChallenge::new("ch1".to_string());
    assert!(challenge.is_active());
    assert_eq!(challenge.attempts_left, 3);

    challenge.record_attempt();
    assert!(challenge.is_active());
    assert_eq!(challenge.attempts_left, 2);

    challenge.record_attempt();
    assert!(challenge.is_active());
    assert_eq!(challenge.attempts_left, 1);

    challenge.record_attempt();
    assert!(!challenge.is_active());
    assert_eq!(challenge.attempts_left, 0);
}

#[test]
fn test_two_factor_challenge_complete() {
    let mut challenge = TwoFactorChallenge::new("ch1".to_string());
    challenge.complete();
    assert!(challenge.completed);
    assert!(!challenge.is_active());
}
