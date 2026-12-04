//! Wasm server-sent event (SSE) wake coverage.
//!
//! WHY: on wasm the SSE body comes from a host `ReadableStream`. The sync
//! `send_sse` consumer parks while the stream has no chunk, so the chunk wake
//! must reach the consumer that parked. A detached task that owns the promise
//! waker leaves the consumer parked and burns the turn's central processing
//! unit (CPU) budget (issue #1327). This file covers the same rule for
//! `WasmSseIterator` itself, beside the reader's own error test.
//!
//! WHAT: a `ReadableStream` enqueues one `data: wake` event from a host timer,
//! then closes. The test parks the iterator on `Wait`, registers the wake a
//! valtron consumer registers, waits on the host loop, and then reads the
//! event.
//!
//! HOW: `setTimeout` drives the chunk, so the answer comes from the host event
//! loop, not from a synchronous mock. The test does not poll the iterator
//! while it waits: that absence of a poll loop is the proof that it does not
//! spin.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use foundation_core::valtron::{Stream, WakeResult, WakeableStream};
use foundation_netio::event_source::{Event, ParseResult};
use foundation_netio::shared::client::http_client::SseProgress;
use foundation_netio::wasm::client::stream::WasmSseIterator;
use foundation_testbed::bindgen::wasm_bindgen::{JsCast, JsValue};
use foundation_testbed::bindgen::{js_sys, wasm_bindgen_futures, web_sys};
use wasm_bindgen_test::wasm_bindgen_test;

/// Yield to the host event loop with a zero-delay timer. It reads
/// `globalThis.setTimeout`, so it works in a browser, a Worker and Deno.
async fn yield_host() {
    let promise = js_sys::Promise::new(&mut |resolve, _reject| {
        let global = js_sys::global();
        let set_timeout = js_sys::Reflect::get(&global, &JsValue::from_str("setTimeout"))
            .ok()
            .and_then(|value| value.dyn_into::<js_sys::Function>().ok());
        if let Some(set_timeout) = set_timeout {
            let _ = set_timeout.call2(&global, &resolve, &JsValue::from_f64(0.0));
        } else {
            let _ = resolve.call0(&JsValue::UNDEFINED);
        }
    });
    let _ = wasm_bindgen_futures::JsFuture::from(promise).await;
}

/// A `ReadableStream` that enqueues one SSE event from a host timer, then
/// closes one timer tick later.
fn stream_that_enqueues_on_a_host_timer() -> web_sys::ReadableStream {
    js_sys::eval(
        r#"(function () {
            const encoder = new TextEncoder();
            return new ReadableStream({
                start(controller) {
                    setTimeout(() => {
                        try { controller.enqueue(encoder.encode('data: wake\n\n')); } catch (_) { return; }
                        setTimeout(() => { try { controller.close(); } catch (_) {} }, 0);
                    }, 0);
                },
            });
        })()"#,
    )
    .expect("create the host-timer SSE stream")
    .unchecked_into()
}

fn event_data(parse_result: &ParseResult) -> Option<String> {
    match &parse_result.event {
        Event::Message { data, .. } => Some(data.clone()),
        Event::Reconnect | Event::Comment(_) => None,
    }
}

/// A chunk pushed by the host timer wakes the consumer that parked on it.
#[wasm_bindgen_test]
async fn sse_coverage_host_timer_chunk_wakes_the_parked_consumer() {
    let mut events = WasmSseIterator::new(stream_that_enqueues_on_a_host_timer());

    // First poll is the deferred `Connecting` progress.
    match events.next() {
        Some(Stream::Pending(SseProgress::Connecting)) => {}
        other => panic!("expected Pending(Connecting), got {other:?}"),
    }

    // Poll until the reader parks: the chunk is not ready yet.
    let mut parked = false;
    for _ in 0..50 {
        match events.next() {
            Some(Stream::Wait) => {
                parked = true;
                break;
            }
            Some(Stream::Pending(_) | Stream::Init | Stream::Ignore) => {}
            Some(Stream::Next(_)) => panic!("the chunk cannot arrive before the host timer"),
            other => panic!("unexpected item while parking: {other:?}"),
        }
    }
    assert!(parked, "the reader must park while the host timer runs");

    // Register the wake a valtron consumer registers on `Wait`.
    let fired = Arc::new(AtomicBool::new(false));
    let signal = Arc::clone(&fired);
    let registered = events.wake(Box::new(move || signal.store(true, Ordering::SeqCst)));
    assert_eq!(
        registered,
        WakeResult::Successful,
        "the host promise can wake"
    );

    // The chunk is still not available synchronously. A consumer that spins
    // would see an event here; the correct consumer keeps parking.
    assert!(
        matches!(events.next(), Some(Stream::Wait)),
        "the chunk comes from the host timer, not from the poll"
    );

    // Wait on the host loop only. The iterator is not polled until the wake
    // fires, so this loop cannot spin on the iterator.
    for _ in 0..2000 {
        if fired.load(Ordering::SeqCst) {
            break;
        }
        yield_host().await;
    }
    assert!(
        fired.load(Ordering::SeqCst),
        "the host promise must wake the parked consumer"
    );

    // The wake means the reader has a chunk. Drain the stream without a busy
    // loop: each poll makes progress or yields to the host loop.
    let mut next_events = 0usize;
    loop {
        match events.next() {
            Some(Stream::Next(result)) => {
                assert_eq!(event_data(&result).as_deref(), Some("wake"));
                next_events += 1;
            }
            Some(Stream::Wait | Stream::Pending(_) | Stream::Init | Stream::Ignore) => {
                yield_host().await;
            }
            Some(Stream::Delayed(_) | Stream::Spread(_)) => yield_host().await,
            None => break,
        }
    }
    assert_eq!(
        next_events, 1,
        "the host-timer chunk must reach the consumer exactly once"
    );
}
