//! Shared acceptance test driver for `foundation_mcp`.

use std::sync::Arc;

use foundation_context::{Ctx, MonotonicClock};
use foundation_mcp::{McpError, McpResult, McpScopeConfig, McpServiceScope, McpTool};
use serde_json::Value;

/// Protocol driver for interacting with an [`McpServiceScope`] over JSON-RPC 2.0 payloads.
pub struct McpScopeDriver {
    scope: McpServiceScope,
    ctx: Ctx,
}

impl McpScopeDriver {
    /// Creates a new driver with an explicit [`McpScopeConfig`] and deterministic test [`Ctx`].
    #[must_use]
    pub fn new(config: McpScopeConfig) -> Self {
        Self {
            scope: McpServiceScope::new(config),
            ctx: Ctx::fixed(Arc::new(MonotonicClock::new())),
        }
    }

    /// Returns a reference to the test context.
    #[must_use]
    pub fn ctx(&self) -> &Ctx {
        &self.ctx
    }

    /// Registers a tool into the underlying scope.
    ///
    /// # Errors
    ///
    /// Returns any registration or schema validation error from [`McpServiceScope::register_tool`].
    pub fn register_tool(&mut self, tool: Arc<dyn McpTool>) -> McpResult<()> {
        self.scope.register_tool(tool)?;
        Ok(())
    }

    /// Sends a JSON-RPC JSON value payload to the scope and parses any JSON response.
    ///
    /// # Errors
    ///
    /// Returns protocol or payload errors produced by [`McpServiceScope::handle_jsonrpc`].
    pub async fn send_json(&self, payload: &Value) -> Result<Option<Value>, McpError> {
        let raw = serde_json::to_vec(payload).expect("serialize test request");
        match self.scope.handle_jsonrpc(self.ctx.fork(), &raw).await {
            Ok(Some(bytes)) => {
                let parsed: Value =
                    serde_json::from_slice(&bytes).expect("response must be valid JSON");
                Ok(Some(parsed))
            }
            Ok(None) => Ok(None),
            Err(trace) => Err(trace.current_context().clone()),
        }
    }

    /// Sends raw wire bytes to the scope.
    ///
    /// # Errors
    ///
    /// Returns protocol or payload errors produced by [`McpServiceScope::handle_jsonrpc`].
    pub async fn send_raw(&self, bytes: &[u8]) -> Result<Option<Vec<u8>>, McpError> {
        self.scope
            .handle_jsonrpc(self.ctx.fork(), bytes)
            .await
            .map_err(|trace| trace.current_context().clone())
    }
}
