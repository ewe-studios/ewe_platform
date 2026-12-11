//! # Valtron runtime bootstrap (spec-43 — multi-threaded executor)
//!
//! WHY: The `foundation_netio` WebSocket client schedules its read/write task on
//! the valtron executor (`execute(task, …)`). Under the `multi` feature that work
//! runs on a global background thread pool — but the pool must be INITIALIZED and
//! its [`PoolGuard`] held alive. We want all CPU threads driving browser sockets,
//! so we seed the pool with `available_parallelism()` workers once per process.
//!
//! WHAT: [`ensure_runtime`] — idempotent, process-global init of the valtron
//! multi-threaded pool, with an optional RNG seed (for future deterministic
//! scheduling/RNG behavior).
//!
//! HOW: A `OnceLock<PoolGuard>` holds the guard for the lifetime of the test
//! process (never dropped → the pool stays up across all parallel tests). The
//! first driver to connect starts the pool when the host has no pool.
//! A host that starts its own pool keeps its guard alive while the browser uses it.

use std::sync::OnceLock;
use std::thread::available_parallelism;

use foundation_core::valtron::{multi::is_pool_initialized, PoolGuard};

static POOL: OnceLock<PoolGuard> = OnceLock::new();

/// Start the browser pool on all available CPU threads if the host has no active pool.
///
/// If the host already owns a pool, keep that pool alive until the browser closes.
/// The first call that starts a browser-owned pool uses `seed`. The default seed is zero.
pub fn ensure_runtime(seed: Option<u64>) {
    if is_pool_initialized() {
        return;
    }
    POOL.get_or_init(|| {
        let threads = available_parallelism().map_or(4, std::num::NonZeroUsize::get);
        tracing::debug!(
            threads,
            seed = seed.unwrap_or(0),
            "initializing valtron multi-threaded pool"
        );
        // Some(threads) = use all CPU threads.
        foundation_core::valtron::initialize_pool(seed.unwrap_or(0), Some(threads))
    });
}
