//! Wire conversion helpers between `foundation_core` domain types and generated Protobuf types.

use crate::core::config::PromiseServerError;
use crate::proto::v1;
use foundation_connectrpc::ConnectError;

/// Encodes a [`PromiseServerError`] into a `ConnectRPC` error with a lossless [`v1::PromiseErrorDetail`].
#[must_use]
pub fn server_error_to_rpc(_err: PromiseServerError) -> ConnectError {
    todo!("Story 7 Step 2")
}

/// Decodes a `ConnectRPC` error back into a [`PromiseServerError`].
#[must_use]
pub fn rpc_error_to_server(_err: &ConnectError) -> PromiseServerError {
    todo!("Story 7 Step 2")
}

/// Placeholder helper asserting generated `PromiseErrorDetail` linkage.
#[must_use]
pub fn empty_error_detail() -> v1::PromiseErrorDetail {
    v1::PromiseErrorDetail::default()
}
