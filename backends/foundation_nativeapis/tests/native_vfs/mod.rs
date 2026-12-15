#![cfg(feature = "vfs-native")]

use foundation_core::valtron::valtron_test;
use foundation_nativeapis::native::vfs::{NativeFs, NativeFsConfig};
use foundation_nativeapis::shared::vfs::{
    AsyncVfsDirectory, AsyncVfsFile, AsyncVfsFileSystem, SyncFs,
};
use foundation_nativeapis::shared::vfs::{
    OpenMode, SeekFrom, SeekableVfsFile, VfsDirectory, VfsFile, VfsFileSystem, VfsFileType,
};
use futures_lite::future::{yield_now, zip};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;

struct TempDir(PathBuf);

impl TempDir {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!(
            "vfs_native_test_{name}_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("create temp dir");
        Self(path)
    }

    fn path(&self) -> &std::path::Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

// A canceled stage operation must remove even a directory created after cancellation.
#[valtron_test]
async fn canceled_staging_creation_releases_the_directory() {
    use std::future::{poll_fn, Future as _};
    use std::sync::mpsc;
    use std::task::Poll;

    let dir = TempDir::new("canceled-staging");
    fs::write(dir.path().join("fence"), b"").expect("write the queue fence");
    let files = NativeFs::with_config(dir.path(), NativeFsConfig::new().with_offload_threads(1))
        .expect("open a filesystem with one worker");
    let fence = files
        .open_path_async(PathBuf::from("fence"), OpenMode::Read)
        .await
        .expect("open the queue fence");
    let (release, wait) = mpsc::channel();
    let mut blocked = Box::pin(fence.read_with_async(move |_| {
        wait.recv().expect("release the queue fence");
        Ok(())
    }));
    poll_fn(|ctx| {
        assert!(blocked.as_mut().poll(ctx).is_pending());
        Poll::Ready(())
    })
    .await;

    let stage = PathBuf::from("stage");
    let mut create = Box::pin(files.create_staging_directory_async(stage.clone(), 0o755));
    poll_fn(|ctx| {
        assert!(create.as_mut().poll(ctx).is_pending());
        Poll::Ready(())
    })
    .await;
    drop(create);
    release.send(()).expect("unblock the file worker");
    blocked.await.expect("complete the queue fence");
    files
        .stat_path_async(PathBuf::from("fence"))
        .await
        .expect("wait for all queued work");
    assert!(!dir.path().join(&stage).exists());

    fs::create_dir(dir.path().join(&stage)).expect("make another owner's directory");
    assert!(files
        .create_staging_directory_async(stage.clone(), 0o755)
        .await
        .is_err());
    assert!(dir.path().join(stage).is_dir());
}

// A queued write must retain both the open file and its staging directory.
#[valtron_test]
async fn canceled_staging_write_closes_the_file_before_cleanup() {
    use std::future::{poll_fn, Future as _};
    use std::sync::mpsc;
    use std::task::Poll;

    let dir = TempDir::new("canceled-staging-write");
    fs::write(dir.path().join("fence"), b"").expect("write the queue fence");
    let files = NativeFs::with_config(dir.path(), NativeFsConfig::new().with_offload_threads(1))
        .expect("open a filesystem with one worker");
    let path = PathBuf::from("stage");
    let stage = files
        .create_staging_directory_async(path.clone(), 0o755)
        .await
        .expect("open the staging directory");
    let writer = files
        .replace_staged_file_async(&stage, "download", 0o666)
        .await
        .expect("open a staged file");
    let fence = files
        .open_path_async(PathBuf::from("fence"), OpenMode::Read)
        .await
        .expect("open the queue fence");
    let (release, wait) = mpsc::channel();
    let mut blocked = Box::pin(fence.read_with_async(move |_| {
        wait.recv().expect("release the queue fence");
        Ok(())
    }));
    poll_fn(|ctx| {
        assert!(blocked.as_mut().poll(ctx).is_pending());
        Poll::Ready(())
    })
    .await;

    let mut write = Box::pin(writer.write_all_at_async(vec![1], 0));
    poll_fn(|ctx| {
        assert!(write.as_mut().poll(ctx).is_pending());
        Poll::Ready(())
    })
    .await;
    drop(write);
    drop(writer);
    drop(stage);
    assert!(dir.path().join(&path).is_dir());

    release.send(()).expect("unblock the file worker");
    blocked.await.expect("complete the queue fence");
    files
        .stat_path_async(PathBuf::from("fence"))
        .await
        .expect("wait for all queued work");
    assert!(!dir.path().join(path).exists());
}

// WHY: Credential storage must reject links and directories writable by other users.
// WHAT: The VFS creates a private directory and rejects a link or a permissive mode.
#[cfg(unix)]
#[valtron_test]
async fn owned_directory_preserves_scope_and_rejects_unsafe_entries() {
    use std::os::unix::fs::{symlink, PermissionsExt as _};

    let tmp = TempDir::new("owned_directory");
    let host = NativeFs::for_host(tmp.path()).unwrap();
    assert!(host
        .open_owned_directory_async("missing".to_owned(), false, 0o077)
        .await
        .unwrap()
        .is_none());
    let scoped = host
        .open_owned_directory_async("credentials".to_owned(), true, 0o077)
        .await
        .unwrap()
        .unwrap();
    let metadata = fs::metadata(scoped.root()).unwrap();
    assert_eq!(metadata.permissions().mode() & 0o077, 0);
    assert!(scoped
        .open_owned_directory_async("/missing/child".to_owned(), false, 0o077)
        .await
        .unwrap()
        .is_none());

    symlink(scoped.root(), tmp.path().join("alias")).unwrap();
    assert!(host
        .open_owned_directory_async("alias".to_owned(), true, 0o077)
        .await
        .is_err());
    fs::set_permissions(scoped.root(), fs::Permissions::from_mode(0o762)).unwrap();
    assert!(host
        .open_owned_directory_async("credentials".to_owned(), false, 0o077)
        .await
        .is_err());
}

#[cfg(unix)]
#[valtron_test]
async fn owned_file_and_entry_rename_preserve_permissions_and_link_targets() {
    use std::os::unix::fs::{symlink, PermissionsExt as _};

    let tmp = TempDir::new("owned_file");
    let files = NativeFs::new(tmp.path()).unwrap();
    let file = files
        .open_owned_file_async("/server.log".to_owned())
        .await
        .unwrap();
    assert_eq!(file.metadata_async().await.unwrap().permissions & 0o077, 0);
    file.write_all_at_async(b"event\n".to_vec(), 0)
        .await
        .unwrap();
    drop(file);
    let target = tmp.path().join("target");
    fs::write(&target, "untouched").unwrap();
    fs::set_permissions(&target, fs::Permissions::from_mode(0o644)).unwrap();
    let previous = tmp.path().join("server.log.1");
    symlink(&target, &previous).unwrap();
    assert!(files
        .open_owned_file_async("/server.log.1".to_owned())
        .await
        .is_err());
    assert!(files
        .open_owned_file_async("/target".to_owned())
        .await
        .is_err());
    files
        .rename_entry_async("/server.log".to_owned(), "/server.log.1".to_owned())
        .await
        .unwrap();
    assert_eq!(fs::read_to_string(previous).unwrap(), "event\n");
    assert_eq!(fs::read_to_string(target).unwrap(), "untouched");
}

#[test]
fn test_read_existing_file() {
    let tmp = TempDir::new("read");
    fs::write(tmp.path().join("hello.txt"), b"hello world").unwrap();

    let native_fs = SyncFs::new(NativeFs::new(tmp.path()).unwrap());
    let data = native_fs.read_file("/hello.txt").unwrap();
    assert_eq!(data, b"hello world");
}

#[valtron_test]
async fn native_read_file_prefix_stops_at_the_bound() {
    let tmp = TempDir::new("bounded_prefix");
    let native = NativeFs::for_host(tmp.path()).unwrap();
    let path = tmp.path().join("recipe");
    fs::write(&path, b"abcdef").unwrap();
    assert_eq!(
        native
            .read_file_prefix_async(path.clone(), 3)
            .await
            .unwrap(),
        b"abc"
    );
    assert_eq!(
        native.read_file_prefix_async(path, 8).await.unwrap(),
        b"abcdef"
    );
    assert!(native
        .read_file_prefix_async(tmp.path().to_path_buf(), 8)
        .await
        .is_err());
}

#[cfg(unix)]
fn native_fixture_name(prefix: &str) -> std::ffi::OsString {
    use std::os::unix::ffi::OsStringExt as _;

    if cfg!(target_os = "macos") {
        // Apple File System (APFS) rejects invalid UTF-8 file names.
        std::ffi::OsString::from(format!("{prefix}雪"))
    } else {
        std::ffi::OsString::from_vec(prefix.bytes().chain([0xff]).collect())
    }
}

#[cfg(unix)]
#[valtron_test]
async fn native_file_stream_preserves_platform_path_bytes() {
    use std::io::Read as _;

    let tmp = TempDir::new("native_file_stream");
    let files = NativeFs::for_host(tmp.path()).unwrap();
    let name = native_fixture_name("entry-");
    fs::write(tmp.path().join(&name), b"ab").unwrap();
    let file = files
        .open_path_async(PathBuf::from(name), OpenMode::Read)
        .await
        .unwrap();
    let mut stream = file.into_reader();
    let mut bytes = [0; 2];
    stream.read_exact(&mut bytes).unwrap();
    assert_eq!(bytes, *b"ab");
}

#[cfg(target_os = "linux")]
#[valtron_test]
async fn native_file_stream_reads_a_nonseekable_descriptor() {
    use std::io::Write as _;
    use std::os::fd::AsRawFd as _;

    let tmp = TempDir::new("native_file_pipe");
    let files = NativeFs::for_host(tmp.path()).unwrap();
    let (input, mut output) = std::io::pipe().unwrap();
    let path = PathBuf::from(format!("/proc/self/fd/{}", input.as_raw_fd()));
    let file = files.open_path_async(path, OpenMode::Read).await.unwrap();
    let read = file.read_with_async(|reader| {
        let mut bytes = [0; 5];
        reader.read_exact(&mut bytes)?;
        Ok(bytes)
    });
    let write = async move { output.write_all(b"token").unwrap() };
    let (bytes, ()) = zip(read, write).await;
    assert_eq!(bytes.unwrap(), *b"token");
}

#[cfg(unix)]
#[valtron_test]
async fn injected_host_filesystem_can_scope_an_existing_directory() {
    use std::os::unix::fs::symlink;

    let tmp = TempDir::new("scope_existing");
    let outside = TempDir::new("scope_outside");
    let files = NativeFs::for_host(tmp.path()).unwrap();
    let subdir = tmp.path().join("credentials");
    fs::create_dir(&subdir).unwrap();
    let target = outside.path().join("private");
    fs::write(&target, b"untouched").unwrap();
    symlink(target, subdir.join("escape")).unwrap();

    let scoped = files.scope_directory_async(subdir).await.unwrap();
    assert!(scoped
        .open_async("/escape".to_owned(), OpenMode::Read)
        .await
        .is_err());
    assert!(scoped
        .scope_directory_async(PathBuf::from("/escape"))
        .await
        .is_err());
}

#[cfg(unix)]
#[valtron_test]
async fn native_archive_output_cannot_replace_a_link_target() {
    use std::os::unix::fs::symlink;

    let tmp = TempDir::new("archive_output");
    let files = NativeFs::new(tmp.path()).unwrap();
    files
        .create_directory_tree_async(PathBuf::from("/tree/child"), 0o750)
        .await
        .unwrap();
    assert!(tmp.path().join("tree/child").is_dir());
    let target = tmp.path().join("original");
    fs::write(&target, b"untouched").unwrap();
    symlink(&target, tmp.path().join("tree/file")).unwrap();
    assert!(files
        .replace_path_async(PathBuf::from("/tree/file"), 0o600)
        .await
        .is_err());
    assert_eq!(fs::read(target).unwrap(), b"untouched");
    symlink(tmp.path().join("tree"), tmp.path().join("alias")).unwrap();
    assert!(files
        .create_directory_tree_async(PathBuf::from("/alias/rejected"), 0o750)
        .await
        .is_err());
    assert!(!tmp.path().join("tree/rejected").exists());
    files
        .remove_directory_tree_async(PathBuf::from("/alias"))
        .await
        .unwrap();
    assert!(fs::symlink_metadata(tmp.path().join("alias")).is_err());
    assert!(tmp.path().join("tree/child").is_dir());
    assert!(files
        .remove_directory_tree_async(PathBuf::from("/"))
        .await
        .is_err());
}

#[valtron_test]
async fn exclusive_file_lock_remains_held_until_its_vfs_handle_drops() {
    let tmp = TempDir::new("exclusive_lock");
    let files = NativeFs::new(tmp.path()).unwrap();
    let name = "/lease";
    let guard = files
        .try_exclusive_lock_async(name.to_owned())
        .await
        .unwrap()
        .unwrap();
    assert!(files
        .try_exclusive_lock_async(name.to_owned())
        .await
        .unwrap()
        .is_none());
    drop(guard);
    assert!(files
        .try_exclusive_lock_async(name.to_owned())
        .await
        .unwrap()
        .is_some());
}

#[cfg(target_os = "linux")]
#[valtron_test]
async fn dropping_owned_guard_unlocks_while_forked_child_is_alive() {
    let temp = TempDir::new("owned_lock_fork");
    let files = NativeFs::new(temp.path()).unwrap();
    let name = "/lease";
    let guard = files
        .try_exclusive_lock_async(name.to_owned())
        .await
        .unwrap()
        .unwrap();

    // The child inherits the open file description. It only calls pause after fork.
    let child = unsafe { libc::fork() };
    if child == 0 {
        loop {
            unsafe { libc::pause() };
        }
    }
    assert!(child > 0, "fork failed");
    drop(guard);
    let reacquired = files.try_exclusive_lock_async(name.to_owned()).await;
    let mut status = 0;
    // Stop and reap the child before checking the lock result.
    let killed = unsafe { libc::kill(child, libc::SIGKILL) };
    let reaped = unsafe { libc::waitpid(child, &raw mut status, 0) };
    assert_eq!(killed, 0, "stop the test child");
    assert_eq!(reaped, child, "reap the test child");
    assert!(reacquired.unwrap().is_some());
}

#[cfg(unix)]
#[valtron_test]
async fn file_lock_accepts_legacy_owner_mode_and_rejects_link_entries() {
    use std::os::unix::fs::{symlink, PermissionsExt as _};

    let tmp = TempDir::new("legacy_lock");
    let files = NativeFs::new(tmp.path()).unwrap();
    let legacy = tmp.path().join("legacy");
    fs::write(&legacy, []).unwrap();
    fs::set_permissions(&legacy, fs::Permissions::from_mode(0o644)).unwrap();
    assert!(files
        .try_exclusive_lock_async("/legacy".to_owned())
        .await
        .unwrap()
        .is_some());
    symlink(legacy, tmp.path().join("alias")).unwrap();
    assert!(files
        .try_exclusive_lock_async("/alias".to_owned())
        .await
        .is_err());
}

// WHY: A host tool must read explicit paths outside its working directory.
// WHAT: The host-path mode reads an absolute file and lists that file by name.
#[valtron_test]
async fn native_host_paths_use_the_platform_path_syntax() {
    let working_dir = TempDir::new("host_paths_working");
    let data_dir = TempDir::new("host_paths_data");
    let input = data_dir.path().join("settings.toml");
    fs::write(&input, b"mode = 'test'").unwrap();

    let native_fs = NativeFs::for_host(working_dir.path()).unwrap();
    let dir = native_fs
        .open_directory_async(data_dir.path().to_str().unwrap().to_owned())
        .await
        .unwrap();
    let entries = dir.list_async().await.unwrap();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].name, "settings.toml");
    let data = native_fs
        .read_file_async(input.to_str().unwrap().to_owned())
        .await
        .unwrap();
    assert_eq!(data, b"mode = 'test'");
}

// WHY: Private data paths must distinguish a link from the linked entry.
// WHAT: Inspect the link itself and reject paths through a linked parent.
#[cfg(unix)]
#[valtron_test]
async fn scoped_metadata_does_not_follow_the_final_link() {
    let root = TempDir::new("no_follow_root");
    let outside = TempDir::new("no_follow_outside");
    fs::write(outside.path().join("private.txt"), b"outside").unwrap();
    std::os::unix::fs::symlink(outside.path(), root.path().join("link")).unwrap();

    let fs = NativeFs::new(root.path()).unwrap();
    let metadata = fs.symlink_metadata_async("/link".to_owned()).await.unwrap();
    assert_eq!(metadata.file_type, VfsFileType::Symlink);
    assert!(fs
        .symlink_metadata_async("/link/private.txt".to_owned())
        .await
        .is_err());
}

#[test]
fn test_write_and_read_back() {
    let tmp = TempDir::new("write");
    let native_fs = SyncFs::new(NativeFs::new(tmp.path()).unwrap());

    native_fs
        .write_file("/output.txt", b"written by vfs")
        .unwrap();

    let on_disk = fs::read(tmp.path().join("output.txt")).unwrap();
    assert_eq!(on_disk, b"written by vfs");

    let via_vfs = native_fs.read_file("/output.txt").unwrap();
    assert_eq!(via_vfs, b"written by vfs");
}

#[test]
fn test_path_containment_rejects_traversal() {
    let tmp = TempDir::new("contain");
    let native_fs = SyncFs::new(NativeFs::new(tmp.path()).unwrap());

    let result = native_fs.read_file("/../../../etc/passwd");
    assert!(result.is_err(), "path traversal should be rejected");
}

#[test]
#[cfg(unix)]
fn test_path_containment_rejects_symlink_escape() {
    let tmp = TempDir::new("symlink_escape");
    std::os::unix::fs::symlink("/etc", tmp.path().join("escape")).unwrap();

    let native_fs = SyncFs::new(NativeFs::new(tmp.path()).unwrap());
    let result = native_fs.read_file("/escape/passwd");
    assert!(result.is_err(), "symlink escape should be rejected");
}

#[test]
fn test_stat_returns_correct_metadata() {
    let tmp = TempDir::new("stat");
    fs::write(tmp.path().join("data.bin"), b"12345").unwrap();

    let native_fs = SyncFs::new(NativeFs::new(tmp.path()).unwrap());
    let meta = native_fs.stat("/data.bin").unwrap();
    assert_eq!(meta.size, 5);
    assert_eq!(meta.file_type, VfsFileType::Regular);
    assert!(meta.modified.is_some());
}

#[test]
fn test_mkdir_and_list() {
    let tmp = TempDir::new("mkdir");
    let native_fs = SyncFs::new(NativeFs::new(tmp.path()).unwrap());

    native_fs.mkdir("/subdir").unwrap();
    native_fs
        .write_file("/subdir/file.txt", b"in subdir")
        .unwrap();

    let dir = native_fs.open_directory("/subdir").unwrap();
    let entries = dir.list().unwrap();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].name, "file.txt");
}

#[test]
fn test_rename_file() {
    let tmp = TempDir::new("rename");
    let native_fs = SyncFs::new(NativeFs::new(tmp.path()).unwrap());

    native_fs.write_file("/old.txt", b"data").unwrap();
    native_fs.rename("/old.txt", "/new.txt").unwrap();

    assert!(!native_fs.exists("/old.txt").unwrap());
    assert_eq!(native_fs.read_file("/new.txt").unwrap(), b"data");
}

#[test]
fn test_remove_file() {
    let tmp = TempDir::new("remove");
    let native_fs = SyncFs::new(NativeFs::new(tmp.path()).unwrap());

    native_fs.write_file("/gone.txt", b"bye").unwrap();
    native_fs.remove("/gone.txt").unwrap();
    assert!(!native_fs.exists("/gone.txt").unwrap());
}

#[test]
fn test_seekable_read_write() {
    let tmp = TempDir::new("seekable");
    let native_fs = SyncFs::new(NativeFs::new(tmp.path()).unwrap());
    native_fs.write_file("/seek.txt", b"ABCDEFGHIJ").unwrap();

    let mut sf = native_fs
        .open_seekable("/seek.txt", OpenMode::ReadWrite)
        .unwrap();

    sf.seek(SeekFrom::Start(3)).unwrap();
    let mut buf = [0u8; 3];
    sf.read(&mut buf).unwrap();
    assert_eq!(&buf, b"DEF");
    assert_eq!(sf.position(), 6);
}

#[test]
#[cfg(unix)]
fn test_symlink_within_root() {
    let tmp = TempDir::new("symlink_ok");
    fs::write(tmp.path().join("real.txt"), b"target file").unwrap();
    std::os::unix::fs::symlink("real.txt", tmp.path().join("link.txt")).unwrap();

    let native_fs = SyncFs::new(NativeFs::new(tmp.path()).unwrap());
    let data = native_fs.read_file("/link.txt").unwrap();
    assert_eq!(data, b"target file");
}

#[test]
fn test_capabilities() {
    let tmp = TempDir::new("caps");
    let native_fs = SyncFs::new(NativeFs::new(tmp.path()).unwrap());
    let caps = native_fs.capabilities();
    assert!(caps.persistent);
    assert!(caps.seekable);
}

#[test]
fn test_root_directory_exists() {
    let tmp = TempDir::new("root");
    let native_fs = SyncFs::new(NativeFs::new(tmp.path()).unwrap());
    assert!(native_fs.exists("/").unwrap());

    let dir = native_fs.open_directory("/").unwrap();
    let entries = dir.list().unwrap();
    assert!(entries.is_empty());
}

#[test]
fn test_create_file_and_read_with_handle() {
    let tmp = TempDir::new("create_handle");
    let native_fs = SyncFs::new(NativeFs::new(tmp.path()).unwrap());

    let file = native_fs.create("/test.txt", 0o644).unwrap();
    file.write_at(b"handle write", 0).unwrap();

    let data = native_fs.read_file("/test.txt").unwrap();
    assert_eq!(data, b"handle write");
}

#[test]
fn test_file_read_at_offset() {
    let tmp = TempDir::new("read_at");
    let native_fs = SyncFs::new(NativeFs::new(tmp.path()).unwrap());
    native_fs.write_file("/offset.bin", b"0123456789").unwrap();

    let file = native_fs.open("/offset.bin", OpenMode::Read).unwrap();
    let mut buf = [0u8; 3];
    let n = file.read_at(&mut buf, 5).unwrap();
    assert_eq!(n, 3);
    assert_eq!(&buf, b"567");
}

#[test]
fn test_remove_all() {
    let tmp = TempDir::new("remove_all");
    let native_fs = SyncFs::new(NativeFs::new(tmp.path()).unwrap());
    native_fs.mkdir("/tree").unwrap();
    native_fs.mkdir("/tree/sub").unwrap();
    native_fs.write_file("/tree/sub/f.txt", b"data").unwrap();
    native_fs.write_file("/tree/g.txt", b"data2").unwrap();

    native_fs.remove_all("/tree").unwrap();
    assert!(!native_fs.exists("/tree").unwrap());
}

#[test]
fn test_mkdir_all() {
    let tmp = TempDir::new("mkdir_all");
    let native_fs = SyncFs::new(NativeFs::new(tmp.path()).unwrap());
    native_fs.mkdir_all("/a/b/c").unwrap();
    assert!(native_fs.exists("/a/b/c").unwrap());
}

/// Bug fix: a path with `..` was mapped to the root directory, so
/// `remove("/a/..")` aimed at the root. It is now refused.
#[valtron_test]
async fn dot_dot_paths_are_refused_not_mapped_to_root() {
    let tmp = TempDir::new("dotdot");
    fs::write(tmp.path().join("keep.txt"), b"k").unwrap();
    let native_fs = NativeFs::new(tmp.path()).unwrap();

    assert!(native_fs.stat_async("/a/..".into()).await.is_err());
    assert!(native_fs.open_directory_async("..".into()).await.is_err());
    assert!(native_fs.remove_async("/keep.txt/..".into()).await.is_err());
    assert!(!native_fs.exists_async("/..".into()).await.unwrap());
    assert!(tmp.path().join("keep.txt").exists());
}

/// Bug fix: a directory handle joined names without the root checks, so
/// `dir.open_directory("..")` left the root.
#[valtron_test]
async fn directory_handles_cannot_leave_the_root() {
    let tmp = TempDir::new("dir_escape");
    fs::create_dir_all(tmp.path().join("sub")).unwrap();
    let native_fs = NativeFs::new(tmp.path()).unwrap();
    let sub = native_fs.open_directory_async("/sub".into()).await.unwrap();

    assert!(sub.open_directory_async("..".into()).await.is_err());
    assert!(sub.open_directory_async("../..".into()).await.is_err());
    assert!(sub.stat_async("../../etc/passwd".into()).await.is_err());
}

#[valtron_test]
async fn async_read_write_round_trip() {
    let tmp = TempDir::new("async_rw");
    let native_fs = NativeFs::new(tmp.path()).unwrap();
    native_fs
        .write_file_async("/a.txt".into(), b"hello".to_vec())
        .await
        .unwrap();
    assert_eq!(
        native_fs.read_file_async("/a.txt".into()).await.unwrap(),
        b"hello"
    );
    let meta = native_fs.stat_async("/a.txt".into()).await.unwrap();
    assert_eq!(meta.size, 5);
}

/// Bug fix: `create` returned a `ReadWrite` handle over a write-only host
/// file, so a read on it failed with "bad file descriptor".
#[valtron_test]
async fn created_files_can_be_read_back() {
    let tmp = TempDir::new("create_rw");
    let native_fs = NativeFs::new(tmp.path()).unwrap();
    let f = native_fs
        .create_async("/n.txt".into(), 0o644)
        .await
        .unwrap();
    f.write_at_async(b"abc".to_vec(), 0).await.unwrap();
    assert_eq!(f.read_at_async(3, 0).await.unwrap(), b"abc");
}

/// A 64 MiB positional read runs on the offload pool, not on the valtron
/// worker. A ticker that shares the worker keeps ticking while the read parks
/// on its result pipe; a blocking read would starve the ticker to zero.
#[valtron_test]
async fn native_fs_large_read_does_not_hold_worker() {
    let tmp = TempDir::new("large_read");
    let size = 64 * 1024 * 1024;
    let data = vec![0xA5u8; size];
    fs::write(tmp.path().join("big.bin"), &data).unwrap();

    let config = NativeFsConfig::new().with_offload_threads(2);
    let native_fs = NativeFs::with_config(tmp.path(), config).unwrap();
    let file = native_fs
        .open_async("/big.bin".into(), OpenMode::Read)
        .await
        .unwrap();

    let ticks = Arc::new(AtomicUsize::new(0));
    let read_done = Arc::new(AtomicBool::new(false));

    // The ticker yields cooperatively and counts each tick. It shares the
    // valtron worker with the read because `zip` polls both on one task.
    let ticker = {
        let ticks = Arc::clone(&ticks);
        let read_done = Arc::clone(&read_done);
        async move {
            while !read_done.load(Ordering::SeqCst) {
                ticks.fetch_add(1, Ordering::SeqCst);
                yield_now().await;
            }
        }
    };

    let read = {
        let read_done = Arc::clone(&read_done);
        async move {
            let result = file.read_at_async(size, 0).await;
            read_done.store(true, Ordering::SeqCst);
            result
        }
    };

    let (read_out, ()) = zip(read, ticker).await;

    assert_eq!(read_out.unwrap(), data);
    assert!(
        ticks.load(Ordering::SeqCst) > 50,
        "the ticker must keep ticking while the offloaded read is pending, saw {} ticks",
        ticks.load(Ordering::SeqCst)
    );
}

#[cfg(unix)]
struct ForkLockChild {
    signal: std::os::unix::net::UnixStream,
    pid: libc::pid_t,
}

#[cfg(unix)]
impl Drop for ForkLockChild {
    fn drop(&mut self) {
        let _ = self.signal.shutdown(std::net::Shutdown::Write);
        // SAFETY: This test owns the child and waits without a status buffer.
        unsafe { libc::waitpid(self.pid, std::ptr::null_mut(), 0) };
    }
}

#[cfg(unix)]
fn hold_inherited_lock() -> ForkLockChild {
    use std::os::fd::AsRawFd as _;
    use std::os::unix::net::UnixStream;

    let (signal, reader) = UnixStream::pair().expect("make the child signal");
    let signal_fd = signal.as_raw_fd();
    let reader_fd = reader.as_raw_fd();
    // SAFETY: The child calls only async-signal-safe functions until _exit.
    let pid = unsafe {
        let pid = libc::fork();
        if pid == 0 {
            let mut marker = 0_u8;
            libc::close(signal_fd);
            libc::read(reader_fd, std::ptr::addr_of_mut!(marker).cast(), 1);
            libc::_exit(0);
        }
        pid
    };
    assert!(pid > 0, "could not fork the lock holder");
    ForkLockChild { signal, pid }
}

// The lock follows an existing image inode. It never creates a replacement.
#[valtron_test]
async fn regular_image_lock_releases_after_fork() {
    let dir = TempDir::new("image-lock");
    fs::write(dir.path().join("image"), b"disk").expect("write the image");
    let files = NativeFs::new(dir.path()).expect("open the filesystem");
    let image = PathBuf::from("image");
    let lease = files
        .try_lock_path_async(image.clone())
        .await
        .expect("lock the image")
        .expect("there is no earlier owner");
    assert!(files
        .try_lock_path_async(image.clone())
        .await
        .expect("check the lock")
        .is_none());
    #[cfg(unix)]
    let inherited = hold_inherited_lock();
    drop(lease);
    assert!(files
        .try_lock_path_async(image)
        .await
        .expect("lock the image again")
        .is_some());
    #[cfg(unix)]
    drop(inherited);
    assert!(files
        .try_lock_path_async(PathBuf::from("absent"))
        .await
        .is_err());
}

#[valtron_test]
async fn native_image_copy_preserves_data_and_rejects_the_same_inode() {
    use std::io::{Seek as _, SeekFrom, Write as _};

    let dir = TempDir::new("sparse-image-copy");
    let source_path = dir.path().join("source");
    let mut source = fs::File::create(&source_path).expect("make image");
    source.write_all(b"start").expect("write the first extent");
    source
        .seek(SeekFrom::Start(4 * 1024 * 1024))
        .expect("leave a hole");
    source.write_all(b"end").expect("write a second extent");
    drop(source);
    let files = NativeFs::new(dir.path()).expect("open the filesystem");
    let target = PathBuf::from("staged/copy");
    files
        .clone_path_async(PathBuf::from("source"), target.clone())
        .await
        .expect("copy the image");
    let contents = fs::read(&source_path).expect("read the source");
    assert_eq!(
        contents,
        fs::read(dir.path().join(&target)).expect("read the copy")
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt as _;
        let size = fs::metadata(&source_path).expect("source metadata");
        if size.blocks() < size.len() / 512 {
            let copy = fs::metadata(dir.path().join(target)).expect("copy metadata");
            assert!(copy.blocks() < size.len() / 512);
        }
    }
    fs::hard_link(&source_path, dir.path().join("alias")).expect("make an alias to the same file");
    assert!(files
        .clone_path_async(PathBuf::from("source"), PathBuf::from("alias"))
        .await
        .is_err());
    assert_eq!(
        contents,
        fs::read(&source_path).expect("the source is intact")
    );
}

// The archive decoder can outlive the caller while it still has a file open.
#[valtron_test]
async fn archive_reader_keeps_the_stage_until_the_file_closes() {
    use std::io::Read as _;

    let dir = TempDir::new("archive-reader-stage");
    let files = NativeFs::new(dir.path()).expect("open the filesystem");
    let path = PathBuf::from("stage");
    let stage = files
        .create_staging_directory_async(path.clone(), 0o700)
        .await
        .expect("create the stage");
    let archive = path.join("archive");
    fs::write(dir.path().join(&archive), b"archive bytes").expect("write the fixture archive");
    let scoped = files.with_staging_lifetime(&stage);
    let mut reader = scoped
        .open_path_async(archive, OpenMode::Read)
        .await
        .expect("open the staged archive")
        .into_reader();
    drop(scoped);
    drop(stage);
    assert!(dir.path().join(&path).is_dir());
    let mut bytes = [0; 13];
    reader
        .read_exact(&mut bytes)
        .expect("read the staged archive");
    assert_eq!(&bytes, b"archive bytes");
    drop(reader);
    assert!(!dir.path().join(path).exists());
}

#[cfg(unix)]
#[valtron_test]
async fn native_path_listing_preserves_bytes_and_inspection_keeps_links() {
    use std::os::unix::fs::symlink;

    let tmp = TempDir::new("native_byte_paths");
    let child = native_fixture_name("file-");
    fs::create_dir(tmp.path().join("sub")).unwrap();
    fs::write(tmp.path().join("sub").join(&child), b"raw").unwrap();
    fs::write(tmp.path().join("sub/data"), b"abcdef").unwrap();
    symlink("data", tmp.path().join("sub/link")).unwrap();
    let files = NativeFs::new(tmp.path()).unwrap();
    let path = PathBuf::from("/sub").join(child);
    let link = PathBuf::from("/sub/link");

    let mut entries = files.list_paths_async("/sub".into()).await.unwrap();
    entries.sort();
    let data = PathBuf::from("/sub/data");
    assert_eq!(entries, [data.clone(), path, link.clone()]);
    let mut walk = files.stream_paths_async("/sub".into()).await.unwrap();
    let mut walked = Vec::new();
    while let Some(child) = walk.next_path_async().await.unwrap() {
        walked.push(child);
    }
    walked.sort();
    assert_eq!(walked, entries);
    assert!(files
        .inspect_path_async(link.clone())
        .await
        .unwrap()
        .is_symlink());
    assert_eq!(
        files.modified_path_async(link).await.unwrap(),
        files.modified_path_async(data.clone()).await.unwrap()
    );
    assert_eq!(files.read_file_tail_async(data, 3).await.unwrap(), b"def");
}

#[cfg(unix)]
#[valtron_test]
async fn native_link_read_retains_raw_target_bytes() {
    use std::os::unix::fs::symlink;

    let tmp = TempDir::new("native_link_bytes");
    let target = PathBuf::from(native_fixture_name("target-"));
    symlink(&target, tmp.path().join("link")).expect("the raw link fixture");
    let files = NativeFs::new(tmp.path()).expect("the native scope");
    assert_eq!(
        files
            .read_link_path_async("/link".into())
            .await
            .expect("the raw target"),
        target
    );
    assert!(files.read_link_path_async("/missing".into()).await.is_err());
}

#[valtron_test]
async fn native_stream_reads_keep_the_decoder_position() {
    let tmp = TempDir::new("native_stream_chunks");
    let files = NativeFs::new(tmp.path()).expect("the native scope");
    let reader = std::io::Cursor::new(b"abc");
    let (reader, first) = files
        .read_stream_chunk_async(reader, 2)
        .await
        .expect("first read");
    assert_eq!(first, b"ab");
    let (reader, second) = files
        .read_stream_chunk_async(reader, 2)
        .await
        .expect("second read");
    assert_eq!(second, b"c");
    let (_, end) = files
        .read_stream_chunk_async(reader, 2)
        .await
        .expect("end of input");
    assert_eq!(end, b"");
}

#[cfg(target_os = "linux")]
#[valtron_test]
async fn trusted_native_write_uses_the_original_path_bytes() {
    use std::os::unix::ffi::OsStringExt as _;

    let dir = TempDir::new("native-path-write");
    let files = NativeFs::for_host(dir.path()).expect("open trusted native storage");
    let name = std::ffi::OsString::from_vec(b"dns-\xff.conf".to_vec());
    let path = dir.path().join(name);
    files
        .write_path_async(path.clone(), b"old content".to_vec())
        .await
        .expect("create the file at its byte path");
    files
        .write_path_async(path.clone(), b"new".to_vec())
        .await
        .expect("replace the existing file");
    assert_eq!(
        fs::read(path).expect("read the file by its byte path"),
        b"new"
    );
}

#[cfg(unix)]
#[valtron_test]
async fn private_native_directory_is_exclusive_with_owner_only_mode() {
    use std::os::unix::fs::PermissionsExt as _;

    use foundation_nativeapis::shared::vfs::VfsError;

    let root = TempDir::new("private-directory");
    let files = NativeFs::new(root.path()).expect("open the test filesystem");
    files.mkdir_private_async("/workload".into()).await.unwrap();
    let directory = root.path().join("workload");
    assert_eq!(
        fs::metadata(&directory).unwrap().permissions().mode() & 0o777,
        0o700
    );
    let child = directory.join("old");
    fs::write(&child, b"keep").unwrap();
    let error = files
        .mkdir_private_async("/workload".into())
        .await
        .unwrap_err();
    assert!(matches!(
        error.current_context(),
        VfsError::AlreadyExists { .. }
    ));
    assert_eq!(fs::read(child).unwrap(), b"keep");
}

#[cfg(windows)]
#[valtron_test]
async fn private_windows_staging_directory_protects_children_and_keeps_existing_entries() {
    use foundation_nativeapis::shared::vfs::VfsError;

    let root = TempDir::new("private-windows-directory");
    let files = NativeFs::new(root.path()).expect("open the test filesystem");
    let stage = files
        .create_staging_directory_async("guarded".into(), 0o700)
        .await
        .expect("create an owner-only guarded stage");
    files
        .mkdir_private_async("/guarded/workload".into())
        .await
        .expect("create an owner-only workload directory");
    let workload = root.path().join("guarded/workload");
    let child = workload.join("child");
    fs::write(&child, b"staged bytes").expect("create a child with inherited permissions");
    let error = files
        .mkdir_private_async("/guarded/workload".into())
        .await
        .expect_err("the same path already exists");
    assert!(matches!(
        error.current_context(),
        VfsError::AlreadyExists { .. }
    ));
    assert_eq!(fs::read(&child).unwrap(), b"staged bytes");

    let acl = std::process::Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            r#"
$ErrorActionPreference = 'Stop'
foreach ($path in @($env:STAGING_TEST_GUARD, $env:STAGING_TEST_DIRECTORY, $env:STAGING_TEST_CHILD)) {
    $acl = Get-Acl -LiteralPath $path
    $rules = $acl.GetAccessRules($true, $true, [System.Security.Principal.SecurityIdentifier])
    if ($rules.Count -ne 1 -or $rules[0].IdentityReference.Value -ne 'S-1-3-4' -or
        $rules[0].AccessControlType -ne 'Allow') { throw "Expected one owner rights entry at $path" }
    if ($path -eq $env:STAGING_TEST_CHILD) {
        if (-not $rules[0].IsInherited) { throw "Expected inherited entry at $path" }
    } elseif (-not $acl.AreAccessRulesProtected -or $rules[0].IsInherited) {
        throw "Expected protected access at $path"
    }
}
"#,
        ])
        .env("STAGING_TEST_GUARD", root.path().join("guarded"))
        .env("STAGING_TEST_DIRECTORY", &workload)
        .env("STAGING_TEST_CHILD", &child)
        .output()
        .expect("read Windows access rules");
    assert!(
        acl.status.success(),
        "{}",
        String::from_utf8_lossy(&acl.stderr)
    );
    drop(stage);
    assert!(!root.path().join("guarded").exists());
}

#[cfg(windows)]
#[valtron_test]
async fn private_windows_file_reopens_and_rejects_inherited_acl() {
    use foundation_nativeapis::shared::vfs::VfsError;

    let directory = TempDir::new("private-windows-file");
    let files = NativeFs::new(directory.path()).expect("open fixture filesystem");
    fs::write(directory.path().join("inherited"), b"ordinary file").expect("create inherited ACL");
    match files.open_owned_file_async("/inherited".into()).await {
        Ok(_) => panic!("an inherited ACL is not private"),
        Err(error) => assert!(matches!(
            error.current_context(),
            VfsError::Io { source } if source.kind() == std::io::ErrorKind::PermissionDenied
        )),
    }
    assert_eq!(
        fs::read(directory.path().join("inherited")).expect("keep the original file"),
        b"ordinary file"
    );
    let private = files
        .open_owned_file_async("/private".into())
        .await
        .expect("create private file");
    private
        .write_all_at_async(b"owned".to_vec(), 0)
        .await
        .expect("write private file");
    drop(private);
    let restored = files
        .open_owned_file_async("/private".into())
        .await
        .expect("reopen private file");
    assert_eq!(restored.read_at_async(5, 0).await.unwrap(), b"owned");
}

#[cfg(unix)]
#[valtron_test]
async fn preparing_mount_entries_keeps_existing_mode_contents_and_links() {
    use std::os::unix::fs::{symlink, PermissionsExt as _};

    let root = TempDir::new("mount-points");
    let files = NativeFs::for_host(root.path()).expect("trust the test root");
    files
        .ensure_directory_entry_async("parent/mount".into(), 0o700)
        .await
        .unwrap();
    let mount = root.path().join("parent/mount");
    assert_eq!(
        fs::metadata(&mount).unwrap().permissions().mode() & 0o7777,
        0o700
    );
    fs::set_permissions(&mount, fs::Permissions::from_mode(0o1777)).unwrap();
    files
        .ensure_directory_entry_async("parent/mount".into(), 0o700)
        .await
        .unwrap();
    assert_eq!(
        fs::metadata(&mount).unwrap().permissions().mode() & 0o7777,
        0o1777
    );

    let resolver = mount.join("resolv.conf");
    files
        .ensure_file_entry_async(resolver.clone())
        .await
        .unwrap();
    fs::write(&resolver, b"existing").unwrap();
    files
        .ensure_file_entry_async(resolver.clone())
        .await
        .unwrap();
    let link = mount.join("alias");
    symlink(&resolver, &link).unwrap();
    files.ensure_file_entry_async(link.clone()).await.unwrap();
    assert_eq!(fs::read_link(link).unwrap(), resolver);
    assert_eq!(fs::read(resolver).unwrap(), b"existing");
}

#[valtron_test]
async fn read_only_private_open_never_creates_a_missing_file() {
    let directory = TempDir::new("owned-read");
    let files = NativeFs::new(directory.path()).expect("open fixture filesystem");
    assert!(files
        .open_owned_read_async("/missing".into())
        .await
        .is_err());
    assert!(!directory.path().join("missing").exists());
    let owned = files.open_owned_file_async("/owned".into()).await.unwrap();
    owned
        .write_all_at_async(b"value".to_vec(), 0)
        .await
        .unwrap();
    drop(owned);
    let read = files.open_owned_read_async("/owned".into()).await.unwrap();
    assert_eq!(read.read_at_async(5, 0).await.unwrap(), b"value");
    assert!(read.write_all_at_async(b"other".to_vec(), 0).await.is_err());
    assert_eq!(fs::read(directory.path().join("owned")).unwrap(), b"value");
}

#[cfg(unix)]
#[valtron_test]
async fn read_only_private_open_rejects_links_and_public_files() {
    use std::os::unix::fs::{symlink, PermissionsExt as _};

    let directory = TempDir::new("owned-read-mode");
    let files = NativeFs::new(directory.path()).expect("open fixture filesystem");
    let private = files
        .open_owned_file_async("/private".into())
        .await
        .unwrap();
    drop(private);
    symlink("private", directory.path().join("alias")).unwrap();
    assert!(files.open_owned_read_async("/alias".into()).await.is_err());
    let path = directory.path().join("private");
    fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
    assert!(files
        .open_owned_read_async("/private".into())
        .await
        .is_err());
}
