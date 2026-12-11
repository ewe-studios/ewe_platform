//! Tests for the run-scoped aliases (`Ctx::alias` and `Ctx::unique`).
//!
//! These pin the stable/fresh split, the per-key counters, the seed replay,
//! the derived text helpers, and the copy rules of `clone`, `fork` and
//! `with_empty_map`.

use std::sync::Arc;

use foundation_context::{Ctx, MinimumElement, MonotonicClock};

fn fixed_ctx() -> Ctx {
    Ctx::fixed(Arc::new(MonotonicClock::new()))
}

#[test]
fn alias_returns_the_same_value_for_one_key() {
    let ctx = fixed_ctx();
    let first = ctx.alias("owner");
    let second = ctx.alias("owner");
    assert_eq!(first, second);
    assert!(first.value().starts_with("owner-00-"));
}

#[test]
fn unique_returns_a_new_value_each_time() {
    let ctx = fixed_ctx();
    let first = ctx.unique("owner");
    let second = ctx.unique("owner");
    assert_ne!(first, second);
    assert!(first.value().starts_with("owner-00-"));
    assert!(second.value().starts_with("owner-01-"));
}

#[test]
fn alias_and_unique_share_one_counter() {
    let ctx = fixed_ctx();
    let fresh = ctx.unique("owner");
    assert!(fresh.value().starts_with("owner-00-"));

    let stable = ctx.alias("owner");
    assert!(stable.value().starts_with("owner-01-"));

    let again = ctx.alias("owner");
    assert_eq!(again, stable);
}

#[test]
fn each_key_has_its_own_scope() {
    let ctx = fixed_ctx();
    let owner = ctx.alias("owner");
    let second_owner = ctx.alias("second-owner");
    assert!(owner.value().starts_with("owner-00-"));
    assert!(second_owner.value().starts_with("second-owner-00-"));
}

#[test]
fn the_same_seed_replays_the_same_values() {
    let a = run_sequence(&Ctx::with_seed(Arc::new(MonotonicClock::new()), 7));
    let b = run_sequence(&Ctx::with_seed(Arc::new(MonotonicClock::new()), 7));
    assert_eq!(a, b);
}

#[test]
fn a_different_seed_gives_different_values() {
    let a = Ctx::with_seed(Arc::new(MonotonicClock::new()), 7).alias("owner");
    let b = Ctx::with_seed(Arc::new(MonotonicClock::new()), 8).alias("owner");
    assert_ne!(a.value(), b.value());
}

#[test]
fn email_secret_and_wrong_secret_follow_the_value() {
    let ctx = fixed_ctx();
    let alias = ctx.alias("owner");
    let value = alias.value();
    assert_eq!(alias.email("example.com"), format!("{value}@example.com"));
    assert!(alias.email("example.com").ends_with("@example.com"));
    assert_eq!(alias.secret(), format!("{value}-secret"));
    assert_eq!(alias.wrong_secret(), format!("{value}-wrong"));
}

#[test]
fn a_clone_returns_the_same_stored_alias() {
    let ctx = fixed_ctx();
    let original = ctx.alias("owner");
    let clone = ctx.clone();
    assert_eq!(clone.alias("owner").value(), original.value());
}

#[test]
fn a_fork_returns_the_same_stored_alias() {
    let ctx = fixed_ctx();
    let original = ctx.alias("owner");
    let fork = ctx.fork();
    assert_eq!(fork.alias("owner").value(), original.value());
}

#[test]
fn with_empty_map_creates_a_new_alias() {
    let ctx = fixed_ctx();
    let original = ctx.alias("owner");

    let empty = ctx.with_empty_map();
    let fresh = empty.alias("owner");
    assert_ne!(fresh.value(), original.value());

    // The original counter continues on its own scope.
    let second = ctx.unique("owner");
    assert!(second.value().starts_with("owner-01-"));
}

#[test]
#[should_panic(expected = "rng")]
fn alias_panics_without_an_rng() {
    let ctx = Ctx::incomplete_for_test(Arc::new(MonotonicClock::new()), MinimumElement::Rng);
    let _ = ctx.alias("owner");
}

/// The same call sequence, so two runs can be compared as whole strings.
fn run_sequence(ctx: &Ctx) -> Vec<String> {
    vec![
        ctx.alias("owner").value().to_string(),
        ctx.unique("owner").value().to_string(),
        ctx.alias("second").value().to_string(),
    ]
}
