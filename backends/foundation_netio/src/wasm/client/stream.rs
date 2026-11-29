//! Wasm response byte streams.
//!
//! WHY: On wasm32 an HTTP response body is a JS `ReadableStream`. The ordinary
//! `send_async` path and the server-sent event (SSE) path both need its bytes,
//! and neither may hold the whole body in memory (root rule 4).
//!
//! WHAT: [`WasmByteStream`] reads a JS `ReadableStream` one chunk at a time and
//! yields `Data::Bytes`, `Data::Retry` and errors. [`WasmSseIterator`] parses
//! the same reader into SSE events.
//!
//! HOW: One read loop owns the `ReadableStreamDefaultReader` and pushes each
//! `Uint8Array` into a `ConcurrentQueue`. The loop is polled inline by the
//! iterator, so its `read()` promise wakes the parked consumer through a
//! `WakeRegistry` (issues #1327 and #1342). The queue is bounded by a chunk
//! count. The loop counts the bytes it hands out and stops at the configured
//! body limit. Dropping the stream cancels the reader and closes the queue.

use core::task::Poll;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use concurrent_queue::ConcurrentQueue;
use foundation_core::extensions::result_ext::BoxedError;
use foundation_core::io::readers::Data;
use foundation_core::valtron::{Stream, WakeCallback, WakeRegistry, WakeResult, WakeableStream};
use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;

use super::host_future::InlineHostFuture;
use crate::event_source::ParseResult;
use crate::shared::client::body_reader::ReadWakeSource;
use crate::shared::client::http_client::SseProgress;
use crate::shared::client::queue_reader::{QueueReader, QueueSseEvents};
use crate::shared::http::HttpClientError;

/// The shared state of one response stream.
///
/// The host reader lives in [`Self::reader`] so the inline read loop and
/// `Drop` can both reach it. Every other field is a `Send + Sync` `Arc`; wasm32
/// runs on one thread, so the `Rc` is safe.
struct BodyState {
    queue: Arc<ConcurrentQueue<Vec<u8>>>,
    done: Arc<AtomicBool>,
    error: Arc<Mutex<Option<String>>>,
    cancelled: Arc<AtomicBool>,
    /// Fires on each push, on an error and at the end, so an async consumer
    /// that parks is polled again.
    wake: Arc<WakeRegistry>,
    /// The JavaScript reader, shared with the read loop.
    reader: SharedReader,
}

/// A host `ReadableStreamDefaultReader` shared by the read loop and its owner.
type SharedReader = Rc<RefCell<Option<web_sys::ReadableStreamDefaultReader>>>;

impl BodyState {
    fn new() -> Self {
        Self {
            queue: Arc::new(ConcurrentQueue::unbounded()),
            done: Arc::new(AtomicBool::new(false)),
            error: Arc::new(Mutex::new(None)),
            cancelled: Arc::new(AtomicBool::new(false)),
            wake: Arc::new(WakeRegistry::new()),
            reader: Rc::new(RefCell::new(None)),
        }
    }

    /// Build the inline read loop for `body`.
    ///
    /// The reader is created now, so `Drop` can cancel it even when the loop is
    /// never polled.
    fn start(
        &self,
        body: &web_sys::ReadableStream,
        chunks: usize,
        max: Option<usize>,
    ) -> InlineHostFuture<()> {
        let handle = body
            .get_reader()
            .unchecked_into::<web_sys::ReadableStreamDefaultReader>();
        *self.reader.borrow_mut() = Some(handle);
        // The promise wake fires the same registry the consumer parks on, so a
        // settled read is never lost.
        InlineHostFuture::with_wake(
            read_stream(
                Rc::clone(&self.reader),
                Arc::clone(&self.queue),
                Arc::clone(&self.done),
                Arc::clone(&self.error),
                Arc::clone(&self.cancelled),
                Arc::clone(&self.wake),
                chunks.max(1),
                max,
            ),
            Arc::clone(&self.wake),
        )
    }

    /// Cancel the transfer: release the JavaScript reader, close the queue and
    /// wake a parked consumer.
    fn cancel(&self) {
        self.cancelled.store(true, Ordering::Release);
        if let Some(reader) = self.reader.borrow_mut().take() {
            // The promise is not awaited here. Handle its rejection: a stream
            // that already errored rejects `cancel()`, and an unhandled
            // rejection stops a Deno host. The closure is small and one per
            // dropped body; the JS promise owns it until it settles.
            let on_reject: Closure<dyn FnMut(JsValue)> = Closure::new(|_reason| {});
            let _ = reader.cancel().catch(&on_reject);
            on_reject.forget();
        }
        self.queue.close();
        self.wake.fire();
    }
}

/// The bytes of one wasm response, read one chunk at a time.
///
/// The read loop is polled inline, so its `reader.read()` promise wakes the
/// consumer that parked on this iterator (issue #1342). The unsafe impls keep
/// the old `Send + Sync` contract; wasm32 runs on one thread.
pub struct WasmByteStream {
    state: BodyState,
    /// The read loop, polled inline. `None` once it ends.
    reader_future: Option<InlineHostFuture<()>>,
}

// SAFETY: wasm32 is single-threaded. `BodyState` holds a `WakeRegistry` of
// non-`Send` callbacks and an `Rc` reader; every field is only touched on the
// one thread.
unsafe impl Send for WasmByteStream {}
unsafe impl Sync for WasmByteStream {}

impl WasmByteStream {
    /// Read `stream`, with at most `chunks` queued ahead of the consumer, and
    /// stop after `max` bytes.
    ///
    /// `chunks` is the configured read-ahead bound (`body_queue_chunks`). A
    /// browser chunk is 16 KiB to 64 KiB, so 16 chunks hold 256 KiB to 1 MiB.
    /// `max` is the configured body limit; `None` means no limit.
    #[must_use]
    pub fn new(stream: web_sys::ReadableStream, chunks: usize, max: Option<usize>) -> Self {
        let state = BodyState::new();
        let reader_future = state.start(&stream, chunks, max);
        Self {
            state,
            reader_future: Some(reader_future),
        }
    }

    /// Register a one-shot readiness callback.
    ///
    /// It fires on the next push, error or end. The method registers first and
    /// then checks the queue, so a chunk that arrived before the call is not
    /// missed. It always returns [`WakeResult::Successful`].
    pub fn register_wake(&self, callback: WakeCallback) -> WakeResult {
        if let Some(future) = &self.reader_future {
            // The future shares this state's registry, and it fires at once
            // when the read promise already settled.
            future.register(callback);
        } else {
            self.state.wake.register(callback);
        }
        let has_error = self.state.error.lock().is_ok_and(|slot| slot.is_some());
        if has_error || !self.state.queue.is_empty() || self.state.done.load(Ordering::Acquire) {
            self.state.wake.fire();
        }
        WakeResult::Successful
    }

    /// A readiness source for an async consumer of these bytes.
    ///
    /// The source registers the calling waker on the shared read registry. The
    /// read loop fires that registry when a chunk, an error or the end arrives,
    /// so `AsyncSendSafeBody` parks instead of self-waking (issue #1357).
    ///
    /// The method registers first and then checks the queue and the settled
    /// flag, so a chunk or promise that arrived before the call is not missed.
    #[must_use]
    pub fn read_wake_source(&self) -> ReadWakeSource {
        let wake = foundation_compact::SendWrapper::new(Arc::clone(&self.state.wake));
        let queue = Arc::clone(&self.state.queue);
        let done = Arc::clone(&self.state.done);
        let error = Arc::clone(&self.state.error);
        let settled = self
            .reader_future
            .as_ref()
            .map(InlineHostFuture::settled_flag);
        Arc::new(move |waker: &core::task::Waker| {
            let waker = waker.clone();
            wake.register(Box::new(move || waker.wake_by_ref()));
            let has_error = error.lock().is_ok_and(|slot| slot.is_some());
            if has_error
                || !queue.is_empty()
                || done.load(Ordering::Acquire)
                || settled
                    .as_ref()
                    .is_some_and(|flag| flag.load(core::sync::atomic::Ordering::SeqCst))
            {
                wake.fire();
            }
            true
        })
    }

    /// The same bytes as a `std::io::Read`, for the server-sent event parser.
    #[must_use]
    pub fn reader(&self) -> QueueReader {
        QueueReader::new(self.state.queue.clone(), self.state.done.clone())
    }

    /// The number of chunks waiting for the consumer.
    ///
    /// This is a test hook: a test proves that the read-ahead stays at or below
    /// `body_queue_chunks`. It is not part of the stable API.
    #[doc(hidden)]
    #[must_use]
    pub fn buffered_chunks(&self) -> usize {
        self.state.queue.len()
    }
}

impl Iterator for WasmByteStream {
    type Item = Result<Data, BoxedError>;

    fn next(&mut self) -> Option<Self::Item> {
        // Advance the read loop to its next await so it can push chunks. The
        // promise it parks on wakes the consumer through the shared registry.
        let reader_finished = self
            .reader_future
            .as_mut()
            .is_some_and(|reader| matches!(reader.poll(), Poll::Ready(())));
        if reader_finished {
            self.reader_future = None;
        }
        if let Ok(bytes) = self.state.queue.pop() {
            return Some(Ok(Data::Bytes(bytes)));
        }
        // A read error or an over-limit body that the reader recorded. It
        // surfaces once the queued chunks are drained.
        if let Ok(mut slot) = self.state.error.lock() {
            if let Some(message) = slot.take() {
                return Some(Err(Box::new(HttpClientError::Reason(message))));
            }
        }
        if self.state.done.load(Ordering::Acquire) {
            None
        } else {
            Some(Ok(Data::Retry))
        }
    }
}

impl Drop for WasmByteStream {
    fn drop(&mut self) {
        self.state.cancel();
    }
}

/// The inline read loop of one response body.
///
/// Each chunk is a `Uint8Array` pushed as `Vec<u8>`. The loop stops after
/// `chunks` queued chunks until the consumer takes one, so a slow consumer does
/// not grow memory. It stops at `max` bytes and records an error that names the
/// limit. When the stream ends, `done` is set. A JavaScript read error is
/// recorded in `error` too, so the consumer surfaces a failure instead of a
/// clean end. Every readiness edge (a push or a transition to closed) fires
/// `wake`.
#[expect(
    clippy::too_many_arguments,
    reason = "one read loop over the shared body state"
)]
async fn read_stream(
    reader: SharedReader,
    queue: Arc<ConcurrentQueue<Vec<u8>>>,
    done: Arc<AtomicBool>,
    error: Arc<Mutex<Option<String>>>,
    cancelled: Arc<AtomicBool>,
    wake: Arc<WakeRegistry>,
    chunks: usize,
    max: Option<usize>,
) {
    let mut total = 0usize;
    loop {
        if cancelled.load(Ordering::Acquire) {
            cancel_reader(&reader).await;
            break;
        }

        // Wait for room before reading the next chunk, so at most `chunks`
        // chunks are held ahead of the consumer.
        while queue.len() >= chunks && !cancelled.load(Ordering::Acquire) {
            yield_to_event_loop().await;
        }
        if cancelled.load(Ordering::Acquire) {
            cancel_reader(&reader).await;
            break;
        }

        let Some(promise) = read_promise(&reader) else {
            // `Drop` took the reader: the transfer is cancelled.
            break;
        };
        let result = match JsFuture::from(promise).await {
            Ok(val) => val,
            Err(e) => {
                set_error(&error, format!("ReadableStream read error: {e:?}"));
                break;
            }
        };

        let done_flag = js_sys::Reflect::get(&result, &JsValue::from_str("done"))
            .ok()
            .and_then(|v| v.as_bool())
            .unwrap_or(true);

        if done_flag {
            break;
        }

        if let Ok(value) = js_sys::Reflect::get(&result, &JsValue::from_str("value")) {
            let array = js_sys::Uint8Array::new(&value);
            let bytes = array.to_vec();
            if bytes.is_empty() {
                continue;
            }
            if let Some(limit) = max {
                // The limit counts the bytes handed to the caller. A chunk that
                // would pass it is refused, so the caller never sees more than
                // `limit` bytes.
                if total.saturating_add(bytes.len()) > limit {
                    set_error(
                        &error,
                        format!("response body exceeds max_body_size of {limit} bytes"),
                    );
                    // Release the connection: no more bytes are wanted.
                    cancel_reader(&reader).await;
                    break;
                }
            }
            total = total.saturating_add(bytes.len());
            tracing::trace!("response chunk: {} bytes", bytes.len());
            if queue.push(bytes).is_err() {
                // The consumer dropped the stream and closed the queue. Cancel
                // the JavaScript reader too, so the source stops producing.
                cancel_reader(&reader).await;
                break;
            }
            wake.fire();
        }
    }

    done.store(true, Ordering::Release);
    queue.close();
    wake.fire();
}

/// The pending `read()` promise of the shared reader, or `None` when `Drop` has
/// taken the reader.
fn read_promise(reader: &SharedReader) -> Option<js_sys::Promise> {
    reader
        .borrow()
        .as_ref()
        .map(web_sys::ReadableStreamDefaultReader::read)
}

/// Cancel the shared reader. A missing reader resolves at once.
async fn cancel_reader(reader: &SharedReader) {
    let promise = reader.borrow().as_ref().map_or_else(
        || js_sys::Promise::resolve(&JsValue::UNDEFINED),
        web_sys::ReadableStreamDefaultReader::cancel,
    );
    let _ = JsFuture::from(promise).await;
}

fn set_error(slot: &Arc<Mutex<Option<String>>>, message: String) {
    tracing::error!("{message}");
    if let Ok(mut guard) = slot.lock() {
        *guard = Some(message);
    }
}

/// Yield to the JavaScript event loop, so the reader task and the consumer make
/// progress on the single wasm thread.
///
/// The macrotask queue is the right level: a microtask yield alone can starve
/// the timer and network callbacks that produce the next chunk. `setTimeout`
/// exists in a browser, a Worker and Deno.
async fn yield_to_event_loop() {
    let global = js_sys::global();
    let set_timeout = js_sys::Reflect::get(&global, &JsValue::from_str("setTimeout"))
        .ok()
        .and_then(|value| value.dyn_ref::<js_sys::Function>().cloned());
    if let Some(set_timeout) = set_timeout {
        let promise = js_sys::Promise::new(&mut |resolve, _reject| {
            let _ = set_timeout.call2(&global, &resolve, &JsValue::from_f64(0.0));
        });
        let _ = JsFuture::from(promise).await;
        return;
    }
    // No timer: a microtask yield is the only option left.
    let promise = js_sys::Promise::resolve(&JsValue::UNDEFINED);
    let _ = JsFuture::from(promise).await;
}

/// Iterator that yields `Stream<ParseResult, SseProgress>` from a wasm
/// `ReadableStream`.
///
/// WHY: AI providers expect SSE events as `Iterator<Item = Stream<
/// ParseResult, SseProgress>>`. On wasm the raw bytes come from a JS
/// `ReadableStream`.
///
/// WHAT: Wraps a shared queue → `QueueReader` → `SseParser` pipeline.
/// Maps parser output into valtron `Stream` variants.
///
/// HOW: The body read loop is polled inline ([`InlineHostFuture`]), so its
/// `reader.read()` promise wakes the consumer that parked on this iterator
/// (issue #1327). The loop keeps the same chunk bound, body limit and cancel
/// behaviour as the ordinary body path.
pub struct WasmSseIterator {
    events: QueueSseEvents,
    state: BodyState,
    /// The body read loop, polled inline. `None` once it ends.
    reader_future: Option<InlineHostFuture<()>>,
    started: bool,
}

impl WasmSseIterator {
    /// Events from `body`, with the default client bounds.
    #[must_use]
    pub fn new(body: web_sys::ReadableStream) -> Self {
        let config = crate::shared::client::ClientConfig::default();
        Self::new_with_limits(body, config.body_queue_chunks, config.max_body_size)
    }

    /// Events from `body`, with the given read-ahead bound and byte limit.
    #[must_use]
    pub fn new_with_limits(
        body: web_sys::ReadableStream,
        chunks: usize,
        max_body_size: Option<u64>,
    ) -> Self {
        let state = BodyState::new();
        let reader_future = state.start(&body, chunks, usize_limit(max_body_size));
        let events = QueueSseEvents::new_with_error(
            Arc::clone(&state.queue),
            Arc::clone(&state.done),
            Arc::clone(&state.error),
            Arc::clone(&state.wake),
        );
        Self {
            events,
            state,
            reader_future: Some(reader_future),
            started: false,
        }
    }
}

// SAFETY: wasm32 is single-threaded; the `!Send` read future and the
// `WakeRegistry` callbacks are only ever touched from that one thread.
unsafe impl Send for WasmSseIterator {}

impl Drop for WasmSseIterator {
    fn drop(&mut self) {
        self.state.cancel();
    }
}

impl WakeableStream for WasmSseIterator {
    /// `next()` polls the body read loop, so a `Wait` means the read promise is
    /// still in flight and the async consumer must re-drive within its budget
    /// before it parks on the wake.
    fn drives_its_producer(&self) -> bool {
        true
    }

    /// A re-poll advances the read loop only when its promise settled; the
    /// budget in the parking adapter bounds the re-polls.
    fn can_make_progress(&self) -> bool {
        true
    }

    fn wake(&mut self, cb: WakeCallback) -> WakeResult {
        self.events.wake(cb);
        // The read promise shares this state's registry. If it settled before
        // the registration, fire the registry now so the wake is not lost.
        if self
            .reader_future
            .as_ref()
            .is_some_and(InlineHostFuture::is_settled)
        {
            self.state.wake.fire();
        }
        WakeResult::Successful
    }
}

impl Iterator for WasmSseIterator {
    type Item = Stream<ParseResult, SseProgress>;

    fn next(&mut self) -> Option<Self::Item> {
        if !self.started {
            self.started = true;
            return Some(Stream::Pending(SseProgress::Connecting));
        }
        // Advance the body reader to its next await so it can push chunks. The
        // promise it parks on wakes the consumer through the shared registry.
        let reader_finished = self
            .reader_future
            .as_mut()
            .is_some_and(|reader| matches!(reader.poll(), Poll::Ready(())));
        if reader_finished {
            self.reader_future = None;
        }
        // Parsing, parking and failing (a malformed feed ends the stream with
        // `Pending(Failed)` then `None`) live in `QueueSseEvents`.
        self.events.next()
    }
}

/// Convert the configured `u64` limit to the `usize` the reader counts in.
pub(crate) fn usize_limit(max: Option<u64>) -> Option<usize> {
    max.map(|value| usize::try_from(value).unwrap_or(usize::MAX))
}
