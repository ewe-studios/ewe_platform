//! The bounded retry for the Cloudflare create path.
//!
//! The local Worker can answer a create with a transport connect failure or a
//! timeout while it warms up (issue #1521). The create helpers of both
//! Cloudflare end-to-end suites retry only that failure, with full-jitter
//! exponential backoff. A cross-Durable-Object refusal keeps its skip rule,
//! and every typed error still fails the test.

use foundation_compact::rng::{ChaCha8Rng, Rng as _, SeedableRng};
#[cfg(feature = "cloudflare")]
use foundation_context::Ctx;
use foundation_sandbox::shared::error::SandboxError;
#[cfg(feature = "cloudflare")]
use foundation_sandbox::shared::error::SandboxResult;

/// The number of retries after the first failed attempt.
pub const CREATE_RETRIES: usize = 3;

/// The base delay of the exponential backoff, in milliseconds.
pub const BACKOFF_BASE_MS: u64 = 250;

/// The cap of one delay, in milliseconds.
pub const BACKOFF_CAP_MS: u64 = 2_000;

/// Whether one error is a transport connect failure or a timeout.
///
/// The retry covers the connect layer only. A typed server error and the
/// cross-Durable-Object limit still fail or skip.
#[must_use]
pub fn is_transport_retryable(error: &SandboxError) -> bool {
    match error {
        SandboxError::BootTimeout { .. }
        | SandboxError::ApiTimeout { .. }
        | SandboxError::ExecTimeout => true,
        SandboxError::Rpc { code, message } => {
            code == "unavailable"
                && (message.contains("transport connect failure")
                    || message.to_lowercase().contains("timeout"))
        }
        _ => false,
    }
}

/// The largest delay of one retry, before jitter, in milliseconds.
///
/// `retry_index` counts retries after the first failed attempt, from zero.
/// The ceiling doubles from the base and stops at the cap.
#[must_use]
pub fn backoff_ceiling_ms(retry_index: usize) -> u64 {
    let exponent = u32::try_from(retry_index).unwrap_or(u32::MAX);
    BACKOFF_BASE_MS
        .checked_shl(exponent.min(31))
        .unwrap_or(BACKOFF_CAP_MS)
        .min(BACKOFF_CAP_MS)
}

/// One full-jitter delay for retry number `retry_index`, in milliseconds.
///
/// The value is uniform in `0..=backoff_ceiling_ms(retry_index)`. It comes
/// from the injected random number generator (RNG), so a seeded RNG gives a
/// replayable delay.
#[must_use]
pub fn draw_backoff_delay_ms(rng: &mut ChaCha8Rng, retry_index: usize) -> u64 {
    let ceiling = backoff_ceiling_ms(retry_index);
    // The low 32 bits are uniform enough for a jitter sample.
    let sample = rng.next_u64() & u64::from(u32::MAX);
    sample % (ceiling + 1)
}

/// Draws one full-jitter delay from the host RNG, in milliseconds.
///
/// The RNG guard is dropped before the caller returns, so a caller never holds
/// the lock across an `.await` or a sleep.
#[must_use]
#[cfg(feature = "cloudflare")]
pub fn retry_delay_ms(retry_index: usize) -> u64 {
    let ctx = Ctx::host();
    let rng = ctx.rng();
    let mut rng = rng.lock().expect("the context RNG lock is not poisoned");
    draw_backoff_delay_ms(&mut rng, retry_index)
}

/// Runs `attempt` with the bounded transport retry and returns its value.
///
/// A transport connect failure or a timeout retries with full-jitter
/// exponential backoff. Every other error panics on the last attempt; the
/// panic message names every attempt and its delay.
///
/// The `cloudflare` feature gates the one caller, the local end-to-end list
/// helper. The other helper functions serve both Cloudflare suites.
#[cfg(feature = "cloudflare")]
pub async fn retry_transport<T, F, Fut>(what: &str, mut attempt: F) -> T
where
    F: FnMut() -> Fut,
    Fut: core::future::Future<Output = SandboxResult<T>>,
{
    let total = CREATE_RETRIES + 1;
    let mut attempts: Vec<String> = Vec::new();
    for number in 1..=total {
        match attempt().await {
            Ok(value) => return value,
            Err(error) if is_transport_retryable(error.current_context()) && number < total => {
                let retry_index = number - 1;
                let delay_ms = retry_delay_ms(retry_index);
                attempts.push(format!(
                    "attempt {number}: {} (retry after {delay_ms} ms)",
                    error.current_context()
                ));
                std::thread::sleep(std::time::Duration::from_millis(delay_ms));
            }
            Err(error) => {
                attempts.push(format!("attempt {number}: {}", error.current_context()));
                panic!("{what}: {}", attempts.join("; "));
            }
        }
    }
    unreachable!("the retry loop always returns or panics")
}

#[test]
fn retry_predicate_covers_transport_and_timeout_only() {
    // The observed failure of issue #1521.
    let observed = SandboxError::Rpc {
        code: "unavailable".to_string(),
        message: "transport connect failure: Timeout occurred".to_string(),
    };
    assert!(is_transport_retryable(&observed));

    let connect = SandboxError::Rpc {
        code: "unavailable".to_string(),
        message: "transport connect failure".to_string(),
    };
    assert!(is_transport_retryable(&connect));

    let read_timeout = SandboxError::Rpc {
        code: "unavailable".to_string(),
        message: "read timeout".to_string(),
    };
    assert!(is_transport_retryable(&read_timeout));

    assert!(is_transport_retryable(&SandboxError::BootTimeout {
        stage: "create".to_string(),
        log_tail: Vec::new(),
    }));
    assert!(is_transport_retryable(&SandboxError::ApiTimeout {
        timeout_ms: 5_000,
    }));
    assert!(is_transport_retryable(&SandboxError::ExecTimeout));

    // A typed server error and the cross-Durable-Object limit are not retried.
    let not_found = SandboxError::Rpc {
        code: "not_found".to_string(),
        message: "no sandbox".to_string(),
    };
    assert!(!is_transport_retryable(&not_found));
    let busy = SandboxError::Rpc {
        code: "unavailable".to_string(),
        message: "the container runtime is busy".to_string(),
    };
    assert!(!is_transport_retryable(&busy));
    assert!(!is_transport_retryable(
        &SandboxError::LocalContainerPortLimit
    ));
    assert!(!is_transport_retryable(&SandboxError::Unauthorized));
    assert!(!is_transport_retryable(&SandboxError::NotFound {
        what: "x".to_string(),
    }));
    assert!(!is_transport_retryable(&SandboxError::InvalidSpec {
        field: "body".to_string(),
        reason: "large".to_string(),
    }));
}

#[test]
fn backoff_ceiling_doubles_and_stops_at_the_cap() {
    assert_eq!(backoff_ceiling_ms(0), 250);
    assert_eq!(backoff_ceiling_ms(1), 500);
    assert_eq!(backoff_ceiling_ms(2), 1_000);
    assert_eq!(backoff_ceiling_ms(3), 2_000);
    // Every later retry stays at the cap.
    assert_eq!(backoff_ceiling_ms(4), 2_000);
    assert_eq!(backoff_ceiling_ms(40), 2_000);
}

#[test]
fn backoff_delay_stays_in_the_jitter_bounds_and_replays() {
    let mut first = ChaCha8Rng::seed_from_u64(7);
    let mut second = ChaCha8Rng::seed_from_u64(7);
    for retry_index in 0..=CREATE_RETRIES {
        let ceiling = backoff_ceiling_ms(retry_index);
        for _ in 0..100 {
            let a = draw_backoff_delay_ms(&mut first, retry_index);
            let b = draw_backoff_delay_ms(&mut second, retry_index);
            assert!(a <= ceiling, "the delay {a} is above the ceiling {ceiling}");
            // The same seed draws the same sequence.
            assert_eq!(a, b, "two RNGs with one seed draw the same delay");
        }
    }
}
