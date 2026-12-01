// Tests build the effect sources on purpose (spec 84, section 6, item 2).
#![allow(clippy::disallowed_methods)]

//! Every `Pending` a parking adapter returns must carry a live wake (issue #1475).
//!
//! WHY: the adapters park on `WakeableStream::wake_send`. A `Successful` result
//! promises that the stream will fire the registered wake. A
//! `DrivenStreamIterator` arms a wake on the output queue, the executor's
//! foreign-wake handle and the sleeper timer. None of those fires when the only
//! thing that can make progress is a runnable task on this same thread: the
//! engine runs only when the adapter re-polls, and the adapter re-polls only on
//! a wake. On the single-threaded engine a `Successful` wake in that state is a
//! dead wake, so the task parks forever.
//!
//! WHAT: a producer parks on a readiness; a sibling task stays runnable. A poll
//! of the adapter must not return `Pending` with no live wake. The re-drive
//! budget varies over the polls a caller may make.
//!
//! HOW: the real single-threaded engine from `SimRuntime` and the real adapters,
//! with a counting waker. A `Pending` while runnable work remains and the waker
//! is not woken is the deadlock.

use std::pin::Pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};

use foundation_context::Ctx;
use foundation_core::valtron::sim::SimRuntime;
use foundation_core::valtron::single;
use foundation_core::valtron::{
    execute, send, DrivenStreamIterator, EventReadinessPtr, StreamIteratorExt, StreamNextStream,
    StreamParkingFutureStream, TaskIterator, TaskStatus, WakeSignal,
};
use futures_core::Stream as _;

use std::time::Duration;

const START: Duration = Duration::from_secs(1_700_000_000);

/// A waker that counts how often it is woken.
#[derive(Default)]
struct WakeCounter(AtomicUsize);

impl Wake for WakeCounter {
    fn wake(self: Arc<Self>) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }

    fn wake_by_ref(self: &Arc<Self>) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

#[derive(Clone, Default)]
struct WakeCount {
    counter: Arc<WakeCounter>,
}

impl WakeCount {
    fn count(&self) -> usize {
        self.counter.0.load(Ordering::SeqCst)
    }

    fn waker(&self) -> Waker {
        Waker::from(Arc::clone(&self.counter))
    }
}

/// The producer: it parks once on `signal`, then yields the value.
struct ParksOnSignal {
    signal: Option<EventReadinessPtr>,
}

impl TaskIterator for ParksOnSignal {
    type Ready = u32;
    type Pending = ();

    fn next_status(&mut self, _ctx: Ctx) -> Option<TaskStatus<u32, ()>> {
        if let Some(signal) = self.signal.take() {
            return Some(TaskStatus::Depends(signal));
        }
        Some(TaskStatus::Ready(42))
    }
}

/// A sibling task that never finishes: every poll yields `Wait`, which the
/// engine requeues. It is the runnable work that only this thread can run.
struct AlwaysRunnable(Arc<AtomicUsize>);

impl TaskIterator for AlwaysRunnable {
    type Ready = ();
    type Pending = ();

    fn next_status(&mut self, _ctx: Ctx) -> Option<TaskStatus<(), ()>> {
        self.0.fetch_add(1, Ordering::SeqCst);
        Some(TaskStatus::Wait)
    }
}

type ParkingStream<T> = StreamParkingFutureStream<DrivenStreamIterator<T>>;

/// Build the adapter over `producer` and register the runnable sibling.
fn build<T>(
    producer: T,
    sibling: AlwaysRunnable,
    budget: usize,
) -> (ParkingStream<T>, WakeCount)
where
    T: TaskIterator + 'static,
    T::Ready: 'static,
    T::Pending: 'static,
{
    let stream = execute(producer, None)
        .expect("the engine is initialized")
        .into_future_stream()
        .with_wait_redrive_budget(budget);
    send(sibling).expect("the sibling is scheduled");
    (stream, WakeCount::default())
}

/// Build the `into_next_stream` adapter over `producer` and register the
/// runnable sibling. The other parking adapters share the same wake boundary.
fn build_next<T>(
    producer: T,
    sibling: AlwaysRunnable,
    budget: usize,
) -> (StreamNextStream<DrivenStreamIterator<T>>, WakeCount)
where
    T: TaskIterator + 'static,
    T::Ready: 'static,
    T::Pending: 'static,
{
    let stream = execute(producer, None)
        .expect("the engine is initialized")
        .into_next_stream()
        .with_wait_redrive_budget(budget);
    send(sibling).expect("the sibling is scheduled");
    (stream, WakeCount::default())
}

fn poll_pending(stream: &mut (impl futures_core::Stream + Unpin), counter: &WakeCount) -> Poll<()> {
    let waker = counter.waker();
    let mut cx = Context::from_waker(&waker);
    match Pin::new(stream).poll_next(&mut cx) {
        Poll::Pending => Poll::Pending,
        Poll::Ready(_) => Poll::Ready(()),
    }
}

/// The core invariant. With runnable engine work and the consumer queue empty,
/// the adapter must self-wake rather than park on a dead wake. Fails while the
/// engine boundary reports a wake that no event can deliver.
#[test]
fn pending_with_runnable_work_has_a_live_wake() {
    for budget in [0_usize, 1, 8, 100] {
        SimRuntime::run(42, START, move |_sim| {
            let signal: EventReadinessPtr = Arc::new(WakeSignal::new());
            let polls = Arc::new(AtomicUsize::new(0));
            let (mut stream, counter) = build(
                ParksOnSignal {
                    signal: Some(signal),
                },
                AlwaysRunnable(Arc::clone(&polls)),
                budget,
            );

            assert_eq!(
                poll_pending(&mut stream, &counter),
                Poll::Pending,
                "budget {budget}: the producer parks, so the adapter parks"
            );
            assert!(
                single::has_runnable_work(),
                "budget {budget}: the sibling keeps runnable engine work"
            );
            assert!(
                counter.count() > 0,
                "budget {budget}: the adapter returned Pending while runnable work remained \
                 and did not self-wake; the registered wake can never fire on this thread, \
                 so the task parks forever (issue #1475)"
            );
        });
    }
}

/// The other parking adapters share the wake boundary, so they share the
/// invariant. `into_next_stream` is checked here as the representative of the
/// class.
#[test]
fn next_stream_pending_with_runnable_work_has_a_live_wake() {
    for budget in [0_usize, 1, 8, 100] {
        SimRuntime::run(43, START, move |_sim| {
            let signal: EventReadinessPtr = Arc::new(WakeSignal::new());
            let (mut stream, counter) = build_next(
                ParksOnSignal {
                    signal: Some(signal),
                },
                AlwaysRunnable(Arc::new(AtomicUsize::new(0))),
                budget,
            );

            assert_eq!(
                poll_pending(&mut stream, &counter),
                Poll::Pending,
                "budget {budget}: the producer parks, so the adapter parks"
            );
            assert!(single::has_runnable_work(), "budget {budget}");
            assert!(
                counter.count() > 0,
                "budget {budget}: StreamNextStream parked on a dead wake (issue #1475)"
            );
        });
    }
}

/// A producer that asks for a timer, then yields the value once and ends.
struct DelayedThenReady {
    asked: bool,
    done: bool,
    delay: Duration,
}

impl TaskIterator for DelayedThenReady {
    type Ready = u32;
    type Pending = ();

    fn next_status(&mut self, _ctx: Ctx) -> Option<TaskStatus<u32, ()>> {
        if !self.asked {
            self.asked = true;
            return Some(TaskStatus::Delayed(self.delay));
        }
        if !self.done {
            self.done = true;
            return Some(TaskStatus::Ready(42));
        }
        None
    }
}

/// Timer expiry and shutdown: a zero-delay timer matures inside the poll, and
/// the adapter ends when the producer closes the stream. No runnable work and no
/// wall time are involved.
#[test]
fn timer_expiry_and_shutdown_end_the_adapter() {
    SimRuntime::run(17, START, |_sim| {
        let mut stream = execute(
            DelayedThenReady {
                asked: false,
                done: false,
                delay: Duration::ZERO,
            },
            None,
        )
        .expect("the engine is initialized")
        .into_next_stream();
        let counter = WakeCount::default();

        let mut got = Vec::new();
        let mut ended = false;
        for _ in 0..64 {
            let waker = counter.waker();
            let mut cx = Context::from_waker(&waker);
            match Pin::new(&mut stream).poll_next(&mut cx) {
                Poll::Ready(Some(value)) => got.push(value),
                Poll::Ready(None) => {
                    ended = true;
                    break;
                }
                Poll::Pending => {}
            }
        }
        assert_eq!(got, vec![42], "the matured timer must yield the value");
        assert!(ended, "the stream must end when the producer closes it");
    });
}
