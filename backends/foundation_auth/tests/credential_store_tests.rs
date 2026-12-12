//! Verify credential storage and its Turso backend.

// The Turso backend and the temporary directory are native only.
#![cfg(all(not(target_arch = "wasm32"), feature = "turso"))]
// The `#[valtron_test]` bodies build a `TursoStorage` and await its methods,
// forcing a `Send` check through the `turso` crate's deep async chain. That
// overflows the default recursion limit (128); raise it here (the depth is in
// the external `turso` dependency).
#![recursion_limit = "256"]

use std::sync::Arc;

#[cfg(feature = "turso")]
use foundation_auth::shared::credential_store::OAuthTokenStore;
use foundation_auth::shared::credential_store::{
    CredentialStorage, CredentialStore, StoredCredential,
};
#[cfg(feature = "turso")]
use foundation_auth::shared::oauth_token::OAuthToken;
use foundation_context::{Ctx, MonotonicClock};
use foundation_core::valtron::valtron_test;
use foundation_db::{StorageBackend, StorageProvider};

fn test_clock() -> Ctx {
    let ctx = Ctx::fixed(Arc::new(MonotonicClock::new()));
    ctx.store(foundation_core::env::simulated(&ctx, 1).expect("simulated env"));
    ctx
}

#[cfg(feature = "turso")]
async fn sqlite_store() -> (CredentialStorage, tempfile::TempDir) {
    let dir = tempfile::tempdir().expect("tempdir");
    let db_path = dir.path().join("auth.sqlite");
    let url = db_path.to_str().expect("non-utf8 tempdir path").to_owned();
    let store = CredentialStorage::turso(&url, foundation_context::Ctx::host())
        .await
        .expect("init turso credential storage");
    (store, dir)
}

#[cfg(feature = "turso")]
#[valtron_test]
async fn sqlite_store_basic_roundtrip() {
    let (store, _dir) = sqlite_store().await;

    store
        .set("test_key", "test_value")
        .await
        .expect("Failed to set credential");

    let value: String = store
        .get("test_key")
        .await
        .expect("Failed to get credential")
        .expect("Credential not found");
    assert_eq!(value, "test_value");

    assert!(store
        .exists("test_key")
        .await
        .expect("Failed to check existence"));
    assert!(!store
        .exists("nonexistent")
        .await
        .expect("Failed to check existence"));

    store
        .delete("test_key")
        .await
        .expect("Failed to delete credential");
    assert!(!store
        .exists("test_key")
        .await
        .expect("Failed to check existence"));
}

#[cfg(feature = "turso")]
#[valtron_test]
async fn sqlite_store_oauth_helpers() {
    let (store, _dir) = sqlite_store().await;

    let token = OAuthToken {
        access_token: "access_123".to_string(),
        token_type: "Bearer".to_string(),
        expires_in: Some(3600),
        refresh_token: Some("refresh_456".to_string()),
        scope: Some("openid profile".to_string()),
        id_token: None,
    };

    store
        .store_oauth_token("test_provider", &token)
        .await
        .expect("Failed to store OAuth token");

    let retrieved = store
        .get_oauth_token("test_provider")
        .await
        .expect("Failed to get OAuth token")
        .expect("OAuth token not found");
    assert_eq!(retrieved.access_token, "access_123");
    assert_eq!(retrieved.refresh_token, Some("refresh_456".to_string()));

    store
        .store_oauth_state("test_state", "verifier_abc", 9_999_999_999)
        .await
        .expect("Failed to store OAuth state");

    let state = store
        .get_oauth_state("test_state")
        .await
        .expect("Failed to get OAuth state")
        .expect("OAuth state not found");
    assert_eq!(state.code_verifier, "verifier_abc");
    assert!(!state.is_expired(&test_clock()));
}

#[cfg(feature = "turso")]
#[valtron_test]
async fn sqlite_store_list_keys_filters_by_prefix() {
    let (store, _dir) = sqlite_store().await;

    store.set("oauth:provider1", "value1").await.unwrap();
    store.set("oauth:provider2", "value2").await.unwrap();
    store.set("jwt:token", "value3").await.unwrap();

    let keys = store.list_keys(None).await.unwrap();
    assert_eq!(keys.len(), 3);

    let keys = store.list_keys(Some("oauth:")).await.unwrap();
    assert_eq!(keys.len(), 2);
    assert!(keys.contains(&"oauth:provider1".to_string()));
    assert!(keys.contains(&"oauth:provider2".to_string()));
}

#[test]
fn stored_credential_tracks_access() {
    let ctx = test_clock();
    let mut stored = StoredCredential::new("secret_data", &ctx);
    assert!(stored.created_at > 0);
    assert!(stored.last_accessed_at.is_none());

    stored.mark_accessed(&ctx);
    assert!(stored.last_accessed_at.is_some());
}

#[valtron_test]
async fn credential_storage_wraps_arbitrary_provider() {
    let provider = StorageProvider::new(StorageBackend::Memory)
        .await
        .expect("Initialize the memory provider");
    let store = CredentialStorage::new(provider);
    store.set("k", "v").await.unwrap();
    let got: String = store.get("k").await.unwrap().unwrap();
    assert_eq!(got, "v");
}
