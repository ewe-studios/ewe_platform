//! Shared pool configuration for multiplexed HTTP/2 and HTTP/3 transports.

use std::time::Duration;

/// Connection pool limits for [`H2Pool`](super::h2_pool::H2Pool) and
/// [`H3Pool`](super::h3_pool::H3Pool).
///
/// Defaults follow established HTTP/2 client pools (Go `net/http` and RFC 7540):
/// - `max_connections_per_host`: 4
/// - `max_concurrent_streams`: 100 (RFC 7540 §6.5.2 recommended minimum)
/// - `idle_timeout`: 90 seconds (Go `http.DefaultTransport` `IdleConnTimeout`)
/// - `acquire_timeout`: 30 seconds
/// - `poll_delay`: 1 millisecond
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PoolConfig {
    /// Maximum pooled connections kept per `(scheme, authority)` target.
    pub max_connections_per_host: usize,
    /// Maximum concurrent RPC streams multiplexed over one connection.
    pub max_concurrent_streams: usize,
    /// Duration an idle connection remains pooled before eviction.
    pub idle_timeout: Duration,
    /// Maximum time to wait when acquiring a pooled connection slot.
    pub acquire_timeout: Duration,
    /// Delay between poll steps in pool pumps and slot acquisition waits.
    pub poll_delay: Duration,
}

impl Default for PoolConfig {
    fn default() -> Self {
        Self {
            max_connections_per_host: 4,
            max_concurrent_streams: 100,
            idle_timeout: Duration::from_secs(90),
            acquire_timeout: Duration::from_secs(30),
            poll_delay: Duration::from_millis(1),
        }
    }
}

impl PoolConfig {
    /// Create a pool configuration with default limits.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Set [`Self::max_connections_per_host`].
    #[must_use]
    pub fn with_max_connections_per_host(mut self, max: usize) -> Self {
        self.max_connections_per_host = max.max(1);
        self
    }

    /// Set [`Self::max_concurrent_streams`].
    #[must_use]
    pub fn with_max_concurrent_streams(mut self, max: usize) -> Self {
        self.max_concurrent_streams = max.max(1);
        self
    }

    /// Set [`Self::idle_timeout`].
    #[must_use]
    pub fn with_idle_timeout(mut self, timeout: Duration) -> Self {
        self.idle_timeout = timeout;
        self
    }

    /// Set [`Self::acquire_timeout`].
    #[must_use]
    pub fn with_acquire_timeout(mut self, timeout: Duration) -> Self {
        self.acquire_timeout = timeout;
        self
    }

    /// Set [`Self::poll_delay`].
    #[must_use]
    pub fn with_poll_delay(mut self, delay: Duration) -> Self {
        self.poll_delay = delay;
        self
    }
}
