//! Shared test helpers for `foundation_logging` acceptance and unit tests.

use std::sync::Arc;
#[cfg(feature = "tracing")]
use std::sync::Mutex;

use foundation_context::{Ctx, MonotonicClock};

/// Build a deterministic `Ctx` seeded from `seed`.
#[must_use]
pub fn seeded_ctx(seed: u64) -> Ctx {
    Ctx::with_seed(Arc::new(MonotonicClock::new()), seed)
}

/// Thread-safe byte buffer writer for capturing `tracing_subscriber` output.
#[cfg(feature = "tracing")]
#[derive(Clone, Default)]
pub struct CaptureWriter {
    buf: Arc<Mutex<Vec<u8>>>,
}

#[cfg(feature = "tracing")]
impl CaptureWriter {
    /// Create an empty capture buffer.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Return the captured bytes as a UTF-8 string.
    #[must_use]
    pub fn output(&self) -> String {
        let bytes = self.buf.lock().expect("CaptureWriter lock poisoned").clone();
        String::from_utf8_lossy(&bytes).into_owned()
    }
}

#[cfg(feature = "tracing")]
pub struct CaptureGuard(Arc<Mutex<Vec<u8>>>);

#[cfg(feature = "tracing")]
impl std::io::Write for CaptureGuard {
    fn write(&mut self, data: &[u8]) -> std::io::Result<usize> {
        let mut guard = self
            .0
            .lock()
            .map_err(|_| std::io::Error::other("CaptureWriter lock poisoned"))?;
        guard.extend_from_slice(data);
        Ok(data.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[cfg(feature = "tracing")]
impl<'a> tracing_subscriber::fmt::MakeWriter<'a> for CaptureWriter {
    type Writer = CaptureGuard;

    fn make_writer(&'a self) -> Self::Writer {
        CaptureGuard(Arc::clone(&self.buf))
    }
}
