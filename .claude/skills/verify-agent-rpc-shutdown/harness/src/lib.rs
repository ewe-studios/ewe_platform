//! Small loom model of `TurnShutdown`.
//!
//! The model mirrors the register/fire handshake in
//! `backends/foundation_ai_agentrpc/src/core/turn.rs`.
//! Each model operation maps to one code line. See the skill's mapping table.

pub mod current {
    //! The ordering in the code at authoring time (`turn.rs:61-90`).
    //!
    //! `register` reads the flag before it takes the lock.
    //! `fire` swaps the flag, then locks and drains the wakers.
    use loom::sync::atomic::{AtomicBool, Ordering};
    use loom::sync::Mutex;

    pub struct Shutdown {
        fired: AtomicBool,
        wakers: Mutex<Vec<usize>>,
    }

    impl Shutdown {
        pub fn new() -> Self {
            Self {
                fired: AtomicBool::new(false),
                wakers: Mutex::new(Vec::new()),
            }
        }

        pub fn is_fired(&self) -> bool {
            self.fired.load(Ordering::SeqCst)
        }

        /// Returns `true` when the caller must wake at once.
        pub fn register(&self, waker: usize) -> bool {
            if self.is_fired() {
                return true;
            }
            let mut wakers = match self.wakers.lock() {
                Ok(guard) => guard,
                Err(poisoned) => poisoned.into_inner(),
            };
            if !wakers.contains(&waker) {
                wakers.push(waker);
            }
            false
        }

        /// Fires the signal and returns every waker to wake.
        pub fn fire(&self) -> Vec<usize> {
            self.fired.swap(true, Ordering::SeqCst);
            let mut wakers = match self.wakers.lock() {
                Ok(guard) => guard,
                Err(poisoned) => poisoned.into_inner(),
            };
            std::mem::take(&mut *wakers)
        }
    }

    impl Default for Shutdown {
        fn default() -> Self {
            Self::new()
        }
    }
}

pub mod fixed {
    //! The ordering that keeps the wake.
    //!
    //! `register` takes the lock before it checks the flag.
    //! `fire` swaps the flag, then locks and drains the wakers.
    use loom::sync::atomic::{AtomicBool, Ordering};
    use loom::sync::Mutex;

    pub struct Shutdown {
        fired: AtomicBool,
        wakers: Mutex<Vec<usize>>,
    }

    impl Shutdown {
        pub fn new() -> Self {
            Self {
                fired: AtomicBool::new(false),
                wakers: Mutex::new(Vec::new()),
            }
        }

        pub fn is_fired(&self) -> bool {
            self.fired.load(Ordering::SeqCst)
        }

        /// Returns `true` when the caller must wake at once.
        pub fn register(&self, waker: usize) -> bool {
            let mut wakers = match self.wakers.lock() {
                Ok(guard) => guard,
                Err(poisoned) => poisoned.into_inner(),
            };
            if self.fired.load(Ordering::SeqCst) {
                return true;
            }
            if !wakers.contains(&waker) {
                wakers.push(waker);
            }
            false
        }

        /// Fires the signal and returns every waker to wake.
        pub fn fire(&self) -> Vec<usize> {
            self.fired.swap(true, Ordering::SeqCst);
            let mut wakers = match self.wakers.lock() {
                Ok(guard) => guard,
                Err(poisoned) => poisoned.into_inner(),
            };
            std::mem::take(&mut *wakers)
        }
    }

    impl Default for Shutdown {
        fn default() -> Self {
            Self::new()
        }
    }
}
