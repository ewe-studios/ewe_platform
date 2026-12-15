//! The host boundary for the container promises that a valtron task must not
//! await.
//!
//! A Cloudflare Durable Object (DO) input/output (I/O) promise settles only on
//! the host coroutine. A valtron task parks on a queue wake that such a promise
//! never sends, so a create, a watcher or a clean-up that runs in valtron must
//! not await the promise itself. It hands the future to the host, and waits on
//! a plain in-process cell that the host fills (#1308, #1309, #1310).
//!
//! The seam is next to [`SlaveProbe`](crate::shared::control::SlaveProbe) and
//! [`RecordWriter`](crate::shared::control::RecordWriter): the task asks, the
//! host acts, and the task never awaits a host promise.

use std::future::Future;
use std::sync::Arc;
use std::sync::Mutex;
use std::task::{Context, Poll, Waker};

use crate::shared::BoxFuture;

/// Runs one future where its host input/output settles.
///
/// A native host has no foreign promise, so it installs no spawner and the
/// caller awaits the future itself. A Cloudflare Worker installs a spawner that
/// starts the future on its own coroutine (`spawn_local`).
pub trait HostSpawn: Send + Sync + 'static {
    /// Starts `future` on the host coroutine and returns at once.
    ///
    /// The future must not be awaited by a valtron task. It completes on the
    /// host coroutine.
    fn spawn(&self, future: BoxFuture<'static, ()>);

    /// Register work that must outlive its observer.
    ///
    /// # Errors
    /// Reports when the host cannot take ownership of the future.
    fn try_spawn(&self, future: BoxFuture<'static, ()>) -> crate::shared::error::SandboxResult<()> {
        self.spawn(future);
        Ok(())
    }

    /// Whether the host finds a stopped substrate on its own each request.
    ///
    /// A Worker replaces the wasm module when an instance fails, so a host
    /// future that waits on a container exit cannot live for the whole sandbox.
    /// Such a host answers `true`, and the control plane reaps a stopped
    /// substrate on the next request or alarm instead of watching it.
    fn reaps_exits(&self) -> bool {
        false
    }
}

/// A one-shot cell that the host fills and a valtron task waits on.
///
/// The wake is a plain Rust [`Waker`], so it does not cross from workerd into
/// the valtron queue.
pub struct HostCell<T> {
    state: Mutex<HostCellState<T>>,
}

struct HostCellState<T> {
    value: Option<T>,
    wakers: Vec<Waker>,
}

impl<T> Default for HostCell<T> {
    fn default() -> Self {
        Self {
            state: Mutex::new(HostCellState {
                value: None,
                wakers: Vec::new(),
            }),
        }
    }
}

impl<T> HostCell<T> {
    /// An empty cell.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HostCellState<T>> {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

impl<T: Send> HostCell<T> {
    /// Stores the value and wakes every waiter. The first value wins.
    pub fn complete(&self, value: T) {
        let wakers = {
            let mut state = self.lock();
            if state.value.is_some() {
                return;
            }
            state.value = Some(value);
            std::mem::take(&mut state.wakers)
        };
        for waker in wakers {
            waker.wake();
        }
    }

    /// Waits for the value.
    pub async fn wait(&self) -> T {
        std::future::poll_fn(|context| self.poll(context)).await
    }

    fn poll(&self, context: &mut Context<'_>) -> Poll<T> {
        let mut state = self.lock();
        if let Some(value) = state.value.take() {
            return Poll::Ready(value);
        }
        // Register the waker while the lock is held, so a completion between
        // the check and the park cannot lose the wake.
        state.wakers.push(context.waker().clone());
        Poll::Pending
    }
}

/// Runs `future` on the host when one is installed, and waits on a plain cell.
///
/// On a host with no spawner, the caller awaits the future itself. That keeps
/// the observable result of a native host the same.
pub async fn run_on_host<F, T>(spawn: Option<&Arc<dyn HostSpawn>>, future: F) -> T
where
    F: Future<Output = T> + Send + 'static,
    T: Send + 'static,
{
    match spawn {
        Some(spawn) => {
            let cell = Arc::new(HostCell::new());
            let answer = Arc::clone(&cell);
            spawn.spawn(Box::pin(async move {
                answer.complete(future.await);
            }));
            cell.wait().await
        }
        None => future.await,
    }
}

/// Runs `future` on the host when one is installed, and does not wait.
///
/// On a host with no spawner, the caller awaits the future itself, so a native
/// host keeps the same observable result.
pub async fn detach_or_await<F>(spawn: Option<&Arc<dyn HostSpawn>>, future: F)
where
    F: Future<Output = ()> + Send + 'static,
{
    match spawn {
        Some(spawn) => spawn.spawn(Box::pin(future)),
        None => future.await,
    }
}
