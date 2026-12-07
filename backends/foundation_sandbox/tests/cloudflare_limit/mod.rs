//! The one skip rule for the local Cloudflare container port limit.
//!
//! The create path no longer crosses Durable Objects: the create is driven to
//! its result in the owning request (issue #1515). The exec and file path
//! still hits the runtime port limit: a container port belongs to the object
//! that made it, and a later container takes the port on the local runtime
//! (issue #1221). That limit stays behind this rule, with a printed reason.
//!
//! Remove the module when issue #1221 closes.

use foundation_errstacks::ErrorTrace;
use foundation_sandbox::shared::error::SandboxError;

/// The text of the local runtime's cross-Durable-Object port limit.
pub const CROSS_DURABLE_OBJECT_LIMIT: &str =
    "Cannot perform I/O on behalf of a different Durable Object";

/// The text of a local create whose stream the runtime ends at the same limit.
pub const STREAM_ENDED: &str = "the response stream ended without an EndStreamResponse";

/// Returns `true` when `text` holds the limit.
#[must_use]
pub fn text_holds_the_limit(text: &str) -> bool {
    text.contains(CROSS_DURABLE_OBJECT_LIMIT) || text.contains(STREAM_ENDED)
}

/// Returns `true` when `error` is the port limit, and prints the reason.
///
/// The typed port refusal and the runtime text both name one rule: a container
/// port belongs to the Durable Object that made it. Every other error still
/// fails the test.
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
#[cfg(feature = "testing")]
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
        "{what}: skip: the local runtime gave the container port to another Durable Object \
         (`{CROSS_DURABLE_OBJECT_LIMIT}`, I/O type TcpPortState); issue #1221 tracks this \
         local-only limit; the path works on a deployed Worker; this test returns"
    );
}
