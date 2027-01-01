//! Shared test utilities: contexts, header lookup, and deterministic clocks.

use std::time::Duration;

use foundation_connectrpc::RpcCtx;
use foundation_netio::shared::http::SimpleHeaders;

/// Build a fresh [`RpcCtx`] with a bounded test deadline.
#[must_use]
pub fn test_ctx() -> RpcCtx {
    RpcCtx::background().with_deadline(Duration::from_secs(15))
}

/// Case-insensitive header lookup for test assertions.
#[must_use]
pub fn header_value(headers: &SimpleHeaders, name: &str) -> Option<String> {
    for (key, values) in headers {
        if format!("{key}").eq_ignore_ascii_case(name) {
            return values.first().cloned();
        }
    }
    None
}
