//! Bounded in-process typed Rust channel for the shared inspection handler.

use core::future::Future;
use core::pin::Pin;
use core::task::{Context, Poll, Waker};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use foundation_inspect::driver::{
    ActionReceipt, Capabilities, ControlTree, DriverError, InspectionSession, ObservationRequest,
    Scope, TargetedAction,
};
use foundation_inspect::shared::Snapshot;

use crate::inspection::{InspectionBackend, SharedInspectionHandler};

enum SendError {
    Full,
    Disconnected,
}

struct ChannelState<T> {
    queue: VecDeque<T>,
    capacity: usize,
    closed: bool,
    recv_waker: Option<Waker>,
}

struct BoundedSender<T> {
    state: Arc<Mutex<ChannelState<T>>>,
}

impl<T> BoundedSender<T> {
    fn try_send(&self, item: T) -> Result<(), SendError> {
        let mut guard = self
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if guard.closed {
            return Err(SendError::Disconnected);
        }
        if guard.capacity == 0 || guard.queue.len() >= guard.capacity {
            return Err(SendError::Full);
        }
        guard.queue.push_back(item);
        let waker = guard.recv_waker.take();
        drop(guard);
        if let Some(waker) = waker {
            waker.wake();
        }
        Ok(())
    }

    fn close(&self) {
        let mut guard = self
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        guard.closed = true;
        let waker = guard.recv_waker.take();
        drop(guard);
        if let Some(waker) = waker {
            waker.wake();
        }
    }
}

impl<T> Drop for BoundedSender<T> {
    fn drop(&mut self) {
        self.close();
    }
}

struct BoundedReceiver<T> {
    state: Arc<Mutex<ChannelState<T>>>,
}

impl<T> BoundedReceiver<T> {
    fn recv(&self) -> RecvFuture<'_, T> {
        RecvFuture { state: &self.state }
    }
}

impl<T> Drop for BoundedReceiver<T> {
    fn drop(&mut self) {
        let mut guard = self
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        guard.closed = true;
        guard.queue.clear();
    }
}

struct RecvFuture<'a, T> {
    state: &'a Arc<Mutex<ChannelState<T>>>,
}

impl<T> Future for RecvFuture<'_, T> {
    type Output = Option<T>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let mut guard = self
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(item) = guard.queue.pop_front() {
            return Poll::Ready(Some(item));
        }
        if guard.closed {
            return Poll::Ready(None);
        }
        guard.recv_waker = Some(cx.waker().clone());
        Poll::Pending
    }
}

fn bounded_channel<T>(capacity: usize) -> (BoundedSender<T>, BoundedReceiver<T>) {
    let state = Arc::new(Mutex::new(ChannelState {
        queue: VecDeque::with_capacity(capacity.min(64)),
        capacity,
        closed: false,
        recv_waker: None,
    }));
    (
        BoundedSender {
            state: Arc::clone(&state),
        },
        BoundedReceiver { state },
    )
}

struct OneshotState<T> {
    value: Option<T>,
    closed: bool,
    waker: Option<Waker>,
}

struct OneshotSender<T> {
    state: Arc<Mutex<OneshotState<T>>>,
    sent: bool,
}

impl<T> OneshotSender<T> {
    fn send(mut self, value: T) {
        let mut guard = self
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        guard.value = Some(value);
        guard.closed = true;
        self.sent = true;
        let waker = guard.waker.take();
        drop(guard);
        if let Some(waker) = waker {
            waker.wake();
        }
    }
}

impl<T> Drop for OneshotSender<T> {
    fn drop(&mut self) {
        if !self.sent {
            let mut guard = self
                .state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            guard.closed = true;
            let waker = guard.waker.take();
            drop(guard);
            if let Some(waker) = waker {
                waker.wake();
            }
        }
    }
}

struct OneshotReceiver<T> {
    state: Arc<Mutex<OneshotState<T>>>,
}

impl<T> Future for OneshotReceiver<T> {
    type Output = Option<T>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let mut guard = self
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(value) = guard.value.take() {
            return Poll::Ready(Some(value));
        }
        if guard.closed {
            return Poll::Ready(None);
        }
        guard.waker = Some(cx.waker().clone());
        Poll::Pending
    }
}

fn oneshot<T>() -> (OneshotSender<T>, OneshotReceiver<T>) {
    let state = Arc::new(Mutex::new(OneshotState {
        value: None,
        closed: false,
        waker: None,
    }));
    (
        OneshotSender {
            state: Arc::clone(&state),
            sent: false,
        },
        OneshotReceiver { state },
    )
}

enum DriverEnvelope {
    Capabilities {
        reply: OneshotSender<Result<Capabilities, DriverError>>,
    },
    Discover {
        scope: Scope,
        reply: OneshotSender<Result<ControlTree, DriverError>>,
    },
    Perform {
        action: TargetedAction,
        reply: OneshotSender<Result<ActionReceipt, DriverError>>,
    },
    Observe {
        request: ObservationRequest,
        reply: OneshotSender<Result<Snapshot, DriverError>>,
    },
    Close {
        reply: OneshotSender<Result<(), DriverError>>,
    },
}

/// Create one bounded in-process session client and its asynchronous handler runner.
#[must_use]
pub fn in_process_session<B: InspectionBackend>(
    handler: Arc<SharedInspectionHandler<B>>,
) -> (InProcessSession, InProcessSessionRunner<B>) {
    let capacity = handler.limits().max_queue_depth;
    let (sender, receiver) = bounded_channel(capacity);
    (
        InProcessSession { sender },
        InProcessSessionRunner { handler, receiver },
    )
}

/// In-process typed Rust session client backed by a bounded channel.
pub struct InProcessSession {
    sender: BoundedSender<DriverEnvelope>,
}

impl InProcessSession {
    fn enqueue(&self, envelope: DriverEnvelope) -> Result<(), DriverError> {
        self.sender.try_send(envelope).map_err(|error| match error {
            SendError::Full => DriverError::LimitExceeded,
            SendError::Disconnected => DriverError::Disconnected,
        })
    }
}

impl InspectionSession for InProcessSession {
    async fn capabilities(&self) -> Result<Capabilities, DriverError> {
        let (reply_tx, reply_rx) = oneshot();
        self.enqueue(DriverEnvelope::Capabilities { reply: reply_tx })?;
        reply_rx.await.unwrap_or(Err(DriverError::Disconnected))
    }

    async fn discover(&self, scope: Scope) -> Result<ControlTree, DriverError> {
        let (reply_tx, reply_rx) = oneshot();
        self.enqueue(DriverEnvelope::Discover {
            scope,
            reply: reply_tx,
        })?;
        reply_rx.await.unwrap_or(Err(DriverError::Disconnected))
    }

    async fn perform(&self, action: TargetedAction) -> Result<ActionReceipt, DriverError> {
        let (reply_tx, reply_rx) = oneshot();
        self.enqueue(DriverEnvelope::Perform {
            action,
            reply: reply_tx,
        })?;
        reply_rx.await.unwrap_or(Err(DriverError::Disconnected))
    }

    async fn observe(&self, request: ObservationRequest) -> Result<Snapshot, DriverError> {
        let (reply_tx, reply_rx) = oneshot();
        self.enqueue(DriverEnvelope::Observe {
            request,
            reply: reply_tx,
        })?;
        reply_rx.await.unwrap_or(Err(DriverError::Disconnected))
    }

    async fn close(self) -> Result<(), DriverError> {
        let (reply_tx, reply_rx) = oneshot();
        self.enqueue(DriverEnvelope::Close { reply: reply_tx })?;
        let result = reply_rx.await.unwrap_or(Err(DriverError::Disconnected));
        self.sender.close();
        result
    }
}

/// Asynchronous runner that serves one [`InProcessSession`] through [`SharedInspectionHandler`].
pub struct InProcessSessionRunner<B> {
    handler: Arc<SharedInspectionHandler<B>>,
    receiver: BoundedReceiver<DriverEnvelope>,
}

impl<B: InspectionBackend> InProcessSessionRunner<B> {
    /// Process queued requests until the session closes or the client disconnects.
    pub async fn run(self) {
        while let Some(envelope) = self.receiver.recv().await {
            match envelope {
                DriverEnvelope::Capabilities { reply } => {
                    reply.send(self.handler.capabilities().await);
                }
                DriverEnvelope::Discover { scope, reply } => {
                    reply.send(self.handler.discover(scope).await);
                }
                DriverEnvelope::Perform { action, reply } => {
                    reply.send(self.handler.perform(action).await);
                }
                DriverEnvelope::Observe { request, reply } => {
                    reply.send(self.handler.observe(request).await);
                }
                DriverEnvelope::Close { reply } => {
                    self.handler.disconnect().await;
                    reply.send(Ok(()));
                    break;
                }
            }
        }
        self.handler.disconnect().await;
    }
}
