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

/// One unpack child as the failure report shows it.
#[derive(Debug)]
#[allow(dead_code, reason = "the failure report formats the whole value")]
struct UnpackChild {
    pid: u32,
    comm: String,
    /// The kernel state: `R` runs, `S` waits, `Z` ended.
    state: String,
    /// The kernel function that the child waits in, such as `pipe_read`.
    wchan: String,
    /// The child's standard input (its own read end of the input pipe).
    input: String,
    /// The child's standard output (its own write end of the output pipe).
    output: String,
}

/// One test descriptor that points at a child input pipe.
#[derive(Debug)]
#[allow(dead_code, reason = "the failure report formats the whole value")]
struct HeldPipe {
    fd: i32,
    target: String,
    unread: u64,
}

/// One descriptor of another process that points at a child input pipe with a
/// write-capable flag.
#[derive(Debug)]
#[allow(dead_code, reason = "the failure report formats the whole value")]
struct PipeHolder {
    pid: u32,
    comm: String,
    fd: i32,
    flags: String,
}

/// The process state when a writer does not end.
#[derive(Debug, Default)]
struct UnpackState {
    children: Vec<UnpackChild>,
    held: Vec<HeldPipe>,
    holders: Vec<PipeHolder>,
}

/// Collects the state that names why a child did not see the end of its input.
///
/// A child reads until its input pipe sees end of file. The pipe inode is the
/// same for both ends, and its `/proc/self/fdinfo` size is the number of unread
/// bytes. A descriptor in the test process or in another process that still
/// holds a write-capable end keeps the child in `read`. The kernel state and
/// the wait channel separate a lost wake from an open writer.
#[allow(
    clippy::too_many_lines,
    reason = "one pass over /proc reads the children, the test descriptors and every other holder"
)]
fn unpack_state() -> UnpackState {
    let mut state = UnpackState::default();
    let mut inodes = Vec::new();
    let mut children: Vec<u32> = Vec::new();
    if let Ok(entries) = std::fs::read_dir("/proc") {
        for entry in entries.flatten() {
            let Some(pid) = entry
                .file_name()
                .to_str()
                .and_then(|text| text.parse::<u32>().ok())
            else {
                continue;
            };
            let comm = std::fs::read(format!("/proc/{pid}/comm"))
                .map_or_default(|bytes| String::from_utf8_lossy(&bytes).trim().to_string());
            if comm.contains("unpack_child") {
                children.push(pid);
            }
        }
    }
    for &pid in &children {
        let comm = std::fs::read(format!("/proc/{pid}/comm"))
            .map_or_default(|bytes| String::from_utf8_lossy(&bytes).trim().to_string());
        let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).unwrap_or_default();
        let kernel_state = stat
            .rsplit_once(')')
            .and_then(|(_, rest)| rest.split_whitespace().next())
            .unwrap_or("?")
            .to_string();
        let wchan = std::fs::read_to_string(format!("/proc/{pid}/wchan"))
            .map_or_default(|text| text.trim().to_string());
        let link = |fd: u32| {
            std::fs::read_link(format!("/proc/{pid}/fd/{fd}")).map_or_else(
                |error| format!("<{error}>"),
                |path| path.to_string_lossy().to_string(),
            )
        };
        let input = link(0);
        if let Some(inode) = input.strip_prefix("pipe:[") {
            inodes.push(inode.trim_end_matches(']').to_string());
        }
        state.children.push(UnpackChild {
            pid,
            comm,
            state: kernel_state,
            wchan,
            input,
            output: link(1),
        });
    }
    if inodes.is_empty() {
        return state;
    }
    // The test process's own descriptors.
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
                if inodes
                    .iter()
                    .any(|known| known == inode.trim_end_matches(']'))
                {
                    let unread = fdinfo_size(fd);
                    state.held.push(HeldPipe {
                        fd,
                        target: link,
                        unread,
                    });
                }
            }
        }
    }
    // Every other process: a leftover write-capable end keeps the child alive.
    let self_pid = std::process::id();
    let Ok(entries) = std::fs::read_dir("/proc") else {
        return state;
    };
    for entry in entries.flatten() {
        let Some(pid) = entry
            .file_name()
            .to_str()
            .and_then(|text| text.parse::<u32>().ok())
        else {
            continue;
        };
        if pid == self_pid || children.contains(&pid) {
            continue;
        }
        let comm = std::fs::read(format!("/proc/{pid}/comm"))
            .map_or_default(|bytes| String::from_utf8_lossy(&bytes).trim().to_string());
        let Ok(fds) = std::fs::read_dir(format!("/proc/{pid}/fd")) else {
            continue;
        };
        for fd in fds.flatten() {
            let Some(number) = fd
                .file_name()
                .to_str()
                .and_then(|text| text.parse::<i32>().ok())
            else {
                continue;
            };
            let Ok(link) = std::fs::read_link(fd.path()) else {
                continue;
            };
            let link = link.to_string_lossy().to_string();
            let Some(inode) = link.strip_prefix("pipe:[") else {
                continue;
            };
            if !inodes
                .iter()
                .any(|known| known == inode.trim_end_matches(']'))
            {
                continue;
            }
            let flags = fdinfo_field(
                std::path::Path::new(&format!("/proc/{pid}/fdinfo/{number}")),
                "flags:",
            )
            .unwrap_or_default();
            // The access mode is the low two bits: O_RDONLY is 0, O_WRONLY is
            // 1 and O_RDWR is 2.
            let writable = u32::from_str_radix(&flags, 8).is_ok_and(|value| value & 3 != 0);
            if writable {
                state.holders.push(PipeHolder {
                    pid,
                    comm: comm.clone(),
                    fd: number,
                    flags,
                });
            }
        }
    }
    state
}

/// The number of unread bytes of a pipe descriptor in this process.
fn fdinfo_size(fd: i32) -> u64 {
    fdinfo_field(
        std::path::Path::new(&format!("/proc/self/fdinfo/{fd}")),
        "size:",
    )
    .and_then(|value| value.parse().ok())
    .unwrap_or(0)
}

/// One field of a `fdinfo` file.
fn fdinfo_field(path: &std::path::Path, name: &str) -> Option<String> {
    let text = std::fs::read_to_string(path).ok()?;
    text.lines().find_map(|line| {
        line.strip_prefix(name)
            .map(|value| value.trim().to_string())
    })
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
        let state = unpack_state();
        eprintln!("the unpack child processes: {:?}", state.children);
        eprintln!(
            "the test descriptors that point at a child input: {:?}",
            state.held
        );
        eprintln!(
            "the other processes that hold a child input: {:?}",
            state.holders
        );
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
