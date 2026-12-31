//! Standalone [`QuarantineAlertBridge`] connecting [`PromiseStore`] alerts to [`PromiseServer`].

use crate::promises::hooks::types::HookConfig;
use foundation_core::durable::promises::shared::{QuarantineAlert, QuarantineAlertSink};
use foundation_core::valtron::{EventQueue, QueueReadiness};
use std::sync::atomic::{AtomicBool, Ordering};

/// Standalone [`QuarantineAlertSink`] backed by a bounded Valtron [`EventQueue`].
///
/// Pass the same `Arc<QuarantineAlertBridge>` to `store.with_quarantine_alert_sink(...)`
/// and `PromiseServer::with_quarantine_alert_bridge(...)`.
#[derive(Debug)]
pub struct QuarantineAlertBridge {
    queue: EventQueue<QuarantineAlert>,
    active: AtomicBool,
}

impl QuarantineAlertBridge {
    /// Builds a new inactive [`QuarantineAlertBridge`] sized from `config`.
    #[must_use]
    pub fn new(config: &HookConfig) -> Self {
        Self {
            queue: EventQueue::bounded(config.notification_queue_capacity.max(1)),
            active: AtomicBool::new(false),
        }
    }

    /// Returns `true` when quarantine alert capture is active.
    #[must_use]
    pub fn is_active(&self) -> bool {
        self.active.load(Ordering::Acquire)
    }

    /// Enables or disables alert queueing when quarantine subscribers attach or stop.
    pub fn set_active(&self, active: bool) {
        self.active.store(active, Ordering::Release);
    }

    /// Pops one queued [`QuarantineAlert`] if available.
    #[must_use]
    pub fn try_pop(&self) -> Option<QuarantineAlert> {
        self.queue.pop().ok()
    }

    /// Returns a [`QueueReadiness`] handle for parking a Valtron drainer task.
    #[must_use]
    pub fn readiness(&self) -> QueueReadiness<QuarantineAlert> {
        self.queue.readiness()
    }

    /// Returns `true` when the underlying queue is closed.
    #[must_use]
    pub fn is_closed(&self) -> bool {
        self.queue.is_closed()
    }

    /// Closes the bridge queue and wakes any parked drainer tasks.
    pub fn close(&self) {
        self.set_active(false);
        let _ = self.queue.close();
    }
}

impl QuarantineAlertSink for QuarantineAlertBridge {
    fn on_alert(&self, alert: QuarantineAlert) {
        if !self.active.load(Ordering::Acquire) {
            return;
        }
        let _ = self.queue.force_push(alert);
    }
}
