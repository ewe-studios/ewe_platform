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
    split_sql, EmptyFs, MigrationRunner, MigrationSet, MigrationSource, QueryStore, TursoStorage,
    DB_CORE, MIGRATIONS,
};

#[test]
fn test_migrations_defined() {
    assert_ne!(MIGRATIONS.len(), 0);
    assert_eq!(MIGRATIONS.len(), 30);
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
    assert_eq!(summary.applied.len(), 30);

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
