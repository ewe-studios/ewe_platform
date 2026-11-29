//! The container promises of the create and the watcher run on the host.
//!
//! A Durable Object (DO) container promise settles only on the host coroutine.
//! A valtron task parks on a queue wake that the promise never sends, so the
//! create task, the watcher and the failure clean-up must not await it. They
//! hand the future to the `HostSpawn` seam and wait on a plain cell (#1308,
//! #1309, #1310, #1293).
//!
//! Each test installs a `FakeHostSpawn`. The old code consults no spawner, so
//! the count is zero and the assertion fails. The count also names which call
//! moved to the host.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};
use std::time::Duration;

use foundation_connectrpc::{Request, RpcCtx};
use foundation_sandbox::shared::control::service::ControlService;
use foundation_sandbox::shared::error::SandboxError;
use foundation_sandbox::shared::rpc::messages::{CreateEvent, CreateRequest};
use foundation_sandbox::shared::rpc::SandboxService;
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

/// Collects one create stream with a bound.
fn create_events(
    h: &Harness,
    service: &ControlService,
) -> Vec<Result<CreateEvent, foundation_errstacks::ErrorTrace<foundation_connectrpc::ConnectError>>>
{
    let response = block_on(service.create(
        RpcCtx::client(h.ctx.clone()),
        Request::new(CreateRequest { spec: spec() }),
    ))
    .expect("the create stream opens");
    let drain = Box::pin(futures::StreamExt::collect::<Vec<_>>(response));
    match block_on(select(drain, Box::pin(watchdog(Duration::from_secs(10))))) {
        Either::Left((events, _watchdog)) => events,
        Either::Right(((), _drain)) => panic!("the create stalled"),
    }
}

/// The exit watch and the boot deadline timer run on the host.
///
/// The create always starts both; on the old code it awaits them in the task.
#[test]
fn the_exit_watch_and_boot_timer_run_on_the_host() {
    let spawner = FakeHostSpawn::new();
    let h = Harness::new(120, true, false).with_host_spawn(spawner.clone());
    let planner = support::planner(&h, Some(h.id()));
    let service = ControlService::new(planner.sandboxes(), support::limits());
    let events = create_events(&h, &service);

    assert!(
        matches!(events.last(), Some(Ok(CreateEvent::Created(_)))),
        "the create result is created"
    );
    assert!(
        spawner.count() >= 2,
        "the exit watch and the boot timer ran on the host, count {}",
        spawner.count()
    );
}

/// A failed create reports its typed error without awaiting the kill.
///
/// The container `destroy` never settles, as a lost host promise does. The old
/// code awaits it in `fail`, so the create stalls and the caller gets no error.
#[test]
fn a_failed_create_does_not_await_the_kill() {
    let spawner = FakeHostSpawn::new();
    let h = Harness::new(121, true, false).with_host_spawn(spawner.clone());
    h.container.set_destroy_pending();
    h.scripted.with_prepare_error(SandboxError::Unauthorized);
    let planner = support::planner(&h, Some(h.id()));
    let service = ControlService::new(planner.sandboxes(), support::limits());
    let events = create_events(&h, &service);

    assert!(
        matches!(events.last(), Some(Err(_))),
        "the create reports the typed error"
    );
    assert!(
        spawner.count() >= 1,
        "the kill and the cleanup ran on the host, count {}",
        spawner.count()
    );
    assert!(
        spawner.pending() >= 1,
        "the create did not wait for the pending destroy"
    );
}

/// A retryable `Info` error waits on the back-off timer on the host.
///
/// The first slave fetch is not listening; the typed client maps it to a
/// retryable error. The create waits on the back-off and retries. The exit
/// watch, the boot timer and the back-off are three host futures.
#[test]
fn a_retry_back_off_runs_on_the_host() {
    let spawner = FakeHostSpawn::driving();
    let h = Harness::new(123, true, false).with_host_spawn(spawner.clone());
    h.container.set_failures(support::not_listening(1));
    let planner = support::planner(&h, Some(h.id()));
    let service = ControlService::new(planner.sandboxes(), support::limits());
    let events = create_events(&h, &service);
    assert!(
        matches!(events.last(), Some(Ok(CreateEvent::Created(_)))),
        "the retry reaches ready"
    );
    assert!(
        spawner.count() >= 3,
        "the back-off timer ran on the host, count {}",
        spawner.count()
    );
}

/// The ready watcher runs on the host, so a container exit reaches it.
///
/// The driving spawner runs each host future on its own thread. The create
/// starts the exit watch, the boot timer and the watcher: three futures. The
/// old code starts the watcher on a valtron task, so the count is zero.
#[test]
fn the_ready_watcher_runs_on_the_host() {
    let spawner = FakeHostSpawn::driving();
    let h = Harness::new(122, true, false).with_host_spawn(spawner.clone());
    let planner = support::planner(&h, Some(h.id()));
    let service = ControlService::new(planner.sandboxes(), support::limits());
    let events = create_events(&h, &service);
    assert!(
        matches!(events.last(), Some(Ok(CreateEvent::Created(_)))),
        "the create result is created"
    );
    assert!(
        spawner.count() >= 3,
        "the exit watch, the boot timer and the watcher ran on the host, count {}",
        spawner.count()
    );

    // The container exits: the host watcher marks the record failed, cleans up
    // and removes it from the same manager.
    h.container.exit();
    let mut removed = false;
    for _ in 0..300 {
        if block_on(planner.sandboxes().list())
            .expect("the list")
            .is_empty()
        {
            removed = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(removed, "the host watcher removed the exited record");
}
