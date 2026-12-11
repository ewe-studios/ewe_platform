//! Tests for `multi::get_allocatable_thread_count`.

#![cfg(feature = "multi")]

use foundation_core::valtron::multi::{get_allocatable_thread_count, get_max_threads};
use serial_test::serial;
use std::env;

#[test]
#[serial]
fn allocatable_thread_count_accounts_for_available_processors() {
    let max_threads = get_max_threads();
    env::remove_var("VALTRON_NUM_THREADS");
    assert_eq!(
        get_allocatable_thread_count(),
        max_threads.saturating_sub(1).max(1)
    );
    if max_threads <= 3 {
        return;
    }

    let new_thread_count = max_threads - 2;
    tracing::debug!("Setting thread count to: {new_thread_count:}");

    let new_thread_count_str = format!("{new_thread_count:}");
    env::set_var("VALTRON_NUM_THREADS", new_thread_count_str.clone());
    assert_eq!(
        env::var("VALTRON_NUM_THREADS").unwrap(),
        new_thread_count_str
    );

    assert_eq!(get_allocatable_thread_count(), max_threads - 2);

    // Don't leak the override into the other pool tests in this binary.
    env::remove_var("VALTRON_NUM_THREADS");
}
