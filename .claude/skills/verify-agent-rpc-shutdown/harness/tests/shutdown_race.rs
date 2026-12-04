//! Regression check for the fixed ordering.
//!
//! The property: a waker that registers during or after `fire` is woken.
//! This test must pass. It guards the fix shape in the skill.

use loom::sync::atomic::{AtomicBool, Ordering};
use loom::sync::Arc;
use verify_turn_shutdown::fixed::Shutdown;

#[test]
fn fixed_register_never_loses_the_wake() {
    loom::model(|| {
        let shutdown = Arc::new(Shutdown::new());
        let woken = Arc::new(AtomicBool::new(false));

        let turn = {
            let shutdown = Arc::clone(&shutdown);
            let woken = Arc::clone(&woken);
            loom::thread::spawn(move || {
                if shutdown.register(0) {
                    woken.store(true, Ordering::SeqCst);
                }
            })
        };

        let shutdown_task = {
            let shutdown = Arc::clone(&shutdown);
            let woken = Arc::clone(&woken);
            loom::thread::spawn(move || {
                for waker in shutdown.fire() {
                    if waker == 0 {
                        woken.store(true, Ordering::SeqCst);
                    }
                }
            })
        };

        turn.join().unwrap();
        shutdown_task.join().unwrap();

        assert!(
            woken.load(Ordering::SeqCst),
            "the fired signal must reach the registered waker"
        );
    });
}
