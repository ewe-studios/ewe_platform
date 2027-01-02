//! Live integration tests for [`SqlKvStore`] over `DB_CORE`'s `kv_store` table.

#![cfg(feature = "turso")]

use foundation_context::Ctx;
use foundation_core::valtron::valtron_test;
use foundation_db::{KeyValueStore, SqlKvStore, TursoStorage};
use futures_lite::StreamExt;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct SampleRecord {
    label: String,
    count: u32,
}

#[valtron_test]
async fn sql_kv_store_crud_list_take_and_insert_if_absent() {
    let ctx = Ctx::try_host().expect("host ctx");
    let storage = TursoStorage::in_memory(ctx).await.expect("in-memory turso");
    let kv = SqlKvStore::new(storage);
    assert_eq!(kv.table(), "kv_store");
    assert!(kv.take_is_atomic());

    // Missing key returns None and exists == false.
    assert!(!kv.exists("missing").await.expect("exists"));
    assert_eq!(kv.get::<String>("missing").await.expect("get"), None);

    // Set and get structured JSON value.
    let first = SampleRecord {
        label: "alpha".to_string(),
        count: 1,
    };
    kv.set("pref:one", first.clone()).await.expect("set one");
    assert!(kv.exists("pref:one").await.expect("exists one"));
    assert_eq!(
        kv.get::<SampleRecord>("pref:one").await.expect("get one"),
        Some(first.clone())
    );

    // Overwrite existing key updates value.
    let updated = SampleRecord {
        label: "alpha-v2".to_string(),
        count: 2,
    };
    kv.set("pref:one", updated.clone())
        .await
        .expect("update one");
    assert_eq!(
        kv.get::<SampleRecord>("pref:one")
            .await
            .expect("get updated"),
        Some(updated)
    );

    // insert_if_absent_async returns true once and false on duplicate.
    assert!(kv
        .insert_if_absent_async("pref:once", "first")
        .await
        .expect("insert first"));
    assert!(!kv
        .insert_if_absent_async("pref:once", "second")
        .await
        .expect("insert second"));
    assert_eq!(
        kv.get::<String>("pref:once").await.expect("get once"),
        Some("first".to_string())
    );

    // Prefix listing returns sorted matching keys only.
    kv.set("other:key", "val").await.expect("set other");
    let pref_keys: Vec<String> = kv
        .list_keys(Some("pref:"))
        .await
        .expect("list pref")
        .map(Result::unwrap)
        .collect()
        .await;
    assert_eq!(pref_keys, vec!["pref:once", "pref:one"]);

    let all_keys: Vec<String> = kv
        .list_keys(None)
        .await
        .expect("list all")
        .map(Result::unwrap)
        .collect()
        .await;
    assert_eq!(all_keys, vec!["other:key", "pref:once", "pref:one"]);

    // Atomic take removes and returns value once.
    let taken: Option<String> = kv.take("pref:once").await.expect("take once");
    assert_eq!(taken.as_deref(), Some("first"));
    let taken_again: Option<String> = kv.take("pref:once").await.expect("take again");
    assert_eq!(taken_again, None);
    assert!(!kv.exists("pref:once").await.expect("exists after take"));

    // Delete removes key.
    kv.delete("other:key").await.expect("delete other");
    assert!(!kv.exists("other:key").await.expect("exists after delete"));
}
