//! Tests for the ready-made effect environment constructors.
//!
//! The real timer lives in `foundation_core`. These cases use a timer that
//! resolves at once, so they need no executor.

use std::sync::Arc;

use foundation_compact::rng::Rng;
use foundation_context::env::{self, Timer, TimerFuture};
use foundation_context::{Ctx, Instant, MonotonicClock};

/// A timer that resolves at once, for tests that never wait.
struct ReadyTimer;

impl Timer for ReadyTimer {
    fn sleep_until(&self, _ctx: Ctx, _deadline: Instant) -> TimerFuture {
        Box::pin(async {})
    }
}

fn timer() -> Arc<dyn Timer> {
    Arc::new(ReadyTimer)
}

#[test]
fn host_installs_the_effects_for_the_target() {
    let ctx = env::host(timer());
    let installed = ctx.require_env().expect("the host installs an Env");
    assert!(installed.timer().is_some(), "the full bundle has a timer");

    let mut bytes = [0u8; 8];
    installed
        .entropy()
        .fill(&mut bytes)
        .expect("the target entropy source works");
    let _ = installed.ids().next_id();
}

#[test]
fn try_host_installs_the_effects() {
    let ctx = env::try_host(timer()).expect("the host effects build");
    let installed = ctx.require_env().expect("the host installs an Env");
    assert!(installed.timer().is_some(), "the full bundle has a timer");
}

#[test]
fn simulated_ctx_replays_from_the_seed() {
    fn draw(seed: u64) -> ([u8; 32], u64) {
        let ctx = env::simulated_ctx(seed, timer());
        let installed = ctx.require_env().expect("the simulation installs an Env");
        let mut bytes = [0u8; 32];
        installed
            .entropy()
            .fill(&mut bytes)
            .expect("a seeded source never fails");
        let rng = ctx.rng();
        let mut rng = match rng.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        (bytes, rng.next_u64())
    }

    assert_eq!(draw(7), draw(7), "one seed replays the effects");
    assert_ne!(
        draw(7).0,
        draw(8).0,
        "a different seed gives different bytes"
    );
}

#[test]
fn simulated_ctx_uses_the_real_clock() {
    let ctx = env::simulated_ctx(3, timer());
    let first = ctx.clock().now();
    let second = ctx.clock().now();
    assert!(second >= first);
}

#[test]
fn install_accepts_a_custom_bundle() {
    let timer = timer();
    let ctx = Ctx::with_seed(Arc::new(MonotonicClock::new()), 4);
    let installed = env::install(&ctx, |ctx| env::simulated(ctx, 4, Arc::clone(&timer)))
        .expect("the seeded effects build");

    let stored = ctx.require_env().expect("install stores the Env");
    assert!(Arc::ptr_eq(&installed.entropy(), &stored.entropy()));
    assert!(stored.timer().is_some(), "the full bundle has a timer");
}
