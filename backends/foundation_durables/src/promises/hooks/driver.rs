//! Lifecycle handle for attached `PromiseServer` hooks.

use crate::promises::hooks::bridge::QuarantineAlertBridge;
use crate::promises::hooks::types::HookSignal;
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

    /// Returns `true` after [`HookRuntimeHandle::stop`] has been called.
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
