//! Native contract for the SQLite worker store.

#![cfg(all(
    feature = "rusqlite",
    not(feature = "libsql-local"),
    not(target_family = "wasm")
))]

use std::{sync::Arc, time::Duration};

use foundation_context::{Clock, Ctx, timer::pending_deadline_count};
use foundation_core::valtron::SimulatedClock;
use foundation_db::{DataValue, QueryStore, RusqliteConfig, RusqliteStore, StorageError};
use futures_lite::{StreamExt, future};

async fn memory() -> RusqliteStore {
    RusqliteStore::open(RusqliteConfig::memory(), Ctx::host())
        .await
        .unwrap()
}

async fn count(store: &RusqliteStore) -> i64 {
    let rows = store
        .query("SELECT count(*) FROM items", &[])
        .await
        .unwrap()
        .collect_all()
        .await
        .unwrap();
    rows[0].get(0).unwrap()
}

#[test]
fn memory_modes_share_only_cloned_connections() {
    future::block_on(async {
        let store = memory().await;
        let clone = store.clone();
        let separate = memory().await;
        store
            .execute_batch("CREATE TABLE items (i, r, t, b, n)")
            .await
            .unwrap();
        assert!(separate.query("SELECT * FROM items", &[]).await.is_err());
        let values = [
            DataValue::Integer(i64::MAX),
            DataValue::Real(1.25),
            DataValue::Text("café 🏔".into()),
            DataValue::Blob(vec![0, 255, 1]),
            DataValue::Null,
        ];
        clone
            .execute("INSERT INTO items VALUES (?, ?, ?, ?, ?)", &values)
            .await
            .unwrap();
        let rows = store
            .query("SELECT i AS integer_value, r, t, b, n FROM items", &[])
            .await
            .unwrap()
            .collect_all()
            .await
            .unwrap();
        assert_eq!(rows.len(), 1);
        let row = &rows[0];
        assert_eq!(row.get_by_name::<i64>("integer_value").unwrap(), i64::MAX);
        assert_eq!(row.get::<f64>(1).unwrap(), 1.25);
        assert_eq!(row.get::<String>(2).unwrap(), "café 🏔");
        assert_eq!(row.get::<Vec<u8>>(3).unwrap(), [0, 255, 1]);
        assert_eq!(row.get::<Option<i64>>(4).unwrap(), None);
        clone.close().await.unwrap();
        assert!(store.query("SELECT 1", &[]).await.is_err());
        store.close().await.unwrap();
    });
}

#[test]
fn parameterized_batches_commit_or_rollback_as_one_unit() {
    future::block_on(async {
        let store =
            RusqliteStore::open(RusqliteConfig::memory().with_max_batch_len(2), Ctx::host())
                .await
                .unwrap();
        store
            .execute_batch("CREATE TABLE items (id INTEGER PRIMARY KEY)")
            .await
            .unwrap();
        let insert = |id| {
            (
                "INSERT INTO items VALUES (?)".into(),
                vec![DataValue::Integer(id)],
            )
        };
        assert!(store.batch_is_transactional());
        store
            .execute_batch_statements(&[insert(1), insert(2)])
            .await
            .unwrap();
        assert_eq!(count(&store).await, 2);
        assert!(
            store
                .execute_batch_statements(&[insert(3), insert(1)])
                .await
                .is_err()
        );
        assert_eq!(count(&store).await, 2);
        assert!(
            store
                .execute_batch_statements(&[insert(3), ("COMMIT".into(), vec![])])
                .await
                .is_err()
        );
        assert_eq!(count(&store).await, 2);
        assert!(
            store
                .execute_batch_statements(&[insert(3), insert(4), insert(5)])
                .await
                .is_err()
        );
        assert_eq!(count(&store).await, 2);
    });
}

#[test]
fn files_reopen_and_invalid_modes_preserve_files() {
    future::block_on(async {
        let worktree = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let dir = tempfile::tempdir_in(worktree).unwrap();
        let path = dir.path().join("gallery.sqlite");
        let store = RusqliteStore::open(RusqliteConfig::file(&path), Ctx::host())
            .await
            .unwrap();
        store
            .execute_batch("CREATE TABLE items (id INTEGER); INSERT INTO items VALUES (1);")
            .await
            .unwrap();
        store.close().await.unwrap();
        let reopened = RusqliteStore::open(RusqliteConfig::file(&path), Ctx::host())
            .await
            .unwrap();
        assert_eq!(count(&reopened).await, 1);
        reopened.close().await.unwrap();

        let corrupt = dir.path().join("corrupt.sqlite");
        let bytes = b"this file is not SQLite";
        std::fs::write(&corrupt, bytes).unwrap();
        assert!(
            RusqliteStore::open(RusqliteConfig::file(&corrupt), Ctx::host())
                .await
                .is_err()
        );
        assert_eq!(std::fs::read(corrupt).unwrap(), bytes);
        for config in [
            RusqliteConfig::file(""),
            RusqliteConfig::file(":memory:"),
            RusqliteConfig::opfs("gallery"),
        ] {
            assert!(matches!(
                RusqliteStore::open(config, Ctx::host()).await,
                Err(StorageError::RusqliteConfig(_))
            ));
        }
    });
}

#[test]
fn dropping_or_expiring_the_cursor_releases_the_connection() {
    future::block_on(async {
        let clock = Arc::new(SimulatedClock::new(Duration::ZERO));
        let ctx = Ctx::fixed(clock.clone());
        let duration = Duration::from_secs(2);
        let store = RusqliteStore::open(
            RusqliteConfig::memory()
                .with_lock_timeout(duration)
                .with_idle_timeout(duration * 2),
            ctx.clone(),
        )
        .await
        .unwrap();
        store
            .execute_batch("CREATE TABLE items (id INTEGER); INSERT INTO items VALUES (1), (2);")
            .await
            .unwrap();
        let mut rows = store
            .query("SELECT id FROM items ORDER BY id", &[])
            .await
            .unwrap();
        assert_eq!(
            rows.next().await.unwrap().unwrap().get::<i64>(0).unwrap(),
            1
        );
        let mut blocked = Box::pin(store.execute("INSERT INTO items VALUES (3)", &[]));
        assert!(future::poll_once(blocked.as_mut()).await.is_none());
        clock.advance(duration);
        assert!(
            matches!(blocked.await, Err(StorageError::LockTimeout { waited, .. }) if waited == duration)
        );
        drop(rows);
        store
            .execute("INSERT INTO items VALUES (3)", &[])
            .await
            .unwrap();

        let mut idle = store.query("SELECT id FROM items", &[]).await.unwrap();
        let injected: Arc<dyn Clock> = clock.clone();
        while pending_deadline_count(&injected) == 0 {
            future::yield_now().await;
        }
        clock.advance(duration * 2);
        let _ = store
            .execute("INSERT INTO items VALUES (4)", &[])
            .await
            .unwrap();
        assert!(matches!(
            idle.next().await,
            Some(Err(StorageError::RusqliteCursorExpired))
        ));
        assert_eq!(count(&store).await, 4);
    });
}

#[test]
fn file_lock_wait_uses_the_injected_clock() {
    future::block_on(async {
        let worktree = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let dir = tempfile::tempdir_in(worktree).unwrap();
        let path = dir.path().join("locked.sqlite");
        let clock = Arc::new(SimulatedClock::new(Duration::ZERO));
        let ctx = Ctx::fixed(clock.clone());
        let wait = Duration::from_millis(50);
        let first = RusqliteStore::open(RusqliteConfig::file(&path), ctx.clone())
            .await
            .unwrap();
        let second = RusqliteStore::open(
            RusqliteConfig::file(&path).with_lock_timeout(wait),
            ctx.clone(),
        )
        .await
        .unwrap();
        first
            .execute_batch(
                "CREATE TABLE items(id INTEGER); BEGIN IMMEDIATE; INSERT INTO items VALUES(1);",
            )
            .await
            .unwrap();
        let mut write = Box::pin(second.execute("INSERT INTO items VALUES(2)", &[]));
        assert!(future::poll_once(write.as_mut()).await.is_none());
        let injected: Arc<dyn Clock> = clock.clone();
        while pending_deadline_count(&injected) == 0 {
            future::yield_now().await;
        }
        clock.advance(wait);
        assert!(
            matches!(write.await, Err(StorageError::LockTimeout { waited, .. }) if waited == wait)
        );

        first.execute_batch("COMMIT").await.unwrap();
        second
            .execute("INSERT INTO items VALUES(2)", &[])
            .await
            .unwrap();
        assert_eq!(count(&second).await, 2);
    });
}

#[test]
fn rejects_operations_above_the_queue_capacity() {
    future::block_on(async {
        let store =
            RusqliteStore::open(RusqliteConfig::memory().with_queue_capacity(1), Ctx::host())
                .await
                .unwrap();
        let mut cursor = store.query("SELECT 1", &[]).await.unwrap();
        assert!(matches!(
            store.execute("SELECT 2", &[]).await,
            Err(StorageError::RusqliteQueueFull)
        ));
        assert!(cursor.next().await.unwrap().is_ok());
        assert!(cursor.next().await.is_none());
        store
            .execute_batch("CREATE TABLE items (value INTEGER)")
            .await
            .unwrap();
        for value in 0..16 {
            assert!(matches!(
                store.query("SELECT * FROM missing", &[]).await,
                Err(StorageError::Rusqlite(_))
            ));
            store
                .execute("INSERT INTO items VALUES (?)", &[DataValue::Integer(value)])
                .await
                .unwrap();
        }
        assert_eq!(count(&store).await, 16);
        store.close().await.unwrap();
    });
}
