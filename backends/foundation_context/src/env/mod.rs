//! The optional `Env` typed entry of [`Ctx`](crate::Ctx).
//!
//! `Ctx` carries three engine-minimum elements: the clock, the config and the
//! seeded random number generator. This module adds the three remaining ambient
//! effects in one optional entry:
//!
//! - the [`timer`], which waits until a deadline on the clock of the `Ctx`,
//!   when a host installs one;
//! - the [`entropy`] source, which gives random bytes for keys and tokens;
//! - the [`ids`] source, which gives new sortable IDs.
//!
//! One bundle gives one `get` and one error. A `Ctx::get::<T>()` keys on one
//! `TypeId`, so a trait object cannot be an entry on its own.
//!
//! A [`Ctx`](crate::Ctx) installs the entropy and ID sources by default. A host
//! that needs waits installs the full bundle with one of the ready-made
//! constructors in this module: [`host`], [`try_host`] or [`simulated_ctx`].
//! `foundation_core` passes the real timer to them.
//!
//! The `Env` holds no clock. The clock is an engine-minimum element of `Ctx`
//! (spec 76), and a second clock would break the deterministic simulation law
//! "one clock per run". The `Env` also holds no `Ctx`, so the map cannot close
//! an `Arc` cycle.

pub mod entropy;
pub mod ids;
pub mod timer;

use std::sync::Arc;

use derive_more::{Display, Error};

use crate::Ctx;

pub use entropy::{EntropySource, EntropySourceExt, OsEntropy, SeededEntropy};
pub use ids::{CounterSource, IdSource, Scru128Source};
pub use timer::{Timer, TimerFuture};

/// The side-effect sources that are not engine-minimum elements of
/// [`Ctx`](crate::Ctx).
///
/// Clone is cheap: each field is an `Arc`. The `Ctx` holds one `Env` as a typed
/// entry.
#[derive(Clone)]
pub struct Env {
    timer: Option<Arc<dyn Timer>>,
    entropy: Arc<dyn EntropySource>,
    ids: Arc<dyn IdSource>,
}

impl Env {
    /// An `Env` from three sources.
    #[must_use]
    pub fn new(
        timer: Arc<dyn Timer>,
        entropy: Arc<dyn EntropySource>,
        ids: Arc<dyn IdSource>,
    ) -> Self {
        Self {
            timer: Some(timer),
            entropy,
            ids,
        }
    }

    /// An `Env` with the effect sources and no timer.
    ///
    /// [`Ctx`](crate::Ctx) installs this bundle by default, so a caller gets
    /// the entropy and ID sources without a host. A host that needs waits
    /// installs a full `Env` with `foundation_core::env::host`.
    #[must_use]
    pub fn effects(entropy: Arc<dyn EntropySource>, ids: Arc<dyn IdSource>) -> Self {
        Self {
            timer: None,
            entropy,
            ids,
        }
    }

    /// The timer, when one is installed.
    #[must_use]
    pub fn timer(&self) -> Option<Arc<dyn Timer>> {
        self.timer.clone()
    }

    /// The entropy source.
    #[must_use]
    pub fn entropy(&self) -> Arc<dyn EntropySource> {
        Arc::clone(&self.entropy)
    }

    /// The ID source.
    #[must_use]
    pub fn ids(&self) -> Arc<dyn IdSource> {
        Arc::clone(&self.ids)
    }

    /// A copy with a different timer. The other two members stay shared.
    #[must_use]
    pub fn with_timer(self, timer: Arc<dyn Timer>) -> Self {
        Self {
            timer: Some(timer),
            ..self
        }
    }

    /// A copy with a different entropy source. The other two members stay
    /// shared.
    #[must_use]
    pub fn with_entropy(self, entropy: Arc<dyn EntropySource>) -> Self {
        Self { entropy, ..self }
    }

    /// A copy with a different ID source. The other two members stay shared.
    #[must_use]
    pub fn with_ids(self, ids: Arc<dyn IdSource>) -> Self {
        Self { ids, ..self }
    }
}

impl core::fmt::Debug for Env {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Env").finish_non_exhaustive()
    }
}

/// Why an `Env` is not available.
#[derive(Debug, Clone, PartialEq, Eq, Display, Error)]
pub enum EnvError {
    /// The context holds no `Env`. The host did not install one.
    #[display("the context holds no Env (the host did not install one)")]
    Missing,
    /// A real source failed while the host built the `Env`.
    #[display("the effect source failed: {_0}")]
    Source(#[error(not(source))] String),
}

impl EnvError {
    /// The error of a failed real source, as `EnvError::Source`.
    #[must_use]
    pub fn source(error: &impl core::fmt::Display) -> Self {
        Self::Source(error.to_string())
    }
}

/// Build a full `Env` from a timer and an entropy source.
///
/// The ID source takes its 32-byte seed from `entropy`. `ctx` supplies the
/// clock for the ID source.
///
/// A caller that needs its own sources uses this function with [`install`]. A
/// host entry point uses [`host`] instead.
///
/// # Errors
/// [`EnvError::Source`] when the entropy source fails.
pub fn from_sources(
    ctx: &Ctx,
    timer: Arc<dyn Timer>,
    entropy: Arc<dyn EntropySource>,
) -> Result<Env, EnvError> {
    let ids = Scru128Source::new(ctx.clock(), entropy.as_ref())
        .map_err(|error| EnvError::Source(error.to_string()))?;
    Ok(Env::new(timer, entropy, Arc::new(ids)))
}

/// The real effects of a native host.
///
/// `timer` is the host timer. `foundation_core` supplies its valtron timer. The
/// entropy source selects its backend at compile time: the operating system on
/// native, and `WebCrypto` on wasm32.
///
/// # Errors
/// [`EnvError::Source`] when the entropy source fails.
pub fn system(ctx: &Ctx, timer: Arc<dyn Timer>) -> Result<Env, EnvError> {
    from_sources(ctx, timer, Arc::new(OsEntropy))
}

/// The real effects of a wasm host.
///
/// `timer` is the host timer. `foundation_core` supplies its valtron timer. The
/// entropy source uses `WebCrypto` on wasm32-unknown-unknown and the operating
/// system on native.
///
/// # Errors
/// [`EnvError::Source`] when the entropy source fails.
pub fn wasm(ctx: &Ctx, timer: Arc<dyn Timer>) -> Result<Env, EnvError> {
    from_sources(ctx, timer, Arc::new(OsEntropy))
}

/// The effects of a simulation. The same `ctx` clock and the same `seed` replay
/// the run.
///
/// # Errors
/// [`EnvError::Source`] when the seeded source cannot be built. A seeded source
/// does not fail, so this error exists for a uniform builder surface.
pub fn simulated(ctx: &Ctx, seed: u64, timer: Arc<dyn Timer>) -> Result<Env, EnvError> {
    from_sources(ctx, timer, Arc::new(SeededEntropy::new(seed)))
}

/// Stores the result of `build` in `ctx` and returns it.
///
/// # Errors
/// The error of the builder that `build` calls.
pub fn install(
    ctx: &Ctx,
    build: impl FnOnce(&Ctx) -> Result<Env, EnvError>,
) -> Result<Env, EnvError> {
    let env = build(ctx)?;
    ctx.store(env.clone());
    Ok(env)
}

/// The host effects of the current target.
#[cfg(target_family = "wasm")]
fn host_effects(ctx: &Ctx, timer: Arc<dyn Timer>) -> Result<Env, EnvError> {
    wasm(ctx, timer)
}

/// The host effects of the current target.
#[cfg(not(target_family = "wasm"))]
fn host_effects(ctx: &Ctx, timer: Arc<dyn Timer>) -> Result<Env, EnvError> {
    system(ctx, timer)
}

/// A host context with the real effects of the current target.
///
/// The function builds [`Ctx::host`] and installs the effects. The target
/// selects the backend: a native host uses the operating system, and a wasm host
/// uses `WebCrypto`. A host entry point calls this function, so it does not
/// repeat the per-environment choice.
///
/// A caller that builds a custom bundle calls [`system`], [`wasm`] or
/// [`simulated`] with its own timer, and installs the result.
///
/// # Panics
/// Panics when the entropy source or the ID source fails. Use [`try_host`] to
/// handle the failure.
#[must_use]
pub fn host(timer: Arc<dyn Timer>) -> Ctx {
    try_host(timer).expect("the host effect environment")
}

/// Like [`host`], but returns the error when a real source fails.
///
/// # Errors
/// [`EnvError::Source`] when the entropy source or the ID source fails.
pub fn try_host(timer: Arc<dyn Timer>) -> Result<Ctx, EnvError> {
    let ctx = Ctx::try_host().map_err(|error| EnvError::source(&error))?;
    let env = host_effects(&ctx, timer)?;
    ctx.store(env);
    Ok(ctx)
}

/// A simulation context from `seed`, with the effects of a simulation.
///
/// The clock is the real [`MonotonicClock`](crate::MonotonicClock). The context
/// RNG and the entropy source use `seed`, so the same seed repeats the stream.
/// Use this constructor in a test or in a simulation that chooses its seed.
///
/// # Panics
/// Panics when the seeded effect environment cannot be built. A seeded source
/// does not fail, so this panic cannot occur in practice.
#[must_use]
pub fn simulated_ctx(seed: u64, timer: Arc<dyn Timer>) -> Ctx {
    let ctx = Ctx::with_seed(Arc::new(crate::MonotonicClock::new()), seed);
    let env = simulated(&ctx, seed, timer).expect("the seeded effect environment cannot fail");
    ctx.store(env);
    ctx
}
