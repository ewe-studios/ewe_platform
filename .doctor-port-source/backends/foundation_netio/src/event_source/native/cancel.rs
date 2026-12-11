//! Cancellation for a native server-sent event (SSE) consumer.
//!
//! WHY: dropping a native SSE consumer used to leave the spawned task and its
//! socket alive until the server ended the feed. The task kept reading a
//! connection that no one consumed, and the server kept writing (issue #1345).
//! The wasm reader already sets a cancel flag in its `Drop`.
//!
//! WHAT: [`SseCancellation`] is the shared guard. It holds the cancel flag, the
//! connected socket slot, and the wrapper types that keep the guard alive for
//! as long as the consumer iterator or stream.
//!
//! HOW: the task records its connection in the slot when it connects and checks
//! the flag on every poll. On drop, the guard sets the flag and shuts the socket
//! down; the parked read then ends and the task closes the connection.

use std::pin::Pin;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll};

use foundation_core::valtron::{SendWakeCallback, WakeCallback, WakeResult, WakeableStream};
use futures_core::Stream;

use crate::http::HttpClientConnection;

/// Shared cancellation state for one SSE consumer.
pub(crate) struct SseCancellation {
    cancelled: Arc<AtomicBool>,
    connection: Arc<Mutex<Option<HttpClientConnection>>>,
}

impl SseCancellation {
    pub(crate) fn new() -> Self {
        Self {
            cancelled: Arc::new(AtomicBool::new(false)),
            connection: Arc::new(Mutex::new(None)),
        }
    }

    pub(crate) fn token(&self) -> Arc<AtomicBool> {
        Arc::clone(&self.cancelled)
    }

    pub(crate) fn connection_slot(&self) -> Arc<Mutex<Option<HttpClientConnection>>> {
        Arc::clone(&self.connection)
    }
}

impl Drop for SseCancellation {
    fn drop(&mut self) {
        self.cancelled.store(true, Ordering::SeqCst);
        let connection = self
            .connection
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .take();
        if let Some(connection) = connection {
            let _ = connection.shutdown(std::net::Shutdown::Both);
        }
    }
}

/// An SSE iterator that owns its cancellation guard.
pub(crate) struct GuardedSseIterator<I> {
    inner: I,
    _cancel: SseCancellation,
}

impl<I> GuardedSseIterator<I> {
    pub(crate) fn new(inner: I, cancel: SseCancellation) -> Self {
        Self {
            inner,
            _cancel: cancel,
        }
    }
}

impl<I: Iterator> Iterator for GuardedSseIterator<I> {
    type Item = I::Item;

    fn next(&mut self) -> Option<Self::Item> {
        self.inner.next()
    }
}

impl<I> WakeableStream for GuardedSseIterator<I>
where
    I: WakeableStream,
    I::D: Send + 'static,
    I::P: Send + 'static,
{
    fn wake(&mut self, cb: WakeCallback) -> WakeResult {
        self.inner.wake(cb)
    }

    fn wake_send(&mut self, cb: SendWakeCallback) -> WakeResult {
        self.inner.wake_send(cb)
    }

    fn drives_its_producer(&self) -> bool {
        self.inner.drives_its_producer()
    }

    fn can_make_progress(&self) -> bool {
        self.inner.can_make_progress()
    }

    fn announce(&mut self) {
        self.inner.announce();
    }
}

/// An SSE stream that owns its cancellation guard.
pub(crate) struct GuardedSseStream<S> {
    inner: Pin<Box<S>>,
    _cancel: SseCancellation,
}

impl<S> GuardedSseStream<S> {
    pub(crate) fn new(inner: S, cancel: SseCancellation) -> Self {
        Self {
            inner: Box::pin(inner),
            _cancel: cancel,
        }
    }
}

impl<S: Stream> Stream for GuardedSseStream<S> {
    type Item = S::Item;

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let this = self.get_mut();
        this.inner.as_mut().poll_next(cx)
    }
}
