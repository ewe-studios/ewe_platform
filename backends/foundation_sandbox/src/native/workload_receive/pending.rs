//! Hold verified workloads until the authenticated client claims them.

use std::collections::BTreeMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::Poll;

use foundation_compact::{rng::Rng, Instant};
use foundation_connectrpc::{Code, ConnectError, ConnectResult, RpcCtx};
use foundation_context::Ctx;
use futures::{
    channel::{mpsc, oneshot},
    Stream, StreamExt,
};

use crate::shared::control::{spawn_detached, wait_until};
use crate::shared::driver::{CreateArtifactStage, CreatePhase, CreateProgress};
use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::guest_deploy::{WorkloadActivationEvent, WorkloadBegin, WorkloadReceipt};
use crate::shared::limits::SandboxLimits;

use super::input::VerifiedWorkload;
use super::io;

#[derive(Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) enum WorkloadCaller {
    #[cfg(feature = "native-lan")]
    Certificate(String),
    // Each listener has a separate receipt store and one bearer credential.
    Bearer(String),
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    Local,
}

impl WorkloadCaller {
    pub(crate) fn from_call(ctx: &RpcCtx, listener: Option<&Self>) -> SandboxResult<Self> {
        if let Some(caller) = ctx.request.extensions.get::<Self>() {
            return Ok(caller.clone());
        }
        if let Some(caller) = listener {
            return Ok(caller.clone());
        }
        #[cfg(feature = "native-lan")]
        {
            use foundation_auth::client_auth::{AuthMethod, Principal};
            if let Some(Principal {
                method: AuthMethod::ClientCertificate { fingerprint_sha256 },
                ..
            }) = foundation_connectrpc_auth::get_auth_artifact::<Principal>(ctx)
            {
                return Ok(Self::Certificate(fingerprint_sha256.clone()));
            }
        }
        Err(SandboxError::Unauthorized.into())
    }
}

#[derive(Default)]
pub(crate) struct PendingWorkloads {
    entries: Mutex<BTreeMap<String, Pending>>,
}

struct Pending {
    owner: WorkloadCaller,
    until: Instant,
    begin: WorkloadBegin,
    stage: VerifiedWorkload,
}

impl PendingWorkloads {
    pub(crate) fn issue(
        self: &Arc<Self>,
        ctx: &Ctx,
        owner: WorkloadCaller,
        begin: WorkloadBegin,
        stage: VerifiedWorkload,
        limits: &SandboxLimits,
    ) -> SandboxResult<WorkloadReceipt> {
        let id = {
            let rng = ctx.rng();
            let mut rng = rng
                .lock()
                .map_err(|error| io("generate workload receipt", &error))?;
            format!("{:016x}{:016x}", rng.next_u64(), rng.next_u64())
        };
        let now = ctx.clock().now();
        let until = now + limits.upload_idle_timeout;
        {
            let mut entries = self
                .entries
                .lock()
                .map_err(|error| io("store workload receipt", &error))?;
            entries.retain(|_, pending| pending.until > now);
            if entries.len() >= limits.max_workload_receipts || entries.contains_key(&id) {
                return Err(SandboxError::InvalidSpec {
                    field: "workload".to_string(),
                    reason: "cannot reserve another workload activation receipt".to_string(),
                }
                .into());
            }
            entries.insert(
                id.clone(),
                Pending {
                    owner,
                    until,
                    begin,
                    stage,
                },
            );
        }

        let store = Arc::downgrade(self);
        let context = ctx.clone();
        let expiry_id = id.clone();
        spawn_detached(async move {
            if let Err(error) = wait_until(until, &context).await {
                tracing::warn!(%error, "cannot wait for staged workload expiry");
                return;
            }
            if let Some(store) = store.upgrade() {
                if let Ok(mut entries) = store.entries.lock() {
                    if entries
                        .get(&expiry_id)
                        .is_some_and(|stage| stage.until == until)
                    {
                        entries.remove(&expiry_id);
                    }
                }
            }
        });

        Ok(WorkloadReceipt { id })
    }

    pub(crate) fn claim(
        &self,
        ctx: &Ctx,
        owner: &WorkloadCaller,
        receipt: &WorkloadReceipt,
    ) -> SandboxResult<(WorkloadBegin, VerifiedWorkload)> {
        let now = ctx.clock().now();
        let mut entries = self
            .entries
            .lock()
            .map_err(|error| io("claim workload receipt", &error))?;
        if !entries
            .get(&receipt.id)
            .is_some_and(|stage| &stage.owner == owner && stage.until > now)
        {
            return Err(SandboxError::Unauthorized.into());
        }
        entries
            .remove(&receipt.id)
            .map(|stage| (stage.begin, stage.stage))
            .ok_or_else(|| SandboxError::Unauthorized.into())
    }
}

type ActivationResult = ConnectResult<WorkloadActivationEvent>;

/// Run accepted activation independently of its observer.
pub(crate) fn observe_activation(
    events: impl Stream<Item = ActivationResult> + Send + 'static,
) -> SandboxResult<impl Stream<Item = ActivationResult> + Send + 'static> {
    let (mut send_progress, progress) = mpsc::channel(0);
    let (send_result, result) = oneshot::channel();
    let work = async move {
        let mut events = std::pin::pin!(events);
        let result = loop {
            match events.next().await {
                Some(Ok(step @ WorkloadActivationEvent::Progress(_))) => {
                    if let Err(error) = send_progress.try_send(step) {
                        // Full means the observer still has an unread update.
                        // Closed means it no longer wants progress. Both are best effort.
                        if error.is_disconnected() {
                            send_progress.close_channel();
                        }
                    }
                }
                Some(result) => break result,
                None => {
                    break Err(ConnectError::new(
                        Code::Unavailable,
                        "the workload activation task ended without a result",
                    )
                    .into())
                }
            }
        };
        if let Err(Err(error)) = send_result.send(result) {
            tracing::warn!(
                code = ?error.current_context().code(),
                "native workload activation failed after the client stopped observing"
            );
        }
    };
    foundation_core::valtron::send(foundation_core::valtron::from_future(work))
        .map_err(|error| io("schedule workload activation", &error))?;

    Ok(progress.map(Ok).chain(futures::stream::once(async move {
        result.await.unwrap_or_else(|_| {
            Err(ConnectError::new(Code::Unavailable, "the workload activation task stopped").into())
        })
    })))
}

/// Coordinates the host deadline with the first irreversible publication step.
#[derive(Clone)]
pub(crate) struct ActivationBudget {
    deadline: Option<Instant>,
    phase: Arc<Mutex<ActivationPhase>>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ActivationPhase {
    Preparing,
    Cancelled,
    Publishing,
}

impl ActivationBudget {
    pub(crate) fn new(deadline: Option<Instant>) -> Self {
        Self {
            deadline,
            phase: Arc::new(Mutex::new(ActivationPhase::Preparing)),
        }
    }

    pub(super) fn begin_publication(&self, ctx: &Ctx) -> SandboxResult<()> {
        let mut phase = self
            .phase
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if *phase == ActivationPhase::Cancelled
            || self
                .deadline
                .is_some_and(|deadline| ctx.clock().now() >= deadline)
        {
            return Err(SandboxError::from_connect(&activation_deadline()).into());
        }
        *phase = ActivationPhase::Publishing;
        Ok(())
    }

    fn cancel_preparation(&self) -> bool {
        let mut phase = self
            .phase
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if *phase == ActivationPhase::Publishing {
            return false;
        }
        *phase = ActivationPhase::Cancelled;
        true
    }

    fn wake_at(&self, heartbeat: Instant, artifact_idle: Option<Instant>) -> Instant {
        let phase = self
            .phase
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if *phase == ActivationPhase::Publishing {
            heartbeat
        } else {
            self.deadline
                .into_iter()
                .chain(artifact_idle)
                .fold(heartbeat, Instant::min)
        }
    }
}

fn activation_deadline() -> ConnectError {
    ConnectError::new(Code::DeadlineExceeded, "workload activation deadline")
}

/// Drive activation under the host execution and artifact idle limits.
pub(crate) fn activation_events(
    ctx: Ctx,
    limits: &SandboxLimits,
    budget: ActivationBudget,
    mut progress: mpsc::Receiver<CreateProgress>,
    activate: impl Future<Output = ActivationResult> + Send + 'static,
) -> impl Stream<Item = ActivationResult> + Send + 'static {
    let clock = ctx.clock();
    let heartbeat = limits.create_heartbeat_interval;
    let idle = limits.create_idle_timeout;
    let error_limit = limits.max_error_message;
    let mut phase = CreatePhase::Accepted;
    let mut since = clock.now();
    let mut last_change = since;
    let mut last_bytes = 0;
    let mut next_heartbeat = since + heartbeat;
    let mut next_wake = budget.wake_at(next_heartbeat, None);
    let mut wake = Some(wake_for_activation(ctx.clone(), next_wake));
    let mut activate = Some(Box::pin(activate));
    let mut result = None;
    futures::stream::poll_fn(move |cx| {
        let now = clock.now();
        let artifact_idle = matches!(
            phase,
            CreatePhase::Artifact {
                stage: CreateArtifactStage::Fetching | CreateArtifactStage::Downloading,
                ..
            }
        )
        .then(|| last_change + idle);
        if let Some(failure) = activation_failure(
            budget.deadline,
            now,
            artifact_idle,
            phase,
            last_change,
            last_bytes,
            error_limit,
        ) {
            if activate.is_some() && budget.cancel_preparation() {
                activate = None;
                return Poll::Ready(Some(Err(failure.into())));
            }
        }
        if let Some(task) = &mut activate {
            if let Poll::Ready(outcome) = task.as_mut().poll(cx) {
                activate = None;
                result = Some(outcome);
            }
        }
        if result.is_none() && activate.is_some() && now >= next_heartbeat {
            next_heartbeat = now + heartbeat;
            let elapsed_ms =
                u64::try_from(now.duration_since(since).as_millis()).unwrap_or(u64::MAX);
            return Poll::Ready(Some(Ok(WorkloadActivationEvent::Progress(
                CreateProgress::Heartbeat { phase, elapsed_ms },
            ))));
        }
        if let Poll::Ready(Some(step)) = Pin::new(&mut progress).poll_next(cx) {
            if let Some((current, bytes)) = step.advancement() {
                if current != phase {
                    phase = current;
                    since = now;
                    last_change = now;
                    last_bytes = bytes;
                } else if bytes > last_bytes {
                    last_change = now;
                    last_bytes = bytes;
                }
            }
            return Poll::Ready(Some(Ok(WorkloadActivationEvent::Progress(step))));
        }
        if result.is_some() || activate.is_none() {
            return Poll::Ready(result.take());
        }
        let due = budget.wake_at(next_heartbeat, artifact_idle);
        if wake.is_some() && due != next_wake {
            next_wake = due;
            wake = Some(wake_for_activation(ctx.clone(), due));
        }
        let Some(timer) = wake.as_mut() else {
            return Poll::Pending;
        };
        match timer.as_mut().poll(cx) {
            Poll::Ready(Ok(())) => {
                cx.waker().wake_by_ref();
                Poll::Pending
            }
            Poll::Ready(Err(error)) => {
                if budget.cancel_preparation() {
                    activate = None;
                    Poll::Ready(Some(Err(error
                        .current_context()
                        .to_connect(error_limit)
                        .into())))
                } else {
                    tracing::warn!(%error, "workload heartbeat timer failed during publication");
                    wake = None;
                    Poll::Pending
                }
            }
            Poll::Pending => Poll::Pending,
        }
    })
}

fn activation_failure(
    deadline: Option<Instant>,
    now: Instant,
    artifact_idle: Option<Instant>,
    phase: CreatePhase,
    last_change: Instant,
    last_bytes: u64,
    error_limit: usize,
) -> Option<ConnectError> {
    if deadline.is_some_and(|deadline| now >= deadline) {
        return Some(activation_deadline());
    }
    artifact_idle.filter(|due| now >= *due).map(|_| {
        SandboxError::CreateStalled {
            name: "workload activation".to_string(),
            stage: format!("{phase:?}"),
            done: last_bytes,
            elapsed_ms: u64::try_from(now.duration_since(last_change).as_millis())
                .unwrap_or(u64::MAX),
            silence: false,
        }
        .to_connect(error_limit)
    })
}

fn wake_for_activation(
    ctx: Ctx,
    until: Instant,
) -> crate::shared::BoxFuture<'static, SandboxResult<()>> {
    Box::pin(async move { wait_until(until, &ctx).await })
}
