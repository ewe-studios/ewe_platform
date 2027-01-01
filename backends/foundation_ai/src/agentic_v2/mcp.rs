//! Model Context Protocol (MCP) adapter for `agentic_v2` durable tool actions.
//!
//! Exposes registered [`ToolActionRegistry`] durable actions directly through an
//! [`McpServiceScope`] without a parallel tool execution loop.

use std::collections::BTreeMap;
use std::sync::Arc;

use foundation_auth::authorization::AuthDecision;
use foundation_core::durable::promises::shared::PromisePayload;
use foundation_mcp::{
    BoxFuture, Ctx, ErrorTrace, McpContentBlock, McpError, McpResult, McpServiceScope, McpTool,
    McpToolMeta, McpToolOutput,
};
use serde_json::Value;

use crate::agentic_v2::descriptor::{RegisteredToolAction, ToolActionRegistry, ToolDescriptor};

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
        McpToolMeta::new_dynamic(
            self.descriptor.action_name.clone(),
            self.descriptor.version.clone(),
            self.descriptor.description.clone(),
            self.descriptor.schema.schema.clone(),
            None,
        )
    }

    fn call(&self, _ctx: Ctx, args: Value) -> BoxFuture<'_, McpResult<McpToolOutput>> {
        let action = Arc::clone(&self.action);
        let action_name = self.descriptor.action_name.clone();
        let decision = self.descriptor.capability.decision.clone();
        Box::pin(async move {
            match decision {
                AuthDecision::Allow => {}
                AuthDecision::Deny { reason } => {
                    return Err(ErrorTrace::new(McpError::ToolExecution {
                        tool: action_name,
                        message: format!("authorization denied: {reason}"),
                    }));
                }
                AuthDecision::RequireApproval { reason, .. } => {
                    return Err(ErrorTrace::new(McpError::ToolExecution {
                        tool: action_name,
                        message: format!("approval required: {reason}"),
                    }));
                }
            }

            let payload = PromisePayload::Json {
                value: args,
                metadata: BTreeMap::new(),
            };
            let result = action.run(payload).await.map_err(|err| {
                let message = match err {
                    PromisePayload::Text { value, .. } => value,
                    PromisePayload::Json { value, .. } => value.to_string(),
                    PromisePayload::Binary {
                        data, content_type, ..
                    } => format!(
                        "binary error payload ({} bytes, content_type: {})",
                        data.len(),
                        content_type.as_deref().unwrap_or("application/octet-stream")
                    ),
                    PromisePayload::Protobuf { schema, data, .. } => {
                        format!("protobuf error payload ({schema}, {} bytes)", data.len())
                    }
                    PromisePayload::Flatbuffers { schema, data, .. } => {
                        format!("flatbuffers error payload ({schema}, {} bytes)", data.len())
                    }
                    PromisePayload::Arrow { schema, data, .. } => format!(
                        "arrow error payload ({}, {} bytes)",
                        schema.as_deref().unwrap_or("unnamed"),
                        data.len()
                    ),
                };
                ErrorTrace::new(McpError::ToolExecution {
                    tool: action_name.clone(),
                    message,
                })
            })?;

            match result {
                PromisePayload::Json { value, .. } => {
                    let text = value.to_string();
                    Ok(McpToolOutput::text(text).with_structured(value))
                }
                PromisePayload::Text { value, .. } => Ok(McpToolOutput::text(value)),
                PromisePayload::Binary {
                    data, content_type, ..
                } => Ok(McpToolOutput {
                    content: vec![McpContentBlock::Resource {
                        uri: format!("durable://{action_name}/binary"),
                        mime_type: content_type
                            .or_else(|| Some(String::from("application/octet-stream"))),
                        text: None,
                        blob: Some(encode_base64(&data)),
                    }],
                    structured_content: None,
                    is_error: false,
                }),
                PromisePayload::Protobuf { schema, data, .. } => Ok(McpToolOutput {
                    content: vec![McpContentBlock::Resource {
                        uri: format!("durable://{action_name}/protobuf/{schema}"),
                        mime_type: Some(String::from("application/x-protobuf")),
                        text: None,
                        blob: Some(encode_base64(&data)),
                    }],
                    structured_content: None,
                    is_error: false,
                }),
                PromisePayload::Flatbuffers { schema, data, .. } => Ok(McpToolOutput {
                    content: vec![McpContentBlock::Resource {
                        uri: format!("durable://{action_name}/flatbuffers/{schema}"),
                        mime_type: Some(String::from("application/x-flatbuffers")),
                        text: None,
                        blob: Some(encode_base64(&data)),
                    }],
                    structured_content: None,
                    is_error: false,
                }),
                PromisePayload::Arrow { schema, data, .. } => {
                    let uri = match schema {
                        Some(schema_name) => format!("durable://{action_name}/arrow/{schema_name}"),
                        None => format!("durable://{action_name}/arrow"),
                    };
                    Ok(McpToolOutput {
                        content: vec![McpContentBlock::Resource {
                            uri,
                            mime_type: Some(String::from("application/vnd.apache.arrow.stream")),
                            text: None,
                            blob: Some(encode_base64(&data)),
                        }],
                        structured_content: None,
                        is_error: false,
                    })
                }
            }
        })
    }
}

/// Encodes raw bytes as standard RFC 4648 Base64 with `=` padding.
fn encode_base64(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0];
        let b1 = if chunk.len() > 1 { chunk[1] } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] } else { 0 };

        out.push(TABLE[(b0 >> 2) as usize] as char);
        out.push(TABLE[(((b0 & 0x03) << 4) | (b1 >> 4)) as usize] as char);
        if chunk.len() > 1 {
            out.push(TABLE[(((b1 & 0x0F) << 2) | (b2 >> 6)) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(TABLE[(b2 & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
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
            let adapter = Arc::new(DurableActionMcpTool::new(descriptor, action));
            scope.register_tool(adapter)?;
            count += 1;
        }
        Ok(count)
    }
}
