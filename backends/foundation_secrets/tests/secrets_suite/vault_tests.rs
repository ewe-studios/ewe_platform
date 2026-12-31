//! Named vault isolation, separate SQL tables, tags, environment locks, and
//! cross-vault Associated Data (AAD) tamper rejection tests.

#![cfg(not(target_arch = "wasm32"))]

use std::collections::BTreeSet;
use std::sync::Arc;

use foundation_db::QueryStore as _;
use foundation_secrets::{
    AuditReaderRole, AuditStreamConfig, MemoryAuditStream, MemorySecretVaultStore,
    SealedSecretRecord, SecretAuditStream, SecretName, SecretScope, SecretValue, SecretVault,
    SecretVaultManager, SecretVaultStore, SecretsError, SqlAuditStream, SqlSecretVaultStore,
    VaultName,
};

use crate::common::{test_ctx, test_sealer, test_turso_store};

#[test]
fn vault_name_validation_and_safe_sql_table_names() {
    let valid_dev = VaultName::new("acme-dev").expect("acme-dev valid");
    assert_eq!(valid_dev.sql_table_name(), "secret_vault_acme_dev");

    let valid_under = VaultName::new("team_alpha_01").expect("team_alpha_01 valid");
    assert_eq!(valid_under.sql_table_name(), "secret_vault_team_alpha_01");

    let max_len = "a".repeat(63);
    assert!(VaultName::new(&max_len).is_ok());

    let too_long = "a".repeat(64);
    assert!(matches!(
        VaultName::new(&too_long),
        Err(SecretsError::InvalidVaultName(_))
    ));

    for bad in [
        "",
        "Acme-Prod",
        "1vault",
        "-vault",
        "_vault",
        "acme.prod",
        "acme/prod",
        "acme prod",
        "acme;DROP TABLE secret_vaults",
        "acme' OR '1'='1",
    ] {
        assert!(
            matches!(VaultName::new(bad), Err(SecretsError::InvalidVaultName(_))),
            "expected InvalidVaultName for {bad:?}"
        );
    }
}

#[allow(clippy::too_many_lines)]
async fn exercise_named_vaults_crud_tags_locks_and_tamper<
    S: SecretVaultStore,
    A: SecretAuditStream,
>(
    store: Arc<S>,
    audit: Arc<A>,
) {
    let (ctx, _clock) = test_ctx(101);
    let dev_name = VaultName::new("acme-dev").expect("dev vault");
    let prod_name = VaultName::new("acme-prod").expect("prod vault");

    // Intentionally register TWO distinct KEKs on the manager.
    let dev_sealer = test_sealer("kek-dev-v1", 7, &ctx);
    let prod_sealer = test_sealer("kek-prod-v1", 9, &ctx);

    let manager = SecretVaultManager::new(Arc::clone(&store), Arc::clone(&audit), ctx.clone());
    manager
        .register_vault_sealer(dev_name.clone(), Arc::clone(&dev_sealer), Vec::new())
        .expect("register dev sealer");
    manager
        .register_vault_sealer(prod_name.clone(), Arc::clone(&prod_sealer), Vec::new())
        .expect("register prod sealer");

    let dev_rec = manager
        .create_vault(
            "owner",
            dev_name.clone(),
            Some("dev".to_string()),
            Some("kek-dev-v1".to_string()),
        )
        .await
        .expect("create acme-dev");
    assert_eq!(dev_rec.environment.as_deref(), Some("dev"));

    let prod_rec = manager
        .create_vault(
            "owner",
            prod_name.clone(),
            Some("prod".to_string()),
            Some("kek-prod-v1".to_string()),
        )
        .await
        .expect("create acme-prod");
    assert_eq!(prod_rec.environment.as_deref(), Some("prod"));

    // Table-name collision (`acme_prod` vs `acme-prod`) is rejected.
    let colliding = VaultName::new("acme_prod").expect("valid syntax");
    let collision_err = manager
        .create_vault(
            "owner",
            colliding,
            Some("prod".to_string()),
            Some("kek-prod-v1".to_string()),
        )
        .await
        .expect_err("colliding SQL table name must fail");
    assert!(matches!(collision_err, SecretsError::VaultAlreadyExists(_)));

    let dev_vault = manager.open_vault(&dev_name).await.expect("open acme-dev");
    let prod_vault = manager
        .open_vault(&prod_name)
        .await
        .expect("open acme-prod");

    // Environment lock allows matching env and fails closed on mismatch.
    prod_vault
        .check_environment_lock("prod")
        .await
        .expect("prod matches acme-prod");
    let env_mismatch = prod_vault
        .check_environment_lock("dev")
        .await
        .expect_err("dev must fail against acme-prod");
    assert!(matches!(
        env_mismatch,
        SecretsError::EnvironmentMismatch {
            ref vault,
            ref locked_env,
            ref requested_env
        } if vault == "acme-prod" && locked_env == "prod" && requested_env == "dev"
    ));

    let prod_scope = SecretScope::new("prod").expect("valid scope");
    let staging_scope = SecretScope::new("staging").expect("valid scope");
    let db_url = SecretName::new("database_url").expect("valid name");
    let api_key = SecretName::new("api_key").expect("valid name");

    let secret_v1 = SecretValue::new("postgres://prod-v1");
    assert_eq!(format!("{secret_v1:?}"), "<redacted>");

    let db_tags: BTreeSet<String> = ["database", "tier:critical"]
        .into_iter()
        .map(String::from)
        .collect();
    let meta_v1 = prod_vault
        .put_secret_with_tags("owner", &prod_scope, &db_url, &secret_v1, db_tags.clone())
        .await
        .expect("put v1");
    assert_eq!(meta_v1.vault, prod_name);
    assert_eq!(meta_v1.version, 1);
    assert_eq!(meta_v1.kek_id, "kek-prod-v1");
    assert_eq!(meta_v1.tags, db_tags);

    let loaded_v1 = prod_vault
        .get_secret("service-a", &prod_scope, &db_url)
        .await
        .expect("get v1");
    assert_eq!(loaded_v1.expose(), "postgres://prod-v1");

    // Current-value update increments version while preserving created_at.
    let secret_v2 = SecretValue::new("postgres://prod-v2");
    let meta_v2 = prod_vault
        .put_secret_with_tags("owner", &prod_scope, &db_url, &secret_v2, db_tags)
        .await
        .expect("put v2");
    assert_eq!(meta_v2.version, 2);
    assert_eq!(meta_v2.created_at, meta_v1.created_at);

    // Put a second secret with a different tag and verify optional tag filtering.
    let api_tags: BTreeSet<String> = ["payments"].into_iter().map(String::from).collect();
    prod_vault
        .put_secret_with_tags(
            "owner",
            &prod_scope,
            &api_key,
            &SecretValue::new("sk_prod_123"),
            api_tags,
        )
        .await
        .expect("put api_key");

    let all_in_scope = prod_vault
        .list_metadata("service-a", &prod_scope, None)
        .await
        .expect("list all");
    assert_eq!(all_in_scope.len(), 2);

    let db_only = prod_vault
        .list_metadata("service-a", &prod_scope, Some("database"))
        .await
        .expect("list tagged database");
    assert_eq!(db_only.len(), 1);
    assert_eq!(db_only[0].name, db_url);

    // Tampering test 1: swap blob from (acme-prod, prod, database_url) into
    // (acme-prod, staging, database_url).
    let raw_prod = store
        .get_record(&prod_name, &prod_scope, &db_url)
        .await
        .expect("raw read")
        .expect("prod record exists");
    let mut swapped_scope = SealedSecretRecord {
        meta: raw_prod.meta.clone(),
        blob: raw_prod.blob.clone(),
    };
    swapped_scope.meta.scope = staging_scope.clone();
    store
        .put_record(&prod_name, &swapped_scope)
        .await
        .expect("plant swapped-scope row");

    let err = prod_vault
        .get_secret("attacker", &staging_scope, &db_url)
        .await
        .expect_err("AAD must reject swapped scope");
    assert!(matches!(err, SecretsError::Seal(_)));

    // Tampering test 2: swap blob into a different secret name inside the same scope.
    let mut swapped_name = raw_prod.clone();
    swapped_name.meta.name = api_key.clone();
    store
        .put_record(&prod_name, &swapped_name)
        .await
        .expect("plant swapped-name row");

    let err = prod_vault
        .get_secret("attacker", &prod_scope, &api_key)
        .await
        .expect_err("AAD must reject swapped name");
    assert!(matches!(err, SecretsError::Seal(_)));

    // Tampering test 3: cross-vault AAD tamper rejection EVEN IF both vaults
    // accidentally use the exact same KEK!
    let shared_kek_dev = SecretVault::new(
        dev_name.clone(),
        Arc::clone(&store),
        Arc::clone(&prod_sealer),
        Arc::clone(&audit),
        ctx.clone(),
    );
    let mut copied_across_vaults = raw_prod;
    copied_across_vaults.meta.vault = dev_name.clone();
    store
        .put_record(&dev_name, &copied_across_vaults)
        .await
        .expect("plant cross-vault copied row");

    let cross_vault_err = shared_kek_dev
        .get_secret("attacker", &prod_scope, &db_url)
        .await
        .expect_err("AAD bound to vault name must reject cross-vault copy even with same KEK");
    assert!(matches!(cross_vault_err, SecretsError::Seal(_)));

    // Dev vault still writes and reads cleanly under its own KEK.
    dev_vault
        .put_secret(
            "owner",
            &SecretScope::new("dev").expect("dev scope"),
            &db_url,
            &SecretValue::new("postgres://dev-v1"),
        )
        .await
        .expect("put dev secret");
    let dev_val = dev_vault
        .get_secret(
            "dev-worker",
            &SecretScope::new("dev").expect("dev scope"),
            &db_url,
        )
        .await
        .expect("get dev secret");
    assert_eq!(dev_val.expose(), "postgres://dev-v1");

    // Delete works and subsequent read fails with NotFound.
    assert!(prod_vault
        .delete_secret("owner", &prod_scope, &db_url)
        .await
        .expect("delete existing"));
    assert!(!prod_vault
        .delete_secret("owner", &prod_scope, &db_url)
        .await
        .expect("delete missing returns false"));
    let missing = prod_vault
        .get_secret("owner", &prod_scope, &db_url)
        .await
        .expect_err("deleted secret must be NotFound");
    assert!(matches!(
        missing,
        SecretsError::NotFound { ref vault, .. } if vault == "acme-prod"
    ));

    // Audit stream recorded the tampering rejections with vault names.
    let prod_events = audit
        .read_vault_events(AuditReaderRole::PlatformOwner, &prod_name, 0, 100)
        .await
        .expect("owner reads prod audit");
    assert!(prod_events.iter().any(|e| e.outcome == "denied_tampered"));
    assert!(prod_events.iter().all(|e| e.vault == "acme-prod"));
}

#[test]
fn memory_named_vaults_crud_tags_locks_and_aad_tamper_rejection() {
    futures_lite::future::block_on(async {
        let store = Arc::new(MemorySecretVaultStore::new());
        let audit = Arc::new(MemoryAuditStream::default());
        exercise_named_vaults_crud_tags_locks_and_tamper(store, audit).await;
    });
}

#[foundation_core::valtron::valtron_test]
async fn sql_named_vaults_separate_tables_and_aad_tamper_rejection() {
    let db = test_turso_store().await;
    let store = Arc::new(SqlSecretVaultStore::new(Arc::clone(&db)));
    let audit = Arc::new(SqlAuditStream::new(
        Arc::clone(&db),
        AuditStreamConfig::default(),
    ));
    exercise_named_vaults_crud_tags_locks_and_tamper(store, audit).await;

    // Verify two separate physical SQL tables exist in sqlite_master.
    let rows = db
        .query(
            "SELECT name FROM sqlite_master WHERE type = 'table' AND substr(name, 1, 13) = 'secret_vault_' ORDER BY name ASC",
            &[],
        )
        .await
        .expect("query sqlite_master")
        .collect_all()
        .await
        .expect("collect table names");
    let table_names: Vec<String> = rows
        .iter()
        .map(|row| row.get_by_name::<String>("name").expect("table name"))
        .collect();
    assert_eq!(
        table_names,
        vec![
            "secret_vault_acme_dev".to_string(),
            "secret_vault_acme_prod".to_string()
        ]
    );
}
