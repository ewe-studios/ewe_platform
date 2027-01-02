//! Migration tests: rebuild and unit-conversion migrations.

use foundation_core::valtron::valtron_test;
use foundation_db::{DataValue, MigrationRunner, QueryStore, TursoStorage, DB_CORE, MIGRATIONS};
use foundation_vfs::EmptyFs;

#[valtron_test]
async fn old_rate_limit_table_is_rebuilt() {
    // Simulate a deployed database whose `rate_limits` table has the old shape
    // (`key` is the primary key; no `id` and no `window_end`) and whose earlier
    // migrations are already recorded. Only 027, 028, 029, 030, and 031 are
    // pending, so the runner does not re-run 014 (which fails on the old shape)
    // and rebuilds the table.
    let store = TursoStorage::new(":memory:", foundation_context::Ctx::host())
        .await
        .unwrap();
    store
        .execute_batch(
            "CREATE TABLE _migrations (\
                 id TEXT PRIMARY KEY, \
                 name TEXT NOT NULL, \
                 applied_at INTEGER DEFAULT 0)",
        )
        .await
        .unwrap();
    for migration in MIGRATIONS.iter().filter(|m| {
        m.id != "027_rebuild_rate_limits"
            && m.id != "028_create_tos_acceptances"
            && m.id != "029_create_passkeys"
            && m.id != "030_add_oauth_client_allowed_audiences"
            && m.id != "031_create_multitenancy_tables"
            && m.id != "032_create_delegated_admins_tables"
            && m.id != "033_create_sign_in_policy_tables"
            && m.id != "034_create_vault_and_two_panel_policy_tables"
    }) {
        if migration.id == "016_create_oauth_clients" {
            store.execute_batch(migration.sql).await.unwrap();
        }
        store
            .execute(
                "INSERT INTO _migrations (id, name) VALUES (?, ?)",
                &[
                    DataValue::Text(migration.id.to_string()),
                    DataValue::Text(migration.name.to_string()),
                ],
            )
            .await
            .unwrap();
    }
    store
        .execute_batch(
            "CREATE TABLE rate_limits (\
                 key TEXT PRIMARY KEY, \
                 count INTEGER NOT NULL DEFAULT 0, \
                 window_start INTEGER NOT NULL)",
        )
        .await
        .unwrap();

    let summary = MigrationRunner::from_static(&DB_CORE)
        .run_async(&EmptyFs::new(), &store)
        .await
        .unwrap();
    assert_eq!(
        summary.applied.len(),
        8,
        "only 027, 028, 029, 030, 031, 032, 033, and 034 should be pending"
    );

    // The documented columns must now exist: an insert with all of them
    // succeeds (it would fail on the old shape), and the row reads back.
    store
        .execute(
            "INSERT INTO rate_limits (id, key, count, window_start, window_end) VALUES (?, ?, ?, ?, ?)",
            &[
                DataValue::Text("id".into()),
                DataValue::Text("k".into()),
                DataValue::Integer(3),
                DataValue::Integer(0),
                DataValue::Integer(60),
            ],
        )
        .await
        .unwrap();

    let rows = store
        .query(
            "SELECT id, key, count, window_start, window_end FROM rate_limits WHERE key = ?",
            &[DataValue::Text("k".into())],
        )
        .await
        .unwrap()
        .collect_all()
        .await
        .unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].get::<i64>(2).unwrap(), 3);
}
