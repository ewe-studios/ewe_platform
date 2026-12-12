//! The host API for the effect environment (spec 84).
//!
//! [`Env`] and the environment builders live in `foundation_context`, because
//! the timer trait must sit below `foundation_core`. This module supplies
//! valtron's [`ValtronTimer`] and the simple host API. Only a host entry point
//! calls these functions.
//!
//! A host entry point calls [`host`]. The function builds the context, installs
//! the effects and selects the backend for the target:
//!
//! ```
//! let ctx = foundation_core::env::host();
//! # let _ = ctx;
//! ```
//!
//! A caller that builds a custom bundle keeps the two-step form:
//!
//! ```
//! # use foundation_context::Ctx;
//! # use foundation_core::env;
//! let ctx = Ctx::host();
//! let env = env::install(&ctx, env::wasm).expect("the host effect environment");
//! # let _ = env;
//! ```
//!
//! The real bundles use valtron's [`ValtronTimer`], so they compile on native and
//! on wasm.

use std::sync::Arc;

use foundation_context::{Ctx, Instant};

pub use foundation_context::env::{
    CounterSource, EntropySource, Env, EnvError, IdSource, OsEntropy, Scru128Source, SeededEntropy,
    Timer, TimerFuture,
};

/// The real timer: valtron's sleep on the clock of the given [`Ctx`].
///
/// The timer reads no clock. Valtron compares `deadline` with the clock of the
/// `Ctx` that the caller passes, so one timer works on real time and on
/// simulated time. The deterministic simulation harness moves the clock.
#[derive(Debug, Clone, Copy, Default)]
pub struct ValtronTimer;

impl Timer for ValtronTimer {
    fn sleep_until(&self, ctx: Ctx, deadline: Instant) -> TimerFuture {
        Box::pin(async move {
            #[cfg(all(feature = "std", not(target_family = "wasm")))]
            crate::valtron::sleep_until_async(deadline, &ctx).await;

            // A single-threaded wasm host has no threads, so the `!Send` valtron
            // task future is safe to assert as `Send` here (spec 84, section
            // 6.6). The worker runs the timer on the JavaScript event loop.
            #[cfg(target_family = "wasm")]
            foundation_compact::SendWrapper::new(crate::valtron::sleep_until_async(deadline, &ctx))
                .await;
        })
    }
}

/// The real effects of a native host.
///
/// # Errors
/// [`EnvError::Source`] when the operating-system entropy source fails.
pub fn system(ctx: &Ctx) -> Result<Env, EnvError> {
    foundation_context::env::system(ctx, Arc::new(ValtronTimer))
}

/// The real effects of a Worker or a browser page.
///
/// The entropy source selects its backend at compile time: `WebCrypto` on
/// wasm32-unknown-unknown, the operating system on native.
///
/// # Errors
/// [`EnvError::Source`] when the `WebCrypto` entropy source fails.
pub fn wasm(ctx: &Ctx) -> Result<Env, EnvError> {
    foundation_context::env::wasm(ctx, Arc::new(ValtronTimer))
}

/// The effects of a simulation. The same `ctx` clock and the same `seed` replay
/// the run.
///
/// # Errors
/// [`EnvError::Source`] when the seeded source cannot be built. A seeded source
/// does not fail, so this error exists for a uniform builder surface.
pub fn simulated(ctx: &Ctx, seed: u64) -> Result<Env, EnvError> {
    foundation_context::env::simulated(ctx, seed, Arc::new(ValtronTimer))
}

/// Stores the result of `build` in `ctx` and returns it.
///
/// # Errors
/// The error of the builder that `build` calls.
pub fn install(ctx: &Ctx, build: fn(&Ctx) -> Result<Env, EnvError>) -> Result<Env, EnvError> {
    foundation_context::env::install(ctx, build)
}

/// A host context with the real effects of the current target.
///
/// The function builds [`Ctx::host`] and installs the effects. The target
/// selects the backend: a native host uses the operating system, and a wasm host
/// uses `WebCrypto`. A host entry point calls this function, so it does not
/// repeat the per-environment choice.
///
/// # Panics
/// Panics when the entropy source or the ID source fails. Use [`try_host`] to
/// handle the failure.
#[must_use]
pub fn host() -> Ctx {
    foundation_context::env::host(Arc::new(ValtronTimer))
}

/// Like [`host`], but returns the error when a real source fails.
///
/// # Errors
/// [`EnvError::Source`] when the entropy source or the ID source fails.
pub fn try_host() -> Result<Ctx, EnvError> {
    foundation_context::env::try_host(Arc::new(ValtronTimer))
}

/// A simulation context from `seed`, with the effects of a simulation.
///
/// The clock is the real [`MonotonicClock`](foundation_context::MonotonicClock).
/// The context RNG and the entropy source use `seed`, so the same seed repeats
/// the stream. Use this constructor in a test or in a simulation that chooses
/// its seed.
///
/// # Panics
/// Panics when the seeded effect environment cannot be built. A seeded source
/// does not fail, so this panic cannot occur in practice.
#[must_use]
pub fn simulated_ctx(seed: u64) -> Ctx {
    foundation_context::env::simulated_ctx(seed, Arc::new(ValtronTimer))
}

/// Converts an `env = ...` macro expression into an [`Env`].
///
/// The macros accept a ready `Env` or a `Result<Env, E>`. A failed `Result`
/// stops the program before the pool starts, with the error in the message.
#[doc(hidden)]
pub trait IntoEnv {
    /// The `Env`, or a panic that names the failure.
    fn into_env(self) -> Env;
}

impl IntoEnv for Env {
    fn into_env(self) -> Env {
        self
    }
}

impl<E: core::fmt::Display> IntoEnv for Result<Env, E> {
    fn into_env(self) -> Env {
        match self {
            Ok(env) => env,
            Err(error) => {
                panic!("the host could not build the effect environment: {error}")
            }
        }
    }
}
