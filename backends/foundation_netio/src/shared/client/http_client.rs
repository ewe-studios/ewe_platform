//! Cross-platform HTTP client trait.
//!
//! WHY: AI providers and other HTTP consumers need a single interface that works
//! on both native (TCP sockets) and wasm32 (browser `fetch` / CF Workers).
//! By coding against `dyn HttpClient`, callers become platform-agnostic.
//!
//! WHAT: Defines the `HttpClient` trait with four methods:
//! - `send_async()` — returns a future (async callers `.await` it)
//! - `send_sse_async()` — returns a future stream (async callers `.next().await`)
//! - `send()` — returns a result directly (sync callers)
//! - `send_sse()` — returns a sync iterator (sync callers `for item in iter`)
//!
//! HOW: Trait is `#[async_trait]` and object-safe (`Arc<dyn HttpClient>`).
//! Native sync methods call `NativeHttpClient` directly.
//! Native async methods use `ClientRequest::send_async()` and `into_future_stream()`.
//! Wasm async methods use `fetch()`. Wasm sync wraps async via `block_on_collect()`.

use std::pin::Pin;

use foundation_core::valtron::{Stream, WakeableStream};

use super::request::PreparedRequest;
use super::request_task::HttpExchangeClientTask;
use crate::event_source::ParseResult;
use crate::shared::http::{HttpClientError, SendSafeBody, SimpleResponse};

/// Progress indicator for SSE streams.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SseProgress {
    Connecting,
    Reading,
    Reconnecting,
    /// A deterministic failure surfaced in-band, before the iterator ends.
    ///
    /// On wasm, `send_sse` is lazy and can no longer carry the error on its
    /// `Result`, so a fetch failure is emitted as this variant. On native, a
    /// status other than `200 OK` or an exceeded frame or body cap is emitted
    /// here instead of ending the stream silently. Carries the message; the
    /// model layer maps it to `ModelState::Error`. Dropping the `Copy` derive
    /// is inherent — `String` is not `Copy`.
    Failed(String),
}

/// Boxed sync iterator yielding SSE events — for sync callers.
///
/// It is a [`WakeableStream`] so a consumer that sees `Stream::Wait` (no event
/// yet, e.g. the wasm fetch still in flight) can register a readiness callback
/// and park — a valtron task returns `TaskStatus::Depends` on it — instead of
/// re-polling. Streams that cannot signal readiness keep the default `wake`
/// (`WakeResult::NotSupported`) and the consumer falls back to re-polling.
pub type BoxedSseIterator = Box<
    dyn WakeableStream<D = ParseResult, P = SseProgress, Item = Stream<ParseResult, SseProgress>>
        + Send,
>;

/// Boxed async stream yielding SSE events — for async callers.
pub type BoxedSseFutureStream =
    Pin<Box<dyn futures_core::Stream<Item = Stream<ParseResult, SseProgress>> + Send>>;

/// Platform-agnostic HTTP client with both async and sync surfaces.
///
/// Async methods return async types (futures, future streams).
/// Sync methods return sync types (results, iterators).
/// Each platform implements both properly — no lazy delegation.
///
/// Store as `Arc<dyn HttpClient>` for dynamic dispatch.
#[async_trait::async_trait]
pub trait HttpClient: Send + Sync {
    /// Send an HTTP request asynchronously.
    async fn send_async(
        &self,
        req: PreparedRequest,
    ) -> Result<SimpleResponse<SendSafeBody>, HttpClientError>;

    /// Send an SSE request asynchronously — returns a future stream.
    async fn send_sse_async(
        &self,
        req: PreparedRequest,
    ) -> Result<BoxedSseFutureStream, HttpClientError>;

    /// Send an HTTP request synchronously.
    ///
    /// # Errors
    ///
    /// Returns [`HttpClientError`] if the request fails.
    fn send(&self, req: PreparedRequest) -> Result<SimpleResponse<SendSafeBody>, HttpClientError>;

    /// Send an SSE request synchronously — returns a sync iterator.
    ///
    /// # Errors
    ///
    /// Returns [`HttpClientError`] if the request fails.
    fn send_sse(&self, req: PreparedRequest) -> Result<BoxedSseIterator, HttpClientError>;

    fn open_exchange(&self, req: PreparedRequest) -> HttpExchangeClientTask;

    /// Open an exchange that the caller can cancel.
    ///
    /// Dropping or cancelling the guard closes the exchange socket, so a task
    /// that is parked on a response read stops at its next poll. The default
    /// implementation ignores the guard; the native client supports it.
    #[cfg(all(feature = "multi", not(target_family = "wasm")))]
    fn open_exchange_with_cancel(
        &self,
        req: PreparedRequest,
        cancel: &crate::http::ExchangeCancellation,
    ) -> HttpExchangeClientTask {
        let _ = cancel;
        self.open_exchange(req)
    }
}
