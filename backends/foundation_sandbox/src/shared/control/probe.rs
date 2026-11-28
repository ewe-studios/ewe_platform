//! The host boundary of the slave `Info` and `Prepare` calls.
//!
//! A Durable Object (DO) input/output (I/O) promise settles only on the host
//! coroutine. A valtron task parks on a queue wake that such a promise never
//! sends, so the create task must not await `Info` or `Prepare`. It asks the
//! host for the call and waits on a plain in-process cell. The host performs the
//! call on its own async task and fills the cell.
//!
//! The seam is next to [`RecordWriter`](crate::shared::control::RecordWriter):
//! the create task asks, the host acts, and the task never awaits a host
//! promise.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Poll, Waker};
use std::time::Duration;

use crate::shared::control::SlaveClient;
use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::rpc::messages::{PrepareRequest, PrepareResponse, SlaveInfo};
use crate::shared::BoxFuture;

/// One slave call that the host performs for the create task.
pub enum ProbeRequest {
    /// The create task waits for the slave to answer. This is the readiness
    /// probe of the create.
    Info {
        /// The typed client of the slave.
        client: Arc<SlaveClient>,
        /// The deadline of this one call.
        timeout: Duration,
    },
    /// The create task prepares the guest.
    Prepare {
        /// The typed client of the slave.
        client: Arc<SlaveClient>,
        /// The request of the call.
        request: PrepareRequest,
        /// The deadline of this one call.
        timeout: Duration,
    },
}

impl ProbeRequest {
    /// Performs the call on the caller's async task.
    ///
    /// The host awaits this on its own coroutine, so the slave promise settles
    /// where its wake reaches the caller.
    pub async fn run(self) -> ProbeAnswer {
        match self {
            Self::Info { client, timeout } => ProbeAnswer::Info(client.info(timeout).await),
            Self::Prepare {
                client,
                request,
                timeout,
            } => ProbeAnswer::Prepare(client.prepare(request, timeout).await),
        }
    }
}

/// The answer of one [`ProbeRequest`].
pub enum ProbeAnswer {
    /// The answer of an `Info` call.
    Info(SandboxResult<SlaveInfo>),
    /// The answer of a `Prepare` call.
    Prepare(SandboxResult<PrepareResponse>),
}

/// Runs the slave calls that the create task must not await.
///
/// The create task calls [`info`](Self::info) or [`prepare`](Self::prepare) and
/// waits on an in-process cell. The host calls [`take`](Self::take) while it
/// drives the create stream, runs the request on its own async task, and calls
/// [`complete`](Self::complete). The host registers [`requested`](Self::requested)
/// so it parks until the create task asks for a call.
pub trait SlaveProbe: Send + Sync + 'static {
    /// Asks the host for one `Info` call. The answer arrives through the cell.
    fn info(
        &self,
        client: Arc<SlaveClient>,
        timeout: Duration,
    ) -> BoxFuture<'static, SandboxResult<SlaveInfo>>;

    /// Asks the host for one `Prepare` call. The answer arrives through the
    /// cell.
    fn prepare(
        &self,
        client: Arc<SlaveClient>,
        request: PrepareRequest,
        timeout: Duration,
    ) -> BoxFuture<'static, SandboxResult<PrepareResponse>>;

    /// Takes the pending request, if the create task asked for a call.
    fn take(&self) -> Option<ProbeRequest>;

    /// Stores the answer of the request and wakes the create task.
    fn complete(&self, answer: ProbeAnswer);

    /// Resolves when the create task asks for a call.
    fn requested(&self) -> BoxFuture<'static, ()>;

    /// Drops a stale request or answer, so one create starts with an empty cell.
    fn reset(&self);
}

/// One in-process request and answer cell.
#[derive(Default)]
struct ProbeState {
    /// The request that the host must run.
    request: Option<ProbeRequest>,
    /// The answer that the create task must read.
    answer: Option<ProbeAnswer>,
    /// Whether a request is in flight; the task must not ask again.
    inflight: bool,
    /// The create task that waits for the answer.
    task_waker: Option<Waker>,
    /// The host that waits for a request.
    host_waker: Option<Waker>,
}

/// The default host-boundary probe.
///
/// The host that builds it also drives the create stream. It takes each request
/// and runs it where its slave promise settles.
#[derive(Default)]
pub struct HostSlaveProbe {
    state: Arc<Mutex<ProbeState>>,
    dispatched: AtomicUsize,
    served: AtomicUsize,
}

impl HostSlaveProbe {
    /// An empty probe.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// How many requests the host already took, in total.
    #[must_use]
    pub fn dispatched(&self) -> usize {
        self.dispatched.load(Ordering::SeqCst)
    }

    /// How many answers the host already delivered, in total.
    #[must_use]
    pub fn served(&self) -> usize {
        self.served.load(Ordering::SeqCst)
    }

    /// The number of requests that wait for the host, zero or one.
    #[must_use]
    pub fn pending(&self) -> usize {
        usize::from(self.lock().request.is_some())
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, ProbeState> {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

impl SlaveProbe for HostSlaveProbe {
    fn info(
        &self,
        client: Arc<SlaveClient>,
        timeout: Duration,
    ) -> BoxFuture<'static, SandboxResult<SlaveInfo>> {
        let mut request = Some(ProbeRequest::Info { client, timeout });
        let state = Arc::clone(&self.state);
        Box::pin(async move {
            match await_answer(&state, &mut request).await {
                ProbeAnswer::Info(result) => result,
                ProbeAnswer::Prepare(_) => Err(mismatched_answer("Info")),
            }
        })
    }

    fn prepare(
        &self,
        client: Arc<SlaveClient>,
        request: PrepareRequest,
        timeout: Duration,
    ) -> BoxFuture<'static, SandboxResult<PrepareResponse>> {
        let mut request = Some(ProbeRequest::Prepare {
            client,
            request,
            timeout,
        });
        let state = Arc::clone(&self.state);
        Box::pin(async move {
            match await_answer(&state, &mut request).await {
                ProbeAnswer::Prepare(result) => result,
                ProbeAnswer::Info(_) => Err(mismatched_answer("Prepare")),
            }
        })
    }

    fn take(&self) -> Option<ProbeRequest> {
        let request = self.lock().request.take();
        if request.is_some() {
            self.dispatched.fetch_add(1, Ordering::SeqCst);
        }
        request
    }

    fn complete(&self, answer: ProbeAnswer) {
        let task_waker = {
            let mut state = self.lock();
            state.answer = Some(answer);
            state.inflight = false;
            state.task_waker.take()
        };
        if let Some(waker) = task_waker {
            waker.wake();
        }
        self.served.fetch_add(1, Ordering::SeqCst);
    }

    fn requested(&self) -> BoxFuture<'static, ()> {
        let state = Arc::clone(&self.state);
        Box::pin(std::future::poll_fn(move |context| {
            let mut state = state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if state.request.is_some() {
                return Poll::Ready(());
            }
            state.host_waker = Some(context.waker().clone());
            Poll::Pending
        }))
    }

    fn reset(&self) {
        let mut state = self.lock();
        *state = ProbeState::default();
    }
}

/// Waits for the answer of one request. It asks the host on the first poll.
async fn await_answer(
    state: &Mutex<ProbeState>,
    request: &mut Option<ProbeRequest>,
) -> ProbeAnswer {
    std::future::poll_fn(|context| {
        let host_waker = {
            let mut state = state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if let Some(answer) = state.answer.take() {
                return Poll::Ready(answer);
            }
            if !state.inflight {
                state.inflight = true;
                state.request = request.take();
            }
            // Store the task waker under the same lock as the request, so a
            // host that answers at once cannot lose the wake.
            state.task_waker = Some(context.waker().clone());
            state.host_waker.take()
        };
        if let Some(waker) = host_waker {
            waker.wake();
        }
        Poll::Pending
    })
    .await
}

/// The typed error of an answer for the other call.
fn mismatched_answer(call: &str) -> foundation_errstacks::ErrorTrace<SandboxError> {
    SandboxError::Io {
        op: "probe".to_string(),
        message: format!("the host answered {call} with the other slave call"),
    }
    .into()
}
