//! Cancellation for one in-flight native HTTP exchange.
//!
//! WHY: a caller can stop reading a streamed response at any time.
//! The exchange runs as a task on the valtron pool, so dropping its iterator
//! does not stop the task. Without cancellation the task keeps the socket open
//! until the response ends or the idle deadline passes. The server then writes
//! to a connection that no one reads. Issue #1838 reports this for the sandbox
//! workload relay: a failed streamed response left a connection active after
//! the caller closed the call.
//!
//! WHAT: [`ExchangeCancellation`] holds a cancellation token and the live
//! connection. [`HttpExchangeTask`](super::HttpExchangeTask) records the
//! connection here and checks the token on every poll. The guard's `Drop` sets
//! the token and shuts the socket down, so a parked read ends at once. This
//! follows the server-sent events (SSE) guard of issue #1345.
//!
//! HOW: the guard lives as long as the response body. Drop the body or call
//! [`ExchangeCancellation::cancel`] to stop the exchange.

use std::net::Shutdown;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use super::HttpClientConnection;

/// Shares one cancellation token and one live connection between an exchange
/// task and its caller.
///
/// The task keeps a clone of the connection in the slot while it owns it. The
/// guard shuts that clone down, which wakes a parked read on the same socket.
#[derive(Debug, Clone)]
pub struct ExchangeCancellation {
    cancelled: Arc<AtomicBool>,
    connection: Arc<Mutex<Option<HttpClientConnection>>>,
}

impl ExchangeCancellation {
    /// Start a guard whose exchange is not yet cancelled.
    #[must_use]
    pub fn new() -> Self {
        Self {
            cancelled: Arc::new(AtomicBool::new(false)),
            connection: Arc::new(Mutex::new(None)),
        }
    }

    /// Stop the exchange and close its connection now.
    ///
    /// Idempotent. A task that has not recorded its connection yet checks the
    /// token at its next poll and closes the connection itself.
    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::SeqCst);
        let connection = self
            .connection
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .take();
        if let Some(connection) = connection {
            let _ = connection.shutdown(Shutdown::Both);
        }
    }

    /// Whether the exchange was cancelled.
    #[must_use]
    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::SeqCst)
    }

    /// The task's cancellation token.
    pub(crate) fn token(&self) -> Arc<AtomicBool> {
        Arc::clone(&self.cancelled)
    }

    /// The slot where the task records its live connection.
    pub(crate) fn connection_slot(&self) -> Arc<Mutex<Option<HttpClientConnection>>> {
        Arc::clone(&self.connection)
    }
}

impl Default for ExchangeCancellation {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for ExchangeCancellation {
    fn drop(&mut self) {
        self.cancel();
    }
}
