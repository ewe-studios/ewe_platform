//! The exec and file background tasks run on the host coroutine.
//!
//! On a Cloudflare Worker a container promise settles only on the host
//! coroutine. The stdin end, the exec timeout, the file-write abort and the
//! unpack abort used detached valtron tasks, so each parked for ever (#1404).
//! They now use the `HostSpawn` seam.
//!
//! Each test installs a `FakeHostSpawn`. The old code consults no spawner, so
//! the count is zero and the assertion fails.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};
use std::time::Duration;

use foundation_sandbox::shared::command::{Command, StdinMode};
use foundation_sandbox::shared::control::SandboxHandle;
use foundation_sandbox::shared::unpack::UnpackOptions;
use foundation_sandbox::shared::BoxByteStream;
use futures::future::{select, Either};

use super::support::{self, block_on, spec, FakeHostSpawn, Harness};

/// A future that fires after a fixed wall-clock wait.
struct Watchdog {
    done: Arc<AtomicBool>,
    waker: Arc<Mutex<Option<Waker>>>,
}

impl std::future::Future for Watchdog {
    type Output = ();

    fn poll(self: std::pin::Pin<&mut Self>, context: &mut Context<'_>) -> Poll<()> {
        if self.done.load(Ordering::SeqCst) {
            return Poll::Ready(());
        }
        *self
            .waker
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(context.waker().clone());
        if self.done.load(Ordering::SeqCst) {
            Poll::Ready(())
        } else {
            Poll::Pending
        }
    }
}

fn watchdog(after: Duration) -> Watchdog {
    let done = Arc::new(AtomicBool::new(false));
    let waker: Arc<Mutex<Option<Waker>>> = Arc::new(Mutex::new(None));
    let thread_done = Arc::clone(&done);
    let thread_waker = Arc::clone(&waker);
    std::thread::spawn(move || {
        std::thread::sleep(after);
        thread_done.store(true, Ordering::SeqCst);
        if let Some(waker) = thread_waker
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .take()
        {
            waker.wake();
        }
    });
    Watchdog { done, waker }
}

/// One ready sandbox of the harness.
fn ready(h: &Harness) -> SandboxHandle {
    let planner = support::planner(h, Some(h.id()));
    block_on(planner.sandboxes().create(spec())).expect("the sandbox is ready")
}

/// Dropping the stdin writer sends the end of the input on the host.
#[test]
fn the_stdin_eof_runs_on_the_host() {
    let spawner = FakeHostSpawn::new();
    let h = Harness::new(124, true, false).with_host_spawn(spawner.clone());
    let handle = ready(&h);
    let before = spawner.count();
    let command = Command {
        stdin: StdinMode::Piped,
        ..Command::new(["sh"])
    };
    let mut exec = block_on(handle.exec(command)).expect("the exec starts");
    let stdin = exec.stdin().expect("the stdin writer");
    drop(stdin);
    assert!(
        spawner.count() > before,
        "the stdin end ran on the host, count {}",
        spawner.count()
    );
}

/// The exec timeout task runs on the host.
#[test]
fn the_exec_timeout_runs_on_the_host() {
    let spawner = FakeHostSpawn::new();
    let h = Harness::new(125, true, false).with_host_spawn(spawner.clone());
    let handle = ready(&h);
    let before = spawner.count();
    let command = Command {
        timeout: Some(Duration::from_secs(60)),
        ..Command::new(["sh"])
    };
    let _exec = block_on(handle.exec(command)).expect("the exec starts");
    assert!(
        spawner.count() > before,
        "the exec timeout ran on the host, count {}",
        spawner.count()
    );
}

/// Dropping a file write before its commit aborts it on the host.
#[test]
fn the_file_write_abort_runs_on_the_host() {
    let spawner = FakeHostSpawn::new();
    let h = Harness::new(126, true, false).with_host_spawn(spawner.clone());
    let handle = ready(&h);
    let before = spawner.count();
    let data: BoxByteStream = Box::pin(futures::stream::pending());
    let write = handle.write_file("/workspace/tmp/a", 0o644, data);
    let outcome = block_on(select(
        Box::pin(write),
        Box::pin(watchdog(Duration::from_millis(500))),
    ));
    let write = match outcome {
        Either::Right(((), write)) => write,
        Either::Left(_) => panic!("the write finished before the abort"),
    };
    drop(write);
    assert!(
        spawner.count() > before,
        "the file-write abort ran on the host, count {}",
        spawner.count()
    );
}

/// Dropping an unpack before its commit aborts it on the host.
#[test]
fn the_unpack_abort_runs_on_the_host() {
    let spawner = FakeHostSpawn::new();
    let h = Harness::new(127, true, false).with_host_spawn(spawner.clone());
    let handle = ready(&h);
    let before = spawner.count();
    let tar: BoxByteStream = Box::pin(futures::stream::pending());
    let unpack = handle.unpack("/workspace", tar, UnpackOptions::default());
    let outcome = block_on(select(
        Box::pin(unpack),
        Box::pin(watchdog(Duration::from_millis(500))),
    ));
    let unpack = match outcome {
        Either::Right(((), unpack)) => unpack,
        Either::Left(_) => panic!("the unpack finished before the abort"),
    };
    drop(unpack);
    assert!(
        spawner.count() > before,
        "the unpack abort ran on the host, count {}",
        spawner.count()
    );
}
