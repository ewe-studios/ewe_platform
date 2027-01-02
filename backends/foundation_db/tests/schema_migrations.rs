//! Schema migration registry and domain migration-set checks.
//!
//! Written in ASD-STE100 Simplified Technical English (STE).

#![recursion_limit = "256"]

use std::collections::HashSet;
use std::path::Path;

use foundation_context::Ctx;
use foundation_core::valtron::valtron_test;
use foundation_db::stores::{
    durable_promises, AUTH_POSTGRES_MIGRATIONS, AUTH_SQLITE_MIGRATIONS,
    DOCUMENTS_POSTGRES_MIGRATIONS, DOCUMENTS_SQLITE_MIGRATIONS, KV_POSTGRES_MIGRATIONS,
    KV_SQLITE_MIGRATIONS, RATE_LIMIT_POSTGRES_MIGRATIONS, RATE_LIMIT_SQLITE_MIGRATIONS,
};
use foundation_db::{
    split_sql, DataValue, EmptyFs, MigrationRunner, MigrationSet, MigrationSource, QueryStore,
    TursoStorage, DB_CORE, MIGRATIONS,
};

#[test]
fn test_migrations_defined() {
    assert_ne!(MIGRATIONS.len(), 0);
    assert_eq!(MIGRATIONS.len(), 34);
    for migration in MIGRATIONS {
        assert!(
            !migration.sql.trim().is_empty(),
            "migration {} must have non-empty SQL",
            migration.id
        );
    }
}

#[test]
fn test_social_login_migrations_present() {
    let ids: Vec<&str> = MIGRATIONS.iter().map(|m| m.id).collect();
    assert!(
        ids.contains(&"024_create_upstream_providers"),
        "024_create_upstream_providers must be registered"
    );
    assert!(
        ids.contains(&"025_create_user_provider_links"),
        "025_create_user_provider_links must be registered"
    );
}

#[test]
fn test_vectors_migration_present() {
    let ids: Vec<&str> = MIGRATIONS.iter().map(|m| m.id).collect();
    assert!(
        ids.contains(&"023_create_vectors"),
        "023_create_vectors must be registered: the upgrade repair needs it"
    );
}

#[test]
fn test_passkeys_migration_present() {
    let ids: Vec<&str> = MIGRATIONS.iter().map(|m| m.id).collect();
    assert!(
        ids.contains(&"029_create_passkeys"),
        "029_create_passkeys must be registered"
    );
}

#[test]
fn test_oauth_client_allowed_audiences_migration_present() {
    let ids: Vec<&str> = MIGRATIONS.iter().map(|m| m.id).collect();
    assert!(
        ids.contains(&"030_add_oauth_client_allowed_audiences"),
        "030_add_oauth_client_allowed_audiences must be registered"
    );
}

#[test]
fn test_multitenancy_migration_present() {
    let ids: Vec<&str> = MIGRATIONS.iter().map(|m| m.id).collect();
    assert!(
        ids.contains(&"031_create_multitenancy_tables"),
        "031_create_multitenancy_tables must be registered"
    );
    assert!(
        ids.contains(&"032_create_delegated_admins_tables"),
        "032_create_delegated_admins_tables must be registered"
    );
    assert!(
        ids.contains(&"033_create_sign_in_policy_tables"),
        "033_create_sign_in_policy_tables must be registered"
    );
    assert!(
        ids.contains(&"034_create_vault_and_two_panel_policy_tables"),
        "034_create_vault_and_two_panel_policy_tables must be registered"
    );
}

#[test]
fn test_migration_ids_unique() {
    let ids: Vec<&str> = MIGRATIONS.iter().map(|m| m.id).collect();
    let unique_ids: HashSet<_> = ids.iter().collect();
    assert_eq!(ids.len(), unique_ids.len(), "Migration IDs must be unique");
}

/// Every SQLite migration file across the core and domain directories is
/// registered in `DB_CORE`, with no duplicate or stray files.
#[test]
fn every_migration_file_is_registered_and_every_migration_has_a_file() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let dirs = [
        "src/core/schema/sql",
        "src/stores/kv/sqlite/migrations/kv_sqlite",
        "src/stores/auth/sqlite/migrations/auth_sqlite",
        "src/stores/rate_limit/sqlite/migrations/rate_limit_sqlite",
        "src/stores/documents/sqlite/migrations/documents_sqlite",
    ];
    let mut file_names = Vec::new();
    for rel in dirs {
        let dir = root.join(rel);
        for entry in std::fs::read_dir(&dir).unwrap() {
            let name = entry.unwrap().file_name().into_string().unwrap();
            if Path::new(&name)
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("sql"))
            {
                let stem = &name[..name.len() - 4];
                let (_, suffix) = stem.split_once('_').unwrap();
                file_names.push(suffix.to_string());
            }
        }
    }
    file_names.sort();
    let mut core_names: Vec<String> = MIGRATIONS
        .iter()
        .map(|m| m.id.split_once('_').unwrap().1.to_string())
        .collect();
    core_names.sort();
    assert_eq!(
        file_names, core_names,
        "SQL files and registered migration names differ"
    );
}

#[valtron_test]
async fn every_domain_sqlite_migration_set_applies_on_turso() {
    let sets: &[&MigrationSet] = &[
        &KV_SQLITE_MIGRATIONS,
        &AUTH_SQLITE_MIGRATIONS,
        &RATE_LIMIT_SQLITE_MIGRATIONS,
        &DOCUMENTS_SQLITE_MIGRATIONS,
        &durable_promises::sqlite::migrations::MIGRATIONS,
    ];

    for set in sets {
        let store = TursoStorage::new(":memory:", Ctx::host()).await.unwrap();
        let runner = MigrationRunner::from_static(set);
        let summary = runner
            .run_async(&EmptyFs, &store)
            .await
            .unwrap_or_else(|err| panic!("group {} failed to apply: {err}", set.group));
        assert!(
            !summary.applied.is_empty(),
            "group {} must apply at least one migration",
            set.group
        );
        // A second run must be a no-op.
        let second = runner.run_async(&EmptyFs, &store).await.unwrap();
        assert!(
            second.applied.is_empty(),
            "group {} must be idempotent on re-run",
            set.group
        );
    }
}

#[valtron_test]
async fn db_core_applies_cleanly_on_turso() {
    let store = TursoStorage::new(":memory:", Ctx::host()).await.unwrap();
    let summary = MigrationRunner::from_static(&DB_CORE)
        .run_async(&EmptyFs, &store)
        .await
        .unwrap();
    assert_eq!(summary.applied.len(), 34);

    let tables = store
        .query(
            "SELECT name FROM sqlite_master WHERE type = 'table' AND name = 'passkeys'",
            &[],
        )
        .await
        .unwrap()
        .collect_all()
        .await
        .unwrap();
    assert_eq!(tables.len(), 1, "passkeys table must exist after DB_CORE");

    let columns: Vec<String> = store
        .query("PRAGMA table_info('passkeys')", &[])
        .await
        .unwrap()
        .collect_all()
        .await
        .unwrap()
        .iter()
        .map(|row| row.get::<String>(1).unwrap())
        .collect();
    assert_eq!(
        columns,
        vec![
            "id",
            "user_id",
            "name",
            "credential_id",
            "credential_public_key",
            "counter",
            "created_at",
            "last_used_at",
        ]
    );

    let oauth_columns: Vec<String> = store
        .query("PRAGMA table_info('oauth_clients')", &[])
        .await
        .unwrap()
        .collect_all()
        .await
        .unwrap()
        .iter()
        .map(|row| row.get::<String>(1).unwrap())
        .collect();
    assert!(
        oauth_columns.contains(&"allowed_audiences".to_string()),
        "oauth_clients must include allowed_audiences after DB_CORE"
    );

    store
        .execute(
            "INSERT INTO oauth_clients (id, name, client_secret_hash, redirect_uris, grant_types, scopes) VALUES ('client-1', 'Client One', 'secret-hash', '[]', '[]', '[]')",
            &[],
        )
        .await
        .unwrap();
    let rows = store
        .query(
            "SELECT allowed_audiences FROM oauth_clients WHERE id = 'client-1'",
            &[],
        )
        .await
        .unwrap()
        .collect_all()
        .await
        .unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].get::<String>(0).unwrap(), "[]");
}

#[valtron_test]
async fn multitenancy_tables_and_constraints_apply_on_turso() {
    let store = TursoStorage::new(":memory:", Ctx::host()).await.unwrap();
    let summary = MigrationRunner::from_static(&DB_CORE)
        .run_async(&EmptyFs, &store)
        .await
        .unwrap();
    assert_eq!(summary.applied.len(), 34);

    let expected_tables = [
        "super_admin",
        "tenants",
        "tenant_user_links",
        "tenant_owner",
        "tenant_memberships",
        "tenant_invitations",
        "cedar_policies",
        "delegated_admins",
        "delegated_admin_tenants",
        "tenant_apps",
        "instance_sign_in_settings",
        "instance_sign_in_methods",
        "platform_sign_in_methods",
        "vault_secrets",
        "tenant_upstream_providers",
        "tenant_sign_in_settings",
        "tenant_sign_in_methods",
    ];
    for table in expected_tables {
        let rows = store
            .query(
                "SELECT name FROM sqlite_master WHERE type = 'table' AND name = ?",
                &[DataValue::Text(table.to_string())],
            )
            .await
            .unwrap()
            .collect_all()
            .await
            .unwrap();
        assert_eq!(rows.len(), 1, "table {table} must exist after DB_CORE");
    }

    let cedar_columns: Vec<String> = store
        .query("PRAGMA table_info('cedar_policies')", &[])
        .await
        .unwrap()
        .collect_all()
        .await
        .unwrap()
        .iter()
        .map(|row| row.get::<String>(1).unwrap())
        .collect();
    assert_eq!(
        cedar_columns,
        vec![
            "namespace",
            "policy_text",
            "schema_text",
            "entities_json",
            "version",
        ]
    );

    // super_admin rejects any singleton value other than 1 and rejects a second row.
    store
        .execute(
            "INSERT INTO super_admin (singleton, main_user_id, email, established_at) VALUES (1, 'user-1', 'owner@example.com', 1000)",
            &[],
        )
        .await
        .unwrap();
    let non_one = store
        .execute(
            "INSERT INTO super_admin (singleton, main_user_id, email, established_at) VALUES (2, 'user-2', 'other@example.com', 2000)",
            &[],
        )
        .await;
    assert!(
        non_one.is_err(),
        "super_admin CHECK (singleton = 1) must reject singleton = 2"
    );
    let duplicate_one = store
        .execute(
            "INSERT INTO super_admin (singleton, main_user_id, email, established_at) VALUES (1, 'user-3', 'third@example.com', 3000)",
            &[],
        )
        .await;
    assert!(
        duplicate_one.is_err(),
        "super_admin primary key must reject a second row"
    );

    // tenant_owner enforces one owner per tenant via its primary key.
    store
        .execute(
            "INSERT INTO tenant_owner (tenant_id, account_id, appointed_at, updated_at) VALUES ('tenant-1', 'acct-1', 1000, 1000)",
            &[],
        )
        .await
        .unwrap();
    let second_owner = store
        .execute(
            "INSERT INTO tenant_owner (tenant_id, account_id, appointed_at, updated_at) VALUES ('tenant-1', 'acct-2', 2000, 2000)",
            &[],
        )
        .await;
    assert!(
        second_owner.is_err(),
        "tenant_owner primary key must enforce one owner per tenant"
    );
    store
        .execute(
            "INSERT INTO tenant_owner (tenant_id, account_id, appointed_at, updated_at) VALUES ('tenant-2', 'acct-3', 2000, 2000)",
            &[],
        )
        .await
        .unwrap();
}

#[valtron_test]
async fn sign_in_policy_tables_and_constraints_apply_on_turso() {
    let store = TursoStorage::new(":memory:", Ctx::host()).await.unwrap();
    let summary = MigrationRunner::from_static(&DB_CORE)
        .run_async(&EmptyFs, &store)
        .await
        .unwrap();
    assert_eq!(summary.applied.len(), 34);

    // Default instance registration mode is invite_only.
    let settings = store
        .query(
            "SELECT singleton, registration_mode FROM instance_sign_in_settings",
            &[],
        )
        .await
        .unwrap()
        .collect_all()
        .await
        .unwrap();
    assert_eq!(settings.len(), 1);
    assert_eq!(settings[0].get::<i64>(0).unwrap(), 1);
    assert_eq!(settings[0].get::<String>(1).unwrap(), "invite_only");

    // Default instance methods enable only passkey and disable all six optional methods.
    let methods = store
        .query(
            "SELECT method, enabled FROM instance_sign_in_methods ORDER BY method ASC",
            &[],
        )
        .await
        .unwrap()
        .collect_all()
        .await
        .unwrap();
    let pairs: Vec<(String, i64)> = methods
        .iter()
        .map(|row| (row.get::<String>(0).unwrap(), row.get::<i64>(1).unwrap()))
        .collect();
    assert_eq!(
        pairs,
        vec![
            ("email_magic_link".to_string(), 0),
            ("email_otp".to_string(), 0),
            ("facebook".to_string(), 0),
            ("google".to_string(), 0),
            ("passkey".to_string(), 1),
            ("password".to_string(), 0),
            ("x".to_string(), 0),
        ]
    );

    // CHECK constraints reject disabling passkey, invalid methods, invalid modes, and singleton != 1.
    let disable_instance_passkey = store
        .execute(
            "UPDATE instance_sign_in_methods SET enabled = 0 WHERE method = 'passkey'",
            &[],
        )
        .await;
    assert!(
        disable_instance_passkey.is_err(),
        "instance_sign_in_methods must forbid disabling passkey"
    );

    let invalid_singleton = store
        .execute(
            "INSERT INTO instance_sign_in_settings (singleton, registration_mode) VALUES (2, 'open')",
            &[],
        )
        .await;
    assert!(
        invalid_singleton.is_err(),
        "instance_sign_in_settings must enforce singleton = 1"
    );

    let invalid_mode = store
        .execute(
            "UPDATE instance_sign_in_settings SET registration_mode = 'closed' WHERE singleton = 1",
            &[],
        )
        .await;
    assert!(
        invalid_mode.is_err(),
        "instance_sign_in_settings must enforce valid registration_mode values"
    );

    let invalid_method = store
        .execute(
            "INSERT INTO instance_sign_in_methods (method, enabled) VALUES ('sms', 1)",
            &[],
        )
        .await;
    assert!(
        invalid_method.is_err(),
        "instance_sign_in_methods must reject unknown methods"
    );

    let disable_tenant_passkey = store
        .execute(
            "INSERT INTO tenant_sign_in_methods (tenant_id, method, enabled) VALUES ('t-1', 'passkey', 0)",
            &[],
        )
        .await;
    assert!(
        disable_tenant_passkey.is_err(),
        "tenant_sign_in_methods must forbid disabling passkey"
    );

    store
        .execute(
            "INSERT INTO tenant_sign_in_methods (tenant_id, method, enabled) VALUES ('t-1', 'passkey', 1)",
            &[],
        )
        .await
        .unwrap();
}

#[valtron_test]
async fn every_domain_postgres_migration_set_plans_with_valid_sql() {
    let sets: &[&MigrationSet] = &[
        &KV_POSTGRES_MIGRATIONS,
        &AUTH_POSTGRES_MIGRATIONS,
        &RATE_LIMIT_POSTGRES_MIGRATIONS,
        &DOCUMENTS_POSTGRES_MIGRATIONS,
        &durable_promises::postgres::migrations::MIGRATIONS,
    ];

    for set in sets {
        let planned = MigrationRunner::from_static(set)
            .plan(&EmptyFs)
            .await
            .unwrap_or_else(|err| panic!("group {} failed to plan: {err}", set.group));
        assert!(
            !planned.is_empty(),
            "group {} must contain at least one migration",
            set.group
        );
        for item in planned {
            assert!(
                !item.sql.trim().is_empty(),
                "group {} migration {} has empty SQL",
                item.group,
                item.number
            );
            let statements = split_sql(&item.sql);
            assert!(
                !statements.is_empty(),
                "group {} migration {} produced no SQL statements",
                item.group,
                item.number
            );
        }
        if let MigrationSource::Embedded(list) = set.source {
            assert_ne!(list.len(), 0);
        } else {
            panic!("group {} must use MigrationSource::Embedded", set.group);
        }
    }
}
