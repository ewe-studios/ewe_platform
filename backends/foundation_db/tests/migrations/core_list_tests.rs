//! Core migration list and domain migration-set checks.
//!
//! Written in ASD-STE100 Simplified Technical English (STE).

use std::path::Path;

use foundation_core::valtron::valtron_test;
use foundation_db::stores::{
    durable_promises, AUTH_POSTGRES_MIGRATIONS, AUTH_SQLITE_MIGRATIONS,
    DOCUMENTS_POSTGRES_MIGRATIONS, DOCUMENTS_SQLITE_MIGRATIONS, KV_POSTGRES_MIGRATIONS,
    KV_SQLITE_MIGRATIONS, RATE_LIMIT_POSTGRES_MIGRATIONS, RATE_LIMIT_SQLITE_MIGRATIONS,
};
use foundation_db::{
    split_sql, EmptyFs, MigrationRunner, MigrationSet, MigrationSource, DB_CORE, DB_CORE_GROUP,
    MIGRATIONS,
};

use crate::common;

#[test]
fn every_sql_file_is_a_core_migration() {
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
        .map(|migration| migration.id.split_once('_').unwrap().1.to_string())
        .collect();
    core_names.sort();
    assert_eq!(
        file_names, core_names,
        "SQL files and core migration names differ"
    );
}

#[test]
fn core_numbers_are_one_to_twenty_eight() {
    let numbers: Vec<u64> = MIGRATIONS
        .iter()
        .map(|migration| migration.id.split('_').next().unwrap().parse().unwrap())
        .collect();
    assert_eq!(numbers, (1..=28).collect::<Vec<u64>>());
}

#[test]
fn db_core_is_the_static_core_group() {
    assert_eq!(DB_CORE.group, DB_CORE_GROUP);
    match &DB_CORE.source {
        MigrationSource::Static(migrations) => {
            assert_eq!(migrations.len(), MIGRATIONS.len());
            assert!(migrations
                .iter()
                .any(|migration| migration.id == "023_create_vectors"));
            assert!(migrations
                .iter()
                .all(|migration| !migration.sql.trim().is_empty()));
        }
        other => panic!("DB_CORE must be a Static group, got {other:?}"),
    }
}

#[valtron_test]
async fn domain_sqlite_migration_sets_apply_on_turso() {
    let sets: &[(&MigrationSet, &str)] = &[
        (&KV_SQLITE_MIGRATIONS, "kv_sqlite"),
        (&AUTH_SQLITE_MIGRATIONS, "auth_sqlite"),
        (&RATE_LIMIT_SQLITE_MIGRATIONS, "rate_limit_sqlite"),
        (&DOCUMENTS_SQLITE_MIGRATIONS, "documents_sqlite"),
        (
            &durable_promises::sqlite::migrations::MIGRATIONS,
            "durable_promises_sqlite",
        ),
    ];

    for (set, expected_group) in sets {
        assert_eq!(set.group, *expected_group);
        let store = common::memory_store().await;
        let summary = MigrationRunner::from_static(set)
            .run_async(&EmptyFs, &store)
            .await
            .unwrap_or_else(|err| panic!("group {expected_group} failed: {err}"));
        assert!(
            !summary.applied.is_empty(),
            "group {expected_group} must apply at least one migration"
        );
    }
}

#[valtron_test]
async fn domain_postgres_migration_sets_have_valid_sql() {
    let sets: &[(&MigrationSet, &str)] = &[
        (&KV_POSTGRES_MIGRATIONS, "kv_postgres"),
        (&AUTH_POSTGRES_MIGRATIONS, "auth_postgres"),
        (&RATE_LIMIT_POSTGRES_MIGRATIONS, "rate_limit_postgres"),
        (&DOCUMENTS_POSTGRES_MIGRATIONS, "documents_postgres"),
        (
            &durable_promises::postgres::migrations::MIGRATIONS,
            "durable_promises_postgres",
        ),
    ];

    for (set, expected_group) in sets {
        assert_eq!(set.group, *expected_group);
        let planned = MigrationRunner::from_static(set)
            .plan(&EmptyFs)
            .await
            .unwrap_or_else(|err| panic!("group {expected_group} failed to plan: {err}"));
        assert_ne!(planned.len(), 0);
        for migration in planned {
            assert_ne!(migration.sql.trim(), "");
            assert_ne!(split_sql(&migration.sql).len(), 0);
        }
    }
}
