//! Wasm SSE read-error test.
//!
//! WHY: on wasm, SSE bytes come from a JS `ReadableStream` read by
//! `spawn_stream_reader`. A read that rejects must surface as a failure, not a
//! clean end — otherwise a broken feed stalls its consumer instead of failing
//! it (spec 70 feature 07 §3).
//!
//! WHAT: build a `ReadableStream` that yields one `data: hello` event and then
//! errors, feed it to `WasmSseIterator`, and assert the consumer sees
//! `Connecting`, then the event, then `Pending(Failed)`, then the end.
//!
//! HOW: the stream's `pull` callback enqueues the event on its first call and
//! errors the controller on the next. The test polls the iterator and yields to
//! the JS event loop between polls so the reader task can run.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use foundation_core::url::Uri;
use foundation_core::valtron::{Stream, WakeResult};
use foundation_netio::shared::client::http_client::SseProgress;
use foundation_netio::shared::client::{HttpClient, PreparedRequest};
use foundation_netio::shared::http::{Extensions, SendSafeBody, SimpleHeaders, SimpleMethod};
use foundation_netio::wasm::client::stream::WasmSseIterator;
use foundation_netio::wasm::client::FetchHttpClient;
use foundation_testbed::bindgen::wasm_bindgen::closure::Closure;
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

/// Install a `fetch` that answers one SSE message and then `[DONE]`, each after
/// one `setTimeout` tick. The timer proves the answer comes from the host event
/// loop, not from a synchronous mock. The previous `fetch` is saved so the test
/// can put it back for the other suites in the same module.
fn install_delayed_sse_fetch() {
    js_sys::eval(
        r#"(function () {
            const encoder = new TextEncoder();
            const chunks = [
                'data: {"choices":[{"delta":{"content":"hello"}}]}\n\n',
                'data: [DONE]\n\n',
            ];
            globalThis.__sse_mock_previous_fetch = globalThis.fetch;
            globalThis.fetch = () => Promise.resolve(new Response(
                new ReadableStream({
                    start(controller) {
                        let index = 0;
                        const push = () => {
                            if (index < chunks.length) {
                                controller.enqueue(encoder.encode(chunks[index]));
                                index += 1;
                                setTimeout(push, 10);
                            } else {
                                controller.close();
                            }
                        };
                        setTimeout(push, 10);
                    },
                }),
                { status: 200, headers: { 'content-type': 'text/event-stream' } },
            ));
        })()"#,
    )
    .expect("install the delayed SSE fetch");
}

/// Put back the `fetch` that `install_delayed_sse_fetch` replaced.
fn restore_fetch() {
    js_sys::eval(
        r#"(function () {
            globalThis.fetch = globalThis.__sse_mock_previous_fetch;
            delete globalThis.__sse_mock_previous_fetch;
        })()"#,
    )
    .expect("restore the previous fetch");
}

/// The lazy `send_sse` fetch promise wakes the consumer that parked on it.
///
/// WHY: the sync `send_sse` path used to spawn the fetch with `spawn_local`. The
/// JavaScript promise then woke the detached task, not the valtron consumer that
/// parked on the iterator, so on a Worker the turn burned its central processing
/// unit (CPU) budget (issue #1327). The iterator now polls the fetch inline with
/// a registry-backed waker, so the promise wake reaches the consumer.
///
/// WHAT: a mock `fetch` answers one SSE message and `[DONE]` a host timer tick
/// apart. The test starts the fetch, registers the wake a valtron consumer
/// registers, and proves the wake fires after the host timer.
///
/// HOW: replace `globalThis.fetch` with a JS function that returns a `Response`
/// over a `ReadableStream` fed by `setTimeout`, then yield to the host loop.
#[wasm_bindgen_test]
async fn lazy_sse_fetch_wakes_the_parked_consumer() {
    install_delayed_sse_fetch();

    let client = FetchHttpClient::new();
    let request = PreparedRequest {
        method: SimpleMethod::POST,
        url: Uri::parse("http://sse.mock/chat/completions").expect("uri"),
        headers: SimpleHeaders::new(),
        body: SendSafeBody::Bytes(b"{}".to_vec()),
        extensions: Extensions::new(),
        body_readiness: None,
    };
    let mut iter = client.send_sse(request).expect("send_sse");

    // The first poll starts the fetch and primes the promise waker.
    match iter.next() {
        Some(Stream::Pending(SseProgress::Connecting)) => {}
        other => panic!("expected Pending(Connecting), got {other:?}"),
    }
    // The fetch is in flight, so the next poll parks.
    assert!(
        matches!(iter.next(), Some(Stream::Wait)),
        "the fetch promise is still in flight"
    );

    // Register the wake a valtron consumer registers on `Wait`.
    let fired = Arc::new(AtomicBool::new(false));
    let signal = Arc::clone(&fired);
    let registered = iter.wake(Box::new(move || signal.store(true, Ordering::SeqCst)));
    assert_eq!(registered, WakeResult::Successful, "the fetch can wake");

    // Let the host event loop run the fetch and its body timers. The promise
    // wake must reach the registered callback; the test fails if it never does.
    // The bound keeps the test inside the host runner's timeout on a failure.
    for _ in 0..100 {
        if fired.load(Ordering::SeqCst) {
            break;
        }
        yield_host().await;
    }
    assert!(
        fired.load(Ordering::SeqCst),
        "the fetch promise must wake the parked consumer"
    );

    // Drain the body: the message and `[DONE]` arrive, then the stream ends.
    let mut next_events = 0usize;
    for step in 0..200 {
        match iter.next() {
            Some(Stream::Next(_)) => next_events += 1,
            Some(Stream::Wait | Stream::Pending(_) | Stream::Init | Stream::Ignore) => {
                yield_host().await;
            }
            Some(Stream::Delayed(_)) | Some(Stream::Spread(_)) => yield_host().await,
            None => break,
        }
        if step == 199 {
            panic!("sse: the body did not end after {next_events} events");
        }
    }
    restore_fetch();
    assert_eq!(
        next_events, 2,
        "the lazy SSE stream must deliver the message and [DONE]"
    );
}

async fn yield_now() {
    let promise = js_sys::Promise::new(&mut |resolve, _reject| {
        web_sys::window()
            .expect("window")
            .set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, 0)
            .expect("set_timeout");
    });
    let _ = wasm_bindgen_futures::JsFuture::from(promise).await;
}

/// A `ReadableStream` that enqueues one SSE event on its first `pull` and
/// errors the controller on the next.
fn stream_that_errors_after_one_event() -> web_sys::ReadableStream {
    use std::cell::Cell;
    use std::rc::Rc;

    let pulls = Rc::new(Cell::new(0u32));

    let pull = {
        let pulls = Rc::clone(&pulls);
        Closure::<dyn FnMut(JsValue)>::new(move |controller: JsValue| {
            let controller: web_sys::ReadableStreamDefaultController = controller.unchecked_into();
            let n = pulls.get();
            pulls.set(n + 1);
            if n == 0 {
                let chunk = js_sys::Uint8Array::from(&b"data: hello\n\n"[..]);
                controller
                    .enqueue_with_chunk(&chunk)
                    .expect("enqueue the event");
            } else {
                controller.error_with_e(&JsValue::from_str("synthetic SSE read error"));
            }
        })
    };

    let underlying = web_sys::UnderlyingSource::new();
    underlying.set_pull(pull.into_js_value().unchecked_ref::<js_sys::Function>());
    web_sys::ReadableStream::new_with_underlying_source(&underlying).expect("stream")
}

#[wasm_bindgen_test]
async fn sse_read_error_surfaces_failed_not_a_clean_end() {
    let mut events = WasmSseIterator::new(stream_that_errors_after_one_event());

    // First poll is the deferred `Connecting` progress.
    match events.next() {
        Some(Stream::Pending(SseProgress::Connecting)) => {}
        other => panic!("expected Pending(Connecting), got {other:?}"),
    }

    // Then the event, then Failed, then the end — yielding so the reader task
    // can push its chunk and record its error.
    let mut saw_event = false;
    let mut saw_failed = false;
    for _ in 0..2000 {
        match events.next() {
            Some(Stream::Pending(SseProgress::Failed(msg))) => {
                assert!(!msg.is_empty(), "the failure carries a message");
                saw_failed = true;
                break;
            }
            Some(Stream::Next(_)) => saw_event = true,
            // Wait, other pending states, and the Init/Ignore/Delayed/Spread
            // states all mean "keep polling after yielding to the JS loop".
            Some(_) => yield_now().await,
            None => panic!("the stream ended without surfacing the read error"),
        }
    }
    assert!(
        saw_event,
        "the consumer must get the event before the failure"
    );
    assert!(saw_failed, "the consumer must see Pending(Failed)");
    assert!(events.next().is_none(), "a failed stream ends");
}
