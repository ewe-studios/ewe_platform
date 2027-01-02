//! Atomic six-state execution lifecycle, bounded Valtron event queue, and resource tracking.
//!
//! Each execution owns an unforgeable token, a bounded `EventQueue`, a reserved
//! out-of-band terminal slot, a redacted diagnostic log, and an injected clock
//! for deadline and backpressure-aware idle-chunk tracking.

use std::collections::BTreeMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicU8, AtomicUsize, Ordering};
use std::sync::Arc;
use std::task::{Context, Poll, Waker};

use foundation_compact::{Duration, Instant};
use foundation_context::sync::Mutex;
use foundation_context::Clock;
use foundation_core::valtron::{EventQueue, SendWakeCallback};
use serde::{Deserialize, Serialize};

use crate::config::{DiagnosticOverflowPolicy, ExecutionLimits};
use crate::error::StructuredError;
use crate::redaction::SecretRedactor;

/// Six lifecycle states of one isolated provider execution.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExecutionState {
    /// Initial active state before the first non-completion chunk arrives.
    Pending,
    /// Active state after sequence `0` enters the stream.
    Streaming,
    /// Terminal success state after a valid completion event.
    Completed,
    /// Terminal failure state after an error or protocol violation.
    Failed,
    /// Terminal aborted state triggered by caller cancel or consumer drop.
    Cancelled,
    /// Terminal timeout state triggered by deadline or active idle expiry.
    TimedOut,
}

impl ExecutionState {
    const PENDING_U8: u8 = 0;
    const STREAMING_U8: u8 = 1;
    const COMPLETED_U8: u8 = 2;
    const FAILED_U8: u8 = 3;
    const CANCELLED_U8: u8 = 4;
    const TIMED_OUT_U8: u8 = 5;

    /// Returns `true` when this state is terminal and absorbing.
    #[must_use]
    pub const fn is_terminal(self) -> bool {
        matches!(
            self,
            Self::Completed | Self::Failed | Self::Cancelled | Self::TimedOut
        )
    }

    const fn as_u8(self) -> u8 {
        match self {
            Self::Pending => Self::PENDING_U8,
            Self::Streaming => Self::STREAMING_U8,
            Self::Completed => Self::COMPLETED_U8,
            Self::Failed => Self::FAILED_U8,
            Self::Cancelled => Self::CANCELLED_U8,
            Self::TimedOut => Self::TIMED_OUT_U8,
        }
    }

    const fn from_u8(value: u8) -> Self {
        match value {
            Self::STREAMING_U8 => Self::Streaming,
            Self::COMPLETED_U8 => Self::Completed,
            Self::FAILED_U8 => Self::Failed,
            Self::CANCELLED_U8 => Self::Cancelled,
            Self::TIMED_OUT_U8 => Self::TimedOut,
            _ => Self::Pending,
        }
    }
}

/// Typed payload carried by one ordered stream event.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum StreamEventPayload {
    /// Incremental generated text chunk.
    TextChunk {
        /// Redacted text delta.
        text: String,
    },
    /// Incremental or complete tool call emitted by the adapter.
    ToolCall {
        /// Tool call correlation identifier.
        id: String,
        /// Target tool name.
        name: String,
        /// Serialized tool arguments.
        arguments: String,
    },
    /// Token usage counters reported by the provider.
    UsageUpdate {
        /// Prompt input token count.
        input_tokens: u64,
        /// Generated output token count.
        output_tokens: u64,
        /// Combined total token count.
        total_tokens: u64,
    },
    /// Final success marker terminating the stream.
    Completion {
        /// Provider stop reason string.
        stop_reason: String,
    },
}

/// One ordered, redacted event delivered to the stream consumer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StreamEvent {
    /// Contiguous zero-based sequence number assigned by the runtime.
    pub sequence: u64,
    /// Typed event content.
    pub payload: StreamEventPayload,
    /// Optional redacted auxiliary metadata attributes.
    #[serde(default)]
    pub metadata: BTreeMap<String, String>,
}

/// Bounded, secret-redacted diagnostic log captured during one execution.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiagnosticLog {
    /// Captured redacted diagnostic log lines.
    pub entries: Vec<String>,
    /// Current combined byte size of stored entries.
    pub total_bytes: usize,
    /// Configured maximum byte cap for this log.
    pub max_bytes: usize,
}

impl DiagnosticLog {
    /// Creates an empty diagnostic log with the configured byte cap.
    #[must_use]
    pub const fn new(max_bytes: usize) -> Self {
        Self {
            entries: Vec::new(),
            total_bytes: 0,
            max_bytes,
        }
    }

    /// Redacts and appends one diagnostic line while enforcing `max_bytes`.
    ///
    /// # Errors
    ///
    /// Returns `ResourceLimit` when `policy` is `FailWithResourceLimit` and the
    /// redacted entry would exceed `max_bytes`.
    pub fn append(
        &mut self,
        raw_line: &str,
        redactor: &SecretRedactor,
        policy: DiagnosticOverflowPolicy,
    ) -> Result<(), StructuredError> {
        let redacted = redactor.redact_str(raw_line);
        let entry_bytes = redacted.len();
        if self.total_bytes.saturating_add(entry_bytes) > self.max_bytes {
            match policy {
                DiagnosticOverflowPolicy::FailWithResourceLimit => {
                    return Err(StructuredError::resource_limit(format!(
                        "diagnostic log exceeded configured {} byte limit",
                        self.max_bytes
                    )));
                }
                DiagnosticOverflowPolicy::Truncate => {
                    let remaining = self.max_bytes.saturating_sub(self.total_bytes);
                    if remaining == 0 {
                        return Ok(());
                    }
                    let truncated = truncate_utf8_prefix(&redacted, remaining);
                    self.total_bytes = self.total_bytes.saturating_add(truncated.len());
                    self.entries.push(truncated.to_string());
                    return Ok(());
                }
            }
        }
        self.total_bytes = self.total_bytes.saturating_add(entry_bytes);
        self.entries.push(redacted);
        Ok(())
    }
}

fn truncate_utf8_prefix(text: &str, max_bytes: usize) -> &str {
    if text.len() <= max_bytes {
        return text;
    }
    let mut end = max_bytes;
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}

/// Observable live resource counters proving leak-free teardown after termination.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResourceSnapshot {
    /// Count of currently running executions.
    pub active_executions: usize,
    /// Count of in-flight outbound network handles.
    pub open_network_handles: usize,
    /// Count of active deadline or idle watchdog timers.
    pub active_timers: usize,
    /// Indicates whether the execution stream is closed.
    pub stream_closed: bool,
    /// Indicates whether the isolate or worker context has been reclaimed.
    pub isolate_reclaimed: bool,
}

/// Shared atomic resource counters tracked by a runtime instance.
#[derive(Debug, Default)]
pub struct RuntimeResourceCounters {
    active_executions: AtomicUsize,
    open_network_handles: AtomicUsize,
    active_timers: AtomicUsize,
}

impl RuntimeResourceCounters {
    /// Creates a new zeroed counter tracker.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Acquires one active execution slot within `max_concurrent`.
    ///
    /// # Errors
    ///
    /// Returns `ResourceLimit` when `max_concurrent` executions are already running.
    pub fn try_acquire_execution(&self, max_concurrent: usize) -> Result<(), StructuredError> {
        let mut current = self.active_executions.load(Ordering::SeqCst);
        loop {
            if current >= max_concurrent {
                return Err(StructuredError::resource_limit(format!(
                    "active executions reached configured maximum ({max_concurrent})"
                )));
            }
            match self.active_executions.compare_exchange(
                current,
                current + 1,
                Ordering::SeqCst,
                Ordering::SeqCst,
            ) {
                Ok(_) => return Ok(()),
                Err(actual) => current = actual,
            }
        }
    }

    /// Releases one active execution slot.
    pub fn release_execution(&self) {
        saturating_dec(&self.active_executions);
    }

    /// Increments the count of open network handles.
    pub fn acquire_network_handle(&self) {
        self.open_network_handles.fetch_add(1, Ordering::SeqCst);
    }

    /// Decrements the count of open network handles.
    pub fn release_network_handle(&self) {
        saturating_dec(&self.open_network_handles);
    }

    /// Increments the count of active watchdog timers.
    pub fn acquire_timer(&self) {
        self.active_timers.fetch_add(1, Ordering::SeqCst);
    }

    /// Decrements the count of active watchdog timers.
    pub fn release_timer(&self) {
        saturating_dec(&self.active_timers);
    }

    /// Captures a runtime-level resource snapshot.
    #[must_use]
    pub fn snapshot(&self, stream_closed: bool, isolate_reclaimed: bool) -> ResourceSnapshot {
        ResourceSnapshot {
            active_executions: self.active_executions.load(Ordering::SeqCst),
            open_network_handles: self.open_network_handles.load(Ordering::SeqCst),
            active_timers: self.active_timers.load(Ordering::SeqCst),
            stream_closed,
            isolate_reclaimed,
        }
    }
}

/// Resource Acquisition Is Initialization (RAII) guard for one open network handle.
#[derive(Debug)]
pub struct NetworkHandleGuard {
    counters: Arc<RuntimeResourceCounters>,
}

impl NetworkHandleGuard {
    /// Acquires one network handle counter and releases it automatically on drop.
    #[must_use]
    pub fn acquire(counters: Arc<RuntimeResourceCounters>) -> Self {
        counters.acquire_network_handle();
        Self { counters }
    }
}

impl Drop for NetworkHandleGuard {
    fn drop(&mut self) {
        self.counters.release_network_handle();
    }
}

/// RAII guard for one active watchdog timer.
#[derive(Debug)]
pub struct TimerGuard {
    counters: Arc<RuntimeResourceCounters>,
}

impl TimerGuard {
    /// Acquires one timer counter and releases it automatically on drop.
    #[must_use]
    pub fn acquire(counters: Arc<RuntimeResourceCounters>) -> Self {
        counters.acquire_timer();
        Self { counters }
    }
}

impl Drop for TimerGuard {
    fn drop(&mut self) {
        self.counters.release_timer();
    }
}

type AbortCallback = Box<dyn FnOnce() + Send + 'static>;

/// Cooperative and preemptive abort signal shared between caller, watchdogs, and transport.
#[derive(Clone, Default)]
pub struct AbortToken {
    inner: Arc<AbortTokenInner>,
}

#[derive(Default)]
struct AbortTokenInner {
    aborted: AtomicBool,
    callbacks: Mutex<Vec<AbortCallback>>,
    wakers: Mutex<Vec<Waker>>,
}

impl std::fmt::Debug for AbortToken {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AbortToken")
            .field("aborted", &self.is_aborted())
            .finish()
    }
}

impl AbortToken {
    /// Creates a fresh non-aborted token.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns `true` after `abort()` has fired.
    #[must_use]
    pub fn is_aborted(&self) -> bool {
        self.inner.aborted.load(Ordering::SeqCst)
    }

    /// Registers a callback that runs immediately if already aborted, or once on abort.
    pub fn on_abort(&self, callback: impl FnOnce() + Send + 'static) {
        if self.is_aborted() {
            callback();
            return;
        }
        let mut guard = recover_lock!(self.inner.callbacks.lock());
        if self.is_aborted() {
            drop(guard);
            callback();
            return;
        }
        guard.push(Box::new(callback));
    }

    /// Triggers the abort signal once, firing every registered callback and waking waiters.
    pub fn abort(&self) {
        if self.inner.aborted.swap(true, Ordering::SeqCst) {
            return;
        }
        let callbacks = {
            let mut guard = recover_lock!(self.inner.callbacks.lock());
            std::mem::take(&mut *guard)
        };
        for callback in callbacks {
            callback();
        }
        let wakers = {
            let mut guard = recover_lock!(self.inner.wakers.lock());
            std::mem::take(&mut *guard)
        };
        for waker in wakers {
            waker.wake();
        }
    }

    /// Returns a future that resolves when this token aborts.
    #[must_use]
    pub fn aborted(&self) -> AbortFuture {
        AbortFuture {
            token: self.clone(),
        }
    }
}

/// Future resolving as soon as its `AbortToken` fires.
pub struct AbortFuture {
    token: AbortToken,
}

impl Future for AbortFuture {
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        if self.token.is_aborted() {
            return Poll::Ready(());
        }
        {
            let mut guard = recover_lock!(self.token.inner.wakers.lock());
            guard.push(cx.waker().clone());
        }
        if self.token.is_aborted() {
            Poll::Ready(())
        } else {
            Poll::Pending
        }
    }
}

/// Reserved terminal item held outside the bounded `EventQueue`.
#[derive(Debug, Clone)]
enum TerminalOutcome {
    Completed(StreamEvent),
    Error(StructuredError),
}

/// Non-blocking outcome of one consumer read from `ExecutionChannel`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TryPopOutcome {
    /// Delivered one ordered stream event.
    Event(StreamEvent),
    /// Delivered the single terminal structured error.
    Error(StructuredError),
    /// No item is currently available and the execution is still active.
    Pending,
    /// Execution reached a terminal state and all deliverable items finished.
    Ended,
}

/// Result of attempting to emit one event from an adapter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmitOutcome {
    /// Event entered the bounded queue with the assigned zero-based sequence number.
    Enqueued(u64),
    /// Completion event committed via the reserved terminal slot with its sequence number.
    Completed(u64),
    /// Emission arrived after a terminal state and dropped without mutating state.
    DroppedPostTerminal,
}

#[derive(Debug)]
struct IdleTimerState {
    accumulated_active: Duration,
    active_since: Option<Instant>,
    paused_for_backpressure: bool,
}

/// Shared execution state machine, bounded `EventQueue`, and reserved terminal slot.
pub struct ExecutionChannel {
    execution_token: String,
    state: AtomicU8,
    next_sequence: AtomicU64,
    emit_lock: Mutex<()>,
    queue: EventQueue<StreamEvent>,
    terminal_slot: Mutex<Option<TerminalOutcome>>,
    terminal_delivered: AtomicBool,
    clock: Arc<dyn Clock>,
    started_at: Instant,
    idle_timer: Mutex<IdleTimerState>,
    diagnostic_log: Mutex<DiagnosticLog>,
    redactor: Arc<SecretRedactor>,
    limits: ExecutionLimits,
    abort: AbortToken,
    counters: Arc<RuntimeResourceCounters>,
    execution_released: AtomicBool,
    stream_closed: AtomicBool,
    isolate_reclaimed: AtomicBool,
    consumer_wakers: Mutex<Vec<Waker>>,
    valtron_wakers: Mutex<Vec<SendWakeCallback>>,
    vacancy_wakers: Mutex<Vec<Waker>>,
}

impl std::fmt::Debug for ExecutionChannel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ExecutionChannel")
            .field("state", &self.state())
            .field("next_sequence", &self.next_sequence.load(Ordering::SeqCst))
            .field("queue_len", &self.queue.len())
            .field("stream_closed", &self.stream_closed.load(Ordering::SeqCst))
            .field(
                "isolate_reclaimed",
                &self.isolate_reclaimed.load(Ordering::SeqCst),
            )
            .finish_non_exhaustive()
    }
}

impl ExecutionChannel {
    /// Creates a new `Pending` execution channel with bounded queue and reserved terminal slot.
    #[must_use]
    pub fn new(
        execution_token: String,
        limits: ExecutionLimits,
        redactor: Arc<SecretRedactor>,
        clock: Arc<dyn Clock>,
        counters: Arc<RuntimeResourceCounters>,
    ) -> Arc<Self> {
        let now = clock.now();
        let queue = EventQueue::bounded(limits.queue_capacity);
        let max_diag = limits.max_diagnostic_bytes;
        Arc::new(Self {
            execution_token,
            state: AtomicU8::new(ExecutionState::Pending.as_u8()),
            next_sequence: AtomicU64::new(0),
            emit_lock: Mutex::new(()),
            queue,
            terminal_slot: Mutex::new(None),
            terminal_delivered: AtomicBool::new(false),
            clock,
            started_at: now,
            idle_timer: Mutex::new(IdleTimerState {
                accumulated_active: Duration::ZERO,
                active_since: Some(now),
                paused_for_backpressure: false,
            }),
            diagnostic_log: Mutex::new(DiagnosticLog::new(max_diag)),
            redactor,
            limits,
            abort: AbortToken::new(),
            counters,
            execution_released: AtomicBool::new(false),
            stream_closed: AtomicBool::new(false),
            isolate_reclaimed: AtomicBool::new(false),
            consumer_wakers: Mutex::new(Vec::new()),
            valtron_wakers: Mutex::new(Vec::new()),
            vacancy_wakers: Mutex::new(Vec::new()),
        })
    }

    /// Returns the unforgeable per-execution stream token.
    #[must_use]
    pub fn execution_token(&self) -> &str {
        &self.execution_token
    }

    /// Verifies that a supplied handle token matches this execution's unforgeable token.
    ///
    /// # Errors
    ///
    /// Returns `AdapterRuntime` when the token does not match.
    pub fn verify_token(&self, candidate: &str) -> Result<(), StructuredError> {
        if candidate == self.execution_token {
            Ok(())
        } else {
            Err(StructuredError::adapter_runtime(
                "forged or mismatched execution stream handle",
            ))
        }
    }

    /// Returns the current atomic `ExecutionState`.
    #[must_use]
    pub fn state(&self) -> ExecutionState {
        ExecutionState::from_u8(self.state.load(Ordering::SeqCst))
    }

    /// Returns the shared `AbortToken`.
    #[must_use]
    pub fn abort_token(&self) -> AbortToken {
        self.abort.clone()
    }

    /// Returns the configured execution limits.
    #[must_use]
    pub fn limits(&self) -> &ExecutionLimits {
        &self.limits
    }

    /// Returns the secret redactor for this execution.
    #[must_use]
    pub fn redactor(&self) -> &Arc<SecretRedactor> {
        &self.redactor
    }

    /// Returns the shared resource counters.
    #[must_use]
    pub fn counters(&self) -> &Arc<RuntimeResourceCounters> {
        &self.counters
    }

    /// Returns elapsed total execution duration from the injected clock.
    #[must_use]
    pub fn total_elapsed(&self) -> Duration {
        self.clock.now().saturating_duration_since(self.started_at)
    }

    /// Returns active idle duration excluding backpressure pause intervals.
    #[must_use]
    pub fn active_idle_elapsed(&self) -> Duration {
        let guard = recover_lock!(self.idle_timer.lock());
        let current = guard.active_since.map_or(Duration::ZERO, |since| {
            self.clock.now().saturating_duration_since(since)
        });
        guard.accumulated_active.saturating_add(current)
    }

    /// Returns `true` when the producer is currently paused on a full bounded queue.
    #[must_use]
    pub fn is_in_backpressure(&self) -> bool {
        let guard = recover_lock!(self.idle_timer.lock());
        guard.paused_for_backpressure
    }

    /// Pauses the idle-chunk timer while total execution deadline continues ticking.
    pub fn pause_idle_for_backpressure(&self) {
        let now = self.clock.now();
        let mut guard = recover_lock!(self.idle_timer.lock());
        if !guard.paused_for_backpressure {
            if let Some(since) = guard.active_since.take() {
                guard.accumulated_active = guard
                    .accumulated_active
                    .saturating_add(now.saturating_duration_since(since));
            }
            guard.paused_for_backpressure = true;
        }
    }

    /// Resumes the idle-chunk timer after backpressure clears.
    pub fn resume_idle_after_backpressure(&self) {
        let now = self.clock.now();
        let mut guard = recover_lock!(self.idle_timer.lock());
        if guard.paused_for_backpressure {
            guard.paused_for_backpressure = false;
            guard.active_since = Some(now);
        }
    }

    /// Resets the active idle-chunk timer upon successful chunk emission.
    pub fn reset_idle_timer(&self) {
        let now = self.clock.now();
        let mut guard = recover_lock!(self.idle_timer.lock());
        guard.accumulated_active = Duration::ZERO;
        guard.paused_for_backpressure = false;
        guard.active_since = Some(now);
    }

    /// Checks whether the total execution deadline or active idle-chunk timeout has expired.
    #[must_use]
    pub fn check_timeouts(&self) -> Option<StructuredError> {
        if self.state().is_terminal() {
            return None;
        }
        let total_limit = Duration::from_millis(self.limits.total_deadline_ms);
        if self.total_elapsed() >= total_limit {
            return Some(StructuredError::timeout(format!(
                "execution exceeded total deadline of {} ms",
                self.limits.total_deadline_ms
            )));
        }
        if !self.is_in_backpressure() {
            let idle_limit = Duration::from_millis(self.limits.idle_chunk_timeout_ms);
            if self.active_idle_elapsed() >= idle_limit {
                return Some(StructuredError::timeout(format!(
                    "execution exceeded idle-chunk timeout of {} ms",
                    self.limits.idle_chunk_timeout_ms
                )));
            }
        }
        None
    }

    /// Appends one redacted diagnostic line within `max_diagnostic_bytes`.
    ///
    /// # Errors
    ///
    /// Returns `ResourceLimit` when the diagnostic log overflows under `FailWithResourceLimit`.
    pub fn record_diagnostic_log(&self, line: &str) -> Result<(), StructuredError> {
        if self.state().is_terminal() {
            return Ok(());
        }
        let mut guard = recover_lock!(self.diagnostic_log.lock());
        guard.append(line, &self.redactor, self.limits.diagnostic_overflow_policy)
    }

    /// Returns a cloned snapshot of the captured redacted diagnostic log.
    #[must_use]
    pub fn diagnostic_log(&self) -> DiagnosticLog {
        recover_lock!(self.diagnostic_log.lock()).clone()
    }

    /// Marks the isolate or edge worker context as reclaimed and releases the execution slot once.
    pub fn mark_isolate_reclaimed(&self) {
        self.isolate_reclaimed.store(true, Ordering::SeqCst);
        self.stream_closed.store(true, Ordering::SeqCst);
        let _ = self.queue.close();
        if !self.execution_released.swap(true, Ordering::SeqCst) {
            self.counters.release_execution();
        }
        self.wake_all();
    }

    /// Captures the current `ResourceSnapshot` for this execution and its runtime.
    #[must_use]
    pub fn resource_snapshot(&self) -> ResourceSnapshot {
        self.counters.snapshot(
            self.stream_closed.load(Ordering::SeqCst) || self.queue.is_closed(),
            self.isolate_reclaimed.load(Ordering::SeqCst),
        )
    }

    /// Emits one stream event, validating token and size, redacting secrets, and applying backpressure.
    ///
    /// # Errors
    ///
    /// Returns `AdapterRuntime` when the handle token is forged or the event exceeds `max_event_bytes`.
    #[tracing::instrument(skip(self, token, payload, metadata))]
    pub async fn emit_event(
        self: &Arc<Self>,
        token: &str,
        payload: StreamEventPayload,
        metadata: BTreeMap<String, String>,
    ) -> Result<EmitOutcome, StructuredError> {
        self.verify_token(token)?;

        if self.state().is_terminal() {
            return Ok(EmitOutcome::DroppedPostTerminal);
        }

        // Enforce max_event_bytes on serialized event representation.
        let estimated_size = estimate_event_bytes(&payload, &metadata);
        if estimated_size > self.limits.max_event_bytes {
            let err = StructuredError::adapter_runtime(format!(
                "stream event size {estimated_size} exceeds configured {} byte limit",
                self.limits.max_event_bytes
            ));
            let _ = self.commit_failure(err.clone());
            return Err(self.redactor.redact_error(err));
        }

        // Redact secrets before storing or delivering.
        let provisional = self.redactor.redact_event(StreamEvent {
            sequence: 0,
            payload,
            metadata,
        });

        if matches!(provisional.payload, StreamEventPayload::Completion { .. }) {
            let seq = {
                let _emit_guard = recover_lock!(self.emit_lock.lock());
                let mut slot = recover_lock!(self.terminal_slot.lock());
                if !self.try_transition_to_terminal(ExecutionState::Completed) {
                    return Ok(EmitOutcome::DroppedPostTerminal);
                }
                let seq = self.next_sequence.fetch_add(1, Ordering::SeqCst);
                let final_event = StreamEvent {
                    sequence: seq,
                    payload: provisional.payload,
                    metadata: provisional.metadata,
                };
                *slot = Some(TerminalOutcome::Completed(final_event));
                let _ = self.queue.close();
                self.stream_closed.store(true, Ordering::SeqCst);
                seq
            };
            tracing::debug!(
                sequence = seq,
                "committed completion via reserved terminal slot"
            );
            self.wake_all();
            return Ok(EmitOutcome::Completed(seq));
        }

        let mut pending_payload = Some((provisional.payload, provisional.metadata));
        loop {
            if self.state().is_terminal() {
                self.resume_idle_after_backpressure();
                return Ok(EmitOutcome::DroppedPostTerminal);
            }

            {
                let _emit_guard = recover_lock!(self.emit_lock.lock());
                if self.state().is_terminal() {
                    self.resume_idle_after_backpressure();
                    return Ok(EmitOutcome::DroppedPostTerminal);
                }
                if !self.queue.is_full() {
                    let (ev_payload, ev_meta) = pending_payload.take().unwrap_or_else(|| {
                        (
                            StreamEventPayload::TextChunk {
                                text: String::new(),
                            },
                            BTreeMap::new(),
                        )
                    });
                    let seq = self.next_sequence.fetch_add(1, Ordering::SeqCst);
                    if seq == 0 {
                        let _ = self.state.compare_exchange(
                            ExecutionState::Pending.as_u8(),
                            ExecutionState::Streaming.as_u8(),
                            Ordering::SeqCst,
                            Ordering::SeqCst,
                        );
                    }
                    let event = StreamEvent {
                        sequence: seq,
                        payload: ev_payload,
                        metadata: ev_meta,
                    };
                    if let Err(push_err) = self.queue.push(event) {
                        // Queue closed concurrently before push.
                        drop(push_err);
                        self.resume_idle_after_backpressure();
                        return Ok(EmitOutcome::DroppedPostTerminal);
                    }
                    self.reset_idle_timer();
                    self.wake_consumers();
                    return Ok(EmitOutcome::Enqueued(seq));
                }
            }

            // Bounded queue is full: suspend emission and pause idle-chunk timer while total deadline ticks.
            self.pause_idle_for_backpressure();
            tracing::debug!("bounded event queue full; pausing idle timer for backpressure");
            VacancyFuture {
                channel: Arc::clone(self),
            }
            .await;
            self.resume_idle_after_backpressure();
        }
    }

    /// Atomically commits `Failed` via the reserved terminal slot while preserving queued events to drain.
    ///
    /// Returns `true` when this call won first-terminal-state arbitration.
    #[tracing::instrument(skip(self, error), fields(category = %error.category))]
    pub fn commit_failure(&self, error: StructuredError) -> bool {
        let redacted = self.redactor.redact_error(error);
        {
            let _emit_guard = recover_lock!(self.emit_lock.lock());
            let mut slot = recover_lock!(self.terminal_slot.lock());
            if !self.try_transition_to_terminal(ExecutionState::Failed) {
                return false;
            }
            *slot = Some(TerminalOutcome::Error(redacted));
            let _ = self.queue.close();
            self.stream_closed.store(true, Ordering::SeqCst);
        }
        self.abort.abort();
        self.wake_all();
        true
    }

    /// Atomically commits `Cancelled`, drops unread buffered events immediately, and triggers abort hooks.
    ///
    /// Idempotent when already in any terminal state.
    #[tracing::instrument(skip(self, reason))]
    pub fn commit_cancel(&self, reason: impl Into<String>) -> bool {
        let redacted = self
            .redactor
            .redact_error(StructuredError::cancellation(reason));
        {
            let _emit_guard = recover_lock!(self.emit_lock.lock());
            let mut slot = recover_lock!(self.terminal_slot.lock());
            if !self.try_transition_to_terminal(ExecutionState::Cancelled) {
                return false;
            }
            let _ = self.queue.close();
            self.drop_buffered_events();
            *slot = Some(TerminalOutcome::Error(redacted));
            self.stream_closed.store(true, Ordering::SeqCst);
        }
        self.abort.abort();
        self.wake_all();
        true
    }

    /// Atomically commits `TimedOut`, drops unread buffered events immediately, and triggers abort hooks.
    #[tracing::instrument(skip(self, error))]
    pub fn commit_timeout(&self, error: StructuredError) -> bool {
        let redacted = self.redactor.redact_error(error);
        {
            let _emit_guard = recover_lock!(self.emit_lock.lock());
            let mut slot = recover_lock!(self.terminal_slot.lock());
            if !self.try_transition_to_terminal(ExecutionState::TimedOut) {
                return false;
            }
            let _ = self.queue.close();
            self.drop_buffered_events();
            *slot = Some(TerminalOutcome::Error(redacted));
            self.stream_closed.store(true, Ordering::SeqCst);
        }
        self.abort.abort();
        self.wake_all();
        true
    }

    /// Attempts to pop the next deliverable event or terminal error without blocking.
    #[must_use]
    pub fn try_pop_for_consumer(&self) -> TryPopOutcome {
        let current_state = self.state();

        // Cancelled and TimedOut drop unread buffered events immediately.
        if matches!(
            current_state,
            ExecutionState::Cancelled | ExecutionState::TimedOut
        ) {
            self.drop_buffered_events();
        } else if let Ok(event) = self.queue.pop() {
            // Drain queued prior events in strict FIFO order for Active, Completed, and Failed.
            self.wake_vacancy();
            return TryPopOutcome::Event(event);
        }

        // Queue is empty (or aborted): check reserved terminal slot if execution reached a terminal state.
        if self.state().is_terminal() {
            let terminal = {
                let mut slot = recover_lock!(self.terminal_slot.lock());
                let terminal_state = self.state();
                if matches!(
                    terminal_state,
                    ExecutionState::Cancelled | ExecutionState::TimedOut
                ) {
                    self.drop_buffered_events();
                } else if let Ok(event) = self.queue.pop() {
                    // Drain items pushed before the terminal transition while holding the slot lock.
                    drop(slot);
                    self.wake_vacancy();
                    return TryPopOutcome::Event(event);
                }
                slot.take()
            };
            if let Some(outcome) = terminal {
                self.terminal_delivered.store(true, Ordering::SeqCst);
                return match outcome {
                    TerminalOutcome::Completed(event) => TryPopOutcome::Event(event),
                    TerminalOutcome::Error(err) => TryPopOutcome::Error(err),
                };
            }
            if self.terminal_delivered.load(Ordering::SeqCst) {
                return TryPopOutcome::Ended;
            }
            return TryPopOutcome::Pending;
        }

        TryPopOutcome::Pending
    }

    /// Registers an async `Waker` for the stream consumer.
    pub fn register_consumer_waker(&self, waker: Waker) {
        let mut guard = recover_lock!(self.consumer_wakers.lock());
        guard.push(waker);
    }

    /// Registers a Valtron `SendWakeCallback` for `WakeableStream` integration.
    pub fn register_valtron_wake(&self, cb: SendWakeCallback) {
        if !self.queue.is_empty() || self.state().is_terminal() {
            cb();
            return;
        }
        let mut guard = recover_lock!(self.valtron_wakers.lock());
        guard.push(cb);
    }

    fn try_transition_to_terminal(&self, target: ExecutionState) -> bool {
        let mut current = self.state.load(Ordering::SeqCst);
        loop {
            if ExecutionState::from_u8(current).is_terminal() {
                return false;
            }
            match self.state.compare_exchange(
                current,
                target.as_u8(),
                Ordering::SeqCst,
                Ordering::SeqCst,
            ) {
                Ok(_) => return true,
                Err(actual) => current = actual,
            }
        }
    }

    fn drop_buffered_events(&self) {
        while self.queue.pop().is_ok() {}
    }

    fn wake_consumers(&self) {
        let wakers = {
            let mut guard = recover_lock!(self.consumer_wakers.lock());
            std::mem::take(&mut *guard)
        };
        for waker in wakers {
            waker.wake();
        }
        let callbacks = {
            let mut guard = recover_lock!(self.valtron_wakers.lock());
            std::mem::take(&mut *guard)
        };
        for cb in callbacks {
            cb();
        }
    }

    fn wake_vacancy(&self) {
        let wakers = {
            let mut guard = recover_lock!(self.vacancy_wakers.lock());
            std::mem::take(&mut *guard)
        };
        for waker in wakers {
            waker.wake();
        }
    }

    fn wake_all(&self) {
        self.wake_consumers();
        self.wake_vacancy();
    }
}

struct VacancyFuture {
    channel: Arc<ExecutionChannel>,
}

impl Future for VacancyFuture {
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        if !self.channel.queue.is_full() || self.channel.state().is_terminal() {
            return Poll::Ready(());
        }
        {
            let mut guard = recover_lock!(self.channel.vacancy_wakers.lock());
            guard.push(cx.waker().clone());
        }
        if !self.channel.queue.is_full() || self.channel.state().is_terminal() {
            Poll::Ready(())
        } else {
            Poll::Pending
        }
    }
}

fn saturating_dec(counter: &AtomicUsize) {
    let mut current = counter.load(Ordering::SeqCst);
    loop {
        if current == 0 {
            return;
        }
        match counter.compare_exchange(current, current - 1, Ordering::SeqCst, Ordering::SeqCst) {
            Ok(_) => return,
            Err(actual) => current = actual,
        }
    }
}

fn estimate_event_bytes(
    payload: &StreamEventPayload,
    metadata: &BTreeMap<String, String>,
) -> usize {
    let payload_bytes = match payload {
        StreamEventPayload::TextChunk { text } => text.len(),
        StreamEventPayload::ToolCall {
            id,
            name,
            arguments,
        } => id.len() + name.len() + arguments.len(),
        StreamEventPayload::UsageUpdate { .. } => 24,
        StreamEventPayload::Completion { stop_reason } => stop_reason.len(),
    };
    let meta_bytes: usize = metadata.iter().map(|(k, v)| k.len() + v.len()).sum();
    payload_bytes.saturating_add(meta_bytes)
}
