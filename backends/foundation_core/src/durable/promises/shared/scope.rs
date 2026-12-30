//! Shared scope validation, matching, and narrowing helpers for durable promises and workers.

use crate::durable::promises::shared::error::PromiseStoreError;

/// Default maximum UTF-8 byte length for a durable action, worker, or approval scope.
///
/// Matches the 256-byte cap used across durable promise identifiers and metadata labels.
pub const DEFAULT_MAX_SCOPE_BYTES: usize = 256;

/// Validates an action, worker, or approval target scope against syntax and `max_bytes`.
///
/// A valid scope is non-empty, has byte length at most `max_bytes`, contains
/// lowercase American Standard Code for Information Interchange (ASCII) letters,
/// digits, hyphens, and underscores separated by single dots, and contains no
/// leading dot, trailing dot, or consecutive dots.
///
/// # Errors
///
/// Returns [`PromiseStoreError::InvalidScope`] when validation fails.
pub fn normalize_and_validate_action_scope(
    raw: &str,
    max_bytes: usize,
) -> Result<String, PromiseStoreError> {
    if raw.is_empty() {
        return Err(PromiseStoreError::InvalidScope {
            reason: String::from("scope must not be empty"),
        });
    }
    if max_bytes == 0 || raw.len() > max_bytes {
        return Err(PromiseStoreError::InvalidScope {
            reason: format!(
                "scope length {} exceeds maximum of {max_bytes} bytes",
                raw.len()
            ),
        });
    }
    if raw.starts_with('.') || raw.ends_with('.') {
        return Err(PromiseStoreError::InvalidScope {
            reason: String::from("scope must not start or end with a dot"),
        });
    }
    for segment in raw.split('.') {
        if segment.is_empty() {
            return Err(PromiseStoreError::InvalidScope {
                reason: String::from("scope must not contain consecutive dots"),
            });
        }
        if let Some(bad) = segment
            .bytes()
            .find(|b| !matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_'))
        {
            return Err(PromiseStoreError::InvalidScope {
                reason: format!(
                    "scope contains disallowed byte 0x{bad:02x}; allowed characters are [a-z0-9_-] separated by single dots"
                ),
            });
        }
    }
    Ok(raw.to_owned())
}

/// Returns `true` when `candidate` equals `granted` or is a dot-delimited child of `granted`.
#[must_use]
pub fn is_scope_equal_or_narrower(candidate: &str, granted: &str) -> bool {
    if candidate == granted {
        return true;
    }
    candidate
        .strip_prefix(granted)
        .is_some_and(|rest| rest.starts_with('.'))
}

/// Returns `true` when a task with `task_scope` is visible to a worker with `worker_scope`.
///
/// - An unscoped worker (`worker_scope == None`) matches only unscoped tasks (`task_scope == None`).
/// - A scoped worker (`worker_scope == Some(ws)`) matches only tasks whose scope equals `ws`
///   or starts with `"{ws}."`.
#[must_use]
pub fn scope_matches_filter(task_scope: Option<&str>, worker_scope: Option<&str>) -> bool {
    match (task_scope, worker_scope) {
        (None, None) => true,
        (Some(ts), Some(ws)) => is_scope_equal_or_narrower(ts, ws),
        _ => false,
    }
}
