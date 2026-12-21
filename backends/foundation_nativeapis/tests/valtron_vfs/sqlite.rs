//! Integration tests: `SyncFs<LibsqlDelta>` through valtron.
//!
//! These tests verify the sync-bridge code path for `LibsqlDelta`.
//! `SyncFs<LibsqlDelta>` routes all
//! operations through valtron's `exec_async`. Direct async calls on
//! `LibsqlDelta` bypass the bridge.

#![cfg(feature = "vfs-sqlite")]

use std::path::PathBuf;

use foundation_core::valtron::{initialize_pool, PoolGuard};
use foundation_nativeapis::native::vfs::libsql_delta::LibsqlDelta;
use foundation_nativeapis::shared::vfs::exec_async::exec_async;
use foundation_nativeapis::shared::vfs::SyncFs;
use foundation_nativeapis::shared::vfs::{
    DeltaStore, OpenMode, SeekableVfsFile, VfsDirectory, VfsFile, VfsFileSystem,
};

/// Opens a `LibsqlDelta` and wraps it in `SyncFs`, the sync face of an
/// I/O-backed store.
fn open_sync(path: &std::path::Path) -> SyncFs<LibsqlDelta> {
    let path = path.to_path_buf();
    SyncFs::new(
        exec_async(async move {
            LibsqlDelta::new(
                path,
                foundation_context::Ctx::fixed(std::sync::Arc::new(
                    foundation_context::MonotonicClock::new(),
                )),
            )
            .await
        })
        .unwrap(),
    )
}

fn init_pool() -> PoolGuard {
    initialize_pool(42, Some(3))
}

struct TempFile(PathBuf);

impl TempFile {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!(
            "valtron_libsql_{}_{}_{}",
            name,
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _ = std::fs::remove_file(&path);
        Self(path)
    }

    fn path(&self) -> &std::path::Path {
        &self.0
    }
}

impl Drop for TempFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
        // Also remove -journal and -wal files if they exist
        let _ = std::fs::remove_file(format!("{}-journal", self.0.display()));
        let _ = std::fs::remove_file(format!("{}-wal", self.0.display()));
        let _ = std::fs::remove_file(format!("{}-shm", self.0.display()));
    }
}

// ── SyncFs<LibsqlDelta>: Basic Operations ──

#[test]
#[foundation_macros::timeout(60_000)]
#[serial_test::serial]
#[tracing_test::traced_test]
fn sync_libsql_mkdir_and_stat() {
    let _guard = init_pool();
    let tmp = TempFile::new("mkdir_stat");
    let sync = open_sync(tmp.path());

    sync.mkdir("/src").unwrap();
    sync.mkdir("/src/lib").unwrap();

    let meta = sync.stat("/src").unwrap();
    assert_eq!(meta.size, 0);

    assert!(sync.exists("/src").unwrap());
    assert!(sync.exists("/src/lib").unwrap());
    assert!(!sync.exists("/src/lib/nope").unwrap());
}

#[test]
#[foundation_macros::timeout(60_000)]
#[serial_test::serial]
#[tracing_test::traced_test]
fn sync_libsql_create_write_read() {
    let _guard = init_pool();
    let tmp = TempFile::new("create_write_read");
    let sync = open_sync(tmp.path());

    let file = sync.create("/hello.txt", 0o644).unwrap();
    file.write_at(b"hello world", 0).unwrap();

    let mut buf = vec![0u8; 11];
    let n = file.read_at(&mut buf, 0).unwrap();
    assert_eq!(n, 11);
    assert_eq!(&buf, b"hello world");

    assert_eq!(file.size().unwrap(), 11);
}

#[test]
#[foundation_macros::timeout(60_000)]
#[serial_test::serial]
#[tracing_test::traced_test]
fn sync_libsql_read_file_write_file() {
    let _guard = init_pool();
    let tmp = TempFile::new("read_write_file");
    let sync = open_sync(tmp.path());

    sync.write_file("/test.txt", b"test content").unwrap();
    let data = sync.read_file("/test.txt").unwrap();
    assert_eq!(&data, b"test content");

    // Overwrite (bug fix: the old chunks were kept, so this failed on a
    // UNIQUE constraint)
    sync.write_file("/test.txt", b"new content").unwrap();
    let data = sync.read_file("/test.txt").unwrap();
    assert_eq!(&data, b"new content");

    // Empty content (bug fix: an INSERT with no rows was invalid SQL)
    sync.write_file("/test.txt", b"").unwrap();
    assert_eq!(sync.read_file("/test.txt").unwrap(), b"");
}

#[test]
#[foundation_macros::timeout(60_000)]
#[serial_test::serial]
#[tracing_test::traced_test]
fn sync_libsql_open_seekable() {
    let _guard = init_pool();
    let tmp = TempFile::new("open_seekable");
    let sync = open_sync(tmp.path());

    sync.write_file("/seek.txt", b"0123456789abcdef").unwrap();

    let mut seekable = sync.open_seekable("/seek.txt", OpenMode::Read).unwrap();

    let mut buf = vec![0u8; 4];
    let n = seekable.read(&mut buf).unwrap();
    assert_eq!(n, 4);
    assert_eq!(&buf, b"0123");
    assert_eq!(seekable.position(), 4);

    let n = seekable.read(&mut buf).unwrap();
    assert_eq!(n, 4);
    assert_eq!(&buf, b"4567");
    assert_eq!(seekable.position(), 8);
}

#[test]
#[foundation_macros::timeout(60_000)]
#[serial_test::serial]
#[tracing_test::traced_test]
fn sync_libsql_seek_operations() {
    let _guard = init_pool();
    let tmp = TempFile::new("seek_ops");
    let sync = open_sync(tmp.path());

    sync.write_file("/seek.txt", b"0123456789").unwrap();
    let mut seekable = sync.open_seekable("/seek.txt", OpenMode::Read).unwrap();

    // SeekFrom::Start
    let pos = seekable.seek(std::io::SeekFrom::Start(5)).unwrap();
    assert_eq!(pos, 5);

    // SeekFrom::Current
    let pos = seekable.seek(std::io::SeekFrom::Current(2)).unwrap();
    assert_eq!(pos, 7);

    // SeekFrom::End
    let pos = seekable.seek(std::io::SeekFrom::End(-3)).unwrap();
    assert_eq!(pos, 7);
}

#[test]
#[foundation_macros::timeout(60_000)]
#[serial_test::serial]
#[tracing_test::traced_test]
fn sync_libsql_rename_and_remove() {
    let _guard = init_pool();
    let tmp = TempFile::new("rename_remove");
    let sync = open_sync(tmp.path());

    sync.write_file("/old.txt", b"content").unwrap();
    sync.rename("/old.txt", "/new.txt").unwrap();

    assert!(!sync.exists("/old.txt").unwrap());
    assert!(sync.exists("/new.txt").unwrap());

    sync.remove("/new.txt").unwrap();
    assert!(!sync.exists("/new.txt").unwrap());
}

#[test]
#[foundation_macros::timeout(60_000)]
#[serial_test::serial]
#[tracing_test::traced_test]
fn sync_libsql_remove_all() {
    let _guard = init_pool();
    let tmp = TempFile::new("remove_all");
    let sync = open_sync(tmp.path());

    sync.mkdir("/a").unwrap();
    sync.write_file("/a/b.txt", b"data").unwrap();
    sync.mkdir("/a/c").unwrap();
    sync.write_file("/a/c/d.txt", b"more").unwrap();

    sync.remove_all("/a").unwrap();
    assert!(!sync.exists("/a").unwrap());
}

#[test]
#[foundation_macros::timeout(60_000)]
#[serial_test::serial]
#[tracing_test::traced_test]
fn sync_libsql_chmod() {
    let _guard = init_pool();
    let tmp = TempFile::new("chmod");
    let sync = open_sync(tmp.path());

    sync.write_file("/file.txt", b"data").unwrap();
    let before = sync.stat("/file.txt").unwrap();
    assert_eq!(before.permissions, 0o644);

    sync.chmod("/file.txt", 0o755).unwrap();
    let after = sync.stat("/file.txt").unwrap();
    assert_eq!(after.permissions, 0o755);
}

#[test]
#[foundation_macros::timeout(60_000)]
#[serial_test::serial]
#[tracing_test::traced_test]
fn sync_libsql_directory_operations() {
    let _guard = init_pool();
    let tmp = TempFile::new("dir_ops");
    let sync = open_sync(tmp.path());

    sync.mkdir("/dir").unwrap();
    sync.write_file("/dir/a.txt", b"a").unwrap();
    sync.write_file("/dir/b.txt", b"bb").unwrap();

    let dir = sync.open_directory("/dir").unwrap();
    let entries = dir.list().unwrap();
    assert_eq!(entries.len(), 2);
    assert!(entries.iter().any(|e| e.name == "a.txt"));
    assert!(entries.iter().any(|e| e.name == "b.txt"));
}

#[test]
#[foundation_macros::timeout(60_000)]
#[serial_test::serial]
#[tracing_test::traced_test]
fn sync_libsql_copy() {
    let _guard = init_pool();
    let tmp = TempFile::new("copy");
    let sync = open_sync(tmp.path());

    sync.write_file("/src.txt", b"source data").unwrap();
    sync.copy("/src.txt", "/dst.txt").unwrap();

    assert_eq!(sync.read_file("/src.txt").unwrap(), b"source data");
    assert_eq!(sync.read_file("/dst.txt").unwrap(), b"source data");
}

// ── SyncFs<LibsqlDelta>: DeltaStore Operations ──

#[test]
#[foundation_macros::timeout(60_000)]
#[serial_test::serial]
#[tracing_test::traced_test]
fn sync_libsql_whiteout() {
    let _guard = init_pool();
    let tmp = TempFile::new("whiteout");
    let sync = open_sync(tmp.path());

    sync.add_whiteout("/hidden.txt", 1).unwrap();
    assert!(sync.is_whiteout("/hidden.txt").unwrap().is_some());
    assert_eq!(sync.is_whiteout("/not_hidden.txt").unwrap(), None);

    sync.remove_whiteout("/hidden.txt").unwrap();
    assert_eq!(sync.is_whiteout("/hidden.txt").unwrap(), None);
}
#[test]
#[foundation_macros::timeout(60_000)]
#[serial_test::serial]
#[tracing_test::traced_test]
fn sync_libsql_list_whiteouts() {
    let _guard = init_pool();
    let tmp = TempFile::new("list_whiteouts");
    let sync = open_sync(tmp.path());

    sync.add_whiteout("/src/a.rs", 1).unwrap();
    sync.add_whiteout("/src/b.rs", 2).unwrap();
    sync.add_whiteout("/lib/c.rs", 3).unwrap();

    let whiteouts = sync.list_whiteouts("/src").unwrap();
    assert_eq!(whiteouts.len(), 2);
}

#[test]
#[foundation_macros::timeout(60_000)]
#[serial_test::serial]
#[tracing_test::traced_test]
fn sync_libsql_reset() {
    let _guard = init_pool();
    let tmp = TempFile::new("reset");
    let sync = open_sync(tmp.path());

    sync.mkdir("/data").unwrap();
    sync.write_file("/data/file.txt", b"data").unwrap();
    sync.add_whiteout("/hidden.txt", 1).unwrap();

    sync.reset().unwrap();

    assert_eq!(sync.is_whiteout("/hidden.txt").unwrap(), None);
    // Root should still exist
    assert!(sync.exists("/").unwrap() || sync.stat("/").is_ok());
}

#[test]
#[foundation_macros::timeout(60_000)]
#[serial_test::serial]
#[tracing_test::traced_test]
fn sync_libsql_flush() {
    let _guard = init_pool();
    let tmp = TempFile::new("flush");
    let sync = open_sync(tmp.path());

    sync.flush().unwrap();
}

// ── Large File Test (chunked storage) ──

#[test]
#[foundation_macros::timeout(120_000)]
#[serial_test::serial]
#[tracing_test::traced_test]
fn sync_libsql_large_file_chunked() {
    let _guard = init_pool();
    let tmp = TempFile::new("large_file");
    let sync = open_sync(tmp.path());

    // Write a file larger than the default 64KB chunk size
    let data: Vec<u8> = (0..=u8::MAX).cycle().take(200_000).collect();
    sync.write_file("/large.bin", &data).unwrap();

    let read = sync.read_file("/large.bin").unwrap();
    assert_eq!(read.len(), data.len());
    assert_eq!(read, data);
}

#[test]
#[foundation_macros::timeout(60_000)]
#[serial_test::serial]
#[tracing_test::traced_test]
fn sync_libsql_chunk_boundary_and_invalid_offsets() {
    let _guard = init_pool();
    let tmp = TempFile::new("chunk_boundary");
    let sync = open_sync(tmp.path());
    let file = sync.create("/data", 0o644).unwrap();
    let boundary = file.chunk_size as u64;
    file.write_at(b"abcdefgh", boundary - 4).unwrap();
    file.write_at(b"XY", boundary - 1).unwrap();

    let mut buf = [0; 8];
    assert_eq!(file.read_at(&mut [], 0).unwrap(), 0);
    assert_eq!(file.read_at(&mut buf, boundary - 4).unwrap(), 8);
    assert_eq!(&buf, b"abcXYfgh");
    assert!(file.write_at(b"z", u64::MAX).is_err());
    assert!(file.truncate(u64::MAX).is_err());
    assert_eq!(file.size().unwrap(), boundary + 4);

    file.truncate(boundary + 1).unwrap();
    let mut tail = [0; 4];
    assert_eq!(file.read_at(&mut tail, boundary - 1).unwrap(), 2);
    assert_eq!(&tail[..2], b"XY");
}

#[test]
#[foundation_macros::timeout(60_000)]
#[serial_test::serial]
#[tracing_test::traced_test]
fn sync_libsql_sparse_writes_and_truncation() {
    let _guard = init_pool();
    let tmp = TempFile::new("sparse");
    let sync = open_sync(tmp.path());
    let file = sync.create("/data", 0o644).unwrap();
    let end = 2 * file.chunk_size + 3;
    file.write_at(b"left", 0).unwrap();
    file.write_at(b"right", end as u64).unwrap();
    let mut expected = vec![0; end];
    expected[..4].copy_from_slice(b"left");
    expected.extend_from_slice(b"right");
    assert_eq!(sync.read_file("/data").unwrap(), expected);
    file.truncate(2).unwrap();
    file.truncate(end as u64).unwrap();
    expected.truncate(2);
    expected.resize(end, 0);
    assert_eq!(sync.read_file("/data").unwrap(), expected);
    assert_eq!(
        sync.stat("/data").unwrap().checksum,
        foundation_nativeapis::shared::vfs::types::Checksum::Blake3(
            *blake3::hash(&expected).as_bytes()
        )
    );
}

#[test]
#[foundation_macros::timeout(60_000)]
#[serial_test::serial]
#[tracing_test::traced_test]
fn sync_libsql_chunk_failure_rolls_back_file_and_metadata() {
    let _guard = init_pool();
    let tmp = TempFile::new("rollback");
    let sync = open_sync(tmp.path());
    let file = sync.create("/data", 0o644).unwrap();
    let original = vec![1; file.chunk_size + 7];
    sync.write_file("/data", &original).unwrap();
    let checksum = sync.stat("/data").unwrap().checksum;
    let db = file.db.clone();
    exec_async(async move {
        db.execute_batch(
            "CREATE TRIGGER reject_second_chunk BEFORE INSERT ON vfs_chunks
             WHEN NEW.chunk_idx = 1 BEGIN SELECT RAISE(ABORT, 'test chunk failure'); END;",
        )
        .await
        .unwrap();
        Ok(())
    })
    .unwrap();

    let replacement = vec![2; file.chunk_size + 12];
    assert!(file.write_at(&replacement, 0).is_err());
    assert_eq!(sync.read_file("/data").unwrap(), original);
    assert!(sync.write_file("/data", &replacement).is_err());
    assert_eq!(sync.read_file("/data").unwrap(), original);
    assert_eq!(sync.stat("/data").unwrap().checksum, checksum);

    // The trigger also detects attempts to rewrite an untouched chunk.
    file.write_at(b"ok", 0).unwrap();
    let result = sync.read_file("/data").unwrap();
    assert_eq!(&result[..2], b"ok");
    assert_eq!(&result[2..], &original[2..]);
}
