//! Error types for JavaScript Object Notation Remote Procedure Call (JSON-RPC) 2.0 encoding,
//! decoding, and stream framing.

use derive_more::{Display, Error};

/// Structured error returned by the JSON-RPC 2.0 codec and frame decoder.
#[derive(Debug, Clone, PartialEq, Eq, Display, Error)]
pub enum JsonRpcCodecError {
    /// Incoming or outgoing frame exceeds the configured byte limit.
    #[display("JSON-RPC frame size {actual} bytes exceeds limit {limit} bytes")]
    FrameTooLarge {
        /// Actual frame size in bytes.
        actual: usize,
        /// Configured maximum frame size in bytes.
        limit: usize,
    },

    /// Wire bytes or frame headers are malformed.
    #[display("JSON-RPC framing error: {message}")]
    FramingError {
        /// Diagnostic description of the framing failure.
        message: String,
    },

    /// Decoded JSON object violates the JSON-RPC 2.0 schema or dialect.
    #[display("JSON-RPC protocol violation: {message}")]
    ProtocolViolation {
        /// Diagnostic description of the protocol violation.
        message: String,
    },
}
