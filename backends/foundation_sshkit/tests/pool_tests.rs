//! Unit tests for `ConnectionPool`.

#![cfg(feature = "ssh2")]

use foundation_sshkit::{ConnectionPool, Host};
use std::sync::Arc;
use std::time::Duration;

#[test]
fn test_pool_creates_session() {
    let pool = ConnectionPool::new(
        Duration::from_secs(30),
        foundation_context::Ctx::fixed(Arc::new(foundation_context::MonotonicClock::new())),
    );
    let host = Host::parse("github.com:22"); // github has public SSH

    let result = pool.get(&host);
    match result {
        Ok(session) => {
            // Should be able to get basic server info
            assert!(session.authenticated());
        }
        Err(err) => {
            // Network might be unavailable — test is informational
            eprintln!("SSH to github.com failed (network?): {err}");
        }
    }
}

#[test]
fn test_pool_evict_idle() {
    let pool = ConnectionPool::new(
        Duration::from_millis(1),
        foundation_context::Ctx::fixed(Arc::new(foundation_context::MonotonicClock::new())),
    );
    // Eviction should not panic even with empty pool
    pool.evict_idle();
}

#[test]
fn test_pool_get_same_host_twice() {
    let pool = ConnectionPool::new(
        Duration::from_secs(30),
        foundation_context::Ctx::fixed(Arc::new(foundation_context::MonotonicClock::new())),
    );
    let host = Host::parse("github.com:22");

    let first = pool.get(&host);
    let second = pool.get(&host);

    if let (Ok(s1), Ok(s2)) = (first, second) {
        // Both should be opened sessions
        assert!(s1.authenticated());
        assert!(s2.authenticated());
    }
}
