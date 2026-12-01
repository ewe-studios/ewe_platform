//! Regression tests for a cancelled producer flush leader (issue #1474).
//!
//! One caller drives the producer queue at a time. If that caller's future is
//! dropped during a flush, the queue must free the leader role and keep the
//! sequence order. These tests drop the leader at each await point. Each test
//! then requires a later append to finish with `Ok` or a typed error.
//!
//! A watchdog bounds every wait. A regression fails the test in two seconds.
//! The suite never hangs.

use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::task::{Context as TaskContext, Poll, Wake, Waker};
use std::time::Duration;

use foundation_context::{Ctx, MonotonicClock};
use foundation_core::durable::client::{
    AppendResult, ClientConfig, ClientError, ClientFuture, ClientRequest, ClientResponse,
    ClientTransport, DurableClient, Producer, RetryPolicy,
};
use foundation_core::durable::StreamName;
use foundation_core::env::{CounterSource, Env, SeededEntropy, Timer, TimerFuture};

/// The polls a healthy flush needs, with a wide margin. A parked flush stays
/// pending, so the budget acts as a deterministic watchdog.
const POLL_BUDGET: usize = 64;

/// The most time a later append may take. A hang fails the test.
const WATCHDOG: Duration = Duration::from_secs(2);

/// A boxed producer append future.
type AppendFuture = Pin<Box<dyn Future<Output = Result<AppendResult, ClientError>> + Send>>;

/// A waker that does nothing. The test re-polls by hand.
struct NoopWake;

impl Wake for NoopWake {
    fn wake(self: Arc<Self>) {}
}

fn noop_waker() -> Waker {
    Arc::new(NoopWake).into()
}

/// Poll a future once with a no-op waker.
fn poll_once(future: &mut AppendFuture) -> Poll<Result<AppendResult, ClientError>> {
    let waker = noop_waker();
    let mut cx = TaskContext::from_waker(&waker);
    future.as_mut().poll(&mut cx)
}

/// Build an append future that owns its producer clone.
fn append_future(producer: &Producer, data: &'static [u8]) -> AppendFuture {
    let producer = producer.clone();
    Box::pin(async move { producer.append(data.to_vec(), Some("text/plain")).await })
}

/// Run a later append under a two-second watchdog.
///
/// A parked producer never wakes. The watchdog turns that hang into a test
/// failure. The detached thread is left parked, but the test process exits.
fn await_with_watchdog(future: AppendFuture) -> Result<AppendResult, ClientError> {
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = sender.send(futures_lite::future::block_on(future));
    });
    match receiver.recv_timeout(WATCHDOG) {
        Ok(result) => result,
        Err(error) => panic!("the later append did not finish within {WATCHDOG:?}: {error}"),
    }
}

/// A response with no headers.
fn response(status: u16, body: &[u8]) -> ClientResponse {
    ClientResponse {
        status,
        headers: std::collections::BTreeMap::new(),
        body: body.to_vec(),
    }
}

/// The value of a request header, matched without case.
fn header(request: &ClientRequest, name: &str) -> Option<String> {
    request
        .headers
        .iter()
        .find(|(key, _)| key.eq_ignore_ascii_case(name))
        .map(|(_, value)| value.clone())
}

/// A transport whose request future stays pending for one poll.
///
/// The test stops after the first poll. That puts the leader at the transport
/// await, where the test drops it. A later request resolves on its second poll.
struct ControlledTransport {
    requests: Mutex<Vec<ClientRequest>>,
    fail: AtomicBool,
}

impl ControlledTransport {
    fn new() -> Arc<Self> {
        Arc::new(Self {
            requests: Mutex::new(Vec::new()),
            fail: AtomicBool::new(false),
        })
    }

    fn requests(&self) -> usize {
        self.requests.lock().expect("requests").len()
    }

    fn fail(&self) {
        self.fail.store(true, Ordering::SeqCst);
    }

    fn stop_failing(&self) {
        self.fail.store(false, Ordering::SeqCst);
    }
}

impl ClientTransport for ControlledTransport {
    fn send(&self, request: ClientRequest) -> ClientFuture<'_, ClientResponse> {
        self.requests.lock().expect("requests").push(request);
        let response = if self.fail.load(Ordering::SeqCst) {
            response(500, b"down")
        } else {
            response(200, b"")
        };
        let mut polled = false;
        Box::pin(futures_lite::future::poll_fn(move |cx| {
            if polled {
                Poll::Ready(Ok(response.clone()))
            } else {
                polled = true;
                // Wake the executor, so a blocking later append polls again
                // and the request completes.
                cx.waker().wake_by_ref();
                Poll::Pending
            }
        }))
    }
}

/// A timer that stays pending until the test resolves it.
struct ManualTimer {
    calls: Mutex<usize>,
    resolve: Arc<AtomicBool>,
}

impl ManualTimer {
    fn new() -> Arc<Self> {
        Arc::new(Self {
            calls: Mutex::new(0),
            resolve: Arc::new(AtomicBool::new(false)),
        })
    }

    fn calls(&self) -> usize {
        *self.calls.lock().expect("timer calls")
    }

    fn resolve(&self) {
        self.resolve.store(true, Ordering::SeqCst);
    }
}

impl Timer for ManualTimer {
    fn sleep_until(&self, _ctx: Ctx, _deadline: foundation_context::Instant) -> TimerFuture {
        *self.calls.lock().expect("timer calls") += 1;
        let resolve = self.resolve.clone();
        Box::pin(futures_lite::future::poll_fn(move |_cx| {
            if resolve.load(Ordering::SeqCst) {
                Poll::Ready(())
            } else {
                Poll::Pending
            }
        }))
    }
}

/// A context with a real monotonic clock and a timer under test control.
fn timed_ctx(timer: Arc<ManualTimer>) -> Ctx {
    let clock: Arc<dyn foundation_context::Clock> = Arc::new(MonotonicClock::new());
    let ctx = Ctx::fixed(clock);
    ctx.store(Env::new(
        timer,
        Arc::new(SeededEntropy::new(7)),
        Arc::new(CounterSource::new(1)),
    ));
    ctx
}

fn client_config() -> ClientConfig {
    ClientConfig {
        base_url: "http://server".to_string(),
        default_headers: Vec::new(),
    }
}

/// Build a producer with no clock and no retry.
fn plain_producer(transport: Arc<ControlledTransport>) -> Producer {
    DurableClient::new(transport, client_config())
        .stream(&StreamName::parse("v1/stream/orders").expect("name"))
        .producer("p1")
        .linger(Duration::ZERO)
        .build()
        .expect("a producer")
}

/// Poll a leader until `reached` is true, within the poll budget.
fn poll_until(mut future: AppendFuture, reached: impl Fn() -> bool) -> AppendFuture {
    for _ in 0..POLL_BUDGET {
        let _ = poll_once(&mut future);
        if reached() {
            return future;
        }
    }
    panic!("the leader did not reach the await point within {POLL_BUDGET} polls");
}

#[test]
fn given_a_leader_cancelled_at_linger_when_a_later_append_runs_then_it_finishes() {
    let transport = ControlledTransport::new();
    let producer = plain_producer(transport.clone());

    // The first poll parks the leader at the first yield of `wait_linger`.
    let mut leader = append_future(&producer, b"a");
    assert!(matches!(poll_once(&mut leader), Poll::Pending));
    assert_eq!(transport.requests(), 0, "the leader has not sent yet");
    drop(leader);

    let result = await_with_watchdog(append_future(&producer, b"b"));
    assert!(result.is_ok(), "the later append finishes: {result:?}");
    assert!(transport.requests() >= 1, "the later append sends its data");
}

#[test]
fn given_a_leader_cancelled_at_the_linger_timer_when_a_later_append_runs_then_it_finishes() {
    let transport = ControlledTransport::new();
    let timer = ManualTimer::new();
    let producer = DurableClient::new(transport.clone(), client_config())
        .with_ctx(timed_ctx(timer.clone()))
        .stream(&StreamName::parse("v1/stream/orders").expect("name"))
        .producer("p1")
        .linger(Duration::from_millis(5))
        .build()
        .expect("a producer");

    // Poll until the leader waits on the linger timer.
    let leader = poll_until(append_future(&producer, b"a"), || timer.calls() > 0);
    assert_eq!(transport.requests(), 0, "the leader has not sent yet");
    drop(leader);
    // The later flush must not wait on real time.
    timer.resolve();

    let result = await_with_watchdog(append_future(&producer, b"b"));
    assert!(result.is_ok(), "the later append finishes: {result:?}");
}

#[test]
fn given_a_leader_cancelled_at_send_when_a_later_append_runs_then_it_finishes() {
    let transport = ControlledTransport::new();
    let producer = plain_producer(transport.clone());

    // Poll until the leader waits on the transport.
    let leader = poll_until(append_future(&producer, b"a"), || transport.requests() > 0);
    drop(leader);

    let result = await_with_watchdog(append_future(&producer, b"b"));
    assert!(result.is_ok(), "the later append finishes: {result:?}");

    let requests = transport.requests.lock().expect("requests");
    assert_eq!(requests.len(), 3, "one cancelled send and two resends");
    // The cancelled batch goes again with its sequence and its data. The
    // server deduplicates it. The later append takes the next sequence.
    assert_eq!(header(&requests[1], "producer-seq").as_deref(), Some("0"));
    assert_eq!(requests[1].body, b"a");
    assert_eq!(header(&requests[2], "producer-seq").as_deref(), Some("1"));
    assert_eq!(requests[2].body, b"b");
}

#[test]
fn given_a_leader_cancelled_at_a_retry_wait_when_a_later_append_runs_then_it_finishes() {
    let transport = ControlledTransport::new();
    transport.fail();
    let timer = ManualTimer::new();
    let producer = DurableClient::new(transport.clone(), client_config())
        .with_ctx(timed_ctx(timer.clone()))
        .with_retry_policy(RetryPolicy::default().jitter(0.0))
        .stream(&StreamName::parse("v1/stream/orders").expect("name"))
        .producer("p1")
        .linger(Duration::ZERO)
        .build()
        .expect("a producer");

    // The retryable 500 parks the leader in the retry wait. `linger` is zero,
    // so the wait is the only timer call.
    let leader = poll_until(append_future(&producer, b"a"), || timer.calls() > 0);
    drop(leader);
    transport.stop_failing();
    timer.resolve();

    let result = await_with_watchdog(append_future(&producer, b"b"));
    assert!(result.is_ok(), "the later append finishes: {result:?}");
}

#[test]
fn given_a_cancelled_leader_after_detach_then_the_waiting_clone_fails_with_detached() {
    let transport = ControlledTransport::new();
    let producer = plain_producer(transport.clone());

    // The leader groups both appends and parks on the send.
    let mut leader = append_future(&producer, b"a");
    assert!(matches!(poll_once(&mut leader), Poll::Pending));
    let mut follower = append_future(&producer, b"b");
    assert!(matches!(poll_once(&mut follower), Poll::Pending));
    assert!(matches!(poll_once(&mut leader), Poll::Pending));
    assert!(transport.requests() > 0);

    producer.detach();
    drop(leader);

    // The in-flight ticket must fail with `Detached`. It must not park the
    // waiting clone forever.
    let result = await_with_watchdog(follower);
    assert!(
        matches!(result, Err(ClientError::Detached)),
        "the waiting clone gets Detached: {result:?}"
    );
}

#[test]
fn given_two_clones_when_one_leader_is_cancelled_then_the_other_makes_progress() {
    let transport = ControlledTransport::new();
    let producer = plain_producer(transport.clone());

    // The first poll makes the leader and parks it at the linger yield.
    let mut leader = append_future(&producer, b"a");
    assert!(matches!(poll_once(&mut leader), Poll::Pending));

    // The second clone appends while the first drives the queue, then waits.
    let mut follower = append_future(&producer, b"b");
    assert!(matches!(poll_once(&mut follower), Poll::Pending));

    // The leader groups both appends and parks on the send.
    assert!(matches!(poll_once(&mut leader), Poll::Pending));
    assert!(transport.requests() > 0, "the leader sent the group");
    drop(leader);

    // The surviving clone must finish the group after the cancel.
    let result = await_with_watchdog(follower);
    assert!(result.is_ok(), "the surviving clone finishes: {result:?}");
}
