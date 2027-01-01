//! Pure-Rust JavaScript Object Notation Remote Procedure Call (JSON-RPC) 2.0 protocol types,
//! dialect decoding, and incremental stream framing.
//!
//! This crate compiles on both native targets and WebAssembly (`wasm32-unknown-unknown`).
//! All frame size limits are passed explicitly by callers.

pub mod error;
pub mod framing;
pub mod message;

pub use error::JsonRpcCodecError;
pub use framing::{FrameEncoder, IncrementalFrameDecoder, JsonRpcFramingMode};
pub use message::{
    from_json_slice_payload, to_json_vec_payload, JsonRpcBatch, JsonRpcDialect, JsonRpcError,
    JsonRpcId, JsonRpcMessage, JsonRpcNotification, JsonRpcPayload, JsonRpcRequest,
    JsonRpcResponse, JSONRPC_VERSION,
};
