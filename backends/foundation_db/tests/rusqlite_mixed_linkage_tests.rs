//! A mixed native link must refuse the rusqlite provider before opening a file.

#![cfg(all(target_os = "macos", feature = "rusqlite", feature = "libsql-local"))]

use foundation_context::Ctx;
use foundation_db::{LibsqlStore, QueryStore, RusqliteConfig, RusqliteStore, StorageError};

#[test]
fn refuses_sqlite_before_open_when_libsql_is_linked() {
    futures_lite::future::block_on(async {
        let worktree = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let dir = tempfile::tempdir_in(worktree).unwrap();
        let path = dir.path().join("must-not-create.sqlite");
        let error = RusqliteStore::open(RusqliteConfig::file(&path), Ctx::host()).await;
        assert!(
            matches!(error, Err(StorageError::Connection(message)) if message.contains("libsql"))
        );
        assert!(!path.exists());
        let libsql = LibsqlStore::in_memory(Ctx::host()).await.unwrap();
        let rows = libsql
            .query("SELECT 42", &[])
            .await
            .unwrap()
            .collect_all()
            .await
            .unwrap();
        assert_eq!(rows[0].get::<i64>(0).unwrap(), 42);
    });
}
