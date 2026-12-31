//! Integration tests for [`SqliteCasPinStore`], [`PostgresCasPinStore`], and [`BlobStoreCasBackend`].

#![recursion_limit = "256"]

use std::collections::BTreeMap;
#[cfg(all(
    not(target_arch = "wasm32"),
    any(feature = "rusqlite", feature = "libsql-local", feature = "postgres")
))]
use std::sync::Arc;

use foundation_compact::crypto::Blake3Hasher;
use foundation_core::valtron::valtron_test;
use foundation_db::engines::memory::MemoryStorage;
use foundation_db::BlobStoreCasBackend;
use foundation_storage::cas::{CasBlobBackend, CasDigest, CasError, CasPinStore};
use foundation_storage_cas::{CasConfig, CasEngine, CasStore, ChunkingStrategy, MemoryCasPinStore};

fn digest_of(label: &[u8]) -> CasDigest {
    CasDigest::from_bytes(Blake3Hasher::hash_bytes(label))
}

#[cfg(all(
    not(target_arch = "wasm32"),
    any(feature = "rusqlite", feature = "libsql-local", feature = "postgres")
))]
async fn verify_pin_store_contract<P: CasPinStore>(store: &P) {
    let digest_a = digest_of(b"manifest-a");
    let digest_b = digest_of(b"manifest-b");

    // Empty pin_id is rejected.
    let err = store
        .pin("", digest_a, 1_000, BTreeMap::new())
        .await
        .expect_err("empty pin_id must fail");
    assert!(matches!(err, CasError::InvalidConfig { .. }));

    // Pinning and reading back preserves metadata and timestamp.
    let mut meta = BTreeMap::new();
    meta.insert("owner".to_string(), "alice".to_string());
    store
        .pin("pin-b", digest_b, 2_000, meta.clone())
        .await
        .expect("pin-b");
    store
        .pin("pin-a", digest_a, 1_000, BTreeMap::new())
        .await
        .expect("pin-a");

    let fetched = store
        .get_pin("pin-b")
        .await
        .expect("get pin-b")
        .expect("pin-b exists");
    assert_eq!(fetched.pin_id, "pin-b");
    assert_eq!(fetched.manifest_digest, digest_b);
    assert_eq!(fetched.created_at_ms, 2_000);
    assert_eq!(fetched.metadata, meta);

    // Re-pinning same (pin_id, manifest_digest) is idempotent.
    store
        .pin("pin-a", digest_a, 9_999, BTreeMap::new())
        .await
        .expect("idempotent re-pin");

    // Re-pinning existing pin_id to a different manifest fails with PinConflict.
    let conflict = store
        .pin("pin-a", digest_b, 9_999, BTreeMap::new())
        .await
        .expect_err("pin conflict expected");
    assert_eq!(
        conflict,
        CasError::PinConflict {
            pin_id: "pin-a".to_string()
        }
    );

    // list_pins returns pins ordered by pin_id ASC.
    let listed = store.list_pins().await.expect("list_pins");
    let ids: Vec<&str> = listed.iter().map(|p| p.pin_id.as_str()).collect();
    assert_eq!(ids, vec!["pin-a", "pin-b"]);

    assert!(store.is_manifest_pinned(digest_a).await.expect("pinned a"));
    assert!(store.is_manifest_pinned(digest_b).await.expect("pinned b"));
    assert!(!store
        .is_manifest_pinned(digest_of(b"unpinned"))
        .await
        .expect("unpinned"));

    // Unpinning removes the pin; unpinning an absent pin succeeds.
    store.unpin("pin-a").await.expect("unpin pin-a");
    store.unpin("pin-absent").await.expect("unpin absent");
    assert_eq!(store.get_pin("pin-a").await.expect("get after unpin"), None);
    assert!(!store
        .is_manifest_pinned(digest_a)
        .await
        .expect("unpinned a"));
    assert!(store
        .is_manifest_pinned(digest_b)
        .await
        .expect("still pinned b"));
}

#[valtron_test]
async fn blob_store_cas_backend_paginates_and_respects_unknown_timestamp_gc() {
    let memory = MemoryStorage::new();
    let backend = BlobStoreCasBackend::new(memory).with_page_limit(2);
    let pin_store = MemoryCasPinStore::new();
    let config = CasConfig::default().with_chunking(ChunkingStrategy::Fixed { chunk_size: 128 });
    let engine = CasEngine::new(backend, pin_store, config);

    let payload_keep: Vec<u8> = (0..400_u32).map(|i| (i % 251) as u8).collect();
    let payload_drop: Vec<u8> = (0..350_u32).map(|i| ((i * 7) % 251) as u8).collect();

    let ref_keep = engine
        .put_bytes("application/octet-stream", &payload_keep, BTreeMap::new())
        .await
        .expect("put keep");
    let ref_drop = engine
        .put_bytes("application/octet-stream", &payload_drop, BTreeMap::new())
        .await
        .expect("put drop");

    engine
        .pin("pin-keep", ref_keep.manifest_digest, 1_000, BTreeMap::new())
        .await
        .expect("pin keep");

    // Verify head reports created_at_ms: None and byte_length: 0 without buffering.
    let manifest_key = ref_keep
        .manifest_digest
        .manifest_key("")
        .expect("manifest key");
    let head = engine
        .backend()
        .head(&manifest_key)
        .await
        .expect("head")
        .expect("exists");
    assert_eq!(head.created_at_ms, None);
    assert_eq!(head.byte_length, 0);

    // Positive grace period preserves None-timestamp unpinned objects.
    let grace_report = engine
        .sweep_unpinned(100_000, 1_000)
        .await
        .expect("sweep positive grace");
    assert_eq!(grace_report.deleted_manifests, 0);
    assert_eq!(grace_report.deleted_blobs, 0);
    assert!(grace_report.skipped_grace_period >= 1);

    // Zero grace period deletes unpinned objects while keeping pinned ones.
    let zero_report = engine
        .sweep_unpinned(100_000, 0)
        .await
        .expect("sweep zero grace");
    assert_eq!(zero_report.deleted_manifests, 1);
    assert!(zero_report.deleted_blobs >= 1);

    let read_keep = engine
        .get_bytes(ref_keep.manifest_digest)
        .await
        .expect("read keep");
    assert_eq!(read_keep, payload_keep);

    let missing = engine
        .get_manifest(ref_drop.manifest_digest)
        .await
        .expect_err("drop must be deleted");
    assert!(matches!(missing, CasError::NotFound { .. }));
}

#[cfg(all(not(target_arch = "wasm32"), feature = "rusqlite"))]
#[valtron_test]
async fn rusqlite_cas_pin_store_contract() {
    use foundation_context::Ctx;
    use foundation_db::{RusqliteConfig, RusqliteStore, SqliteCasPinStore};

    let ctx = Ctx::host();
    let query_store = Arc::new(
        RusqliteStore::open(RusqliteConfig::memory(), ctx)
            .await
            .expect("open in-memory RusqliteStore"),
    );
    let pin_store = SqliteCasPinStore::new(query_store);
    pin_store.migrate().await.expect("migrate cas_pins sqlite");
    verify_pin_store_contract(&pin_store).await;
}

#[cfg(all(not(target_arch = "wasm32"), feature = "libsql-local"))]
#[valtron_test]
async fn libsql_cas_pin_store_contract() {
    use foundation_context::Ctx;
    use foundation_db::{LibsqlStore, SqliteCasPinStore};

    let ctx = Ctx::host();
    let temp_dir = tempfile::TempDir::new().expect("create temp dir for LibsqlStore");
    let db_path = temp_dir.path().join("cas_pins.db");
    let url = db_path.to_str().expect("UTF-8 temp path");
    let query_store = Arc::new(
        LibsqlStore::new_kv(url, None, ctx)
            .await
            .expect("open local LibsqlStore"),
    );
    let pin_store = SqliteCasPinStore::new(query_store);
    pin_store.migrate().await.expect("migrate cas_pins libsql");
    verify_pin_store_contract(&pin_store).await;
}

#[cfg(all(not(target_arch = "wasm32"), feature = "postgres"))]
#[valtron_test]
async fn postgres_cas_pin_store_contract() {
    use foundation_db::{PostgresCasPinStore, PostgresStore, QueryStore};

    let Ok(url) = std::env::var("POSTGRES_TEST_URL") else {
        return;
    };
    let schema = format!("cas_pins_spec_{}", std::process::id());
    let query_store = Arc::new(
        PostgresStore::connect(&url).expect("connect to live PostgreSQL via POSTGRES_TEST_URL"),
    );
    query_store
        .execute_batch(&format!(
            "CREATE SCHEMA IF NOT EXISTS {schema}; SET search_path TO {schema};"
        ))
        .await
        .expect("create isolated PostgreSQL test schema");

    let pin_store = PostgresCasPinStore::new(Arc::clone(&query_store));
    pin_store
        .migrate()
        .await
        .expect("migrate cas_pins postgres");
    verify_pin_store_contract(&pin_store).await;

    let _ = query_store
        .execute_batch(&format!("DROP SCHEMA IF EXISTS {schema} CASCADE;"))
        .await;
}
