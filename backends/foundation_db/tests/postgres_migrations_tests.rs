//! Live PostgreSQL integration tests for all five domain migration sets.
//!
//! Each test connects to `POSTGRES_TEST_URL`, creates an isolated schema,
//! applies one migration set twice to confirm idempotency, executes an
//! `INSERT` and `SELECT` against key tables, and drops the schema.

#![cfg(all(not(target_arch = "wasm32"), feature = "postgres"))]
#![allow(clippy::disallowed_methods)]

use std::sync::atomic::{AtomicUsize, Ordering};

use foundation_core::valtron::valtron_test;
use foundation_db::stores::durable_promises::postgres::migrations::MIGRATIONS as DURABLE_PROMISES_POSTGRES_MIGRATIONS;
use foundation_db::stores::{
    AUTH_POSTGRES_MIGRATIONS, DOCUMENTS_POSTGRES_MIGRATIONS, KV_POSTGRES_MIGRATIONS,
    RATE_LIMIT_POSTGRES_MIGRATIONS,
};
use foundation_db::{
    DataValue, EmptyFs, MigrationRunner, MigrationSet, MigrationSource, PostgresStore, QueryStore,
};

static SCHEMA_SEQ: AtomicUsize = AtomicUsize::new(0);

/// Connect to PostgreSQL and create an isolated schema for one test.
///
/// Returns `None` when `POSTGRES_TEST_URL` is unset.
async fn open_isolated_schema(prefix: &str) -> Option<(PostgresStore, String)> {
    let Ok(url) = std::env::var("POSTGRES_TEST_URL") else {
        eprintln!("Skipping PostgreSQL migration test: POSTGRES_TEST_URL is unset.");
        return None;
    };

    let seq = SCHEMA_SEQ.fetch_add(1, Ordering::SeqCst);
    let schema = format!("{prefix}_{}_{}", std::process::id(), seq);
    let store =
        PostgresStore::connect(&url).expect("connect to live PostgreSQL via POSTGRES_TEST_URL");
    store
        .execute_batch(&format!(
            "CREATE SCHEMA {schema}; SET search_path TO {schema};"
        ))
        .await
        .expect("create isolated PostgreSQL test schema");
    Some((store, schema))
}

/// Drop the isolated schema after a test finishes.
async fn drop_isolated_schema(store: &PostgresStore, schema: &str) {
    store
        .execute_batch(&format!("DROP SCHEMA IF EXISTS {schema} CASCADE;"))
        .await
        .expect("drop isolated PostgreSQL test schema");
}

/// Return the expected number of migrations in a static or embedded set.
fn expected_count(set: &MigrationSet) -> usize {
    match &set.source {
        MigrationSource::Static(items) => items.len(),
        MigrationSource::Embedded(items) => items.len(),
        MigrationSource::Directory(_) => panic!("expected static or embedded migration set"),
    }
}

/// Apply one migration set twice and verify first-run and idempotent counts.
async fn apply_twice(store: &PostgresStore, set: &'static MigrationSet) {
    let runner = MigrationRunner::from_static(set);

    let first = runner
        .run_async(&EmptyFs, store)
        .await
        .expect("first migration run succeeds");
    assert_eq!(
        first.applied.len(),
        expected_count(set),
        "first run must apply all migrations in group '{}'",
        set.group
    );

    let second = runner
        .run_async(&EmptyFs, store)
        .await
        .expect("second migration run succeeds");
    assert_eq!(
        second.applied,
        Vec::new(),
        "second run must apply zero migrations in group '{}'",
        set.group
    );
}

#[valtron_test]
async fn kv_postgres_migrations_apply_and_roundtrip() {
    let Some((store, schema)) = open_isolated_schema("mig_test_kv").await else {
        return;
    };

    apply_twice(&store, &KV_POSTGRES_MIGRATIONS).await;

    let inserted = store
        .execute(
            "INSERT INTO kv_store (key, value) VALUES ($1, $2)",
            &[
                DataValue::Text("greeting".to_string()),
                DataValue::Text("hello".to_string()),
            ],
        )
        .await
        .expect("insert into kv_store");
    assert_eq!(inserted, 1);

    let rows = store
        .query(
            "SELECT key, value FROM kv_store WHERE key = $1",
            &[DataValue::Text("greeting".to_string())],
        )
        .await
        .expect("select from kv_store")
        .collect_all()
        .await
        .expect("collect kv_store rows");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].get::<String>(0).unwrap(), "greeting");
    assert_eq!(rows[0].get::<String>(1).unwrap(), "hello");

    drop_isolated_schema(&store, &schema).await;
}

#[valtron_test]
async fn auth_postgres_migrations_apply_and_roundtrip() {
    let Some((store, schema)) = open_isolated_schema("mig_test_auth").await else {
        return;
    };

    apply_twice(&store, &AUTH_POSTGRES_MIGRATIONS).await;

    let user_inserted = store
        .execute(
            "INSERT INTO users (id, email, username) VALUES ($1, $2, $3)",
            &[
                DataValue::Text("user-1".to_string()),
                DataValue::Text("alice@example.com".to_string()),
                DataValue::Text("alice".to_string()),
            ],
        )
        .await
        .expect("insert into users");
    assert_eq!(user_inserted, 1);

    let session_inserted = store
        .execute(
            "INSERT INTO sessions (id, user_id, token, expires_at) VALUES ($1, $2, $3, $4)",
            &[
                DataValue::Text("sess-1".to_string()),
                DataValue::Text("user-1".to_string()),
                DataValue::Text("tok-abc".to_string()),
                DataValue::Integer(1_800_000_000_000),
            ],
        )
        .await
        .expect("insert into sessions");
    assert_eq!(session_inserted, 1);

    let user_rows = store
        .query(
            "SELECT id, email FROM users WHERE id = $1",
            &[DataValue::Text("user-1".to_string())],
        )
        .await
        .expect("select from users")
        .collect_all()
        .await
        .expect("collect users rows");
    assert_eq!(user_rows.len(), 1);
    assert_eq!(user_rows[0].get::<String>(0).unwrap(), "user-1");
    assert_eq!(user_rows[0].get::<String>(1).unwrap(), "alice@example.com");

    let session_rows = store
        .query(
            "SELECT id, user_id, token, expires_at FROM sessions WHERE id = $1",
            &[DataValue::Text("sess-1".to_string())],
        )
        .await
        .expect("select from sessions")
        .collect_all()
        .await
        .expect("collect sessions rows");
    assert_eq!(session_rows.len(), 1);
    assert_eq!(session_rows[0].get::<String>(0).unwrap(), "sess-1");
    assert_eq!(session_rows[0].get::<String>(1).unwrap(), "user-1");
    assert_eq!(session_rows[0].get::<String>(2).unwrap(), "tok-abc");
    assert_eq!(session_rows[0].get::<i64>(3).unwrap(), 1_800_000_000_000);

    drop_isolated_schema(&store, &schema).await;
}

#[valtron_test]
async fn rate_limit_postgres_migrations_apply_and_roundtrip() {
    let Some((store, schema)) = open_isolated_schema("mig_test_rl").await else {
        return;
    };

    apply_twice(&store, &RATE_LIMIT_POSTGRES_MIGRATIONS).await;

    let inserted = store
        .execute(
            "INSERT INTO rate_limits (id, key, count, window_start, window_end) \
             VALUES ($1, $2, $3, $4, $5)",
            &[
                DataValue::Text("rl-1".to_string()),
                DataValue::Text("ip:127.0.0.1".to_string()),
                DataValue::Integer(3),
                DataValue::Integer(1_700_000_000_000),
                DataValue::Integer(1_700_000_060_000),
            ],
        )
        .await
        .expect("insert into rate_limits");
    assert_eq!(inserted, 1);

    let rows = store
        .query(
            "SELECT id, key, count, window_start, window_end FROM rate_limits WHERE id = $1",
            &[DataValue::Text("rl-1".to_string())],
        )
        .await
        .expect("select from rate_limits")
        .collect_all()
        .await
        .expect("collect rate_limits rows");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].get::<String>(0).unwrap(), "rl-1");
    assert_eq!(rows[0].get::<String>(1).unwrap(), "ip:127.0.0.1");
    assert_eq!(rows[0].get::<i64>(2).unwrap(), 3);
    assert_eq!(rows[0].get::<i64>(3).unwrap(), 1_700_000_000_000);
    assert_eq!(rows[0].get::<i64>(4).unwrap(), 1_700_000_060_000);

    drop_isolated_schema(&store, &schema).await;
}

#[valtron_test]
async fn documents_postgres_migrations_apply_and_roundtrip() {
    let Some((store, schema)) = open_isolated_schema("mig_test_docs").await else {
        return;
    };

    apply_twice(&store, &DOCUMENTS_POSTGRES_MIGRATIONS).await;

    let inserted = store
        .execute(
            "INSERT INTO documents (collection_key, doc_id, content, metadata, title, summary, record_type, r2_key) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
            &[
                DataValue::Text("notes".to_string()),
                DataValue::Text("doc-1".to_string()),
                DataValue::Text("{\"body\":\"hello\"}".to_string()),
                DataValue::Text("{\"tag\":\"test\"}".to_string()),
                DataValue::Text("First Note".to_string()),
                DataValue::Text("Short summary".to_string()),
                DataValue::Text("note".to_string()),
                DataValue::Text("r2/notes/doc-1".to_string()),
            ],
        )
        .await
        .expect("insert into documents");
    assert_eq!(inserted, 1);

    let rows = store
        .query(
            "SELECT collection_key, doc_id, content, title, record_type, r2_key \
             FROM documents WHERE collection_key = $1 AND doc_id = $2",
            &[
                DataValue::Text("notes".to_string()),
                DataValue::Text("doc-1".to_string()),
            ],
        )
        .await
        .expect("select from documents")
        .collect_all()
        .await
        .expect("collect documents rows");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].get::<String>(0).unwrap(), "notes");
    assert_eq!(rows[0].get::<String>(1).unwrap(), "doc-1");
    assert_eq!(rows[0].get::<String>(2).unwrap(), "{\"body\":\"hello\"}");
    assert_eq!(rows[0].get::<String>(3).unwrap(), "First Note");
    assert_eq!(rows[0].get::<String>(4).unwrap(), "note");
    assert_eq!(rows[0].get::<String>(5).unwrap(), "r2/notes/doc-1");

    drop_isolated_schema(&store, &schema).await;
}

#[valtron_test]
async fn durable_promises_postgres_migrations_apply_and_roundtrip() {
    let Some((store, schema)) = open_isolated_schema("mig_test_dp").await else {
        return;
    };

    apply_twice(&store, &DURABLE_PROMISES_POSTGRES_MIGRATIONS).await;

    let promise_id = "00000000-0000-0000-0000-000000000001".to_string();
    let data = r#"{"kind":"json","value":"payload"}"#.to_string();
    let data_hash = "09090909090909090909090909090909".to_string();
    let requester = "requester-1".to_string();

    let inserted = store
        .execute(
            "INSERT INTO durable_promises \
             (id, unique_name, root_scope, detached, action_name, version, data, data_hash, \
              metadata, requester_identity, deadline, status, created_at) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)",
            &[
                DataValue::Text(promise_id.clone()),
                DataValue::Text("scope/p-1".to_string()),
                DataValue::Text("scope".to_string()),
                DataValue::Integer(0),
                DataValue::Text("send-email".to_string()),
                DataValue::Text("1".to_string()),
                DataValue::Text(data),
                DataValue::Text(data_hash),
                DataValue::Text("{}".to_string()),
                DataValue::Text(requester),
                DataValue::Integer(1_800_000_000_000),
                DataValue::Text("pending".to_string()),
                DataValue::Integer(1_767_225_600_000),
            ],
        )
        .await
        .expect("insert into durable_promises");
    assert_eq!(inserted, 1);

    let rows = store
        .query(
            "SELECT id, unique_name, action_name, status, data, metadata FROM durable_promises WHERE unique_name = $1",
            &[DataValue::Text("scope/p-1".to_string())],
        )
        .await
        .expect("select from durable_promises")
        .collect_all()
        .await
        .expect("collect durable_promises rows");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].get::<String>(0).unwrap(), promise_id);
    assert_eq!(rows[0].get::<String>(1).unwrap(), "scope/p-1");
    assert_eq!(rows[0].get::<String>(2).unwrap(), "send-email");
    assert_eq!(rows[0].get::<String>(3).unwrap(), "pending");
    let roundtrip_data: serde_json::Value =
        serde_json::from_str(&rows[0].get::<String>(4).unwrap()).unwrap();
    assert_eq!(
        roundtrip_data,
        serde_json::json!({"kind": "json", "value": "payload"})
    );
    let roundtrip_metadata: serde_json::Value =
        serde_json::from_str(&rows[0].get::<String>(5).unwrap()).unwrap();
    assert_eq!(roundtrip_metadata, serde_json::json!({}));

    drop_isolated_schema(&store, &schema).await;
}

#[valtron_test]
async fn all_five_postgres_migration_sets_coexist_in_one_schema() {
    let Some((store, schema)) = open_isolated_schema("mig_test_all").await else {
        return;
    };

    let runner = MigrationRunner::from_static(&KV_POSTGRES_MIGRATIONS)
        .add_from_static(&AUTH_POSTGRES_MIGRATIONS)
        .add_from_static(&RATE_LIMIT_POSTGRES_MIGRATIONS)
        .add_from_static(&DOCUMENTS_POSTGRES_MIGRATIONS)
        .add_from_static(&DURABLE_PROMISES_POSTGRES_MIGRATIONS);

    let expected_total = expected_count(&KV_POSTGRES_MIGRATIONS)
        + expected_count(&AUTH_POSTGRES_MIGRATIONS)
        + expected_count(&RATE_LIMIT_POSTGRES_MIGRATIONS)
        + expected_count(&DOCUMENTS_POSTGRES_MIGRATIONS)
        + expected_count(&DURABLE_PROMISES_POSTGRES_MIGRATIONS);

    let first = runner
        .run_async(&EmptyFs, &store)
        .await
        .expect("combined first migration run succeeds");
    assert_eq!(first.applied.len(), expected_total);

    let second = runner
        .run_async(&EmptyFs, &store)
        .await
        .expect("combined second migration run succeeds");
    assert_eq!(second.applied, Vec::new());

    drop_isolated_schema(&store, &schema).await;
}
