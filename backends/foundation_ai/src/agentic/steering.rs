//! Steering queues & cancel signals (F13).
//!
//! WHY: The agent loop must be interruptible — the user can inject high-priority
//! messages (stop, pause, redirect) that should preempt current tool execution.
//!
//! WHAT: Two `EventQueue<Messages>` queues (priority for immediate
//! interrupt, follow-up for deferred injection) and an `Arc<AtomicU32>` cancel
//! signal carrying `CancelCode as u32`. Queue waits use `TaskStatus::Depends`
//! with the queue's readiness, so the loop never spins on Pending/Delayed. A
//! push wakes the parked task by itself.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, Weak};
use std::time::Duration;

use foundation_core::valtron::{
    share_readiness, EventQueue, EventReadiness, EventReadinessPtr, ReadinessNotifier,
    ReadinessWaker, ResumeSignal,
};

use crate::types::Messages;

// ---------------------------------------------------------------------------
// CancelCode

/// Cancellation/steering signal carried by an `Arc<AtomicU32>`.
/// The atomic holds one of these values as `u32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum CancelCode {
    /// No cancellation requested; normal execution.
    None = 0,
    /// Pause current work and handle priority messages first.
    PauseForPriority = 1,
    /// Abort current session entirely.
    Abort = 2,
}

impl CancelCode {
    /// Read the current cancel code from an atomic signal.
    pub fn load(signal: &Arc<AtomicU32>) -> Self {
        match signal.load(Ordering::SeqCst) {
            1 => CancelCode::PauseForPriority,
            2 => CancelCode::Abort,
            _ => CancelCode::None,
        }
    }

    /// Store this cancel code into an atomic signal.
    pub fn store(self, signal: &Arc<AtomicU32>) {
        signal.store(self as u32, Ordering::SeqCst);
    }

    /// Reset the signal to `None`.
    pub fn reset(signal: &Arc<AtomicU32>) {
        CancelCode::None.store(signal);
    }

    /// Check if any cancellation is pending.
    #[must_use]
    pub fn is_active(self) -> bool {
        self != CancelCode::None
    }
}

// ---------------------------------------------------------------------------
// SteeringQueues

struct AbortReadiness {
    code: Arc<AtomicU32>,
    notifier: Arc<ReadinessNotifier>,
    turn: Option<Arc<ResumeSignal>>,
}

impl EventReadiness for AbortReadiness {
    fn is_ready(&self, _duration: Option<Duration>) -> bool {
        self.turn.as_deref().is_some_and(ResumeSignal::get)
            || CancelCode::load(&self.code) == CancelCode::Abort
    }

    fn register(&self, waker: &ReadinessWaker) -> bool {
        let session = self.notifier.register(waker);
        let turn = self
            .turn
            .as_ref()
            .is_none_or(|signal| signal.register(waker));
        session && turn
    }
}

/// The two steering queues used to inject messages into the agent loop.
#[derive(Clone)]
pub struct SteeringQueues {
    /// High-priority queue — messages here should interrupt current work.
    /// A push wakes the task parked on [`Self::priority_readiness`].
    pub priority: EventQueue<Messages>,
    /// Follow-up queue — messages here are appended after current work completes.
    /// A push wakes the task parked on [`Self::followup_readiness`].
    pub follow_up: EventQueue<Messages>,
    /// Atomic cancel signal read by the agent loop.
    pub cancel_signal: Arc<AtomicU32>,
    abort_notifier: Arc<ReadinessNotifier>,
    running_abort: Arc<Mutex<Weak<ResumeSignal>>>,
    turn_abort: Option<Arc<ResumeSignal>>,
}

impl SteeringQueues {
    /// Create new empty steering queues.
    #[must_use]
    pub fn new() -> Self {
        Self::from_shared(
            EventQueue::unbounded(),
            EventQueue::unbounded(),
            Arc::new(AtomicU32::new(CancelCode::None as u32)),
        )
    }

    /// Wrap existing queues and a cancel code in a new steering handle.
    ///
    /// Clone the handle to share its abort notifier with the agent loop.
    #[must_use]
    pub fn from_shared(
        priority: EventQueue<Messages>,
        follow_up: EventQueue<Messages>,
        cancel_signal: Arc<AtomicU32>,
    ) -> Self {
        Self {
            priority,
            follow_up,
            cancel_signal,
            abort_notifier: Arc::new(ReadinessNotifier::new()),
            running_abort: Arc::new(Mutex::new(Weak::new())),
            turn_abort: None,
        }
    }

    /// Give one turn its own abort signal while it shares the steering queues.
    pub(crate) fn for_turn(&self) -> Self {
        let signal = Arc::new(ResumeSignal::new(false));
        *self
            .running_abort
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Arc::downgrade(&signal);
        Self {
            turn_abort: Some(signal),
            ..self.clone()
        }
    }

    fn active_abort(&self) -> Option<Arc<ResumeSignal>> {
        self.turn_abort.clone().or_else(|| {
            self.running_abort
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .upgrade()
        })
    }

    /// Cancel the registered turn. A later turn receives a new signal.
    pub(crate) fn abort_running_turn(&self) -> bool {
        let Some(signal) = self.active_abort() else {
            return false;
        };
        signal.set(true);
        true
    }

    /// Push a message to the priority queue (interrupts current work).
    pub fn push_priority(&self, msg: Messages) {
        let _ = self.priority.push(msg);
        CancelCode::PauseForPriority.store(&self.cancel_signal);
    }

    /// Push a message to the follow-up queue (processed after current work).
    pub fn push_follow_up(&self, msg: Messages) {
        let _ = self.follow_up.push(msg);
    }

    /// Pop a priority message, if any.
    #[must_use]
    pub fn pop_priority(&self) -> Option<Messages> {
        self.priority.pop().ok()
    }

    /// Pop a follow-up message, if any.
    #[must_use]
    pub fn pop_follow_up(&self) -> Option<Messages> {
        self.follow_up.pop().ok()
    }

    /// Check if the priority queue has messages.
    #[must_use]
    pub fn has_priority(&self) -> bool {
        !self.priority.is_empty()
    }

    /// Check if the follow-up queue has messages.
    #[must_use]
    pub fn has_follow_up(&self) -> bool {
        !self.follow_up.is_empty()
    }

    /// Get the current cancel code.
    #[must_use]
    pub fn cancel_code(&self) -> CancelCode {
        if self
            .active_abort()
            .as_deref()
            .is_some_and(ResumeSignal::get)
        {
            CancelCode::Abort
        } else {
            CancelCode::load(&self.cancel_signal)
        }
    }

    /// Request a hard abort and wake the agent loop if it waits for model output.
    pub fn abort(&self) {
        if !self.abort_running_turn() {
            CancelCode::Abort.store(&self.cancel_signal);
            self.abort_notifier.notify();
        }
    }

    /// Readiness for a model generation that waits for output or a hard abort.
    pub(crate) fn abort_readiness(&self) -> EventReadinessPtr {
        share_readiness(AbortReadiness {
            code: Arc::clone(&self.cancel_signal),
            notifier: Arc::clone(&self.abort_notifier),
            turn: self.turn_abort.clone(),
        })
    }

    /// Whether a hard abort has been requested.
    #[must_use]
    pub fn is_aborted(&self) -> bool {
        self.cancel_code() == CancelCode::Abort
    }

    /// Reset the cancel signal after handling.
    pub fn reset_cancel(&self) {
        self.reset_session_cancel();
        if let Some(signal) = self.active_abort() {
            signal.set(false);
        }
    }

    /// Reset shared steering without clearing the active turn's abort.
    pub(crate) fn reset_session_cancel(&self) {
        CancelCode::reset(&self.cancel_signal);
    }

    /// Consume this turn's abort or a hard abort sent through the shared code.
    pub(crate) fn take_abort(&self) -> bool {
        if let Some(signal) = self.turn_abort.as_deref().filter(|signal| signal.get()) {
            signal.set(false);
            return true;
        }
        self.cancel_signal
            .compare_exchange(
                CancelCode::Abort as u32,
                CancelCode::None as u32,
                Ordering::SeqCst,
                Ordering::SeqCst,
            )
            .is_ok()
    }

    /// Clear priority steering without consuming an abort.
    pub(crate) fn reset_priority(&self) {
        let _ = self.cancel_signal.compare_exchange(
            CancelCode::PauseForPriority as u32,
            CancelCode::None as u32,
            Ordering::SeqCst,
            Ordering::SeqCst,
        );
    }

    /// Check if any steering is pending (priority messages or active cancel).
    #[must_use]
    pub fn is_active(&self) -> bool {
        self.has_priority() || self.cancel_code().is_active()
    }

    /// Readiness signal for `TaskStatus::Depends` — parks the agent task
    /// until a priority message arrives. The push wakes it; zero CPU spin.
    #[must_use]
    pub fn priority_readiness(&self) -> EventReadinessPtr {
        Arc::new(self.priority.readiness())
    }

    /// Readiness signal for `TaskStatus::Depends` — parks the agent task
    /// until a follow-up message arrives. The push wakes it.
    #[must_use]
    pub fn followup_readiness(&self) -> EventReadinessPtr {
        Arc::new(self.follow_up.readiness())
    }

    /// Drain all priority messages (session end: caller persists, then clears).
    #[must_use]
    pub fn drain_priority(&self) -> Vec<Messages> {
        let mut out = Vec::new();
        while let Ok(msg) = self.priority.pop() {
            out.push(msg);
        }
        out
    }

    /// Drain all follow-up messages (session end: caller persists, then clears).
    #[must_use]
    pub fn drain_follow_up(&self) -> Vec<Messages> {
        let mut out = Vec::new();
        while let Ok(msg) = self.follow_up.pop() {
            out.push(msg);
        }
        out
    }
}

impl Default for SteeringQueues {
    fn default() -> Self {
        Self::new()
    }
}
