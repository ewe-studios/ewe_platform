//! Pure-Rust `Agent2Agent` (A2A) remote agent provider built on `foundation_netio` and `foundation_connectrpc`.
//!
//! This backend discovers remote Agent Cards (`/.well-known/agent.json` with fallback to
//! `/.well-known/agent-card.json`), enforces explicit authentication for remote tasks, and
//! streams incremental task status and artifact updates through Valtron [`foundation_core::valtron::WakeableStream`].
//! All modules compile on both native hosts and WebAssembly (`wasm32`) targets.

pub mod config;
pub mod error;
pub mod provider;
pub mod transport;
pub mod types;

pub use config::{A2aAuthMode, A2aConfig, A2aProtocolPreference};
pub use error::{A2aError, A2aRedactor};
pub use provider::{A2aModel, A2aModelStream, A2aProvider};
pub use transport::{A2aStreamProgress, A2aTaskStream, A2aTransport, FoundationNetioA2aTransport};
pub use types::{
    decode_connect_json, encode_connect_json, parse_a2a_sse_data, A2aArtifact, A2aJsonRpcError,
    A2aJsonRpcRequest, A2aJsonRpcResponse, A2aMessage, A2aPart, A2aStreamEvent, A2aTask,
    A2aTaskState, A2aTaskStatus, AgentAuthentication, AgentCapabilities, AgentCard, AgentSkill,
};
