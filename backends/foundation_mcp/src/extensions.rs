//! Future-ready Model Context Protocol (MCP) resource and prompt traits.

use foundation_context::Ctx;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::McpResult;
use crate::tool::{BoxFuture, McpContentBlock};

/// Static metadata describing an MCP resource.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct McpResourceMeta {
    /// Uniform Resource Identifier (URI) of the resource.
    pub uri: &'static str,
    /// Human-readable resource name.
    pub name: &'static str,
    /// Optional human-readable resource description.
    pub description: Option<&'static str>,
    /// Optional media type of the resource body.
    pub mime_type: Option<&'static str>,
}

/// Lightweight MCP resource provider trait.
pub trait McpResource: Send + Sync + 'static {
    /// Returns static metadata describing this resource.
    fn meta(&self) -> McpResourceMeta;

    /// Reads the current resource content using the request [`Ctx`].
    fn read(&self, ctx: Ctx) -> BoxFuture<'_, McpResult<McpContentBlock>>;
}

/// Static descriptor for one argument accepted by an [`McpPrompt`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct McpPromptArgument {
    /// Argument name.
    pub name: &'static str,
    /// Optional description of the argument.
    pub description: Option<&'static str>,
    /// Whether callers must supply this argument.
    pub required: bool,
}

/// Static metadata describing an MCP prompt template.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct McpPromptMeta {
    /// Unique prompt name.
    pub name: &'static str,
    /// Optional human-readable prompt description.
    pub description: Option<&'static str>,
    /// Static list of prompt arguments.
    pub arguments: &'static [McpPromptArgument],
}

/// One message rendered by an [`McpPrompt`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct McpPromptMessage {
    /// Conversation role (for example, `"user"` or `"assistant"`).
    pub role: String,
    /// Content block carried by this prompt message.
    pub content: McpContentBlock,
}

/// Lightweight MCP prompt provider trait.
pub trait McpPrompt: Send + Sync + 'static {
    /// Returns static metadata describing this prompt.
    fn meta(&self) -> McpPromptMeta;

    /// Renders prompt messages for the supplied JSON arguments.
    fn get(&self, ctx: Ctx, args: Value) -> BoxFuture<'_, McpResult<Vec<McpPromptMessage>>>;
}
