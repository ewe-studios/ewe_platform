//! Valtron task drivers and lifecycle handle for attached `PromiseServer` hooks.

use crate::promises::hooks::bridge::QuarantineAlertBridge;
use crate::promises::hooks::router::PrefixRouter;
use crate::promises::hooks::streams::DurableEventStreams;
use crate::promises::hooks::types::{
    HookConfig, HookError, HookSignal, ServerEvent, ServerHookContext, StreamEventHook,
};
use core::future::Future;
use core::pin::Pin;
use foundation_context::Ctx;
use foundation_core::durable::streams::shared::{
    AppendRequest, Chunk, ContentType, DurableService, DurableStream, ReadFrom, ReadLimit,
    ReadRequest, StreamName, StreamOffset,
};
use foundation_core::valtron::{
    from_future, share_readiness, FutureTask, TaskIterator, TaskStatus,
};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

/// Handle controlling attached server hooks and background stream drivers.
pub struct HookRuntimeHandle {
    signals: Vec<HookSignal>,
    quarantine_bridge: Option<Arc<QuarantineAlertBridge>>,
    stopped: AtomicBool,
}

impl HookRuntimeHandle {
    /// Builds a [`HookRuntimeHandle`] from attached hook signals and an optional quarantine bridge.
    #[must_use]
    pub const fn new(
        signals: Vec<HookSignal>,
        quarantine_bridge: Option<Arc<QuarantineAlertBridge>>,
    ) -> Self {
        Self {
            signals,
            quarantine_bridge,
            stopped: AtomicBool::new(false),
        }
    }

    /// Closes all hook notification queues so parked drivers exit cleanly.
    pub fn stop(&self) {
        if self.stopped.swap(true, Ordering::AcqRel) {
            return;
        }
        for signal in &self.signals {
            signal.close();
        }
        if let Some(bridge) = &self.quarantine_bridge {
            bridge.close();
        }
    }

    /// Alias for [`HookRuntimeHandle::stop`] that closes all hook queues for clean shutdown.
    pub fn shutdown(&self) {
        self.stop();
    }

    /// Returns `true` after [`HookRuntimeHandle::stop`] or [`HookRuntimeHandle::shutdown`] runs.
    #[must_use]
    pub fn is_stopped(&self) -> bool {
        self.stopped.load(Ordering::Acquire)
    }
}

impl Drop for HookRuntimeHandle {
    fn drop(&mut self) {
        self.stop();
    }
}

pub(crate) fn json_content_type() -> ContentType {
    ContentType::parse("application/json").expect("static json content type is valid")
}

/// Drains queued [`QuarantineAlert`](foundation_core::durable::promises::shared::QuarantineAlert)
/// entries from `bridge` into the `"quarantine"` durable stream and notifies subscribers.
pub(crate) async fn drain_quarantine_bridge(
    bridge: &QuarantineAlertBridge,
    quarantine_service: &DurableService<DurableStream>,
    router: &PrefixRouter,
    drain_lock: &futures::lock::Mutex<()>,
) {
    let _guard = drain_lock.lock().await;
    let stream_name = DurableEventStreams::quarantine_stream_name();
    let content_type = json_content_type();
    while let Some(alert) = bridge.try_pop() {
        let Ok(bytes) = serde_json::to_vec(&ServerEvent::Quarantine(alert)) else {
            continue;
        };
        let req = AppendRequest {
            chunk: Chunk::new(bytes),
            content_type: Some(content_type.clone()),
            stream_seq: None,
            producer: None,
            close: false,
        };
        if quarantine_service.append(&stream_name, req).await.is_ok() {
            router.notify_quarantine();
        }
    }
}

enum StepOutcome {
    Processed(StreamOffset),
    Park(StreamOffset),
    Closed,
    ErrorDelay,
}

type LoadOffsetFuture =
    Pin<Box<dyn Future<Output = Result<Option<StreamOffset>, HookError>> + Send>>;
type StepFuture = Pin<Box<dyn Future<Output = StepOutcome> + Send>>;

enum DriverState {
    Idle,
    LoadingOffset(FutureTask<LoadOffsetFuture>),
    RunningStep(FutureTask<StepFuture>),
}

/// Valtron [`TaskIterator`] driving one [`StreamEventHook`] with zero busy-spinning.
pub struct StreamEventHookDriver {
    hook: Arc<dyn StreamEventHook>,
    ctx: ServerHookContext,
    stream_name: StreamName,
    signal: HookSignal,
    config: HookConfig,
    from: Option<ReadFrom>,
    state: DriverState,
}

impl StreamEventHookDriver {
    /// Creates a new [`StreamEventHookDriver`] for `hook` on `stream_name`.
    #[must_use]
    pub fn new(
        hook: Arc<dyn StreamEventHook>,
        ctx: ServerHookContext,
        stream_name: StreamName,
        signal: HookSignal,
        config: HookConfig,
    ) -> Self {
        Self {
            hook,
            ctx,
            stream_name,
            signal,
            config,
            from: None,
            state: DriverState::Idle,
        }
    }

    fn spawn_load_offset(&mut self) {
        let hook = Arc::clone(&self.hook);
        let fut: LoadOffsetFuture = Box::pin(async move { hook.load_offset().await });
        self.state = DriverState::LoadingOffset(from_future(fut));
    }

    fn spawn_step(&mut self, from: ReadFrom) {
        let hook = Arc::clone(&self.hook);
        let ctx = self.ctx.clone();
        let stream_name = self.stream_name.clone();
        let signal = self.signal.clone();
        let config = self.config.clone();
        let fut: StepFuture =
            Box::pin(
                async move { run_hook_step(hook, ctx, stream_name, from, signal, config).await },
            );
        self.state = DriverState::RunningStep(from_future(fut));
    }
}

async fn run_hook_step(
    hook: Arc<dyn StreamEventHook>,
    ctx: ServerHookContext,
    stream_name: StreamName,
    from: ReadFrom,
    signal: HookSignal,
    config: HookConfig,
) -> StepOutcome {
    // Drain notifications before reading so any append during read wakes QueueReadiness.
    let _ = signal.drain();

    let hook_limit = hook.read_limit();
    let limit = ReadLimit::new(
        hook_limit.max_bytes.or(Some(config.default_batch_bytes)),
        hook_limit.max_chunks.or(Some(config.default_batch_chunks)),
    );

    let Ok(page) = ctx
        .streams
        .read(&stream_name, ReadRequest { from, limit })
        .await
    else {
        return StepOutcome::ErrorDelay;
    };

    if !page.chunks.is_empty() {
        let mut events = Vec::with_capacity(page.chunks.len());
        for chunk in &page.chunks {
            let Ok(event) = serde_json::from_slice::<ServerEvent>(chunk.as_bytes()) else {
                return StepOutcome::ErrorDelay;
            };
            events.push(event);
        }
        return match hook.on_batch(&ctx, &events, &page.cursor.next).await {
            Ok(()) => StepOutcome::Processed(page.cursor.next),
            Err(_) => StepOutcome::ErrorDelay,
        };
    }

    if signal.is_closed() || page.cursor.closed {
        StepOutcome::Closed
    } else {
        StepOutcome::Park(page.cursor.next)
    }
}

impl TaskIterator for StreamEventHookDriver {
    type Ready = ();
    type Pending = ();

    fn next_status(&mut self, ctx: Ctx) -> Option<TaskStatus<Self::Ready, Self::Pending>> {
        if self.signal.is_closed() && matches!(self.state, DriverState::Idle) {
            return None;
        }

        if matches!(self.state, DriverState::Idle) {
            match self.from.clone() {
                None => self.spawn_load_offset(),
                Some(read_from) => self.spawn_step(read_from),
            }
        }

        match &mut self.state {
            DriverState::Idle => Some(TaskStatus::Delayed(self.config.error_backoff)),
            DriverState::LoadingOffset(task) => match task.next_status(ctx) {
                Some(TaskStatus::Ready(Ok(offset))) => {
                    self.state = DriverState::Idle;
                    self.from = Some(match offset {
                        Some(saved) => ReadFrom::Offset(saved),
                        None => ReadFrom::Start,
                    });
                    if self.signal.is_closed() {
                        None
                    } else {
                        Some(TaskStatus::Ignore)
                    }
                }
                Some(TaskStatus::Ready(Err(_))) | None => {
                    self.state = DriverState::Idle;
                    if self.signal.is_closed() {
                        None
                    } else {
                        Some(TaskStatus::Delayed(self.config.error_backoff))
                    }
                }
                Some(TaskStatus::Depends(readiness)) => Some(TaskStatus::Depends(readiness)),
                Some(TaskStatus::Delayed(duration)) => Some(TaskStatus::Delayed(duration)),
                Some(TaskStatus::Pending(())) => Some(TaskStatus::Pending(())),
                Some(TaskStatus::Ignore | TaskStatus::Spread(_)) => Some(TaskStatus::Ignore),
                Some(TaskStatus::Wait) => Some(TaskStatus::Wait),
                Some(TaskStatus::Init) => Some(TaskStatus::Init),
                Some(TaskStatus::Spawn(action)) => Some(TaskStatus::Spawn(action)),
            },
            DriverState::RunningStep(task) => match task.next_status(ctx) {
                Some(TaskStatus::Ready(outcome)) => {
                    self.state = DriverState::Idle;
                    match outcome {
                        StepOutcome::Processed(next_offset) => {
                            self.from = Some(ReadFrom::Offset(next_offset));
                            if self.signal.is_closed() {
                                None
                            } else {
                                Some(TaskStatus::Ready(()))
                            }
                        }
                        StepOutcome::Park(next_offset) => {
                            self.from = Some(ReadFrom::Offset(next_offset));
                            if self.signal.is_closed() {
                                None
                            } else {
                                Some(TaskStatus::Depends(share_readiness(
                                    self.signal.readiness(),
                                )))
                            }
                        }
                        StepOutcome::Closed => None,
                        StepOutcome::ErrorDelay => {
                            if self.signal.is_closed() {
                                None
                            } else {
                                Some(TaskStatus::Delayed(self.config.error_backoff))
                            }
                        }
                    }
                }
                None => {
                    self.state = DriverState::Idle;
                    if self.signal.is_closed() {
                        None
                    } else {
                        Some(TaskStatus::Delayed(self.config.error_backoff))
                    }
                }
                Some(TaskStatus::Depends(readiness)) => Some(TaskStatus::Depends(readiness)),
                Some(TaskStatus::Delayed(duration)) => Some(TaskStatus::Delayed(duration)),
                Some(TaskStatus::Pending(())) => Some(TaskStatus::Pending(())),
                Some(TaskStatus::Ignore | TaskStatus::Spread(_)) => Some(TaskStatus::Ignore),
                Some(TaskStatus::Wait) => Some(TaskStatus::Wait),
                Some(TaskStatus::Init) => Some(TaskStatus::Init),
                Some(TaskStatus::Spawn(action)) => Some(TaskStatus::Spawn(action)),
            },
        }
    }
}

type DrainFuture = Pin<Box<dyn Future<Output = ()> + Send>>;

enum DrainerState {
    Idle,
    Draining(FutureTask<DrainFuture>),
}

/// Valtron [`TaskIterator`] draining [`QuarantineAlertBridge`] into the `"quarantine"` stream.
pub struct QuarantineAlertDrainer {
    bridge: Arc<QuarantineAlertBridge>,
    quarantine_service: Arc<DurableService<DurableStream>>,
    router: Arc<PrefixRouter>,
    drain_lock: Arc<futures::lock::Mutex<()>>,
    config: HookConfig,
    state: DrainerState,
}

impl QuarantineAlertDrainer {
    /// Creates a new [`QuarantineAlertDrainer`] parked on `bridge.readiness()`.
    #[must_use]
    pub fn new(
        bridge: Arc<QuarantineAlertBridge>,
        quarantine_service: Arc<DurableService<DurableStream>>,
        router: Arc<PrefixRouter>,
        drain_lock: Arc<futures::lock::Mutex<()>>,
        config: HookConfig,
    ) -> Self {
        Self {
            bridge,
            quarantine_service,
            router,
            drain_lock,
            config,
            state: DrainerState::Idle,
        }
    }

    fn spawn_drain(&mut self) {
        let bridge = Arc::clone(&self.bridge);
        let service = Arc::clone(&self.quarantine_service);
        let router = Arc::clone(&self.router);
        let drain_lock = Arc::clone(&self.drain_lock);
        let fut: DrainFuture = Box::pin(async move {
            drain_quarantine_bridge(&bridge, &service, &router, &drain_lock).await;
        });
        self.state = DrainerState::Draining(from_future(fut));
    }
}

impl TaskIterator for QuarantineAlertDrainer {
    type Ready = ();
    type Pending = ();

    fn next_status(&mut self, ctx: Ctx) -> Option<TaskStatus<Self::Ready, Self::Pending>> {
        if self.bridge.is_closed() && matches!(self.state, DrainerState::Idle) {
            return None;
        }

        if matches!(self.state, DrainerState::Idle) {
            self.spawn_drain();
        }

        let DrainerState::Draining(task) = &mut self.state else {
            return Some(TaskStatus::Delayed(self.config.error_backoff));
        };

        match task.next_status(ctx) {
            Some(TaskStatus::Ready(())) | None => {
                self.state = DrainerState::Idle;
                if self.bridge.is_closed() {
                    None
                } else {
                    Some(TaskStatus::Depends(share_readiness(
                        self.bridge.readiness(),
                    )))
                }
            }
            Some(TaskStatus::Depends(readiness)) => Some(TaskStatus::Depends(readiness)),
            Some(TaskStatus::Delayed(duration)) => Some(TaskStatus::Delayed(duration)),
            Some(TaskStatus::Pending(())) => Some(TaskStatus::Pending(())),
            Some(TaskStatus::Ignore | TaskStatus::Spread(_)) => Some(TaskStatus::Ignore),
            Some(TaskStatus::Wait) => Some(TaskStatus::Wait),
            Some(TaskStatus::Init) => Some(TaskStatus::Init),
            Some(TaskStatus::Spawn(action)) => Some(TaskStatus::Spawn(action)),
        }
    }
}
