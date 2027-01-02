//! Model Context Protocol (MCP) service scope, tool registry, and JSON-RPC 2.0 dispatcher.

use std::collections::BTreeMap;
use std::sync::Arc;

use foundation_context::Ctx;
use foundation_errstacks::ErrorTrace;
use foundation_jsonrpc::{
    JsonRpcDialect, JsonRpcError, JsonRpcId, JsonRpcMessage, JsonRpcNotification, JsonRpcPayload,
    JsonRpcRequest, JsonRpcResponse,
};
use foundation_jsonschema::{Draft, ValidationOptions, Validator};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::config::McpScopeConfig;
use crate::error::{McpError, McpResult};
use crate::tool::{McpTool, McpToolOutput, McpToolSchema};

const JSONRPC_INVALID_REQUEST: i64 = -32600;
const JSONRPC_METHOD_NOT_FOUND: i64 = -32601;
const JSONRPC_INVALID_PARAMS: i64 = -32602;

/// Wire descriptor returned for each registered tool in `tools/list`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct McpToolDescriptor {
    /// Unique tool name.
    pub name: String,
    /// Human-readable description of the tool.
    pub description: String,
    /// JSON Schema describing expected tool arguments.
    #[serde(rename = "inputSchema")]
    pub input_schema: Value,
    /// Optional JSON Schema describing structured tool output.
    #[serde(rename = "outputSchema", skip_serializing_if = "Option::is_none")]
    pub output_schema: Option<Value>,
}

struct RegisteredTool {
    tool: Arc<dyn McpTool>,
    name: String,
    description: String,
    input_schema_value: Value,
    output_schema_value: Option<Value>,
    validator: Validator,
    output_validator: Option<Validator>,
}

/// In-memory registry and JSON-RPC 2.0 dispatcher for Model Context Protocol (MCP) tools.
#[derive(Clone)]
pub struct McpServiceScope {
    config: McpScopeConfig,
    tools: BTreeMap<String, Arc<RegisteredTool>>,
}

impl core::fmt::Debug for McpServiceScope {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("McpServiceScope")
            .field("config", &self.config)
            .field("tool_count", &self.tools.len())
            .finish()
    }
}

impl McpServiceScope {
    /// Creates an empty MCP service scope with the supplied configuration.
    #[must_use]
    pub fn new(config: McpScopeConfig) -> Self {
        Self {
            config,
            tools: BTreeMap::new(),
        }
    }

    /// Returns the configuration active for this scope.
    #[must_use]
    pub fn config(&self) -> &McpScopeConfig {
        &self.config
    }

    /// Registers an [`McpTool`], validating its input and optional output schemas
    /// and caching compiled [`Validator`] instances.
    ///
    /// # Errors
    ///
    /// Returns [`McpError::InvalidSchema`] when the tool name is empty or a schema is invalid,
    /// or [`McpError::DuplicateTool`] when a tool with the same name is already registered.
    pub fn register_tool(&mut self, tool: Arc<dyn McpTool>) -> McpResult<&mut Self> {
        let meta = tool.meta();
        let name = meta.name.into_owned();
        let version = meta.version.into_owned();
        let description = meta.description.into_owned();

        if name.trim().is_empty() {
            return Err(ErrorTrace::new(McpError::InvalidSchema {
                tool: name,
                message: String::from("tool name must not be empty"),
            }));
        }
        if self.tools.contains_key(&name) {
            return Err(ErrorTrace::new(McpError::DuplicateTool { name }));
        }

        let input_schema_value = match meta.input_schema {
            McpToolSchema::Static(schema) => {
                schema.validate_definition().map_err(|err| {
                    ErrorTrace::new(McpError::InvalidSchema {
                        tool: name.clone(),
                        message: err.to_string(),
                    })
                })?;
                schema.to_value_for_draft(Draft::Draft202012)
            }
            McpToolSchema::Dynamic(value) => value,
        };

        let output_schema_value = match meta.output_schema {
            Some(McpToolSchema::Static(schema)) => {
                schema.validate_definition().map_err(|err| {
                    ErrorTrace::new(McpError::InvalidSchema {
                        tool: name.clone(),
                        message: format!("invalid output schema: {err}"),
                    })
                })?;
                Some(schema.to_value_for_draft(Draft::Draft202012))
            }
            Some(McpToolSchema::Dynamic(value)) => Some(value),
            None => None,
        };

        let validator = ValidationOptions::new()
            .with_draft(Draft::Draft202012)
            .build(&input_schema_value)
            .map_err(|err| {
                ErrorTrace::new(McpError::InvalidSchema {
                    tool: name.clone(),
                    message: err.to_string(),
                })
            })?;

        let output_validator = if let Some(output_schema) = &output_schema_value {
            Some(
                ValidationOptions::new()
                    .with_draft(Draft::Draft202012)
                    .build(output_schema)
                    .map_err(|err| {
                        ErrorTrace::new(McpError::InvalidSchema {
                            tool: name.clone(),
                            message: format!("invalid output schema: {err}"),
                        })
                    })?,
            )
        } else {
            None
        };

        tracing::debug!(
            tool = name.as_str(),
            version = version.as_str(),
            "registered MCP tool in scope"
        );

        self.tools.insert(
            name.clone(),
            Arc::new(RegisteredTool {
                tool,
                name,
                description,
                input_schema_value,
                output_schema_value,
                validator,
                output_validator,
            }),
        );

        Ok(self)
    }

    /// Copies all registered tools from `other` into this scope.
    ///
    /// # Errors
    ///
    /// Returns [`McpError::DuplicateTool`] when `other` contains a tool name already registered
    /// in this scope.
    pub fn merge_from(&mut self, other: &Self) -> McpResult<&mut Self> {
        for name in other.tools.keys() {
            if self.tools.contains_key(name) {
                return Err(ErrorTrace::new(McpError::DuplicateTool {
                    name: name.clone(),
                }));
            }
        }
        for (name, entry) in &other.tools {
            self.tools.insert(name.clone(), Arc::clone(entry));
        }
        Ok(self)
    }

    /// Returns deterministic wire descriptors for all registered tools.
    #[must_use]
    pub fn list_tools(&self) -> Vec<McpToolDescriptor> {
        self.tools
            .values()
            .map(|entry| McpToolDescriptor {
                name: entry.name.clone(),
                description: entry.description.clone(),
                input_schema: entry.input_schema_value.clone(),
                output_schema: entry.output_schema_value.clone(),
            })
            .collect()
    }

    /// Handles one incoming JSON-RPC 2.0 single or batch payload.
    ///
    /// This method is an alias for [`Self::handle_jsonrpc`].
    ///
    /// # Errors
    ///
    /// Returns [`McpError::PayloadTooLarge`], [`McpError::Codec`], [`McpError::Protocol`],
    /// or [`McpError::Serialization`] when the wire payload cannot be processed.
    pub async fn handle_json_bytes(&self, ctx: Ctx, payload: &[u8]) -> McpResult<Option<Vec<u8>>> {
        self.handle_jsonrpc(ctx, payload).await
    }

    /// Handles one incoming JSON-RPC 2.0 single or batch payload.
    ///
    /// Returns `Ok(None)` when the payload contains only notifications.
    ///
    /// # Errors
    ///
    /// Returns [`McpError::PayloadTooLarge`], [`McpError::Codec`], [`McpError::Protocol`],
    /// or [`McpError::Serialization`] when the wire payload cannot be processed.
    pub async fn handle_jsonrpc(&self, ctx: Ctx, payload: &[u8]) -> McpResult<Option<Vec<u8>>> {
        if payload.len() > self.config.max_body_bytes {
            return Err(ErrorTrace::new(McpError::PayloadTooLarge {
                actual: payload.len(),
                limit: self.config.max_body_bytes,
            }));
        }

        let decoded = JsonRpcPayload::from_json_slice_payload(
            payload,
            JsonRpcDialect::Strict2_0,
            self.config.max_batch_size,
        )
        .map_err(|err| ErrorTrace::new(McpError::Codec(err)))?;

        match decoded {
            JsonRpcPayload::Single(message) => {
                let response = self.dispatch_message(ctx, message).await?;
                match response {
                    Some(resp) => {
                        let bytes = JsonRpcPayload::Single(JsonRpcMessage::Response(resp))
                            .to_json_vec_payload()
                            .map_err(|err| ErrorTrace::new(McpError::Codec(err)))?;
                        Ok(Some(bytes))
                    }
                    None => Ok(None),
                }
            }
            JsonRpcPayload::Batch(messages) => {
                let mut responses = Vec::new();
                for message in messages {
                    if let Some(resp) = self.dispatch_message(ctx.fork(), message).await? {
                        responses.push(JsonRpcMessage::Response(resp));
                    }
                }
                if responses.is_empty() {
                    Ok(None)
                } else {
                    let bytes = JsonRpcPayload::Batch(responses)
                        .to_json_vec_payload()
                        .map_err(|err| ErrorTrace::new(McpError::Codec(err)))?;
                    Ok(Some(bytes))
                }
            }
        }
    }

    async fn dispatch_message(
        &self,
        ctx: Ctx,
        message: JsonRpcMessage,
    ) -> McpResult<Option<JsonRpcResponse>> {
        match message {
            JsonRpcMessage::Request(request) => {
                Ok(Some(self.dispatch_request(ctx, request).await?))
            }
            JsonRpcMessage::Notification(notification) => {
                Self::dispatch_notification(&notification);
                Ok(None)
            }
            JsonRpcMessage::Response(_) => Err(ErrorTrace::new(McpError::Protocol {
                code: JSONRPC_INVALID_REQUEST,
                message: String::from("MCP server does not accept JSON-RPC response objects"),
            })),
        }
    }

    fn dispatch_notification(notification: &JsonRpcNotification) {
        tracing::debug!(
            method = notification.method.as_str(),
            "received MCP notification"
        );
    }

    async fn dispatch_request(
        &self,
        ctx: Ctx,
        request: JsonRpcRequest,
    ) -> McpResult<JsonRpcResponse> {
        let id = request.id;
        match request.method.as_str() {
            "initialize" => Ok(self.handle_initialize(id)),
            "ping" => Ok(JsonRpcResponse::ok(id, json!({}))),
            "tools/list" => self.handle_tools_list(id),
            "tools/call" => self.handle_tools_call(ctx, id, request.params).await,
            other => Ok(JsonRpcResponse::err(
                id,
                JsonRpcError::new(
                    JSONRPC_METHOD_NOT_FOUND,
                    format!("Method not found: {other}"),
                ),
            )),
        }
    }

    fn handle_initialize(&self, id: JsonRpcId) -> JsonRpcResponse {
        JsonRpcResponse::ok(
            id,
            json!({
                "protocolVersion": self.config.protocol_version,
                "capabilities": {
                    "tools": {
                        "listChanged": false
                    }
                },
                "serverInfo": {
                    "name": self.config.server_name,
                    "version": self.config.server_version
                }
            }),
        )
    }

    fn handle_tools_list(&self, id: JsonRpcId) -> McpResult<JsonRpcResponse> {
        let descriptors = self.list_tools();
        let value = serde_json::to_value(descriptors).map_err(|err| {
            ErrorTrace::new(McpError::Serialization {
                message: format!("failed to serialize tool descriptors: {err}"),
            })
        })?;
        Ok(JsonRpcResponse::ok(id, json!({ "tools": value })))
    }

    async fn handle_tools_call(
        &self,
        ctx: Ctx,
        id: JsonRpcId,
        params: Option<Value>,
    ) -> McpResult<JsonRpcResponse> {
        let (name, arguments) = match Self::parse_tool_call_params(params) {
            Ok(parsed) => parsed,
            Err(err) => return Ok(JsonRpcResponse::err(id, err)),
        };

        let Some(entry) = self.tools.get(&name) else {
            return Ok(JsonRpcResponse::err(
                id,
                JsonRpcError::new(JSONRPC_INVALID_PARAMS, format!("unknown tool: {name}")),
            ));
        };

        if let Err(err) = Self::validate_tool_arguments(&name, entry, &arguments) {
            return Ok(JsonRpcResponse::err(id, err));
        }

        tracing::debug!(tool = name.as_str(), "invoking MCP tool");

        let result = entry.tool.call(ctx, arguments).await;
        Self::encode_tool_call_result(id, &name, entry, result)
    }

    fn parse_tool_call_params(params: Option<Value>) -> Result<(String, Value), JsonRpcError> {
        let Some(Value::Object(mut obj)) = params else {
            return Err(JsonRpcError::new(
                JSONRPC_INVALID_PARAMS,
                "tools/call requires a JSON object params payload",
            ));
        };

        let Some(name) = obj.remove("name").and_then(|v| match v {
            Value::String(s) => Some(s),
            _ => None,
        }) else {
            return Err(JsonRpcError::new(
                JSONRPC_INVALID_PARAMS,
                "tools/call requires a string 'name' parameter",
            ));
        };

        let arguments = obj
            .remove("arguments")
            .unwrap_or_else(|| Value::Object(serde_json::Map::new()));

        Ok((name, arguments))
    }

    fn validate_tool_arguments(
        name: &str,
        entry: &RegisteredTool,
        arguments: &Value,
    ) -> Result<(), JsonRpcError> {
        let validation_errors: Vec<Value> = entry
            .validator
            .iter_errors(arguments)
            .map(|err| {
                if let Some(failure) = foundation_jsonschema::to_failure(&err) {
                    json!({
                        "instancePath": failure.instance_path.to_string(),
                        "schemaPath": failure.schema_path.to_string(),
                        "message": err.to_string(),
                    })
                } else {
                    json!({
                        "instancePath": "",
                        "schemaPath": "",
                        "message": err.to_string(),
                    })
                }
            })
            .collect();

        if validation_errors.is_empty() {
            Ok(())
        } else {
            Err(JsonRpcError::new(
                JSONRPC_INVALID_PARAMS,
                format!("invalid arguments for tool '{name}'"),
            )
            .with_data(json!({ "errors": validation_errors })))
        }
    }

    fn validate_tool_output(
        name: &str,
        entry: &RegisteredTool,
        output: &McpToolOutput,
    ) -> McpResult<()> {
        if output.is_error {
            return Ok(());
        }
        let (Some(output_validator), Some(structured)) =
            (&entry.output_validator, &output.structured_content)
        else {
            return Ok(());
        };
        let output_errors: Vec<String> = output_validator
            .iter_errors(structured)
            .map(|err| err.to_string())
            .collect();
        if output_errors.is_empty() {
            Ok(())
        } else {
            Err(ErrorTrace::new(McpError::InvalidOutput {
                tool: name.to_string(),
                message: output_errors.join("; "),
            }))
        }
    }

    fn encode_tool_call_result(
        id: JsonRpcId,
        name: &str,
        entry: &RegisteredTool,
        result: McpResult<McpToolOutput>,
    ) -> McpResult<JsonRpcResponse> {
        match result {
            Ok(output) => {
                Self::validate_tool_output(name, entry, &output)?;
                Self::serialize_tool_output(id, &output, "failed to serialize tool output")
            }
            Err(trace) => Self::encode_tool_call_error(id, &trace),
        }
    }

    fn encode_tool_call_error(
        id: JsonRpcId,
        trace: &ErrorTrace<McpError>,
    ) -> McpResult<JsonRpcResponse> {
        match trace.current_context() {
            McpError::Protocol { code, message } => Ok(JsonRpcResponse::err(
                id,
                JsonRpcError::new(*code, message.clone()),
            )),
            McpError::InvalidArguments { tool, message } => Ok(JsonRpcResponse::err(
                id,
                JsonRpcError::new(
                    JSONRPC_INVALID_PARAMS,
                    format!("invalid arguments for tool '{tool}': {message}"),
                ),
            )),
            _ => {
                let output = McpToolOutput::error(trace.to_string());
                Self::serialize_tool_output(id, &output, "failed to serialize tool error output")
            }
        }
    }

    fn serialize_tool_output(
        id: JsonRpcId,
        output: &McpToolOutput,
        error_prefix: &str,
    ) -> McpResult<JsonRpcResponse> {
        let encoded = serde_json::to_value(output).map_err(|err| {
            ErrorTrace::new(McpError::Serialization {
                message: format!("{error_prefix}: {err}"),
            })
        })?;
        Ok(JsonRpcResponse::ok(id, encoded))
    }
}
