//! Regression test for a cancelled producer append (issue #1478).
//!
//! WHY: one caller drives the producer queue and completes the tickets of a
//! batch. A ticket belongs to the caller that enqueued it. When that caller
//! drops its append future before it reads the outcome, no future removes the
//! outcome, so every cancelled append leaks one entry in `outcomes`.
//!
//! WHAT: two callers append into one batch. The leader completes the batch and
//! consumes its own outcome. The test then drops the other caller's future.
//! The producer must keep no outcome for the dropped caller.
//!
//! HOW: the test polls the futures by hand with a no-op waker, so it controls
//! exactly when each caller is dropped. The transport answers on its second
//! poll, which puts the batch in flight and then completes it.

#![cfg(not(target_arch = "wasm32"))]

use std::collections::BTreeMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context as TaskContext, Poll, Waker};
use std::time::Duration;

use foundation_core::durable::streams::client::{
    AppendResult, ClientConfig, ClientError, ClientFuture, ClientRequest, ClientResponse,
    ClientTransport, DurableClient, Producer,
};
use foundation_core::durable::streams::StreamName;
use proptest::prelude::*;
use proptest::test_runner::RngSeed;

/// A boxed producer append future.
type AppendFuture = Pin<Box<dyn Future<Output = Result<AppendResult, ClientError>> + Send>>;

/// Poll a future once with a no-op waker.
fn poll_once(future: &mut AppendFuture) -> Poll<Result<AppendResult, ClientError>> {
    let mut cx = TaskContext::from_waker(Waker::noop());
    future.as_mut().poll(&mut cx)
}

/// A transport that stays pending for one poll, then answers 200.
///
/// The pending poll puts the batch in flight, so the leader is parked at the
/// transport await. The next poll completes it.
#[derive(Default)]
struct DelayedTransport {
    requests: Mutex<Vec<ClientRequest>>,
}

impl ClientTransport for DelayedTransport {
    fn send(&self, request: ClientRequest) -> ClientFuture<'_, ClientResponse> {
        self.requests.lock().expect("requests").push(request);
        let mut polled = false;
        Box::pin(futures_lite::future::poll_fn(move |cx| {
            if polled {
                Poll::Ready(Ok(ClientResponse {
                    status: 200,
                    headers: BTreeMap::new(),
                    body: Vec::new(),
                }))
            } else {
                polled = true;
                // Wake the executor so a blocking caller polls again.
                cx.waker().wake_by_ref();
                Poll::Pending
            }
        }))
    }
}

/// Build a producer with no clock and no retry.
fn producer(transport: Arc<DelayedTransport>) -> Producer {
    DurableClient::new(
        transport,
        ClientConfig {
            base_url: "http://server".to_string(),
            default_headers: Vec::new(),
        },
    )
    .stream(&StreamName::parse("v1/stream/orders").expect("name"))
    .producer("p1")
    .linger(Duration::ZERO)
    .build()
    .expect("a producer")
}

/// Build an append future that owns its producer clone.
fn append_future(producer: &Producer, data: &[u8]) -> AppendFuture {
    let producer = producer.clone();
    let body = data.to_vec();
    Box::pin(async move { producer.append(body, Some("text/plain")).await })
}

#[test]
fn a_cancelled_append_leaves_no_outcome() {
    let producer = producer(Arc::new(DelayedTransport::default()));

    // The leader enqueues first and parks on the linger yield. The second
    // caller enqueues behind it and waits.
    let mut leader = append_future(&producer, b"leader");
    assert!(
        matches!(poll_once(&mut leader), Poll::Pending),
        "the leader parks on the linger yield"
    );
    let mut cancelled = append_future(&producer, b"cancelled");
    assert!(
        matches!(poll_once(&mut cancelled), Poll::Pending),
        "the waiting caller parks until the batch completes"
    );

    // One poll takes the batch and starts the send; the next poll completes it.
    // The leader consumes its own outcome.
    let mut finished = false;
    for _ in 0..4 {
        if let Poll::Ready(result) = poll_once(&mut leader) {
            result.expect("the leader append");
            finished = true;
            break;
        }
    }
    assert!(finished, "the leader must finish the batch");
    assert_eq!(
        producer.retained_outcomes(),
        1,
        "the completed batch must hold the waiting caller's unconsumed outcome"
    );

    // Drop the waiting caller without reading its outcome.
    drop(cancelled);

    assert_eq!(
        producer.retained_outcomes(),
        0,
        "a cancelled append must not keep its outcome"
    );
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WaiterAction {
    Consume,
    DropInFlight,
    DropAfterCompletion,
}

/// Poll to a terminal state with a fixed budget. There is no wall clock.
fn finish(future: &mut AppendFuture) -> Result<AppendResult, ClientError> {
    for _ in 0..32 {
        if let Poll::Ready(result) = poll_once(future) {
            return result;
        }
    }
    panic!("the ticket did not finish");
}

fn enqueue(producer: &Producer, byte: u8) -> AppendFuture {
    let mut future = append_future(producer, &[byte]);
    assert!(poll_once(&mut future).is_pending());
    future
}

fn assert_result(result: &Result<AppendResult, ClientError>, detached: bool) {
    if detached {
        assert!(matches!(result, Err(ClientError::Detached)));
    } else {
        assert!(result.is_ok(), "{result:?}");
    }
}

fn check_batch(actions: &[WaiterAction], detached: bool) {
    let transport = Arc::new(DelayedTransport::default());
    let producer = producer(Arc::clone(&transport));
    let mut leader = enqueue(&producer, b'a');
    let mut successor = enqueue(&producer, b'b');
    let mut waiters: Vec<_> = (b'c'..)
        .take(actions.len())
        .map(|byte| Some(enqueue(&producer, byte)))
        .collect();

    // The next leader poll sends the whole batch and parks on the transport.
    assert!(poll_once(&mut leader).is_pending());
    assert_eq!(transport.requests.lock().expect("requests").len(), 1);
    assert_eq!(producer.retained_outcomes(), 0);

    let mut cancelled = 1;
    for (waiter, action) in waiters.iter_mut().zip(actions) {
        if *action == WaiterAction::DropInFlight {
            drop(waiter.take());
            cancelled += 1;
            assert_eq!(producer.retained_outcomes(), 0);
        }
    }

    if detached {
        producer.detach();
    }
    drop(leader);
    let mut live_waiters = waiters.iter().filter(|waiter| waiter.is_some()).count();
    assert_eq!(
        producer.retained_outcomes(),
        if detached { live_waiters + 1 } else { 0 },
        "only living callers may keep an outcome when the leader drops"
    );

    // A live caller drives the restored batch or receives the detach error.
    assert_result(&finish(&mut successor), detached);
    let mut consumed = 1;
    assert_eq!(producer.retained_outcomes(), live_waiters);

    for (waiter, action) in waiters.into_iter().zip(actions) {
        let Some(mut waiter) = waiter else { continue };
        match action {
            WaiterAction::Consume => {
                assert_result(&finish(&mut waiter), detached);
                consumed += 1;
            }
            WaiterAction::DropAfterCompletion => {
                drop(waiter);
                cancelled += 1;
            }
            WaiterAction::DropInFlight => unreachable!("the waiter already dropped"),
        }
        live_waiters -= 1;
        assert_eq!(producer.retained_outcomes(), live_waiters);
    }

    assert_eq!(consumed + cancelled, actions.len() + 2);
    assert_eq!(producer.retained_outcomes(), 0);

    let requests = transport.requests.lock().expect("requests");
    assert_eq!(requests.len(), if detached { 1 } else { 2 });
    let expected_payload: Vec<_> = (b'a'..).take(actions.len() + 2).collect();
    for request in requests.iter() {
        assert_eq!(request.body, expected_payload);
        assert!(request
            .headers
            .iter()
            .any(|(name, value)| name.eq_ignore_ascii_case("producer-seq") && value == "0"));
    }
    assert_eq!(producer.sequence(), 1);
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 64,
        rng_seed: RngSeed::Fixed(1478),
        ..ProptestConfig::default()
    })]

    #[test]
    fn producer_tickets_are_consumed_or_cancelled(
        middle in prop::collection::vec(
            prop_oneof![
                Just(WaiterAction::Consume),
                Just(WaiterAction::DropInFlight),
                Just(WaiterAction::DropAfterCompletion),
            ],
            0..6,
        ),
        reverse in any::<bool>(),
    ) {
        let mut actions = vec![WaiterAction::DropInFlight];
        actions.extend(middle);
        actions.push(WaiterAction::DropAfterCompletion);
        if reverse {
            actions.reverse();
        }

        check_batch(&actions, false);
        check_batch(&actions, true);
    }
}
