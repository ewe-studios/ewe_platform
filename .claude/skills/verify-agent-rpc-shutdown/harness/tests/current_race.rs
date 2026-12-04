//! Finding: the current ordering can lose the wake.
//!
//! This test must fail under loom until the code takes the lock before
//! it checks the fired flag. The failure is the evidence for the bug.
//! Do not weaken this assertion.

use loom::sync::atomic::{AtomicBool, Ordering};
use loom::sync::Arc;
use verify_turn_shutdown::current::Shutdown;

#[test]
fn current_register_can_lose_the_wake() {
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
            "current ordering lost the wake"
        );
    });
}
