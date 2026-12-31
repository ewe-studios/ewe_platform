//! Durable trigger stream inbox reader driven by Valtron [`TaskIterator`].

#[cfg(feature = "multi")]
use crate::promises::core::config::PromiseServerError;
use crate::promises::core::server::PromiseServer;
use core::future::Future;
use core::pin::Pin;
use core::time::Duration;
use foundation_context::Ctx;
use foundation_core::durable::promises::shared::{
    PromiseStore, SignedRequest, TriggerOutcome, TriggerPromiseRequest,
};
use foundation_core::durable::streams::shared::{
    Chunk, DurableService, DurableStream, ReadFrom, ReadLimit, ReadRequest, StreamName,
    StreamOffset,
};
use foundation_core::valtron::{
    from_future, share_readiness, FutureTask, ResumeSignal, TaskIterator, TaskStatus,
};
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

/// JavaScript Object Notation (JSON) inbox message carrying a signed trigger request.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TriggerStreamMessage {
    /// Signed trigger request authenticated by [`PromiseServer::trigger_promise`].
    pub request: SignedRequest<TriggerPromiseRequest>,
}

/// Configurable batching and idle-fallback limits for [`TriggerStreamReader`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TriggerInboxConfig {
    /// Maximum stream chunks read per batch (defaults to `64`).
    pub max_batch_chunks: usize,
    /// Maximum stream bytes read per batch (defaults to `1_048_576`, 1 MiB, matching nginx default
    /// `client_max_body_size`).
    pub max_batch_bytes: usize,
    /// Fallback poll delay when the virtual file system (VFS) has no notifier (defaults to
    /// `1_000` milliseconds).
    pub fallback_poll_interval: Duration,
}

impl Default for TriggerInboxConfig {
    fn default() -> Self {
        Self {
            max_batch_chunks: 64,
            max_batch_bytes: 1_048_576,
            fallback_poll_interval: Duration::from_millis(1_000),
        }
    }
}

impl TriggerInboxConfig {
    /// Overrides the maximum stream chunks read per batch.
    #[must_use]
    pub const fn with_max_batch_chunks(mut self, max_batch_chunks: usize) -> Self {
        self.max_batch_chunks = max_batch_chunks;
        self
    }

    /// Overrides the maximum stream bytes read per batch.
    #[must_use]
    pub const fn with_max_batch_bytes(mut self, max_batch_bytes: usize) -> Self {
        self.max_batch_bytes = max_batch_bytes;
        self
    }

    /// Overrides the fallback poll delay when the stream VFS has no notifier.
    #[must_use]
    pub const fn with_fallback_poll_interval(mut self, fallback_poll_interval: Duration) -> Self {
        self.fallback_poll_interval = fallback_poll_interval;
        self
    }
}

/// Summary emitted by [`TriggerStreamReader`] after processing one non-empty batch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TriggerInboxBatchReport {
    /// Number of promises newly triggered in this batch.
    pub triggered: usize,
    /// Number of duplicate idempotent triggers in this batch.
    pub already_triggered: usize,
    /// Number of messages skipped due to malformed JSON or rejected trigger calls.
    pub rejected: usize,
    /// Next stream offset after this batch.
    pub next_offset: StreamOffset,
}

impl Default for TriggerInboxBatchReport {
    fn default() -> Self {
        Self {
            triggered: 0,
            already_triggered: 0,
            rejected: 0,
            next_offset: StreamOffset::from_bytes(Vec::new()),
        }
    }
}

/// Stop handle for a running [`TriggerStreamReader`].
///
/// Calling [`Self::stop`] sets the stop flag and wakes any parked [`ResumeSignal`] immediately.
#[derive(Clone)]
pub struct TriggerStreamHandle {
    stop: Arc<AtomicBool>,
    active_signal: Arc<Mutex<Option<ResumeSignal>>>,
}

impl TriggerStreamHandle {
    /// Signals the reader task to stop cleanly and wakes it if parked on stream readiness.
    pub fn stop(&self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(signal) = self
            .active_signal
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()
        {
            signal.set(true);
        }
    }

    /// Returns `true` when [`Self::stop`] has been called.
    #[must_use]
    pub fn is_stopped(&self) -> bool {
        self.stop.load(Ordering::SeqCst)
    }
}

enum StepOutcome {
    Batch(TriggerInboxBatchReport),
    Closed,
    Park(ResumeSignal, StreamOffset),
    Delay(StreamOffset),
    ErrorDelay,
}

type StepFuture = Pin<Box<dyn Future<Output = StepOutcome> + Send>>;

enum ReaderState {
    Idle,
    Running(FutureTask<StepFuture>),
}

/// Valtron [`TaskIterator`] that reads [`TriggerStreamMessage`] batches from a durable stream and
/// delivers them to [`PromiseServer::trigger_promise`].
pub struct TriggerStreamReader<S: PromiseStore + 'static> {
    service: Arc<DurableService<DurableStream>>,
    name: StreamName,
    from: ReadFrom,
    server: Arc<PromiseServer<S>>,
    config: TriggerInboxConfig,
    stop: Arc<AtomicBool>,
    active_signal: Arc<Mutex<Option<ResumeSignal>>>,
    state: ReaderState,
}

impl<S: PromiseStore + 'static> TriggerStreamReader<S> {
    /// Builds a [`TriggerStreamReader`] and its paired [`TriggerStreamHandle`] over `stream`.
    #[must_use]
    pub fn new(
        stream: DurableStream,
        name: StreamName,
        from: ReadFrom,
        server: Arc<PromiseServer<S>>,
        config: TriggerInboxConfig,
    ) -> (Self, TriggerStreamHandle) {
        Self::from_service(
            Arc::new(DurableService::new(stream)),
            name,
            from,
            server,
            config,
        )
    }

    /// Builds a [`TriggerStreamReader`] and its paired [`TriggerStreamHandle`] over an existing
    /// [`DurableService`].
    #[must_use]
    pub fn from_service(
        service: Arc<DurableService<DurableStream>>,
        name: StreamName,
        from: ReadFrom,
        server: Arc<PromiseServer<S>>,
        config: TriggerInboxConfig,
    ) -> (Self, TriggerStreamHandle) {
        let stop = Arc::new(AtomicBool::new(false));
        let active_signal = Arc::new(Mutex::new(None));
        let handle = TriggerStreamHandle {
            stop: Arc::clone(&stop),
            active_signal: Arc::clone(&active_signal),
        };
        let reader = Self {
            service,
            name,
            from,
            server,
            config,
            stop,
            active_signal,
            state: ReaderState::Idle,
        };
        (reader, handle)
    }

    /// Returns a [`TriggerStreamHandle`] that stops this reader cleanly.
    #[must_use]
    pub fn handle(&self) -> TriggerStreamHandle {
        TriggerStreamHandle {
            stop: Arc::clone(&self.stop),
            active_signal: Arc::clone(&self.active_signal),
        }
    }

    /// Schedules this [`TriggerStreamReader`] onto the active Valtron runtime and returns its stop
    /// handle.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError::InvalidRequest`] when Valtron cannot accept the task.
    #[cfg(feature = "multi")]
    pub fn start(self) -> Result<TriggerStreamHandle, PromiseServerError> {
        let handle = self.handle();
        foundation_core::valtron::send(self).map_err(|err| {
            PromiseServerError::InvalidRequest(format!(
                "valtron trigger reader start failed: {err}"
            ))
        })?;
        Ok(handle)
    }

    fn spawn_step(&mut self) {
        let service = Arc::clone(&self.service);
        let name = self.name.clone();
        let from = self.from.clone();
        let server = Arc::clone(&self.server);
        let config = self.config.clone();
        let stop = Arc::clone(&self.stop);
        let active_signal = Arc::clone(&self.active_signal);
        let fut: StepFuture = Box::pin(async move {
            run_inbox_step(service, name, from, server, config, stop, active_signal).await
        });
        self.state = ReaderState::Running(from_future(fut));
    }
}

async fn process_chunks<S: PromiseStore + 'static>(
    server: &PromiseServer<S>,
    chunks: Vec<Chunk>,
    next_offset: StreamOffset,
) -> TriggerInboxBatchReport {
    let mut report = TriggerInboxBatchReport {
        triggered: 0,
        already_triggered: 0,
        rejected: 0,
        next_offset,
    };
    for chunk in chunks {
        let Ok(message) = serde_json::from_slice::<TriggerStreamMessage>(chunk.as_bytes()) else {
            report.rejected += 1;
            continue;
        };
        match server.trigger_promise(message.request).await {
            Ok(TriggerOutcome::Triggered(_)) => report.triggered += 1,
            Ok(TriggerOutcome::AlreadyTriggered(_)) => report.already_triggered += 1,
            Err(_) => report.rejected += 1,
        }
    }
    report
}

async fn run_inbox_step<S: PromiseStore + 'static>(
    service: Arc<DurableService<DurableStream>>,
    name: StreamName,
    from: ReadFrom,
    server: Arc<PromiseServer<S>>,
    config: TriggerInboxConfig,
    stop: Arc<AtomicBool>,
    active_signal: Arc<Mutex<Option<ResumeSignal>>>,
) -> StepOutcome {
    let limit = ReadLimit::new(Some(config.max_batch_bytes), Some(config.max_batch_chunks));
    let Ok(page) = service.read(&name, ReadRequest { from, limit }).await else {
        return StepOutcome::ErrorDelay;
    };

    if !page.chunks.is_empty() {
        let report = process_chunks(server.as_ref(), page.chunks, page.cursor.next).await;
        return StepOutcome::Batch(report);
    }

    if page.cursor.closed {
        return StepOutcome::Closed;
    }

    if let Some(notifier) = service.notifier(&name) {
        let signal = ResumeSignal::new(false);
        {
            let mut slot = active_signal.lock().unwrap_or_else(PoisonError::into_inner);
            *slot = Some(signal.clone());
        }
        if stop.load(Ordering::SeqCst) {
            signal.set(true);
            return StepOutcome::Closed;
        }
        let cb_signal = signal.clone();
        notifier.register(Box::new(move || cb_signal.set(true)));

        let recheck_req = ReadRequest {
            from: ReadFrom::Offset(page.cursor.next.clone()),
            limit,
        };
        match service.read(&name, recheck_req).await {
            Ok(recheck) if !recheck.chunks.is_empty() => {
                let report =
                    process_chunks(server.as_ref(), recheck.chunks, recheck.cursor.next).await;
                StepOutcome::Batch(report)
            }
            Ok(recheck) if recheck.cursor.closed => StepOutcome::Closed,
            Ok(recheck) => StepOutcome::Park(signal, recheck.cursor.next),
            Err(_) => StepOutcome::ErrorDelay,
        }
    } else {
        StepOutcome::Delay(page.cursor.next)
    }
}

impl<S: PromiseStore + 'static> TaskIterator for TriggerStreamReader<S> {
    type Ready = TriggerInboxBatchReport;
    type Pending = ();

    fn next_status(&mut self, ctx: Ctx) -> Option<TaskStatus<Self::Ready, Self::Pending>> {
        if self.stop.load(Ordering::SeqCst) {
            return None;
        }

        if matches!(self.state, ReaderState::Idle) {
            self.spawn_step();
        }

        let ReaderState::Running(task) = &mut self.state else {
            return Some(TaskStatus::Delayed(self.config.fallback_poll_interval));
        };

        match task.next_status(ctx) {
            Some(TaskStatus::Ready(outcome)) => {
                self.state = ReaderState::Idle;
                match outcome {
                    StepOutcome::Batch(report) => {
                        self.from = ReadFrom::Offset(report.next_offset.clone());
                        *self
                            .active_signal
                            .lock()
                            .unwrap_or_else(PoisonError::into_inner) = None;
                        Some(TaskStatus::Ready(report))
                    }
                    StepOutcome::Closed => {
                        *self
                            .active_signal
                            .lock()
                            .unwrap_or_else(PoisonError::into_inner) = None;
                        None
                    }
                    StepOutcome::Park(signal, next_offset) => {
                        self.from = ReadFrom::Offset(next_offset);
                        if self.stop.load(Ordering::SeqCst) {
                            return None;
                        }
                        Some(TaskStatus::Depends(share_readiness(signal)))
                    }
                    StepOutcome::Delay(next_offset) => {
                        self.from = ReadFrom::Offset(next_offset);
                        Some(TaskStatus::Delayed(self.config.fallback_poll_interval))
                    }
                    StepOutcome::ErrorDelay => {
                        Some(TaskStatus::Delayed(self.config.fallback_poll_interval))
                    }
                }
            }
            None => {
                self.state = ReaderState::Idle;
                Some(TaskStatus::Delayed(self.config.fallback_poll_interval))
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
