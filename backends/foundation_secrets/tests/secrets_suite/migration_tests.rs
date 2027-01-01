//! Crash-resumable per-vault Key Encryption Key (KEK) migration tests.

#![cfg(not(target_arch = "wasm32"))]

use std::sync::Arc;

use foundation_secrets::{
    AuditStreamConfig, MemoryAuditStream, MemorySecretVaultStore, MigrationStatus,
    SecretAuditStream, SecretName, SecretScope, SecretValue, SecretVault, SecretVaultStore,
    SqlAuditStream, SqlSecretVaultStore, VaultMigration, VaultMigrationConfig, VaultName,
};

use crate::common::{test_ctx, test_sealer, test_turso_store};

#[allow(clippy::too_many_lines)]
async fn exercise_crash_resumable_migration<S: SecretVaultStore, A: SecretAuditStream>(
    store: Arc<S>,
    audit: Arc<A>,
) {
    let (ctx, _clock) = test_ctx(202);
    let prod_name = VaultName::new("acme-prod").expect("prod vault");
    let dev_name = VaultName::new("acme-dev").expect("dev vault");

    let dev_sealer = test_sealer("kek-dev-v1", 5, &ctx);
    let old_prod_sealer = test_sealer("kek-prod-v1", 11, &ctx);
    let new_prod_sealer = test_sealer("kek-prod-v2", 22, &ctx);

    let dev_vault = SecretVault::new(
        dev_name.clone(),
        Arc::clone(&store),
        Arc::clone(&dev_sealer),
        Arc::clone(&audit),
        ctx.clone(),
    )
    .with_environment("dev");
    dev_vault.ensure_registered().await.expect("register dev");
    dev_vault
        .put_secret(
            "owner",
            &SecretScope::new("dev").expect("scope"),
            &SecretName::new("db_url").expect("name"),
            &SecretValue::new("postgres://dev-untouched"),
        )
        .await
        .expect("seed dev secret");

    let prod_vault_v1 = SecretVault::new(
        prod_name.clone(),
        Arc::clone(&store),
        Arc::clone(&old_prod_sealer),
        Arc::clone(&audit),
        ctx.clone(),
    )
    .with_environment("prod");
    prod_vault_v1
        .ensure_registered()
        .await
        .expect("register prod");

    let pairs = [
        ("shared", "alpha", "val-alpha-1"),
        ("shared", "beta", "val-beta-2"),
        ("shared", "gamma", "val-gamma-3"),
        ("prod", "db_url", "postgres://prod-secret"),
        ("prod", "jwt_key", "super-signing-secret"),
        ("prod", "stripe_key", "sk_live_migration_test"),
    ];

    for (scope, name, value) in pairs {
        prod_vault_v1
            .put_secret(
                "owner",
                &SecretScope::new(scope).expect("scope"),
                &SecretName::new(name).expect("name"),
                &SecretValue::new(value),
            )
            .await
            .expect("seed prod secret");
    }

    // Batch size 2 over 6 rows in `acme-prod` => 3 batches.
    let config = VaultMigrationConfig::default().with_batch_size(2);
    let step1 = VaultMigration::run_step(
        &prod_name,
        "rot-2026-01",
        store.as_ref(),
        old_prod_sealer.as_ref(),
        new_prod_sealer.as_ref(),
        "kek-prod-v2",
        &config,
        &ctx,
    )
    .await
    .expect("batch 1");
    assert_eq!(step1.vault, prod_name);
    assert_eq!(step1.status, MigrationStatus::InProgress);
    assert_eq!(step1.migrated_count, 2);
    assert!(step1.cursor_after.is_some());

    // Simulate a crash after batch 1: roll cursor back to None to prove already-migrated
    // rows are skipped without double-encryption or corruption.
    let mut persisted = store
        .get_migration_state(&prod_name, "rot-2026-01")
        .await
        .expect("read checkpoint")
        .expect("checkpoint exists");
    assert_eq!(persisted.status, MigrationStatus::InProgress);
    persisted.cursor_after = None;
    store
        .save_migration_state(&persisted)
        .await
        .expect("simulate stale cursor after crash");

    let finished = VaultMigration::run_to_completion(
        &prod_name,
        "rot-2026-01",
        store.as_ref(),
        old_prod_sealer.as_ref(),
        new_prod_sealer.as_ref(),
        "kek-prod-v2",
        &config,
        &ctx,
    )
    .await
    .expect("resume migration to completion");
    assert_eq!(finished.status, MigrationStatus::Completed);
    assert_eq!(finished.migrated_count, 6);

    // Calling run_to_completion again is a no-op idempotent return.
    let repeat = VaultMigration::run_to_completion(
        &prod_name,
        "rot-2026-01",
        store.as_ref(),
        old_prod_sealer.as_ref(),
        new_prod_sealer.as_ref(),
        "kek-prod-v2",
        &config,
        &ctx,
    )
    .await
    .expect("idempotent completion");
    assert_eq!(repeat.migrated_count, 6);

    // Vault registry updated `acme-prod` active_kek_id while leaving `acme-dev` untouched.
    let prod_meta = store
        .get_vault(&prod_name)
        .await
        .expect("get prod vault")
        .expect("prod exists");
    assert_eq!(prod_meta.active_kek_id, "kek-prod-v2");
    let dev_meta = store
        .get_vault(&dev_name)
        .await
        .expect("get dev vault")
        .expect("dev exists");
    assert_eq!(dev_meta.active_kek_id, "kek-dev-v1");

    // Fresh prod vault holding ONLY new_prod_sealer opens every secret cleanly.
    let prod_vault_v2 = SecretVault::new(
        prod_name.clone(),
        Arc::clone(&store),
        new_prod_sealer,
        audit,
        ctx,
    );
    for (scope, name, expected) in pairs {
        let scope = SecretScope::new(scope).expect("scope");
        let name = SecretName::new(name).expect("name");
        let opened = prod_vault_v2
            .get_secret("verifier", &scope, &name)
            .await
            .expect("open under new KEK");
        assert_eq!(opened.expose(), expected);
        let raw = store
            .get_record(&prod_name, &scope, &name)
            .await
            .expect("raw read")
            .expect("row exists");
        assert_eq!(raw.meta.kek_id, "kek-prod-v2");
        assert_eq!(raw.blob.kek_id, "kek-prod-v2");
    }

    // `acme-dev` secret remains sealed under `kek-dev-v1` and opens cleanly!
    let dev_opened = dev_vault
        .get_secret(
            "verifier",
            &SecretScope::new("dev").expect("scope"),
            &SecretName::new("db_url").expect("name"),
        )
        .await
        .expect("open dev secret");
    assert_eq!(dev_opened.expose(), "postgres://dev-untouched");
}

#[test]
fn memory_vault_crash_resumable_migration() {
    futures_lite::future::block_on(async {
        let store = Arc::new(MemorySecretVaultStore::new());
        let audit = Arc::new(MemoryAuditStream::default());
        exercise_crash_resumable_migration(store, audit).await;
    });
}

#[foundation_core::valtron::valtron_test]
async fn sql_vault_crash_resumable_migration() {
    let db = test_turso_store().await;
    let store = Arc::new(SqlSecretVaultStore::new(Arc::clone(&db)));
    let audit = Arc::new(SqlAuditStream::new(db, AuditStreamConfig::default()));
    exercise_crash_resumable_migration(store, audit).await;
}
