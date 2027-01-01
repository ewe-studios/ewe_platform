//! Model Context Protocol (MCP) adapter for `agentic_v2` durable tool actions.
//!
//! Exposes registered [`ToolActionRegistry`] durable actions directly through an
//! [`McpServiceScope`] without a parallel tool execution loop.

use std::collections::BTreeMap;
use std::sync::Arc;

use foundation_core::durable::promises::shared::PromisePayload;
use foundation_mcp::{
    BoxFuture, ConstSchema, Ctx, ErrorTrace, McpError, McpResult, McpServiceScope, McpTool,
    McpToolMeta, McpToolOutput,
};
use serde_json::Value;

use crate::agentic_v2::descriptor::{RegisteredToolAction, ToolActionRegistry, ToolDescriptor};

static DEFAULT_DURABLE_INPUT_SCHEMA: ConstSchema = ConstSchema::object();

/// Adapter exposing one `agentic_v2` durable tool action as an [`McpTool`].
pub struct DurableActionMcpTool {
    descriptor: ToolDescriptor,
    action: Arc<dyn RegisteredToolAction>,
}

impl DurableActionMcpTool {
    /// Wraps a validated [`ToolDescriptor`] and its [`RegisteredToolAction`] runner.
    #[must_use]
    pub fn new(descriptor: ToolDescriptor, action: Arc<dyn RegisteredToolAction>) -> Self {
        Self { descriptor, action }
    }

    /// Returns the durable tool descriptor backing this MCP tool adapter.
    #[must_use]
    pub fn descriptor(&self) -> &ToolDescriptor {
        &self.descriptor
    }
}

impl McpTool for DurableActionMcpTool {
    fn meta(&self) -> McpToolMeta {
        McpToolMeta {
            name: "durable_action",
            version: "1.0.0",
            description: "Durable agentic_v2 tool action",
            input_schema: &DEFAULT_DURABLE_INPUT_SCHEMA,
            output_schema: None,
        }
    }

    fn call(&self, _ctx: Ctx, args: Value) -> BoxFuture<'_, McpResult<McpToolOutput>> {
        let action = Arc::clone(&self.action);
        let action_name = self.descriptor.action_name.clone();
        Box::pin(async move {
            let payload = PromisePayload::Json {
                value: args,
                metadata: BTreeMap::new(),
            };
            let result = action.run(payload).await.map_err(|err| {
                let message = match err {
                    PromisePayload::Text { value, .. } => value,
                    PromisePayload::Json { value, .. } => value.to_string(),
                    other => format!("{other:?}"),
                };
                ErrorTrace::new(McpError::ToolExecution {
                    tool: action_name,
                    message,
                })
            })?;

            match result {
                PromisePayload::Json { value, .. } => {
                    let text = serde_json::to_string(&value).map_err(|err| {
                        ErrorTrace::new(McpError::Serialization {
                            message: format!("failed to serialize durable action output: {err}"),
                        })
                    })?;
                    Ok(McpToolOutput::text(text).with_structured(value))
                }
                PromisePayload::Text { value, .. } => Ok(McpToolOutput::text(value)),
                other => {
                    let value = serde_json::to_value(&other).map_err(|err| {
                        ErrorTrace::new(McpError::Serialization {
                            message: format!("failed to encode durable action payload: {err}"),
                        })
                    })?;
                    let text = serde_json::to_string(&value).map_err(|err| {
                        ErrorTrace::new(McpError::Serialization {
                            message: format!("failed to serialize durable action payload: {err}"),
                        })
                    })?;
                    Ok(McpToolOutput::text(text).with_structured(value))
                }
            }
        })
    }
}

impl ToolActionRegistry {
    /// Registers every durable tool action in this registry into `scope`.
    ///
    /// Returns the number of durable actions registered.
    ///
    /// # Errors
    ///
    /// Returns an [`McpError`] when a tool schema fails validation or a tool name conflicts.
    pub fn register_into_mcp(&self, scope: &mut McpServiceScope) -> McpResult<usize> {
        let entries = self.list_descriptors();
        let mut count = 0usize;
        for descriptor in entries {
            let Some(action) = self.action(&descriptor.action_name) else {
                continue;
            };
            let name = descriptor.action_name.clone();
            let version = descriptor.version.clone();
            let description = descriptor.description.clone();
            let input_schema = descriptor.schema.schema.clone();
            let adapter = Arc::new(DurableActionMcpTool::new(descriptor, action));
            scope.register_tool_with_schema(name, version, description, input_schema, None, adapter)?;
            count += 1;
        }
        Ok(count)
    }
}
