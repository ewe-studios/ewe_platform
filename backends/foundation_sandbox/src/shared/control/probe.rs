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

use std::pin::Pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Poll, Waker};
use std::time::Duration;

use foundation_compact::Instant;
use foundation_context::Ctx;

use crate::shared::control::SlaveClient;
use crate::shared::driver::{SlaveEndpoint, SubstrateExit, SubstrateHandle};
use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::rpc::messages::{PrepareRequest, PrepareResponse, SlaveInfo};
use crate::shared::BoxFuture;

/// One slave call, with the client and the endpoint that reach it.
pub struct ProbeCall {
    /// The typed client of the slave.
    pub client: Arc<SlaveClient>,
    /// How to reach the slave. The host uses it for a direct call.
    pub endpoint: SlaveEndpoint,
    /// The deadline of this one call.
    pub timeout: Duration,
}

/// One slave call that the host performs for the create task.
pub enum ProbeRequest {
    /// The create task waits for the slave to answer. This is the readiness
    /// probe of the create.
    Info(ProbeCall),
    /// The create task prepares the guest.
    Prepare(ProbeCall, PrepareRequest),
    /// The create task waits for the first of the slave answer, the substrate
    /// exit and the deadline. The host runs all three on its own coroutine
    /// (#1308, #1310).
    Await {
        /// The readiness call.
        info: ProbeCall,
        /// The substrate whose exit ends the wait.
        exit: Arc<dyn SubstrateHandle>,
        /// The boot deadline.
        deadline: Instant,
    },
    /// The create task waits on the host timer, for the retry back-off
    /// (#1310).
    Sleep(Instant),
    /// The create task reads the last log bytes of the substrate.
    LogTail {
        /// The substrate.
        handle: Arc<dyn SubstrateHandle>,
        /// The most bytes to read.
        max: usize,
    },
    /// The create task starts the substrate again after an early exit.
    Restart(Arc<dyn SubstrateHandle>),
}

/// The first event of an [`ProbeRequest::Await`].
pub enum Waited {
    /// The slave answered.
    Info(SandboxResult<SlaveInfo>),
    /// The substrate exited.
    Exit(SubstrateExit),
    /// The deadline passed.
    Deadline,
}

/// The answer of one [`ProbeRequest`].
pub enum ProbeAnswer {
    /// The answer of an `Info` call.
    Info(SandboxResult<SlaveInfo>),
    /// The answer of a `Prepare` call.
    Prepare(SandboxResult<PrepareResponse>),
    /// The first event of an `Await` request.
    Waited(Waited),
    /// The answer of a `Sleep` request.
    Slept(SandboxResult<()>),
    /// The answer of a `LogTail` request.
    LogTail(Vec<u8>),
    /// The answer of a `Restart` request.
    Restarted(SandboxResult<bool>),
}

/// Runs a slave call where its promise settles.
///
/// The default caller awaits the typed client. A host whose promises settle
/// only on its own coroutine supplies a caller that runs the call there.
pub trait SlaveCaller: Send + Sync + 'static {
    /// Runs one `Info` call.
    fn info(&self, call: ProbeCall) -> BoxFuture<'static, SandboxResult<SlaveInfo>>;

    /// Runs one `Prepare` call.
    fn prepare(
        &self,
        call: ProbeCall,
        request: PrepareRequest,
    ) -> BoxFuture<'static, SandboxResult<PrepareResponse>>;
}

/// The caller that awaits the typed client.
///
/// It is the default of a host with no foreign promise: the client future
/// settles on the caller's async task.
pub struct ClientSlaveCaller;

impl SlaveCaller for ClientSlaveCaller {
    fn info(&self, call: ProbeCall) -> BoxFuture<'static, SandboxResult<SlaveInfo>> {
        let timeout = call.timeout;
        crate::shared::control::send_box(async move { call.client.info(timeout).await })
    }

    fn prepare(
        &self,
        call: ProbeCall,
        request: PrepareRequest,
    ) -> BoxFuture<'static, SandboxResult<PrepareResponse>> {
        let timeout = call.timeout;
        crate::shared::control::send_box(async move { call.client.prepare(request, timeout).await })
    }
}

/// Runs the slave calls that the create task must not await.
///
/// The create task calls [`info`](Self::info) or [`prepare`](Self::prepare) and
/// waits on an in-process cell. The host calls [`take`](Self::take) while it
/// drives the create stream, runs [`run`](Self::run) on its own async task, and
/// calls [`complete`](Self::complete). The host registers
/// [`requested`](Self::requested) so it parks until the create task asks for a
/// call.
pub trait SlaveProbe: Send + Sync + 'static {
    /// Asks the host for one `Info` call. The answer arrives through the cell.
    fn info(&self, call: ProbeCall) -> BoxFuture<'static, SandboxResult<SlaveInfo>>;

    /// Asks the host for one `Prepare` call. The answer arrives through the
    /// cell.
    fn prepare(
        &self,
        call: ProbeCall,
        request: PrepareRequest,
    ) -> BoxFuture<'static, SandboxResult<PrepareResponse>>;

    /// Asks the host to wait for the first of the slave answer, the substrate
    /// exit and the deadline.
    fn await_slave(
        &self,
        info: ProbeCall,
        exit: Arc<dyn SubstrateHandle>,
        deadline: Instant,
    ) -> BoxFuture<'static, Waited>;

    /// Asks the host to sleep until `deadline`.
    fn sleep(&self, deadline: Instant) -> BoxFuture<'static, SandboxResult<()>>;

    /// Asks the host for the last log bytes of the substrate.
    fn log_tail(&self, handle: Arc<dyn SubstrateHandle>, max: usize)
        -> BoxFuture<'static, Vec<u8>>;

    /// Asks the host to start the substrate again after an early exit.
    fn restart(&self, handle: Arc<dyn SubstrateHandle>) -> BoxFuture<'static, SandboxResult<bool>>;

    /// Takes the pending request, if the create task asked for a call.
    fn take(&self) -> Option<ProbeRequest>;

    /// Runs the request on the caller's async task.
    fn run(&self, request: ProbeRequest) -> BoxFuture<'static, ProbeAnswer>;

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
/// and runs it through its [`SlaveCaller`].
pub struct HostSlaveProbe {
    caller: Arc<dyn SlaveCaller>,
    ctx: Ctx,
    state: Arc<Mutex<ProbeState>>,
    dispatched: AtomicUsize,
    served: AtomicUsize,
}

impl HostSlaveProbe {
    /// A probe over one caller and the context of the host timer.
    #[must_use]
    pub fn new(caller: Arc<dyn SlaveCaller>, ctx: Ctx) -> Self {
        Self {
            caller,
            ctx,
            state: Arc::new(Mutex::new(ProbeState::default())),
            dispatched: AtomicUsize::new(0),
            served: AtomicUsize::new(0),
        }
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
    fn info(&self, call: ProbeCall) -> BoxFuture<'static, SandboxResult<SlaveInfo>> {
        let mut request = Some(ProbeRequest::Info(call));
        let state = Arc::clone(&self.state);
        Box::pin(async move {
            match await_answer(&state, &mut request).await {
                ProbeAnswer::Info(result) => result,
                _ => Err(mismatched_answer("Info")),
            }
        })
    }

    fn prepare(
        &self,
        call: ProbeCall,
        request: PrepareRequest,
    ) -> BoxFuture<'static, SandboxResult<PrepareResponse>> {
        let mut request = Some(ProbeRequest::Prepare(call, request));
        let state = Arc::clone(&self.state);
        Box::pin(async move {
            match await_answer(&state, &mut request).await {
                ProbeAnswer::Prepare(result) => result,
                _ => Err(mismatched_answer("Prepare")),
            }
        })
    }

    fn await_slave(
        &self,
        info: ProbeCall,
        exit: Arc<dyn SubstrateHandle>,
        deadline: Instant,
    ) -> BoxFuture<'static, Waited> {
        let mut request = Some(ProbeRequest::Await {
            info,
            exit,
            deadline,
        });
        let state = Arc::clone(&self.state);
        Box::pin(async move {
            match await_answer(&state, &mut request).await {
                ProbeAnswer::Waited(waited) => waited,
                _ => Waited::Info(Err(mismatched_answer("Await"))),
            }
        })
    }

    fn sleep(&self, deadline: Instant) -> BoxFuture<'static, SandboxResult<()>> {
        let mut request = Some(ProbeRequest::Sleep(deadline));
        let state = Arc::clone(&self.state);
        Box::pin(async move {
            match await_answer(&state, &mut request).await {
                ProbeAnswer::Slept(result) => result,
                _ => Err(mismatched_answer("Sleep")),
            }
        })
    }

    fn log_tail(
        &self,
        handle: Arc<dyn SubstrateHandle>,
        max: usize,
    ) -> BoxFuture<'static, Vec<u8>> {
        let mut request = Some(ProbeRequest::LogTail { handle, max });
        let state = Arc::clone(&self.state);
        Box::pin(async move {
            match await_answer(&state, &mut request).await {
                ProbeAnswer::LogTail(bytes) => bytes,
                _ => Vec::new(),
            }
        })
    }

    fn restart(&self, handle: Arc<dyn SubstrateHandle>) -> BoxFuture<'static, SandboxResult<bool>> {
        let mut request = Some(ProbeRequest::Restart(handle));
        let state = Arc::clone(&self.state);
        Box::pin(async move {
            match await_answer(&state, &mut request).await {
                ProbeAnswer::Restarted(result) => result,
                _ => Err(mismatched_answer("Restart")),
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

    fn run(&self, request: ProbeRequest) -> BoxFuture<'static, ProbeAnswer> {
        let caller = Arc::clone(&self.caller);
        let ctx = self.ctx.clone();
        Box::pin(async move {
            match request {
                ProbeRequest::Info(call) => ProbeAnswer::Info(caller.info(call).await),
                ProbeRequest::Prepare(call, request) => {
                    ProbeAnswer::Prepare(caller.prepare(call, request).await)
                }
                ProbeRequest::Await {
                    info,
                    exit,
                    deadline,
                } => {
                    // Run the slave call, the substrate exit and the timer
                    // together on this host coroutine. No detached future
                    // survives the create request.
                    let info: Pin<Box<dyn std::future::Future<Output = Waited> + Send>> =
                        Box::pin(async move { Waited::Info(caller.info(info).await) });
                    let exit: Pin<Box<dyn std::future::Future<Output = Waited> + Send>> =
                        Box::pin(async move { Waited::Exit(exit.exited().await) });
                    let sleep_ctx = ctx.clone();
                    let timer: Pin<Box<dyn std::future::Future<Output = Waited> + Send>> =
                        Box::pin(async move {
                            let _ = crate::shared::control::wait_until(deadline, &sleep_ctx).await;
                            Waited::Deadline
                        });
                    let (first, _index, _rest) =
                        futures::future::select_all(vec![info, exit, timer]).await;
                    ProbeAnswer::Waited(first)
                }
                ProbeRequest::Sleep(deadline) => {
                    ProbeAnswer::Slept(crate::shared::control::wait_until(deadline, &ctx).await)
                }
                ProbeRequest::LogTail { handle, max } => {
                    ProbeAnswer::LogTail(handle.log_tail(max).await)
                }
                ProbeRequest::Restart(handle) => ProbeAnswer::Restarted(handle.restart().await),
            }
        })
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
