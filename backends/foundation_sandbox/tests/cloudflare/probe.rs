//! The create task asks the host for every slave `Info` and `Prepare` call.
//!
//! A Durable Object (DO) slave promise settles only on the host coroutine. A
//! valtron task parks on a queue wake that such a promise never sends, so the
//! create task must not await the call. It asks the host through `SlaveProbe`.
//! The host runs the call while it drives the create stream.
//!
//! The first test fails on the old code: the create task awaited the port
//! promise and the host never took a request. The second test proves that the
//! host runs both calls and the create task gets each answer before it reports
//! `created`.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};
use std::time::Duration;

use foundation_connectrpc::{Request, RpcCtx};
use foundation_sandbox::shared::control::service::ControlService;
use foundation_sandbox::shared::rpc::messages::{CreateEvent, CreateRequest};
use foundation_sandbox::shared::rpc::SandboxService;
use futures::future::{select, Either};

use super::support::{self, block_on, spec, Harness};

/// A future that fires after a fixed wall-clock wait.
///
/// The watchdog does not use the valtron pool: a plain thread sets the flag and
/// wakes the one waiter. A stalled create then fails the test at once.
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

/// A slave `Info` that never settles does not stall the create.
///
/// The host takes the request and awaits the answer on its own coroutine. The
/// create task waits on the in-process cell, so the host loop can park instead
/// of spin. On the old code the create task awaited the port promise, the host
/// took no request, and this test fails.
#[test]
fn slave_info_that_never_settles_does_not_stall_the_create() {
    let h = Harness::new(98, true, false);
    h.scripted.with_info_pending();
    let planner = support::planner(&h, Some(h.id()));
    let service = ControlService::new(planner.sandboxes(), support::limits());

    let response = block_on(service.create(
        RpcCtx::client(h.ctx.clone()),
        Request::new(CreateRequest { spec: spec() }),
    ))
    .expect("the create stream opens");
    let drain = Box::pin(futures::StreamExt::collect::<Vec<_>>(response));
    let outcome = block_on(select(drain, Box::pin(watchdog(Duration::from_secs(2)))));

    assert!(
        matches!(outcome, Either::Right(((), _drain))),
        "the create must park while the slave Info promise is pending"
    );
    assert_eq!(
        planner.slave_probe().dispatched(),
        1,
        "the host took the Info request"
    );
    assert_eq!(
        planner.slave_probe().served(),
        0,
        "the host cannot answer a pending Info call"
    );
    assert_eq!(
        h.scripted.call_count("info"),
        1,
        "the host issued the one Info call"
    );
}

/// The host runs `Info` and `Prepare`, and the create reports `created` after
/// it has the answer of each call.
#[test]
fn the_host_runs_info_and_prepare_before_ready() {
    let h = Harness::new(99, true, false);
    let planner = support::planner(&h, Some(h.id()));
    let service = ControlService::new(planner.sandboxes(), support::limits());

    let response = block_on(service.create(
        RpcCtx::client(h.ctx.clone()),
        Request::new(CreateRequest { spec: spec() }),
    ))
    .expect("the create stream opens");
    let drain = Box::pin(futures::StreamExt::collect::<Vec<_>>(response));
    let events = match block_on(select(drain, Box::pin(watchdog(Duration::from_secs(10))))) {
        Either::Left((events, _watchdog)) => events,
        Either::Right(((), _drain)) => panic!("the create stalled"),
    };

    let created = matches!(events.last(), Some(Ok(CreateEvent::Created(_))));
    assert!(created, "the create result is created");
    assert_eq!(
        planner.slave_probe().dispatched(),
        2,
        "the host took the Info and Prepare requests"
    );
    assert_eq!(
        planner.slave_probe().served(),
        2,
        "the host delivered the Info and Prepare answers"
    );
    assert_eq!(h.scripted.call_count("info"), 1, "one Info call");
    assert_eq!(h.scripted.call_count("prepare"), 1, "one Prepare call");
}
