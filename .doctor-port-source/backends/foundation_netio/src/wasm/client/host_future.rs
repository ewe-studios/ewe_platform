//! A host future polled inline by a synchronous wasm iterator.
//!
//! WHY: a JavaScript promise settles on the host event loop, which calls the
//! `Waker` it was polled with. A future started with `spawn_local` owns that
//! waker, so the promise wake stops at the detached task and never reaches the
//! valtron task that parked on the iterator (issues #1301 and #1327). Polling
//! the future here keeps the promise's waker in the iterator, and its
//! [`WakeRegistry`] holds the wake callback the parked valtron task registered.
//!
//! WHAT: [`InlineHostFuture`] advances one `!Send` future with a
//! registry-backed [`Waker`]; [`InlineHostFuture::register`] adds a valtron wake
//! callback and fires it at once when the promise already settled.
//!
//! HOW: [`RegistryWake`] stores a "settled" flag and fires the shared registry.
//! The iterator polls the future in its `next()`, so the promise runs only when
//! the consumer asks for data.

use core::pin::Pin;
use core::task::{Context, Poll, Waker};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use foundation_compact::SendWrapper;
use foundation_core::valtron::{WakeCallback, WakeRegistry};

/// A `Waker` that fires a [`WakeRegistry`] when a host promise settles.
///
/// The registry holds non-`Send` callbacks (valtron's single-threaded wake
/// path). `SendWrapper` makes the shared handle satisfy `Waker::from`; wasm32
/// runs on one thread, so every use stays local.
pub(crate) struct RegistryWake {
    registry: SendWrapper<Arc<WakeRegistry>>,
    /// Whether the promise settled since the last poll.
    ready: Arc<AtomicBool>,
}

impl std::task::Wake for RegistryWake {
    fn wake(self: Arc<Self>) {
        self.wake_by_ref();
    }

    fn wake_by_ref(self: &Arc<Self>) {
        // A `register` that runs after this wake sees the flag and fires the
        // registry itself, so a late registration never loses the wake.
        self.ready.store(true, Ordering::SeqCst);
        self.registry.fire();
    }
}

/// One host future polled inline by a synchronous iterator.
pub(crate) struct InlineHostFuture<T> {
    future: Option<Pin<Box<dyn core::future::Future<Output = T>>>>,
    ready: Arc<AtomicBool>,
    wake: Arc<WakeRegistry>,
    waker: Waker,
}

impl<T> InlineHostFuture<T> {
    pub(crate) fn new(future: impl core::future::Future<Output = T> + 'static) -> Self {
        Self::with_wake(future, Arc::new(WakeRegistry::new()))
    }

    /// A future whose promise wake fires `wake`. Use this when a consumer parks
    /// on `wake` directly (a body read loop), so the promise wake and the data
    /// wake reach the same callbacks.
    pub(crate) fn with_wake(
        future: impl core::future::Future<Output = T> + 'static,
        wake: Arc<WakeRegistry>,
    ) -> Self {
        let ready = Arc::new(AtomicBool::new(false));
        let waker = Waker::from(Arc::new(RegistryWake {
            registry: SendWrapper::new(Arc::clone(&wake)),
            ready: Arc::clone(&ready),
        }));
        Self {
            future: Some(Box::pin(future)),
            ready,
            wake,
            waker,
        }
    }

    /// Advance the future once. The settled flag is cleared before the poll, so
    /// a wake that arrives during the poll stays visible to the next
    /// [`Self::register`].
    pub(crate) fn poll(&mut self) -> Poll<T> {
        self.ready.store(false, Ordering::SeqCst);
        let polled = {
            let future = self
                .future
                .as_mut()
                .expect("InlineHostFuture polled after completion");
            let mut cx = Context::from_waker(&self.waker);
            future.as_mut().poll(&mut cx)
        };
        match polled {
            Poll::Ready(value) => {
                self.future = None;
                self.ready.store(false, Ordering::SeqCst);
                Poll::Ready(value)
            }
            Poll::Pending => Poll::Pending,
        }
    }

    /// Register a valtron wake callback; fire it now if the promise settled
    /// before the registration.
    pub(crate) fn register(&self, cb: WakeCallback) {
        self.wake.register(cb);
        if self.ready.load(Ordering::SeqCst) {
            self.wake.fire();
        }
    }

    /// Whether the promise settled since the last poll. A consumer that
    /// registers a wake through another path fires the registry when this is
    /// true, so a settled promise is never lost.
    pub(crate) fn is_settled(&self) -> bool {
        self.ready.load(Ordering::SeqCst)
    }

    /// The settled flag, for a readiness source that registers through the
    /// shared registry instead of [`Self::register`].
    ///
    /// The source checks the flag after it registers, so a promise that
    /// settled first still fires the new callback.
    pub(crate) fn settled_flag(&self) -> Arc<AtomicBool> {
        Arc::clone(&self.ready)
    }
}
