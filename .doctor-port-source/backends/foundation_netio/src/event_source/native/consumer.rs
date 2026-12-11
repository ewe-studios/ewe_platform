//! Simplified consumer-facing API for Server-Sent Events.
//!
//! WHY: Most users want to consume SSE streams without dealing with `TaskIterator`
//! mechanics. This module provides simple iterator-based APIs that hide the
//! underlying executor complexity while still exposing state information.
//!
//! WHAT: Provides `SseStream` - a simple iterator wrapper around `EventSourceTask`
//! that yields `Result<SseEvent, EventSourceError>` where `SseEvent` indicates
//! whether to process an event or skip (pending/delayed).
//!
//! HOW: Uses `execute_stream()` internally and maps Stream states to user-visible
//! variants.

use crate::event_source::{
    Event, EventSourceError, EventSourceProgress, EventSourceTask, ParseResult,
    ReconnectingEventSourceTask, ReconnectingProgress,
};
use crate::http::HttpConnectionPool;
use crate::shared::client::DnsResolver;
use foundation_core::valtron::{execute, DrivenStreamIterator, Stream};
use std::sync::Arc;

/// SSE event wrapper that indicates whether to process or skip.
///
/// WHY: Users need to know when the stream is still working vs. when an actual
/// event is available. This allows them to decide how to handle pending/delayed states.
///
/// WHAT: Enum with `Event` variant containing the actual event and `Skip` variant
/// for pending/delayed states.
#[derive(Debug, Clone)]
pub enum SseStreamEvent {
    /// An actual SSE event is available.
    Event(Event),
    /// Stream is still working, no event yet. User should call `next()` again.
    Skip,
}

impl From<ParseResult> for SseStreamEvent {
    fn from(result: ParseResult) -> Self {
        Self::Event(result.event)
    }
}

/// A simplified SSE event stream consumer.
///
/// WHY: Users want to consume SSE events without understanding `TaskIterator` internals.
///
/// WHAT: Wraps the executor's stream iterator and presents a simple iterator interface
/// that yields `SseEvent` to indicate when events are available vs. when to skip.
///
/// # Examples
///
/// ```no_run
/// use foundation_netio::event_source::SseStream;
/// use foundation_netio::shared::client::SystemDnsResolver;
///
/// // Connect to a server-sent events endpoint.
/// let _stream =
///     SseStream::connect(SystemDnsResolver, "https://api.example.com/events").unwrap();
/// ```
pub struct SseStream<R: DnsResolver + Send + 'static> {
    inner: DrivenStreamIterator<EventSourceTask<R>>,
    /// Dropping the consumer shuts the socket down (issue #1345).
    _cancel: crate::event_source::native::cancel::SseCancellation,
}

impl<R: DnsResolver + Send + 'static> SseStream<R> {
    /// Connect to an SSE endpoint and create a stream.
    ///
    /// # Errors
    ///
    /// Returns `EventSourceError` if:
    /// - URL is invalid
    /// - Executor fails to schedule the task
    pub fn connect(resolver: R, url: impl Into<String>) -> Result<Self, EventSourceError> {
        let cancel = crate::event_source::native::cancel::SseCancellation::new();
        let task = EventSourceTask::connect(resolver, url)?
            .with_cancel(cancel.token(), cancel.connection_slot());
        let inner = execute(task, None)
            .map_err(|e| EventSourceError::Http(format!("Executor error: {e}")))?;
        Ok(Self {
            inner,
            _cancel: cancel,
        })
    }

    /// Connect using an existing connection pool.
    ///
    /// WHY: Allows connection pooling across multiple SSE connections.
    ///
    /// # Errors
    ///
    /// Returns `EventSourceError` if:
    /// - URL is invalid
    /// - Executor fails to schedule the task
    pub fn with_pool(
        url: impl Into<String>,
        pool: Arc<HttpConnectionPool<R>>,
    ) -> Result<Self, EventSourceError> {
        let cancel = crate::event_source::native::cancel::SseCancellation::new();
        let task = EventSourceTask::connect_with_pool(url, pool)?
            .with_cancel(cancel.token(), cancel.connection_slot());
        let inner = execute(task, None)
            .map_err(|e| EventSourceError::Http(format!("Executor error: {e}")))?;
        Ok(Self {
            inner,
            _cancel: cancel,
        })
    }
}

impl<R: DnsResolver + Send + 'static> Iterator for SseStream<R> {
    type Item = Result<SseStreamEvent, EventSourceError>;

    fn next(&mut self) -> Option<Self::Item> {
        match self.inner.next() {
            Some(Stream::Next(parse_result)) => Some(Ok(SseStreamEvent::Event(parse_result.event))),
            // A deterministic failure must reach the caller: skipping it would
            // present a rate limit or an exceeded cap as a clean end of stream.
            Some(Stream::Pending(EventSourceProgress::Failed(failure))) => {
                Some(Err(EventSourceError::Http(failure.to_string())))
            }
            Some(
                Stream::Pending(_)
                | Stream::Delayed(_)
                | Stream::Init
                | Stream::Ignore
                | Stream::Wait
                | Stream::Spread(_),
            ) => Some(Ok(SseStreamEvent::Skip)),
            None => None,
        }
    }
}

/// Reconnecting SSE stream with automatic reconnection support.
///
/// WHY: Production SSE connections can drop. Automatic reconnection with
/// Last-Event-ID tracking is required for reliable event consumption.
///
/// WHAT: Wraps `ReconnectingEventSourceTask` with simplified iterator interface
/// that yields `SseEvent` to indicate event availability.
pub struct ReconnectingSseStream<R: DnsResolver + Clone + Send + 'static> {
    inner: DrivenStreamIterator<ReconnectingEventSourceTask<R>>,
    /// Dropping the consumer shuts the socket down (issue #1345).
    _cancel: crate::event_source::native::cancel::SseCancellation,
}

impl<R: DnsResolver + Clone + Send + 'static> ReconnectingSseStream<R> {
    /// Connect to an SSE endpoint with automatic reconnection.
    ///
    /// # Errors
    ///
    /// Returns `EventSourceError` if:
    /// - URL is invalid
    /// - Executor fails to schedule the task
    pub fn connect(resolver: R, url: impl Into<String>) -> Result<Self, EventSourceError> {
        let cancel = crate::event_source::native::cancel::SseCancellation::new();
        let task = ReconnectingEventSourceTask::connect(resolver, url)?
            .with_cancel(cancel.token(), cancel.connection_slot());
        let inner = execute(task, None)
            .map_err(|e| EventSourceError::Http(format!("Executor error: {e}")))?;
        Ok(Self {
            inner,
            _cancel: cancel,
        })
    }
}

impl<R: DnsResolver + Clone + Send + 'static> Iterator for ReconnectingSseStream<R> {
    type Item = Result<SseStreamEvent, EventSourceError>;

    fn next(&mut self) -> Option<Self::Item> {
        match self.inner.next() {
            Some(Stream::Next(parse_result)) => Some(Ok(SseStreamEvent::Event(parse_result.event))),
            // A deterministic failure must reach the caller: skipping it would
            // present a rate limit or an exceeded cap as a clean end of stream.
            Some(Stream::Pending(ReconnectingProgress::Failed(failure))) => {
                Some(Err(EventSourceError::Http(failure.to_string())))
            }
            Some(
                Stream::Pending(_)
                | Stream::Delayed(_)
                | Stream::Init
                | Stream::Ignore
                | Stream::Wait
                | Stream::Spread(_),
            ) => Some(Ok(SseStreamEvent::Skip)),
            None => None,
        }
    }
}
