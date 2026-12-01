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
use std::sync::Arc;
use std::task::{Context as TaskContext, Poll, Wake, Waker};
use std::time::Duration;

use foundation_core::durable::client::{
    AppendResult, ClientConfig, ClientError, ClientFuture, ClientRequest, ClientResponse,
    ClientTransport, DurableClient, Producer,
};
use foundation_core::durable::StreamName;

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

/// A transport that stays pending for one poll, then answers 200.
///
/// The pending poll puts the batch in flight, so the leader is parked at the
/// transport await. The next poll completes it.
struct DelayedTransport;

impl ClientTransport for DelayedTransport {
    fn send(&self, _request: ClientRequest) -> ClientFuture<'_, ClientResponse> {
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
fn append_future(producer: &Producer, data: &'static [u8]) -> AppendFuture {
    let producer = producer.clone();
    Box::pin(async move { producer.append(data.to_vec(), Some("text/plain")).await })
}

#[test]
fn a_cancelled_append_leaves_no_outcome() {
    let producer = producer(Arc::new(DelayedTransport));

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
