//! Configuration types for [`McpServiceScope`](crate::McpServiceScope).

/// Default Model Context Protocol (MCP) revision advertised during `initialize`.
pub const DEFAULT_PROTOCOL_VERSION: &str = "2025-03-26";

/// Default maximum number of messages accepted in one JSON-RPC 2.0 batch payload.
///
/// Chosen to match common production JSON-RPC server batch caps (100 items).
pub const DEFAULT_MAX_BATCH_SIZE: usize = 100;

/// Default maximum incoming request body size in bytes (1 MiB).
///
/// Matches the default `client_max_body_size` cap used by nginx.
pub const DEFAULT_MAX_BODY_BYTES: usize = 1_048_576;

/// Runtime configuration and limits for an [`McpServiceScope`](crate::McpServiceScope).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpScopeConfig {
    /// Server name returned in `initialize` `serverInfo.name`.
    pub server_name: String,
    /// Server version returned in `initialize` `serverInfo.version`.
    pub server_version: String,
    /// MCP protocol version returned in `initialize` `protocolVersion`.
    pub protocol_version: String,
    /// Maximum number of messages permitted in one JSON-RPC batch array.
    pub max_batch_size: usize,
    /// Maximum size in bytes permitted for one incoming JSON-RPC payload.
    pub max_body_bytes: usize,
}

impl McpScopeConfig {
    /// Creates a new configuration with documented default protocol version and limits.
    #[must_use]
    pub fn new(server_name: impl Into<String>, server_version: impl Into<String>) -> Self {
        Self {
            server_name: server_name.into(),
            server_version: server_version.into(),
            protocol_version: String::from(DEFAULT_PROTOCOL_VERSION),
            max_batch_size: DEFAULT_MAX_BATCH_SIZE,
            max_body_bytes: DEFAULT_MAX_BODY_BYTES,
        }
    }

    /// Overrides the advertised MCP protocol version.
    #[must_use]
    pub fn with_protocol_version(mut self, protocol_version: impl Into<String>) -> Self {
        self.protocol_version = protocol_version.into();
        self
    }

    /// Overrides the maximum number of items accepted in one JSON-RPC batch.
    #[must_use]
    pub fn with_max_batch_size(mut self, max_batch_size: usize) -> Self {
        self.max_batch_size = max_batch_size;
        self
    }

    /// Overrides the maximum incoming payload size in bytes.
    #[must_use]
    pub fn with_max_body_bytes(mut self, max_body_bytes: usize) -> Self {
        self.max_body_bytes = max_body_bytes;
        self
    }
}

impl Default for McpScopeConfig {
    fn default() -> Self {
        Self::new("foundation-mcp", env!("CARGO_PKG_VERSION"))
    }
}
