//! The one skip rule for the local Cloudflare runtime limit.
//!
//! One Durable Object may not perform input/output for another in the local
//! runtime. It refuses the storage delete of the index entry (I/O type
//! `ActorCacheInterface`) and the port of a second container (I/O type
//! `TcpPortState`). Issue #1409 and issue #1221 track this limit.
//!
//! The Cloudflare end-to-end suites call this rule and print its reason.
//! Remove the module when both issues close.

use foundation_errstacks::ErrorTrace;
use foundation_sandbox::shared::error::SandboxError;

/// The text of the local runtime's cross-Durable-Object limit.
pub const CROSS_DURABLE_OBJECT_LIMIT: &str =
    "Cannot perform I/O on behalf of a different Durable Object";

/// The text of a local create whose stream the runtime ends at the same limit.
///
/// A container create can fail as this stream end instead of the
/// cross-Durable-Object text. The runtime limit in issue #1409 is the cause.
pub const STREAM_ENDED: &str = "the response stream ended without an EndStreamResponse";

/// Returns `true` when `text` holds the limit.
#[must_use]
pub fn text_holds_the_limit(text: &str) -> bool {
    text.contains(CROSS_DURABLE_OBJECT_LIMIT) || text.contains(STREAM_ENDED)
}

/// Returns `true` when `error` is the limit, and prints the reason.
///
/// The typed port refusal and the runtime text both name one rule: a Durable
/// Object may only touch its own state. Every other error still fails the test.
pub fn skip_cross_durable_object(what: &str, error: &ErrorTrace<SandboxError>) -> bool {
    let limit = matches!(
        error.current_context(),
        SandboxError::LocalContainerPortLimit
    ) || text_holds_the_limit(&error.current_context().to_string());
    if limit {
        print_reason(what);
    }
    limit
}

/// Returns `true` when `text` is the limit, and prints the reason.
///
/// A raw Connect stream carries the runtime text in an error envelope, so this
/// form reads the bytes instead of a typed error.
pub fn skip_cross_durable_object_text(what: &str, text: &str) -> bool {
    let limit = text_holds_the_limit(text);
    if limit {
        print_reason(what);
    }
    limit
}

/// Prints the reason that a test returns.
fn print_reason(what: &str) {
    println!(
        "{what}: skip: the local runtime refused input/output for another Durable Object \
         (`{CROSS_DURABLE_OBJECT_LIMIT}`); issue #1409 tracks the limit; this test returns"
    );
}
