//! Pure-Rust Agent Client Protocol (ACP) provider over JavaScript Object Notation Remote Procedure Call (JSON-RPC) 2.0 `stdio`.
//!
//! This backend drives external subscription Command Line Interface (CLI) coding harnesses
//! (Gemini CLI, Claude Code, Codex, or custom binaries) through structured JSON-RPC 2.0 messages.
//! The pure-Rust codec, configuration, and provider abstractions compile on both native and
//! WebAssembly (`wasm32`) targets; `StdioProcessTransport` spawns child processes on native hosts.

pub mod config;
pub mod error;
pub mod jsonrpc;
pub mod provider;
pub mod transport;

pub use config::{AcpAuthMode, AcpConfig, AcpFramingMode, AcpHarnessKind, AcpProtocolDialect};
pub use error::{AcpError, AcpRedactor};
pub use jsonrpc::{
    AcpSessionUpdate, FrameEncoder, IncrementalFrameDecoder, JsonRpcCodecError, JsonRpcDialect,
    JsonRpcError, JsonRpcFramingMode, JsonRpcId, JsonRpcMessage, JsonRpcNotification,
    JsonRpcRequest, JsonRpcResponse, JSONRPC_VERSION,
};
pub use provider::{AcpModel, AcpModelStream, AcpProvider};
pub use transport::{
    build_prompt_params, AcpSessionHandle, AcpStreamItem, AcpTransport, SendWakeRegistry,
};

#[cfg(not(target_family = "wasm"))]
pub use transport::StdioProcessTransport;
#[cfg(target_family = "wasm")]
pub use transport::UnsupportedWasmStdioTransport;
