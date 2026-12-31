//! Shared deterministic clock and context helpers for unit tests.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use foundation_compact::{Duration, Instant, SystemTime};
use foundation_context::{Clock, Ctx};

/// Deterministic manual clock that advances only when tests call `advance_ms`.
#[derive(Debug)]
pub struct ManualClock {
    origin: Instant,
    wall_origin: SystemTime,
    offset_ms: AtomicU64,
}

impl ManualClock {
    /// Creates a manual clock starting at zero elapsed milliseconds.
    #[must_use]
    pub fn new() -> Self {
        Self {
            origin: Instant::now(),
            wall_origin: SystemTime::UNIX_EPOCH + Duration::from_secs(1_700_000_000),
            offset_ms: AtomicU64::new(0),
        }
    }

    /// Advances the manual clock by `delta_ms` milliseconds.
    pub fn advance_ms(&self, delta_ms: u64) {
        self.offset_ms.fetch_add(delta_ms, Ordering::SeqCst);
    }
}

impl Default for ManualClock {
    fn default() -> Self {
        Self::new()
    }
}

impl Clock for ManualClock {
    fn now(&self) -> Instant {
        self.origin + self.elapsed()
    }

    fn elapsed(&self) -> Duration {
        Duration::from_millis(self.offset_ms.load(Ordering::SeqCst))
    }

    fn wall_now(&self) -> SystemTime {
        self.wall_origin + self.elapsed()
    }
}

/// Builds a deterministic `Ctx` using the provided `ManualClock` and fixed seed.
#[must_use]
pub fn ctx_with_clock(clock: Arc<ManualClock>) -> Ctx {
    Ctx::with_seed(clock, 42)
}

/// Builds a deterministic `Ctx` with a fresh `ManualClock` and fixed seed.
#[must_use]
pub fn default_ctx() -> Ctx {
    ctx_with_clock(Arc::new(ManualClock::new()))
}
