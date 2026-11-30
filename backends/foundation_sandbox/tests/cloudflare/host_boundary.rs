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
/// The create task holds no container exit promise and no Worker timer. It
/// asks the host probe for one readiness wait, and the probe runs the slave
/// call, the exit watch and the timer together on its own coroutine.
#[test]
fn the_exit_watch_and_boot_timer_run_on_the_host() {
    let spawner = FakeHostSpawn::new();
    let h = Harness::new(120, true, false).with_host_spawn(spawner.clone());
    let planner = support::planner(&h, Some(h.id()));
    let probe = planner.slave_probe();
    let service = ControlService::new(planner.sandboxes(), support::limits());
    let events = create_events(&h, &service);

    assert!(
        matches!(events.last(), Some(Ok(CreateEvent::Created(_)))),
        "the create result is created"
    );
    assert!(
        probe.dispatched() >= 2,
        "the host probe ran the Info call and the readiness wait, count {}",
        probe.dispatched()
    );
    // The only host future of a successful create is the ready watcher. The
    // exit watch and the timer are requests to the probe, not spawned futures.
    assert!(
        spawner.count() <= 1,
        "the exit watch and the boot timer were not spawned, count {}",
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
/// retryable error. The create asks the host probe for the back-off and the
/// next readiness wait, and retries. The back-off is not spawned as a detached
/// host future that could outlive the create request.
#[test]
fn a_retry_back_off_runs_on_the_host() {
    let spawner = FakeHostSpawn::driving();
    let h = Harness::new(123, true, false).with_host_spawn(spawner.clone());
    // The typed client retries one transport error, so two failures make one
    // whole `Info` attempt fail and the create take its back-off.
    h.container.set_failures(support::not_listening(2));
    let planner = support::planner(&h, Some(h.id()));
    let probe = planner.slave_probe();
    let service = ControlService::new(planner.sandboxes(), support::limits());
    let events = create_events(&h, &service);
    assert!(
        matches!(events.last(), Some(Ok(CreateEvent::Created(_)))),
        "the retry reaches ready"
    );
    // Await (failed attempt), Sleep, Await (ready), Prepare.
    assert!(
        probe.dispatched() >= 4,
        "the back-off ran on the host probe, count {}",
        probe.dispatched()
    );
    let short_waits = h
        .timer
        .waits()
        .iter()
        .filter(|wait| **wait <= Duration::from_millis(100))
        .count();
    assert!(
        short_waits >= 1,
        "the back-off wait ran on the host timer, waits {}",
        short_waits
    );
    assert!(
        spawner.count() <= 1,
        "the back-off was not spawned as a detached future, count {}",
        spawner.count()
    );
}

/// The ready watcher runs on the host, so a container exit reaches it.
///
/// The driving spawner runs each host future on its own thread. The create
/// makes the readiness wait a probe request and starts the watcher as the one
/// host future. The old code runs the watcher on a valtron task, so the count
/// is zero and the exit never reaches it.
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
        spawner.count() >= 1,
        "the ready watcher ran on the host, count {}",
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

/// A host that reaps the container exit starts no watcher.
///
/// The Worker replaces its wasm module when an instance fails, so it cannot
/// keep a wait on the container exit for the whole sandbox. It finds a stopped
/// container on its next request or alarm instead.
#[test]
fn a_reaping_host_finds_a_stopped_container_on_the_next_alarm() {
    let spawner = FakeHostSpawn::reaping();
    let h = Harness::new(124, true, false).with_host_spawn(spawner.clone());
    let planner = support::planner(&h, Some(h.id()));
    let service = ControlService::new(planner.sandboxes(), support::limits());
    let events = create_events(&h, &service);
    assert!(
        matches!(events.last(), Some(Ok(CreateEvent::Created(_)))),
        "the create result is created"
    );
    assert_eq!(spawner.count(), 0, "a reaping host starts no exit watcher");

    // The container stops on its own. The alarm reaps it, so the record leaves
    // the control plane.
    h.container.stop_running();
    block_on(planner.on_alarm());
    assert!(
        block_on(planner.sandboxes().list())
            .expect("the list")
            .is_empty(),
        "the reaping host removed the stopped sandbox"
    );
}
