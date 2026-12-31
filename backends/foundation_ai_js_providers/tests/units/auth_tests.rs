//! Unit and property tests for explicit authentication modes (`auth.rs`).

use std::collections::BTreeSet;

use foundation_ai_js_providers::{AuthMode, AuthModeKind, CloudCredentials, ErrorCategory};
use proptest::prelude::*;

#[test]
fn valid_auth_modes_pass_validation_and_report_kind() {
    let api_key = AuthMode::api_key("sk-valid-secret-key");
    assert_eq!(api_key.kind(), AuthModeKind::ApiKey);
    assert!(api_key.validate().is_ok());

    let bearer = AuthMode::bearer_token("tok-valid-bearer");
    assert_eq!(bearer.kind(), AuthModeKind::BearerToken);
    assert!(bearer.validate().is_ok());

    let cloud_secret = CloudCredentials::with_secret_key("AKIA12345678", "secret-val", "us-east-1");
    assert!(cloud_secret.validate().is_ok());
    let cloud_mode = AuthMode::cloud_credentials(cloud_secret);
    assert_eq!(cloud_mode.kind(), AuthModeKind::CloudCredentials);
    assert!(cloud_mode.validate().is_ok());

    let cloud_session_only = CloudCredentials {
        access_key_id: "AKIA12345678".to_string(),
        secret_access_key: None,
        session_token: Some("session-tok-abc".to_string()),
        private_key: None,
        region: "eu-west-1".to_string(),
    };
    assert!(cloud_session_only.validate().is_ok());

    let cloud_private_key_only = CloudCredentials {
        access_key_id: "service-acct".to_string(),
        secret_access_key: None,
        session_token: None,
        private_key: Some("-----BEGIN PRIVATE KEY-----".to_string()),
        region: "us-central1".to_string(),
    };
    assert!(cloud_private_key_only.validate().is_ok());
}

#[test]
fn empty_and_whitespace_credentials_are_rejected_with_authentication_error() {
    for blank in ["", " ", "\t\r\n"] {
        let key_err = AuthMode::api_key(blank).validate().unwrap_err();
        assert_eq!(key_err.category, ErrorCategory::Authentication);

        let tok_err = AuthMode::bearer_token(blank).validate().unwrap_err();
        assert_eq!(tok_err.category, ErrorCategory::Authentication);

        let access_err = CloudCredentials::with_secret_key(blank, "secret-123", "us-east-1")
            .validate()
            .unwrap_err();
        assert_eq!(access_err.category, ErrorCategory::Authentication);

        let region_err = CloudCredentials::with_secret_key("AKIA123", "secret-123", blank)
            .validate()
            .unwrap_err();
        assert_eq!(region_err.category, ErrorCategory::Authentication);

        let secret_err = CloudCredentials::with_secret_key("AKIA123", blank, "us-east-1")
            .validate()
            .unwrap_err();
        assert_eq!(secret_err.category, ErrorCategory::Authentication);

        let session_err = CloudCredentials::with_secret_key("AKIA123", "secret-123", "us-east-1")
            .with_session_token(blank)
            .validate()
            .unwrap_err();
        assert_eq!(session_err.category, ErrorCategory::Authentication);

        let priv_err = CloudCredentials::with_secret_key("AKIA123", "secret-123", "us-east-1")
            .with_private_key(blank)
            .validate()
            .unwrap_err();
        assert_eq!(priv_err.category, ErrorCategory::Authentication);
    }

    let missing_all_secrets = CloudCredentials {
        access_key_id: "AKIA123".to_string(),
        secret_access_key: None,
        session_token: None,
        private_key: None,
        region: "us-east-1".to_string(),
    };
    let err = missing_all_secrets.validate().unwrap_err();
    assert_eq!(err.category, ErrorCategory::Authentication);
}

#[test]
fn debug_formatting_redacts_all_secret_fields() {
    let api_secret = "sk-super-secret-api-9999";
    let api_dbg = format!("{:?}", AuthMode::api_key(api_secret));
    assert!(!api_dbg.contains(api_secret));
    assert!(api_dbg.contains("<redacted>"));

    let bearer_secret = "bearer-super-secret-8888";
    let bearer_dbg = format!("{:?}", AuthMode::bearer_token(bearer_secret));
    assert!(!bearer_dbg.contains(bearer_secret));
    assert!(bearer_dbg.contains("<redacted>"));

    let cloud =
        CloudCredentials::with_secret_key("AKIA-SECRET-ID", "aws-secret-key-val", "us-west-2")
            .with_session_token("aws-session-token-val")
            .with_private_key("pem-private-key-val");
    let cloud_dbg = format!("{:?}", AuthMode::cloud_credentials(cloud));
    assert!(!cloud_dbg.contains("AKIA-SECRET-ID"));
    assert!(!cloud_dbg.contains("aws-secret-key-val"));
    assert!(!cloud_dbg.contains("aws-session-token-val"));
    assert!(!cloud_dbg.contains("pem-private-key-val"));
    assert!(cloud_dbg.contains("us-west-2"));
    assert!(cloud_dbg.contains("<redacted>"));
}

#[test]
fn allowlist_enforcement_and_secret_collection_work() {
    let mut allowed = BTreeSet::new();
    allowed.insert(AuthModeKind::ApiKey);
    allowed.insert(AuthModeKind::CloudCredentials);

    assert!(AuthMode::api_key("sk-ok")
        .validate_for_provider(&allowed)
        .is_ok());

    let disallowed = AuthMode::bearer_token("tok-valid")
        .validate_for_provider(&allowed)
        .unwrap_err();
    assert_eq!(disallowed.category, ErrorCategory::Authentication);

    let empty_allowed = BTreeSet::new();
    let empty_err = AuthMode::api_key("sk-ok")
        .validate_for_provider(&empty_allowed)
        .unwrap_err();
    assert_eq!(empty_err.category, ErrorCategory::Authentication);

    let cloud = CloudCredentials::with_secret_key("AKIA111", "sec222", "us-east-1")
        .with_session_token("sess333")
        .with_private_key("priv444");
    let secrets = AuthMode::cloud_credentials(cloud).collect_secrets();
    assert_eq!(
        secrets,
        vec![
            "AKIA111".to_string(),
            "sec222".to_string(),
            "sess333".to_string(),
            "priv444".to_string()
        ]
    );

    assert_eq!(AuthModeKind::ApiKey.to_string(), "api_key");
    assert_eq!(AuthModeKind::BearerToken.to_string(), "bearer_token");
    assert_eq!(
        AuthModeKind::CloudCredentials.to_string(),
        "cloud_credentials"
    );
}

proptest! {
    #[test]
    fn prop_non_blank_secrets_validate_and_redact_in_debug(
        secret in "[A-Za-z0-9_!@#$%^&*()+=]{8,40}"
    ) {
        let api = AuthMode::api_key(secret.clone());
        let api_dbg = format!("{api:?}");
        prop_assert!(api.validate().is_ok());
        prop_assert!(!api_dbg.contains(&secret));
        prop_assert_eq!(api.collect_secrets(), vec![secret.clone()]);

        let bearer = AuthMode::bearer_token(secret.clone());
        let bearer_dbg = format!("{bearer:?}");
        prop_assert!(bearer.validate().is_ok());
        prop_assert!(!bearer_dbg.contains(&secret));
        prop_assert_eq!(bearer.collect_secrets(), vec![secret]);
    }

    #[test]
    fn prop_whitespace_only_credentials_fail_validation(
        blank in "[ \t\r\n]{0,16}"
    ) {
        let err = AuthMode::api_key(blank.clone()).validate().unwrap_err();
        prop_assert_eq!(err.category, ErrorCategory::Authentication);

        let err_b = AuthMode::bearer_token(blank).validate().unwrap_err();
        prop_assert_eq!(err_b.category, ErrorCategory::Authentication);
    }

    #[test]
    fn prop_allowlist_membership_matches_auth_kind(
        allow_api in any::<bool>(),
        allow_bearer in any::<bool>(),
        allow_cloud in any::<bool>(),
    ) {
        let mut allowed = BTreeSet::new();
        if allow_api {
            allowed.insert(AuthModeKind::ApiKey);
        }
        if allow_bearer {
            allowed.insert(AuthModeKind::BearerToken);
        }
        if allow_cloud {
            allowed.insert(AuthModeKind::CloudCredentials);
        }

        let api = AuthMode::api_key("sk-valid-key");
        prop_assert_eq!(api.validate_for_provider(&allowed).is_ok(), allow_api);

        let bearer = AuthMode::bearer_token("tok-valid-token");
        prop_assert_eq!(bearer.validate_for_provider(&allowed).is_ok(), allow_bearer);

        let cloud = AuthMode::cloud_credentials(
            CloudCredentials::with_secret_key("AKIAVALID", "secret-val", "us-east-1"),
        );
        prop_assert_eq!(cloud.validate_for_provider(&allowed).is_ok(), allow_cloud);
    }
}
