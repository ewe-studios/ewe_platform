//! Isolated per-scenario fixture for durable promise and task lifecycle tests.

#![allow(dead_code)]

use crate::infra::helpers::promise_signer::{TestActorSigner, TestSignatureVerifier};
use foundation_compact::time::unix_millis;
use foundation_context::{Clock, Ctx};
use foundation_core::durable::promises::shared::{
    MemoryPromiseStore, PromiseConfig,
};
use foundation_core::valtron::SimulatedClock;
use std::sync::Arc;
use std::time::Duration;

/// Isolated per-scenario test fixture owning simulated time, store, verifier, and actor signers.
pub struct PromiseFixture {
    pub clock: Arc<SimulatedClock>,
    pub ctx: Ctx,
    pub store: MemoryPromiseStore,
    pub verifier: Arc<TestSignatureVerifier>,
    pub requester: TestActorSigner,
    pub worker_a: TestActorSigner,
    pub worker_b: TestActorSigner,
    pub unrelated_caller: TestActorSigner,
}

impl PromiseFixture {
    /// Builds a fresh isolated fixture with default [`PromiseConfig`].
    #[must_use]
    pub fn new() -> Self {
        Self::with_config(PromiseConfig::default())
    }

    /// Builds a fresh isolated fixture with a custom [`PromiseConfig`].
    #[must_use]
    pub fn with_config(config: PromiseConfig) -> Self {
        let clock = Arc::new(SimulatedClock::new(Duration::ZERO));
        let clock_dyn: Arc<dyn Clock> = clock.clone();
        let ctx = Ctx::fixed(clock_dyn);

        let verifier = Arc::new(TestSignatureVerifier::new());
        let requester = TestActorSigner::from_name("requester");
        let worker_a = TestActorSigner::from_name("worker_a");
        let worker_b = TestActorSigner::from_name("worker_b");
        let unrelated_caller = TestActorSigner::from_name("unrelated_caller");

        verifier.register(&requester);
        verifier.register(&worker_a);
        verifier.register(&worker_b);
        verifier.register(&unrelated_caller);

        let store = MemoryPromiseStore::new(&ctx, verifier.clone(), config);

        Self {
            clock,
            ctx,
            store,
            verifier,
            requester,
            worker_a,
            worker_b,
            unrelated_caller,
        }
    }

    /// Returns the current simulated server wall-clock time in unix milliseconds.
    #[must_use]
    pub fn now_ms(&self) -> u64 {
        u64::try_from(unix_millis(self.ctx.clock().wall_now())).unwrap_or(0)
    }

    /// Advances the simulated server clock by `millis` milliseconds.
    pub fn advance_ms(&self, millis: u64) {
        let delta = Duration::from_millis(millis);
        self.clock.advance(delta);
        self.clock.advance_wall(delta);
    }
}

impl Default for PromiseFixture {
    fn default() -> Self {
        Self::new()
    }
}
