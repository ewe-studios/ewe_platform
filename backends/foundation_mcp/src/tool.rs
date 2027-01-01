//! Core Model Context Protocol (MCP) tool traits, content blocks, and route dispatch hooks.

use core::future::Future;
use core::pin::Pin;
use std::borrow::Cow;
use std::sync::Arc;

use foundation_context::Ctx;
use foundation_jsonschema::ConstSchema;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::{Map, Value};

use crate::error::McpResult;

/// Boxed, `Send` future returned by asynchronous MCP handlers.
pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// Schema definition for a registered MCP tool, supporting compile-time and dynamic schemas.
#[derive(Debug, Clone, PartialEq)]
pub enum McpToolSchema {
    /// Compile-time constant JSON Schema definition.
    Static(&'static ConstSchema),
    /// Runtime dynamic JSON Schema value.
    Dynamic(Value),
}

/// Metadata describing a registered MCP tool.
#[derive(Debug, Clone, PartialEq)]
pub struct McpToolMeta {
    /// Unique tool name advertised in `tools/list` and invoked by `tools/call`.
    pub name: Cow<'static, str>,
    /// Semantic version string of the tool contract.
    pub version: Cow<'static, str>,
    /// Human-readable description of what the tool does.
    pub description: Cow<'static, str>,
    /// JSON Schema describing expected tool arguments.
    pub input_schema: McpToolSchema,
    /// Optional JSON Schema describing structured tool output.
    pub output_schema: Option<McpToolSchema>,
}

impl McpToolMeta {
    /// Creates zero-allocation metadata from static string slices and compile-time schemas.
    #[must_use]
    pub const fn new_static(
        name: &'static str,
        version: &'static str,
        description: &'static str,
        input_schema: &'static ConstSchema,
        output_schema: Option<&'static ConstSchema>,
    ) -> Self {
        Self {
            name: Cow::Borrowed(name),
            version: Cow::Borrowed(version),
            description: Cow::Borrowed(description),
            input_schema: McpToolSchema::Static(input_schema),
            output_schema: match output_schema {
                Some(schema) => Some(McpToolSchema::Static(schema)),
                None => None,
            },
        }
    }

    /// Creates owned metadata from runtime strings and dynamic JSON Schema values.
    #[must_use]
    pub fn new_dynamic(
        name: impl Into<String>,
        version: impl Into<String>,
        description: impl Into<String>,
        input_schema: Value,
        output_schema: Option<Value>,
    ) -> Self {
        Self {
            name: Cow::Owned(name.into()),
            version: Cow::Owned(version.into()),
            description: Cow::Owned(description.into()),
            input_schema: McpToolSchema::Dynamic(input_schema),
            output_schema: output_schema.map(McpToolSchema::Dynamic),
        }
    }
}

/// One typed content item returned inside [`McpToolOutput`] or resource/prompt responses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum McpContentBlock {
    /// Plain UTF-8 text content block.
    Text(String),
    /// Base64-encoded image content block.
    Image {
        /// Base64-encoded image payload.
        data: String,
        /// Media type of the image (for example, `"image/png"`).
        mime_type: String,
    },
    /// Base64-encoded audio content block.
    Audio {
        /// Base64-encoded audio payload.
        data: String,
        /// Media type of the audio (for example, `"audio/wav"`).
        mime_type: String,
    },
    /// Embedded resource content block.
    Resource {
        /// Uniform Resource Identifier (URI) identifying the resource.
        uri: String,
        /// Optional media type of the embedded resource.
        mime_type: Option<String>,
        /// Optional UTF-8 text body of the resource.
        text: Option<String>,
        /// Optional Base64-encoded binary body of the resource.
        blob: Option<String>,
    },
}

impl Serialize for McpContentBlock {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut obj = Map::new();
        match self {
            Self::Text(text) => {
                obj.insert(String::from("type"), Value::String(String::from("text")));
                obj.insert(String::from("text"), Value::String(text.clone()));
            }
            Self::Image { data, mime_type } => {
                obj.insert(String::from("type"), Value::String(String::from("image")));
                obj.insert(String::from("data"), Value::String(data.clone()));
                obj.insert(String::from("mimeType"), Value::String(mime_type.clone()));
            }
            Self::Audio { data, mime_type } => {
                obj.insert(String::from("type"), Value::String(String::from("audio")));
                obj.insert(String::from("data"), Value::String(data.clone()));
                obj.insert(String::from("mimeType"), Value::String(mime_type.clone()));
            }
            Self::Resource {
                uri,
                mime_type,
                text,
                blob,
            } => {
                obj.insert(
                    String::from("type"),
                    Value::String(String::from("resource")),
                );
                let mut res = Map::new();
                res.insert(String::from("uri"), Value::String(uri.clone()));
                if let Some(mime) = mime_type {
                    res.insert(String::from("mimeType"), Value::String(mime.clone()));
                }
                if let Some(body) = text {
                    res.insert(String::from("text"), Value::String(body.clone()));
                }
                if let Some(raw) = blob {
                    res.insert(String::from("blob"), Value::String(raw.clone()));
                }
                obj.insert(String::from("resource"), Value::Object(res));
            }
        }
        Value::Object(obj).serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for McpContentBlock {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = Value::deserialize(deserializer)?;
        let obj = value
            .as_object()
            .ok_or_else(|| serde::de::Error::custom("MCP content block must be a JSON object"))?;
        let kind = obj
            .get("type")
            .and_then(Value::as_str)
            .ok_or_else(|| serde::de::Error::missing_field("type"))?;

        match kind {
            "text" => {
                let text = obj
                    .get("text")
                    .and_then(Value::as_str)
                    .ok_or_else(|| serde::de::Error::missing_field("text"))?;
                Ok(Self::Text(String::from(text)))
            }
            "image" => {
                let data = obj
                    .get("data")
                    .and_then(Value::as_str)
                    .ok_or_else(|| serde::de::Error::missing_field("data"))?;
                let mime_type = obj
                    .get("mimeType")
                    .and_then(Value::as_str)
                    .ok_or_else(|| serde::de::Error::missing_field("mimeType"))?;
                Ok(Self::Image {
                    data: String::from(data),
                    mime_type: String::from(mime_type),
                })
            }
            "audio" => {
                let data = obj
                    .get("data")
                    .and_then(Value::as_str)
                    .ok_or_else(|| serde::de::Error::missing_field("data"))?;
                let mime_type = obj
                    .get("mimeType")
                    .and_then(Value::as_str)
                    .ok_or_else(|| serde::de::Error::missing_field("mimeType"))?;
                Ok(Self::Audio {
                    data: String::from(data),
                    mime_type: String::from(mime_type),
                })
            }
            "resource" => {
                let res = obj
                    .get("resource")
                    .and_then(Value::as_object)
                    .ok_or_else(|| serde::de::Error::missing_field("resource"))?;
                let uri = res
                    .get("uri")
                    .and_then(Value::as_str)
                    .ok_or_else(|| serde::de::Error::missing_field("uri"))?;
                let mime_type = res
                    .get("mimeType")
                    .and_then(Value::as_str)
                    .map(String::from);
                let text = res.get("text").and_then(Value::as_str).map(String::from);
                let blob = res.get("blob").and_then(Value::as_str).map(String::from);
                Ok(Self::Resource {
                    uri: String::from(uri),
                    mime_type,
                    text,
                    blob,
                })
            }
            other => Err(serde::de::Error::custom(format!(
                "unsupported MCP content block type '{other}'"
            ))),
        }
    }
}

/// Output payload returned by an [`McpTool::call`] invocation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct McpToolOutput {
    /// Ordered list of content blocks returned to the caller.
    pub content: Vec<McpContentBlock>,
    /// Optional structured JSON output matching `output_schema`.
    #[serde(rename = "structuredContent", skip_serializing_if = "Option::is_none")]
    pub structured_content: Option<Value>,
    /// Marks whether this output represents a tool execution error.
    #[serde(rename = "isError", default)]
    pub is_error: bool,
}

impl McpToolOutput {
    /// Creates a successful output containing one text block.
    #[must_use]
    pub fn text(message: impl Into<String>) -> Self {
        Self {
            content: vec![McpContentBlock::Text(message.into())],
            structured_content: None,
            is_error: false,
        }
    }

    /// Creates a tool execution error output (`isError: true`) containing one text block.
    #[must_use]
    pub fn error(message: impl Into<String>) -> Self {
        Self {
            content: vec![McpContentBlock::Text(message.into())],
            structured_content: None,
            is_error: true,
        }
    }

    /// Attaches structured JSON content to this tool output.
    #[must_use]
    pub fn with_structured(mut self, structured_content: Value) -> Self {
        self.structured_content = Some(structured_content);
        self
    }
}

/// Executable Model Context Protocol (MCP) tool contract.
pub trait McpTool: Send + Sync + 'static {
    /// Returns static metadata and schemas for this tool.
    fn meta(&self) -> McpToolMeta;

    /// Executes the tool with validated JSON arguments and the request [`Ctx`].
    fn call(&self, ctx: Ctx, args: Value) -> BoxFuture<'_, McpResult<McpToolOutput>>;
}

/// Host-injected bridge for invoking HTTP-route-backed MCP tools through [`Ctx`].
pub trait McpRouteInvoker: Send + Sync + 'static {
    /// Dispatches an MCP tool call targeting an HTTP route `(method, path)`.
    fn invoke_route<'a>(
        &'a self,
        ctx: Ctx,
        method: &'static str,
        path: &'static str,
        args: Value,
    ) -> BoxFuture<'a, McpResult<McpToolOutput>>;
}

/// Context entry wrapping an [`McpRouteInvoker`] for HTTP-route-backed MCP tools.
#[derive(Clone)]
pub struct McpRouteDispatcher {
    invoker: Arc<dyn McpRouteInvoker>,
}

impl McpRouteDispatcher {
    /// Wraps an [`McpRouteInvoker`] so callers can store it in [`Ctx`].
    #[must_use]
    pub fn new(invoker: Arc<dyn McpRouteInvoker>) -> Self {
        Self { invoker }
    }

    /// Forwards a route invocation to the underlying [`McpRouteInvoker`].
    pub fn invoke_route<'a>(
        &'a self,
        ctx: Ctx,
        method: &'static str,
        path: &'static str,
        args: Value,
    ) -> BoxFuture<'a, McpResult<McpToolOutput>> {
        self.invoker.invoke_route(ctx, method, path, args)
    }
}
