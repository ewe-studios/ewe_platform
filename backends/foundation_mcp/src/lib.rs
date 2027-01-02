//! Pure-Rust Model Context Protocol (MCP) tool traits, schema validation, and JSON-RPC 2.0 scope.
//!
//! This crate builds on `foundation_jsonrpc`, `foundation_jsonschema`, `foundation_context`,
//! and `foundation_errstacks` without Tokio so it runs cleanly on native and WebAssembly targets.

pub mod config;
pub mod error;
pub mod extensions;
pub mod scope;
pub mod tool;

pub use config::{
    McpScopeConfig, DEFAULT_MAX_BATCH_SIZE, DEFAULT_MAX_BODY_BYTES, DEFAULT_PROTOCOL_VERSION,
};
pub use error::{McpError, McpResult};
pub use extensions::{
    McpPrompt, McpPromptArgument, McpPromptMessage, McpPromptMeta, McpResource, McpResourceMeta,
};
pub use foundation_context::Ctx;
pub use foundation_errstacks::ErrorTrace;
pub use foundation_jsonschema::{ConstProperty, ConstSchema, ConstType, Validatable};
pub use foundation_macros::mcp_tool as tool;
pub use scope::{McpServiceScope, McpToolDescriptor};
pub use tool::{
    BoxFuture, McpContentBlock, McpRouteDispatcher, McpRouteInvoker, McpTool, McpToolMeta,
    McpToolOutput, McpToolSchema,
};
