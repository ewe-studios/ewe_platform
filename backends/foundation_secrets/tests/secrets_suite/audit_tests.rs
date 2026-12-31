//! Durable Stream append-only audit log and owner-only per-vault read tests.

#![cfg(not(target_arch = "wasm32"))]

use std::sync::Arc;
use std::time::Duration;

use foundation_secrets::{
    AuditReaderRole, AuditStreamConfig, MemoryAuditStream, MemorySecretVaultStore,
    SecretAuditStream, SecretName, SecretScope, SecretValue, SecretVault, SecretsError,
    SqlAuditStream, VaultName,
};

use crate::common::{test_ctx, test_sealer, test_turso_store};

async fn exercise_audit_stream<A: SecretAuditStream>(audit: Arc<A>) {
    let (ctx, clock) = test_ctx(303);
    let store = Arc::new(MemorySecretVaultStore::new());
    let prod_name = VaultName::new("acme-prod").expect("prod vault");
    let dev_name = VaultName::new("acme-dev").expect("dev vault");

    let prod_vault = SecretVault::new(
        prod_name.clone(),
        Arc::clone(&store),
        test_sealer("kek-prod", 3, &ctx),
        Arc::clone(&audit),
        ctx.clone(),
    );
    prod_vault
        .ensure_registered()
        .await
        .expect("register prod vault");

    let dev_vault = SecretVault::new(
        dev_name.clone(),
        store,
        test_sealer("kek-dev", 4, &ctx),
        Arc::clone(&audit),
        ctx,
    );
    dev_vault
        .ensure_registered()
        .await
        .expect("register dev vault");

    let scope = SecretScope::new("prod").expect("scope");
    let name = SecretName::new("webhook_secret").expect("name");

    prod_vault
        .put_secret("owner", &scope, &name, &SecretValue::new("whsec_123"))
        .await
        .expect("put prod");
    clock.advance_wall(Duration::from_secs(5));
    dev_vault
        .put_secret("owner", &scope, &name, &SecretValue::new("whsec_dev"))
        .await
        .expect("put dev");
    clock.advance_wall(Duration::from_secs(5));
    prod_vault
        .get_secret("worker-a", &scope, &name)
        .await
        .expect("get prod");
    clock.advance_wall(Duration::from_secs(5));
    prod_vault
        .delete_secret("owner", &scope, &name)
        .await
        .expect("delete prod");

    // Non-owner service caller fails closed on both global and vault reads.
    let denied = audit
        .read_events(AuditReaderRole::ServiceCaller, 0, 50)
        .await
        .expect_err("service caller must not read audit stream");
    assert!(matches!(denied, SecretsError::Forbidden(_)));

    let denied_vault = audit
        .read_vault_events(AuditReaderRole::ServiceCaller, &prod_name, 0, 50)
        .await
        .expect_err("service caller must not read vault audit stream");
    assert!(matches!(denied_vault, SecretsError::Forbidden(_)));

    // Platform owner reads vault-filtered events in monotonic sequence order.
    let prod_only = audit
        .read_vault_events(AuditReaderRole::PlatformOwner, &prod_name, 0, 50)
        .await
        .expect("owner reads prod events");
    assert_eq!(prod_only.len(), 3);
    assert!(prod_only.iter().all(|e| e.vault == "acme-prod"));
    assert_eq!(prod_only[0].seq, 1);
    assert_eq!(prod_only[0].action, "secret.put");
    assert_eq!(prod_only[1].seq, 3);
    assert_eq!(prod_only[1].action, "secret.get");
    assert_eq!(
        prod_only[1].timestamp_ms - prod_only[0].timestamp_ms,
        10_000
    );
    assert_eq!(prod_only[2].seq, 4);
    assert_eq!(prod_only[2].action, "secret.delete");

    let dev_only = audit
        .read_vault_events(AuditReaderRole::PlatformOwner, &dev_name, 0, 50)
        .await
        .expect("owner reads dev events");
    assert_eq!(dev_only.len(), 1);
    assert_eq!(dev_only[0].vault, "acme-dev");
    assert_eq!(dev_only[0].seq, 2);

    // Cursor pagination with since_seq works per vault.
    let tail = audit
        .read_vault_events(AuditReaderRole::PlatformOwner, &prod_name, 1, 1)
        .await
        .expect("page 2");
    assert_eq!(tail.len(), 1);
    assert_eq!(tail[0].seq, 3);
}

#[test]
fn memory_audit_stream_owner_only_and_monotonic() {
    futures_lite::future::block_on(async {
        let audit = Arc::new(MemoryAuditStream::new(AuditStreamConfig::default()));
        exercise_audit_stream(audit).await;
    });
}

#[foundation_core::valtron::valtron_test]
async fn sql_audit_stream_owner_only_and_monotonic() {
    let db = test_turso_store().await;
    let audit = Arc::new(SqlAuditStream::new(db, AuditStreamConfig::default()));
    exercise_audit_stream(audit).await;
}
