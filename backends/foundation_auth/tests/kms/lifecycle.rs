//! Verify the shared test cleanup with no provider or credential access.

use std::future::ready;
use std::panic::AssertUnwindSafe;
use std::sync::atomic::{AtomicUsize, Ordering};

use foundation_core::valtron::valtron_test;
use futures_util::FutureExt as _;

use crate::common::with_test_resource;

#[valtron_test]
async fn the_shared_resource_is_cleaned_up_after_success_or_test_failure() {
    for fails in [false, true] {
        let cleanups = AtomicUsize::new(0);
        let proof = with_test_resource(
            "a no-op resource",
            ready(Ok::<_, &'static str>(42)),
            |value| async move {
                assert!(!fails, "the fixture fails after deployment");
                value
            },
            || {
                cleanups.fetch_add(1, Ordering::Relaxed);
                ready(Ok(()))
            },
        );

        let outcome = AssertUnwindSafe(proof).catch_unwind().await;
        assert_eq!(outcome.is_err(), fails);
        if let Ok(value) = outcome {
            assert_eq!(value, 42);
        }
        assert_eq!(cleanups.load(Ordering::Relaxed), 1);
    }
}

#[valtron_test]
async fn a_failed_deployment_does_not_repeat_its_partial_cleanup() {
    let cleanups = AtomicUsize::new(0);
    let proof = with_test_resource(
        "a no-op resource",
        async {
            cleanups.fetch_add(1, Ordering::Relaxed);
            Err::<(), _>("the deployer cleaned up its partial resource")
        },
        |()| async { panic!("a failed deployment must not run the proof") },
        || {
            cleanups.fetch_add(1, Ordering::Relaxed);
            ready(Ok(()))
        },
    );
    let outcome = AssertUnwindSafe(proof).catch_unwind().await;
    assert!(outcome.is_err());
    assert_eq!(cleanups.load(Ordering::Relaxed), 1);
}

#[valtron_test]
async fn a_cleanup_failure_is_reported_without_retrying_the_cleanup() {
    let cleanups = AtomicUsize::new(0);
    let proof = with_test_resource(
        "a no-op resource",
        ready(Ok::<_, &'static str>(())),
        |()| ready(()),
        || {
            cleanups.fetch_add(1, Ordering::Relaxed);
            ready(Err::<(), _>("the fixture cleanup fails"))
        },
    );
    let outcome = AssertUnwindSafe(proof).catch_unwind().await;
    assert!(outcome.is_err());
    assert_eq!(cleanups.load(Ordering::Relaxed), 1);
}
