//! Structured error types for Model Context Protocol (MCP) operations.

use derive_more::{Display, Error};
use foundation_errstacks::ErrorTrace;
use foundation_jsonrpc::JsonRpcCodecError;

/// Result alias carrying a contextual [`ErrorTrace`] over [`McpError`].
pub type McpResult<T> = Result<T, ErrorTrace<McpError>>;

/// Structured error returned by MCP tool registration, validation, and protocol dispatch.
#[derive(Debug, Clone, PartialEq, Eq, Display, Error)]
pub enum McpError {
    /// Tool schema definition failed compile-time or registration validation.
    #[display("invalid MCP schema for tool '{tool}': {message}")]
    InvalidSchema {
        /// Registered tool name.
        tool: String,
        /// Validation diagnostic message.
        message: String,
    },

    /// A tool with the same name is already registered in this scope.
    #[display("duplicate MCP tool registration: '{name}'")]
    DuplicateTool {
        /// Conflicting tool name.
        name: String,
    },

    /// Caller requested an unknown tool name.
    #[display("unknown MCP tool: '{name}'")]
    ToolNotFound {
        /// Requested tool name.
        name: String,
    },

    /// Tool arguments failed JSON Schema validation or typed deserialization.
    #[display("invalid arguments for MCP tool '{tool}': {message}")]
    InvalidArguments {
        /// Target tool name.
        tool: String,
        /// Validation or deserialization diagnostic message.
        message: String,
    },

    /// Tool structured output failed JSON Schema validation against `output_schema`.
    #[display("invalid structured output for MCP tool '{tool}': {message}")]
    InvalidOutput {
        /// Target tool name.
        tool: String,
        /// Validation diagnostic message.
        message: String,
    },

    /// Tool execution failed and should be reported as an MCP `isError: true` result.
    #[display("MCP tool '{tool}' execution failed: {message}")]
    ToolExecution {
        /// Target tool name.
        tool: String,
        /// Human-readable failure reason.
        message: String,
    },

    /// JSON-RPC or MCP protocol-level error with an explicit JSON-RPC error code.
    #[display("MCP protocol error ({code}): {message}")]
    Protocol {
        /// JSON-RPC 2.0 numeric error code.
        code: i64,
        /// Human-readable protocol error description.
        message: String,
    },

    /// Incoming wire payload exceeds the configured byte limit.
    #[display("MCP payload size {actual} bytes exceeds limit {limit} bytes")]
    PayloadTooLarge {
        /// Actual incoming payload size in bytes.
        actual: usize,
        /// Configured maximum body size in bytes.
        limit: usize,
    },

    /// Underlying JSON-RPC 2.0 codec or batch error.
    #[display("JSON-RPC codec error: {_0}")]
    Codec(JsonRpcCodecError),

    /// JSON serialization or deserialization error.
    #[display("MCP serialization error: {message}")]
    Serialization {
        /// Diagnostic description of the serialization failure.
        message: String,
    },
}
