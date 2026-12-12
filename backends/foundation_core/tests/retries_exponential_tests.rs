use foundation_core::retries::{ExponentialBackoffDecider, RetryDecider, RetryState};

#[test]
fn can_generate_exponential_backoff() {
    let decider = ExponentialBackoffDecider::default();

    let base = RetryState {
        total_allowed: 2,
        attempt: 0,
        wait: None,
    };

    let reconnection_state = decider.decide(base.clone()).expect("should get returned");
    assert!(reconnection_state.wait.is_some());
    assert_eq!(reconnection_state.attempt, 1);

    let reconnection_state2 = decider
        .decide(reconnection_state.clone())
        .expect("should get returned");
    assert!(reconnection_state2.wait.is_some());
    assert_eq!(reconnection_state2.attempt, 2);

    let reconnection_state3 = decider.decide(reconnection_state2.clone());
    dbg!(&reconnection_state3);
    assert!(reconnection_state3.is_none());
}

/// A seeded decider draws its jitter from the given seed, so a replay gets the
/// same wait. It reads no global entropy.
#[test]
fn a_seeded_decider_repeats_its_jitter() {
    use std::time::Duration;

    let state = RetryState {
        total_allowed: 4,
        attempt: 1,
        wait: None,
    };
    let first = ExponentialBackoffDecider::with_seed(3, 0.6, Duration::from_millis(10), None, 42);
    let second = ExponentialBackoffDecider::with_seed(3, 0.6, Duration::from_millis(10), None, 42);
    assert_eq!(
        first.decide(state.clone()).and_then(|next| next.wait),
        second.decide(state).and_then(|next| next.wait)
    );
}

/// Two default deciders repeat the same jitter. The default seed is fixed, so
/// a test is deterministic.
#[test]
fn the_default_decider_repeats_its_jitter() {
    let state = RetryState {
        total_allowed: 4,
        attempt: 1,
        wait: None,
    };
    let first = ExponentialBackoffDecider::default();
    let second = ExponentialBackoffDecider::default();
    assert_eq!(
        first.decide(state.clone()).and_then(|next| next.wait),
        second.decide(state).and_then(|next| next.wait)
    );
}
