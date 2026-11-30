//! The unpack writer parks on pipe readiness (issue #977).
//!
//! The test fills every task worker of the pool with writers whose child does
//! not read for a second. A blocking write holds all the workers, so a queued
//! progress task cannot run. A write that parks on writability releases the
//! workers, so the progress task runs while the writers wait. One writer
//! streams a 100 MiB archive.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

use foundation_context::Ctx;
use foundation_core::env;
use foundation_core::valtron::timer::sleep_until;
use foundation_core::valtron::{from_future, send};
use foundation_sandbox::native::slave::unpack::{ChildOptions, UnpackSessions};
use foundation_sandbox::shared::error::SandboxResult;

use super::support::TempDir;

/// The writers that fill the task workers.
const WRITERS: usize = 8;
/// The largest chunk of one write.
const CHUNK: usize = 64 * 1024;
/// The size of the archive that the first writer streams.
const BIG_ARCHIVE: usize = 100 * 1024 * 1024;
/// The size of every other writer's archive.
const SMALL_ARCHIVE: usize = 1024 * 1024;

/// The child options that the probe ignores.
fn options() -> ChildOptions {
    ChildOptions {
        oci_whiteouts: false,
        keep_existing_dirs: false,
        skip: Vec::new(),
        max_entries: 1_000_000,
        max_bytes: 1024 * 1024 * 1024,
        max_path_bytes: 4096,
    }
}

/// Streams one archive through one session and commits it.
#[allow(
    clippy::cast_possible_truncation,
    reason = "the offset only grows up to `bytes`, which is a usize"
)]
async fn write_archive(
    sessions: Arc<UnpackSessions>,
    root: PathBuf,
    bytes: usize,
    written: Arc<AtomicU64>,
) -> SandboxResult<(u64, u64)> {
    let upload = sessions.begin(&root, "/", &options()).await?;
    let chunk = vec![0x5a_u8; CHUNK];
    let mut offset = 0_u64;
    while (offset as usize) < bytes {
        let take = CHUNK.min(bytes - (offset as usize));
        sessions
            .chunk(upload.as_str(), offset, &chunk[..take])
            .await?;
        offset = offset.saturating_add(u64::try_from(take).unwrap_or(u64::MAX));
        // The test prints this number when a writer does not end, so the
        // stage of the stuck writer is visible.
        written.store(offset, Ordering::SeqCst);
    }
    sessions.commit(upload.as_str(), offset).await
}

/// Waits until `condition` holds or `timeout` passes.
fn wait_for(ctx: &Ctx, timeout: Duration, condition: impl Fn() -> bool) -> bool {
    let clock = ctx.clock();
    let deadline = clock.now() + timeout;
    while clock.now() < deadline {
        if condition() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    condition()
}

/// One unpack child: its process identifier, its command name, its kernel
/// state, its standard input and its standard output.
type UnpackChild = (u32, String, String, String, String);

/// One test descriptor that points at a child pipe: its number, its target and
/// the unread bytes that the pipe holds.
type HeldPipe = (i32, String, u64);

/// The state of the unpack children and the test descriptors that still point
/// at a child pipe.
///
/// A child reads until its input pipe sees end of file. If a descriptor in the
/// test process still points at the same pipe, the writer end is open, and the
/// child never ends. The kernel state says whether a child ended (`Z`), waits
/// (`S`) or runs (`R`). The pipe inode is the same for both ends, and its
/// `/proc/self/fdinfo` size is the number of unread bytes.
fn unpack_child_pipes() -> (Vec<UnpackChild>, Vec<HeldPipe>) {
    let mut children = Vec::new();
    let mut inodes = Vec::new();
    if let Ok(entries) = std::fs::read_dir("/proc") {
        for entry in entries.flatten() {
            let Some(pid) = entry
                .file_name()
                .to_str()
                .and_then(|text| text.parse::<u32>().ok())
            else {
                continue;
            };
            let Ok(comm) = std::fs::read(format!("/proc/{pid}/comm")) else {
                continue;
            };
            let comm = String::from_utf8_lossy(&comm).trim().to_string();
            if !comm.contains("unpack_child") {
                continue;
            }
            let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).unwrap_or_default();
            let state = stat
                .rsplit_once(')')
                .and_then(|(_, rest)| rest.split_whitespace().next())
                .unwrap_or("?")
                .to_string();
            let link = |fd: u32| {
                std::fs::read_link(format!("/proc/{pid}/fd/{fd}"))
                    .map(|path| path.to_string_lossy().to_string())
                    .unwrap_or_else(|error| format!("<{error}>"))
            };
            let input = link(0);
            if let Some(inode) = input.strip_prefix("pipe:[") {
                inodes.push(inode.trim_end_matches(']').to_string());
            }
            children.push((pid, comm, state, input, link(1)));
        }
    }
    let mut held = Vec::new();
    if let Ok(entries) = std::fs::read_dir("/proc/self/fd") {
        for entry in entries.flatten() {
            let Some(fd) = entry
                .file_name()
                .to_str()
                .and_then(|text| text.parse::<i32>().ok())
            else {
                continue;
            };
            let Ok(link) = std::fs::read_link(entry.path()) else {
                continue;
            };
            let link = link.to_string_lossy().to_string();
            if let Some(inode) = link.strip_prefix("pipe:[") {
                let inode = inode.trim_end_matches(']');
                if inodes.iter().any(|known| known == inode) {
                    let unread = std::fs::read_to_string(format!("/proc/self/fdinfo/{fd}"))
                        .ok()
                        .and_then(|text| {
                            text.lines().find_map(|line| {
                                line.strip_prefix("size:")
                                    .and_then(|value| value.trim().parse::<u64>().ok())
                            })
                        })
                        .unwrap_or(0);
                    held.push((fd, link, unread));
                }
            }
        }
    }
    (children, held)
}

/// The writers park, so a queued task runs while the child reads nothing.
#[test]
fn unpack_writes_park_on_a_slow_reader() {
    crate::pool::pool();
    let ctx = Ctx::host();
    let environment = env::system(&ctx).expect("the host environment");
    ctx.store(environment);
    let directory = TempDir::new("unpack-parking");
    let root: PathBuf = directory.path().to_path_buf();
    let sessions = Arc::new(
        UnpackSessions::new(
            ctx.clone(),
            WRITERS + 2,
            Duration::from_secs(60),
            4 * 1024 * 1024,
        )
        .with_child_program(PathBuf::from(env!("CARGO_BIN_EXE_unpack_child_probe"))),
    );

    let completed = Arc::new(AtomicUsize::new(0));
    let failed = Arc::new(AtomicUsize::new(0));
    let first_bytes = Arc::new(AtomicU64::new(0));
    let progress = Arc::new(AtomicBool::new(false));
    // The bytes that each writer sent, for the failure message.
    let written: Vec<Arc<AtomicU64>> = (0..WRITERS).map(|_| Arc::new(AtomicU64::new(0))).collect();

    // The writers fill every task worker, then park on the full pipes.
    for (index, writer_progress) in written.iter().enumerate() {
        let sessions = Arc::clone(&sessions);
        let root = root.clone();
        let completed = Arc::clone(&completed);
        let failed = Arc::clone(&failed);
        let first_bytes = Arc::clone(&first_bytes);
        let writer_written = Arc::clone(writer_progress);
        let bytes = if index == 0 {
            BIG_ARCHIVE
        } else {
            SMALL_ARCHIVE
        };
        send(from_future(async move {
            match write_archive(sessions, root, bytes, writer_written).await {
                Ok((_, read)) => {
                    if index == 0 {
                        first_bytes.store(read, Ordering::SeqCst);
                    }
                    completed.fetch_add(1, Ordering::SeqCst);
                }
                Err(_) => {
                    failed.fetch_add(1, Ordering::SeqCst);
                }
            }
        }))
        .expect("submit the unpack writer");
    }

    // A short task queued behind the writers. It runs at once only when the
    // writers park.
    let task_ctx = ctx.clone();
    let flag = Arc::clone(&progress);
    send(from_future(async move {
        let deadline = task_ctx.clock().now() + Duration::from_millis(100);
        sleep_until(deadline, &task_ctx).await;
        flag.store(true, Ordering::SeqCst);
    }))
    .expect("submit the progress task");

    // The probe child reads nothing for three seconds, so a blocking writer
    // holds its worker for that whole time. The queued task must still run.
    assert!(
        wait_for(&ctx, Duration::from_millis(2_000), || progress
            .load(Ordering::SeqCst)),
        "the progress task runs while every writer waits: the writes park"
    );

    // After the child drains, every writer completes.
    let ended = wait_for(&ctx, Duration::from_secs(30), || {
        completed.load(Ordering::SeqCst) + failed.load(Ordering::SeqCst) == WRITERS
    });
    let bytes_written: Vec<u64> = written
        .iter()
        .map(|value| value.load(Ordering::SeqCst))
        .collect();
    if !ended {
        #[cfg(feature = "testing")]
        eprintln!("the unpack sessions: {:?}", sessions.debug_sessions());
        #[cfg(feature = "testing")]
        eprintln!(
            "the unpack commits that did not end: {:?}",
            sessions.debug_commits()
        );
        let (children, held) = unpack_child_pipes();
        eprintln!("the unpack child processes: {children:?}");
        eprintln!("the test descriptors that point at a child input: {held:?}");
    }
    assert!(
        ended,
        "every writer ends: completed {}, failed {}, bytes {bytes_written:?}",
        completed.load(Ordering::SeqCst),
        failed.load(Ordering::SeqCst),
    );
    assert_eq!(failed.load(Ordering::SeqCst), 0, "no writer fails");
    assert_eq!(
        first_bytes.load(Ordering::SeqCst),
        u64::try_from(BIG_ARCHIVE).expect("the archive size"),
        "the child read every byte of the 100 MiB archive"
    );
    sessions.remove_all();
}
