//! Loom model of the turn shutdown wake handshake (issue #1473).
//!
//! WHY: `TurnShutdown::register` and `TurnShutdown::fire` run on different
//! tasks. A waker that registers during a fire must still be woken. A race
//! that loses the wake leaves the turn asleep. The registry then aborts the
//! session after the grace period, and the client gets a dropped stream
//! instead of `TurnFailed`. A retry can run the turn twice.
//!
//! WHAT: one loom thread registers a counting waker and one loom thread fires
//! the signal. The test asserts that the fire reaches the waker.
//!
//! HOW: the crate's `loom` feature makes `TurnShutdown` use loom's
//! `AtomicBool` and `Mutex`. A global `--cfg loom` would also build the
//! dependencies with loom, and a dependency that hooks loom in its own tests
//! fails without loom in its normal dependencies. Run the check with:
//!
//! ```sh
//! cargo test -p foundation_ai_agentrpc --profile uat --no-default-features \
//!   --features dst,loom --test turn_shutdown_loom_tests
//! ```
//!
//! The `dst` feature gives the core and `core::turn` without the thread pool,
//! SQLite or a local model backend. The test target requires both features.

#![cfg(feature = "loom")]

use std::sync::Arc;
use std::task::{Wake, Waker};

use foundation_ai_agentrpc::core::turn::TurnShutdown;
use loom::sync::atomic::{AtomicUsize, Ordering};

/// A waker that counts each wake. Loom tracks the counter.
struct CountWakes(AtomicUsize);

impl Wake for CountWakes {
    fn wake(self: Arc<Self>) {
        self.wake_by_ref();
    }

    fn wake_by_ref(self: &Arc<Self>) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

#[test]
fn fire_reaches_a_waker_that_registers_during_the_fire() {
    loom::model(|| {
        let shutdown = TurnShutdown::default();
        let wake_count = Arc::new(CountWakes(AtomicUsize::new(0)));
        let waker = Waker::from(Arc::clone(&wake_count));

        let turn = loom::thread::spawn({
            let shutdown = shutdown.clone();
            move || shutdown.register(&waker)
        });
        let fire = loom::thread::spawn({
            let shutdown = shutdown.clone();
            move || shutdown.fire()
        });

        turn.join().unwrap();
        fire.join().unwrap();

        assert!(
            wake_count.0.load(Ordering::SeqCst) > 0,
            "a fire that races the registration must still wake the turn"
        );
    });
}
