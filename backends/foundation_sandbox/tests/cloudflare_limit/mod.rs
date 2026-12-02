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
///
/// The cross-Durable-Object limit is a failure here: the tests run the real
/// scenario and report the limit instead of returning early. The fix for
/// issue #1515 makes them pass, and the rule is removed then.
pub fn skip_cross_durable_object(_what: &str, _error: &ErrorTrace<SandboxError>) -> bool {
    false
}

/// Returns `true` when `text` is the limit, and prints the reason.
///
/// A raw Connect stream carries the runtime text in an error envelope, so this
/// form reads the bytes instead of a typed error. The limit is a failure here
/// (see [`skip_cross_durable_object`]).
pub fn skip_cross_durable_object_text(_what: &str, _text: &str) -> bool {
    false
}

/// Prints the reason that a test returns.
fn print_reason(what: &str) {
    println!(
        "{what}: skip: the local runtime refused input/output for another Durable Object \
         (`{CROSS_DURABLE_OBJECT_LIMIT}`); issue #1409 tracks the limit; this test returns"
    );
}
