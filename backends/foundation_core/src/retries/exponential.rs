use std::{cell, time};

use foundation_compact::rng::{ChaCha8Rng, Rng, SeedableRng};

use super::{RetryDecider, RetryState, DEFAULT_MIN_DURATION};

#[derive(Clone, Debug)]
pub struct ExponentialBackoffDecider {
    pub factor: u32,
    pub jitter: f32,
    pub min_duration: time::Duration,
    pub max_duration: time::Duration,
    pub rng: cell::RefCell<ChaCha8Rng>,
}

const DEFAULT_JITTER: f32 = 0.6;
const DEFAULT_FACTOR: u32 = 3;
/// The seed of [`ExponentialBackoffDecider::new`]. A fixed seed keeps a test
/// repeatable and reads no global entropy.
const DEFAULT_RNG_SEED: u64 = 0x5EED;

impl Default for ExponentialBackoffDecider {
    /// Returns a `ExponentialBackoffDecider` which uses the default `DEFAULT_FACTOR`
    /// and `DEFAULT_JITTER` and `DEFAULT_MIN_DURATION` values the diferent arguments
    /// required for creating an exponential backoff retry decider.
    fn default() -> Self {
        Self::new(DEFAULT_FACTOR, DEFAULT_JITTER, DEFAULT_MIN_DURATION, None)
    }
}

impl ExponentialBackoffDecider {
    /// Creates a decider from the given factor, jitter and duration bounds.
    ///
    /// # Panics
    /// Panics if `jitter` is not between 0 and 1 (exclusive).
    pub fn new(
        factor: u32,
        jitter: f32,
        min_duration: time::Duration,
        max_duration: impl Into<Option<time::Duration>>,
    ) -> Self {
        Self::with_seed(factor, jitter, min_duration, max_duration, DEFAULT_RNG_SEED)
    }

    /// A decider whose jitter comes from the given seed.
    ///
    /// The engine passes the seed of its run, so a deterministic simulation
    /// test (DST) replays the same jitter. The decider reads no global entropy.
    ///
    /// # Panics
    /// Panics if `jitter` is not between 0 and 1 (exclusive).
    #[must_use]
    pub fn with_seed(
        factor: u32,
        jitter: f32,
        min_duration: time::Duration,
        max_duration: impl Into<Option<time::Duration>>,
        seed: u64,
    ) -> Self {
        assert!(
            jitter > 0f32 && jitter < 1f32,
            "<exponential-backoff>: jitter must be between 0 and 1."
        );
        Self {
            factor,
            jitter,
            min_duration,
            rng: cell::RefCell::new(ChaCha8Rng::seed_from_u64(seed)),
            max_duration: max_duration.into().unwrap_or(time::Duration::MAX),
        }
    }

    pub fn from_duration(
        min_duration: time::Duration,
        max_duration: impl Into<Option<time::Duration>>,
    ) -> Self {
        Self::new(DEFAULT_FACTOR, DEFAULT_JITTER, min_duration, max_duration)
    }
}

impl RetryDecider for ExponentialBackoffDecider {
    fn decide(&self, state: RetryState) -> Option<RetryState> {
        let last_attempt = state.attempt;
        if last_attempt >= state.total_allowed {
            return None;
        }

        let next_attempt = last_attempt.saturating_add(1);

        // create exponential duraton
        let exponent = self.factor.saturating_pow(next_attempt);
        let duration = self.min_duration.saturating_mul(exponent);

        // Apply jitter - use multiples of 100 to prevent rely on floats.
        // `jitter` is in `(0, 1)`, so its duration is below one second. Its
        // milliseconds divided by ten give the hundredths used below.
        let jitter_factor = time::Duration::from_secs_f32(self.jitter).subsec_millis() / 10;
        // A jitter below ten milliseconds gives a zero width. Draw nothing
        // then, because a modulo by zero panics.
        let width = jitter_factor.saturating_mul(2);
        let random = if width == 0 {
            0
        } else {
            self.rng.borrow_mut().next_u32() % width
        };

        let mut duration = duration.saturating_mul(100);
        if random < jitter_factor {
            let jitter = duration.saturating_mul(random) / 100;
            duration = duration.saturating_sub(jitter);
        } else {
            let jitter = duration.saturating_mul(random / 2) / 100;
            duration = duration.saturating_add(jitter);
        }

        duration /= 100;

        // keep within boundaries
        duration = duration.clamp(self.min_duration, self.max_duration);

        Some(RetryState {
            wait: Some(duration),
            attempt: next_attempt,
            total_allowed: state.total_allowed,
        })
    }
}
