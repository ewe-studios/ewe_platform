//! Pure-Rust JavaScript Object Notation Remote Procedure Call (JSON-RPC) 2.0 codec and incremental framing for ACP.
//!
//! This module compiles on both native targets and WebAssembly (`wasm32`).

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::config::{AcpFramingMode, AcpProtocolDialect};
use super::error::AcpError;

/// JSON-RPC 2.0 protocol version token.
pub const JSONRPC_VERSION: &str = "2.0";

/// Identifier on a JSON-RPC 2.0 request or response.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(untagged)]
pub enum JsonRpcId {
    /// Numeric request identifier.
    Number(i64),
    /// String request identifier.
    String(String),
}

/// Outgoing or incoming JSON-RPC 2.0 request message.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct JsonRpcRequest {
    /// Must equal `"2.0"`.
    pub jsonrpc: String,
    /// Correlation identifier echoed in the response.
    pub id: JsonRpcId,
    /// Procedure name (for example `"initialize"`, `"session/new"`, `"session/prompt"`).
    pub method: String,
    /// Optional structured parameter object.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<Value>,
}

impl JsonRpcRequest {
    /// Creates a new JSON-RPC 2.0 request with optional parameters.
    #[must_use]
    pub fn new(id: JsonRpcId, method: impl Into<String>, params: Option<Value>) -> Self {
        Self {
            jsonrpc: String::from(JSONRPC_VERSION),
            id,
            method: method.into(),
            params,
        }
    }
}

/// Outgoing or incoming JSON-RPC 2.0 notification (no `id` field).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct JsonRpcNotification {
    /// Must equal `"2.0"`.
    pub jsonrpc: String,
    /// Event method name (for example `"session/update"`, `"session/cancel"`).
    pub method: String,
    /// Optional structured parameter object.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<Value>,
}

impl JsonRpcNotification {
    /// Creates a new JSON-RPC 2.0 notification with optional parameters.
    #[must_use]
    pub fn new(method: impl Into<String>, params: Option<Value>) -> Self {
        Self {
            jsonrpc: String::from(JSONRPC_VERSION),
            method: method.into(),
            params,
        }
    }
}

/// Error payload carried inside a JSON-RPC 2.0 error response.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct JsonRpcError {
    /// Numeric JSON-RPC 2.0 error code.
    pub code: i64,
    /// Human-readable error summary.
    pub message: String,
    /// Optional structured error details.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<Value>,
}

/// Incoming JSON-RPC 2.0 response message.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct JsonRpcResponse {
    /// Must equal `"2.0"`.
    pub jsonrpc: String,
    /// Correlation identifier matching the originating request.
    pub id: JsonRpcId,
    /// Successful result payload when `error` is `None`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<Value>,
    /// Failure payload when `result` is `None`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<JsonRpcError>,
}

/// Unified decoded JSON-RPC 2.0 message envelope.
#[derive(Debug, Clone, PartialEq)]
pub enum JsonRpcMessage {
    /// Request expecting a response.
    Request(JsonRpcRequest),
    /// Response matching a previous request.
    Response(JsonRpcResponse),
    /// One-way notification carrying streaming updates or cancellation.
    Notification(JsonRpcNotification),
}

impl JsonRpcMessage {
    /// Serializes this message into compact JSON bytes.
    ///
    /// # Errors
    ///
    /// Returns [`AcpError::FramingError`] if JSON serialization fails.
    pub fn to_json_bytes(&self) -> Result<Vec<u8>, AcpError> {
        let encoded = match self {
            Self::Request(req) => serde_json::to_vec(req),
            Self::Response(resp) => serde_json::to_vec(resp),
            Self::Notification(note) => serde_json::to_vec(note),
        };
        encoded.map_err(|error| AcpError::FramingError {
            message: format!("failed to serialize JSON-RPC message: {error}"),
        })
    }

    /// Parses one JSON-RPC 2.0 message from UTF-8 JSON bytes using strict ACP dialect rules.
    ///
    /// # Errors
    ///
    /// Returns [`AcpError::FramingError`] or [`AcpError::ProtocolViolation`] when invalid.
    pub fn from_json_slice(bytes: &[u8]) -> Result<Self, AcpError> {
        Self::from_json_slice_with_dialect(bytes, AcpProtocolDialect::Acp)
    }

    /// Parses one JSON-RPC message from UTF-8 JSON bytes using the selected [`AcpProtocolDialect`].
    ///
    /// Under [`AcpProtocolDialect::CodexAppServer`], incoming JSON objects that omit `"jsonrpc"`
    /// default to `"2.0"`, while any explicit non-`"2.0"` version is rejected.
    ///
    /// # Errors
    ///
    /// Returns [`AcpError::FramingError`] or [`AcpError::ProtocolViolation`] when invalid.
    pub fn from_json_slice_with_dialect(
        bytes: &[u8],
        dialect: AcpProtocolDialect,
    ) -> Result<Self, AcpError> {
        let mut value: Value =
            serde_json::from_slice(bytes).map_err(|error| AcpError::FramingError {
                message: format!("invalid JSON-RPC payload: {error}"),
            })?;
        let Some(obj) = value.as_object_mut() else {
            return Err(AcpError::ProtocolViolation {
                message: String::from("JSON-RPC payload must be a JSON object"),
            });
        };
        if obj.contains_key("jsonrpc") {
            let version = obj.get("jsonrpc").and_then(Value::as_str);
            if version != Some(JSONRPC_VERSION) {
                return Err(AcpError::ProtocolViolation {
                    message: format!("unsupported jsonrpc version: {version:?}"),
                });
            }
        } else {
            match dialect {
                AcpProtocolDialect::CodexAppServer => {
                    obj.insert(
                        String::from("jsonrpc"),
                        Value::String(String::from(JSONRPC_VERSION)),
                    );
                }
                AcpProtocolDialect::Acp => {
                    return Err(AcpError::ProtocolViolation {
                        message: String::from("unsupported jsonrpc version: None"),
                    });
                }
            }
        }
        let has_id = obj.contains_key("id");
        let has_method = obj.contains_key("method");
        let has_result_or_error = obj.contains_key("result") || obj.contains_key("error");

        if has_method && has_id {
            let req: JsonRpcRequest =
                serde_json::from_value(value).map_err(|error| AcpError::ProtocolViolation {
                    message: format!("invalid JSON-RPC request: {error}"),
                })?;
            Ok(Self::Request(req))
        } else if has_method {
            let note: JsonRpcNotification =
                serde_json::from_value(value).map_err(|error| AcpError::ProtocolViolation {
                    message: format!("invalid JSON-RPC notification: {error}"),
                })?;
            Ok(Self::Notification(note))
        } else if has_id && has_result_or_error {
            let resp: JsonRpcResponse =
                serde_json::from_value(value).map_err(|error| AcpError::ProtocolViolation {
                    message: format!("invalid JSON-RPC response: {error}"),
                })?;
            Ok(Self::Response(resp))
        } else {
            Err(AcpError::ProtocolViolation {
                message: String::from(
                    "JSON-RPC object matches neither request, response, nor notification",
                ),
            })
        }
    }
}

/// Typed incremental update parsed from an ACP `session/update` notification.
#[derive(Debug, Clone, PartialEq)]
pub enum AcpSessionUpdate {
    /// Incremental assistant text chunk.
    TextDelta {
        /// Owning ACP session identifier.
        session_id: String,
        /// Incremental text delta.
        text: String,
    },
    /// Incremental assistant reasoning chunk.
    ThoughtDelta {
        /// Owning ACP session identifier.
        session_id: String,
        /// Incremental thought delta.
        text: String,
    },
    /// Tool call event emitted by the harness.
    ToolCall {
        /// Owning ACP session identifier.
        session_id: String,
        /// Correlation identifier of the tool call.
        id: String,
        /// Tool name.
        name: String,
        /// Optional JSON arguments object.
        arguments: Option<Value>,
    },
    /// Token usage update emitted by the harness.
    Usage {
        /// Owning ACP session identifier.
        session_id: String,
        /// Input token count.
        input_tokens: u64,
        /// Output token count.
        output_tokens: u64,
        /// Total token count.
        total_tokens: u64,
    },
    /// Terminal completion update for the active prompt turn.
    Completed {
        /// Owning ACP session identifier.
        session_id: String,
        /// Stop reason string (for example `"end_turn"` or `"stop"`).
        stop_reason: String,
    },
    /// Structured error update reported over `session/update`.
    Error {
        /// Owning ACP session identifier.
        session_id: String,
        /// Error code.
        code: i64,
        /// Error description.
        message: String,
    },
    /// Informational session metadata update emitted by the harness.
    Metadata {
        /// Owning ACP session identifier.
        session_id: String,
        /// Update kind string reported by the harness.
        kind: String,
        /// Raw JSON update object for debug inspection.
        payload: Value,
    },
}

impl AcpSessionUpdate {
    /// Parses an [`AcpSessionUpdate`] from a `session/update` JSON-RPC 2.0 notification.
    ///
    /// # Errors
    ///
    /// Returns [`AcpError::ProtocolViolation`] when required fields are missing or invalid.
    pub fn from_notification(notification: &JsonRpcNotification) -> Result<Self, AcpError> {
        if notification.method != "session/update" {
            return Err(AcpError::ProtocolViolation {
                message: format!(
                    "expected session/update notification, got '{}'",
                    notification.method
                ),
            });
        }
        let Some(params) = notification.params.as_ref().and_then(Value::as_object) else {
            return Err(AcpError::ProtocolViolation {
                message: String::from("session/update requires a JSON object params payload"),
            });
        };
        let session_id = params
            .get("sessionId")
            .or_else(|| params.get("session_id"))
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();

        // Support both flat (`kind`/`type`) and nested (`update: { sessionUpdate, ... }`) shapes.
        let update_obj = params
            .get("update")
            .and_then(Value::as_object)
            .unwrap_or(params);
        let kind = update_obj
            .get("kind")
            .or_else(|| update_obj.get("type"))
            .or_else(|| update_obj.get("sessionUpdate"))
            .and_then(Value::as_str)
            .ok_or_else(|| AcpError::ProtocolViolation {
                message: String::from("session/update missing update kind field"),
            })?;

        match kind {
            "text_delta" | "agent_message_chunk" => {
                let text = update_obj
                    .get("text")
                    .or_else(|| {
                        update_obj
                            .get("content")
                            .and_then(|c| c.get("text").or(Some(c)))
                    })
                    .and_then(Value::as_str)
                    .ok_or_else(|| AcpError::ProtocolViolation {
                        message: String::from("text_delta update missing string text field"),
                    })?;
                Ok(Self::TextDelta {
                    session_id,
                    text: text.to_string(),
                })
            }
            "agent_thought_chunk" | "thought_delta" => {
                let text = update_obj
                    .get("text")
                    .or_else(|| {
                        update_obj
                            .get("content")
                            .and_then(|c| c.get("text").or(Some(c)))
                    })
                    .and_then(Value::as_str)
                    .ok_or_else(|| AcpError::ProtocolViolation {
                        message: String::from("thought_delta update missing string text field"),
                    })?;
                Ok(Self::ThoughtDelta {
                    session_id,
                    text: text.to_string(),
                })
            }
            "tool_call" | "tool_call_update" => {
                let id = update_obj
                    .get("id")
                    .or_else(|| update_obj.get("toolCallId"))
                    .and_then(Value::as_str)
                    .unwrap_or("tool_call")
                    .to_string();
                let name = update_obj
                    .get("name")
                    .or_else(|| update_obj.get("title"))
                    .and_then(Value::as_str)
                    .ok_or_else(|| AcpError::ProtocolViolation {
                        message: String::from("tool_call update missing tool name"),
                    })?
                    .to_string();
                let arguments = update_obj
                    .get("arguments")
                    .or_else(|| update_obj.get("rawInput"))
                    .cloned();
                Ok(Self::ToolCall {
                    session_id,
                    id,
                    name,
                    arguments,
                })
            }
            "usage" | "usage_update" => {
                let turn_usage = update_obj
                    .get("_meta")
                    .and_then(|meta| meta.get("antigravity"))
                    .and_then(|ag| ag.get("turnUsage"))
                    .and_then(Value::as_object);

                let (input_tokens, output_tokens, total_tokens) = if let Some(tu) = turn_usage {
                    let input = tu
                        .get("inputTokens")
                        .or_else(|| tu.get("input_tokens"))
                        .and_then(Value::as_u64)
                        .unwrap_or(0);
                    let output = tu
                        .get("outputTokens")
                        .or_else(|| tu.get("output_tokens"))
                        .and_then(Value::as_u64)
                        .unwrap_or(0);
                    let total = tu
                        .get("totalTokens")
                        .or_else(|| tu.get("total_tokens"))
                        .and_then(Value::as_u64)
                        .unwrap_or_else(|| input.saturating_add(output));
                    (input, output, total)
                } else {
                    let raw_input = update_obj
                        .get("input_tokens")
                        .or_else(|| update_obj.get("inputTokens"))
                        .and_then(Value::as_u64);
                    let raw_output = update_obj
                        .get("output_tokens")
                        .or_else(|| update_obj.get("outputTokens"))
                        .and_then(Value::as_u64);
                    let raw_total = update_obj
                        .get("total_tokens")
                        .or_else(|| update_obj.get("totalTokens"))
                        .and_then(Value::as_u64);

                    if raw_input.is_none() && raw_output.is_none() && raw_total.is_none() {
                        let used = update_obj.get("used").and_then(Value::as_u64).unwrap_or(0);
                        (0, 0, used)
                    } else {
                        let input = raw_input.unwrap_or(0);
                        let output = raw_output.unwrap_or(0);
                        let total = raw_total.unwrap_or_else(|| input.saturating_add(output));
                        (input, output, total)
                    }
                };
                Ok(Self::Usage {
                    session_id,
                    input_tokens,
                    output_tokens,
                    total_tokens,
                })
            }
            "completed" | "done" => {
                let stop_reason = update_obj
                    .get("stop_reason")
                    .or_else(|| update_obj.get("stopReason"))
                    .and_then(Value::as_str)
                    .unwrap_or("stop")
                    .to_string();
                Ok(Self::Completed {
                    session_id,
                    stop_reason,
                })
            }
            "error" => {
                let code = update_obj
                    .get("code")
                    .and_then(Value::as_i64)
                    .unwrap_or(-32000);
                let message = update_obj
                    .get("message")
                    .and_then(Value::as_str)
                    .unwrap_or("ACP session error")
                    .to_string();
                Ok(Self::Error {
                    session_id,
                    code,
                    message,
                })
            }
            "available_commands_update"
            | "session_info_update"
            | "config_option_update"
            | "current_mode_update"
            | "plan"
            | "user_message_chunk" => Ok(Self::Metadata {
                session_id,
                kind: kind.to_string(),
                payload: Value::Object(update_obj.clone()),
            }),
            other => Err(AcpError::ProtocolViolation {
                message: format!("unknown session/update kind: '{other}'"),
            }),
        }
    }
}

/// Encodes JSON-RPC 2.0 messages using the selected [`AcpFramingMode`].
pub struct FrameEncoder;

impl FrameEncoder {
    /// Serializes and frames `message`, rejecting payloads above `max_frame_bytes`.
    ///
    /// # Errors
    ///
    /// Returns [`AcpError::FrameTooLarge`] or [`AcpError::FramingError`].
    pub fn encode(
        framing: AcpFramingMode,
        message: &JsonRpcMessage,
        max_frame_bytes: usize,
    ) -> Result<Vec<u8>, AcpError> {
        let payload = message.to_json_bytes()?;
        if payload.len() > max_frame_bytes {
            return Err(AcpError::FrameTooLarge {
                actual: payload.len(),
                limit: max_frame_bytes,
            });
        }
        match framing {
            AcpFramingMode::Ndjson => {
                let mut framed = Vec::with_capacity(payload.len() + 1);
                framed.extend_from_slice(&payload);
                framed.push(b'\n');
                Ok(framed)
            }
            AcpFramingMode::ContentLength => {
                let header = format!("Content-Length: {}\r\n\r\n", payload.len());
                let mut framed = Vec::with_capacity(header.len() + payload.len());
                framed.extend_from_slice(header.as_bytes());
                framed.extend_from_slice(&payload);
                Ok(framed)
            }
        }
    }
}

/// Incremental streaming frame decoder for JSON-RPC 2.0 over `stdio`.
///
/// Handles arbitrary chunk boundaries and rejects oversized lines or headers immediately.
#[derive(Debug)]
pub struct IncrementalFrameDecoder {
    framing: AcpFramingMode,
    max_frame_bytes: usize,
    dialect: AcpProtocolDialect,
    buffer: Vec<u8>,
    expected_content_length: Option<usize>,
}

impl IncrementalFrameDecoder {
    /// Creates a new decoder bounded by `max_frame_bytes` using the strict ACP dialect.
    #[must_use]
    pub fn new(framing: AcpFramingMode, max_frame_bytes: usize) -> Self {
        Self::new_with_dialect(framing, max_frame_bytes, AcpProtocolDialect::Acp)
    }

    /// Creates a new decoder bounded by `max_frame_bytes` using the selected [`AcpProtocolDialect`].
    #[must_use]
    pub fn new_with_dialect(
        framing: AcpFramingMode,
        max_frame_bytes: usize,
        dialect: AcpProtocolDialect,
    ) -> Self {
        Self {
            framing,
            max_frame_bytes,
            dialect,
            buffer: Vec::new(),
            expected_content_length: None,
        }
    }

    /// Feeds incoming wire bytes and extracts zero or more complete JSON-RPC 2.0 messages.
    ///
    /// # Errors
    ///
    /// Returns [`AcpError::FrameTooLarge`], [`AcpError::FramingError`], or
    /// [`AcpError::ProtocolViolation`].
    pub fn push_bytes(&mut self, chunk: &[u8]) -> Result<Vec<JsonRpcMessage>, AcpError> {
        if chunk.is_empty() {
            return Ok(Vec::new());
        }
        self.buffer.extend_from_slice(chunk);
        match self.framing {
            AcpFramingMode::Ndjson => self.drain_ndjson(),
            AcpFramingMode::ContentLength => self.drain_content_length(),
        }
    }

    /// Returns the number of buffered trailing bytes awaiting frame completion.
    #[must_use]
    pub fn buffered_len(&self) -> usize {
        self.buffer.len()
    }

    fn drain_ndjson(&mut self) -> Result<Vec<JsonRpcMessage>, AcpError> {
        let mut messages = Vec::new();
        loop {
            if let Some(newline_pos) = self.buffer.iter().position(|&b| b == b'\n') {
                let mut line_end = newline_pos;
                if line_end > 0 && self.buffer[line_end - 1] == b'\r' {
                    line_end -= 1;
                }
                if line_end > self.max_frame_bytes {
                    self.buffer.clear();
                    return Err(AcpError::FrameTooLarge {
                        actual: line_end,
                        limit: self.max_frame_bytes,
                    });
                }
                let line = self.buffer[..line_end].to_vec();
                self.buffer.drain(..=newline_pos);
                let trimmed = trim_ascii_bytes(&line);
                if trimmed.is_empty() {
                    continue;
                }
                messages.push(JsonRpcMessage::from_json_slice_with_dialect(
                    trimmed,
                    self.dialect,
                )?);
            } else {
                if self.buffer.len() > self.max_frame_bytes {
                    let actual = self.buffer.len();
                    self.buffer.clear();
                    return Err(AcpError::FrameTooLarge {
                        actual,
                        limit: self.max_frame_bytes,
                    });
                }
                break;
            }
        }
        Ok(messages)
    }

    fn drain_content_length(&mut self) -> Result<Vec<JsonRpcMessage>, AcpError> {
        let mut messages = Vec::new();
        loop {
            if let Some(body_len) = self.expected_content_length {
                if self.buffer.len() < body_len {
                    break;
                }
                let body = self.buffer[..body_len].to_vec();
                self.buffer.drain(..body_len);
                self.expected_content_length = None;
                messages.push(JsonRpcMessage::from_json_slice_with_dialect(
                    &body,
                    self.dialect,
                )?);
                continue;
            }

            let Some(header_end) = find_header_terminator(&self.buffer) else {
                if self.buffer.len() > self.max_frame_bytes {
                    let actual = self.buffer.len();
                    self.buffer.clear();
                    return Err(AcpError::FrameTooLarge {
                        actual,
                        limit: self.max_frame_bytes,
                    });
                }
                break;
            };

            let header_bytes = &self.buffer[..header_end];
            let header_str =
                std::str::from_utf8(header_bytes).map_err(|error| AcpError::FramingError {
                    message: format!("non-UTF-8 Content-Length header: {error}"),
                })?;
            let length = parse_content_length(header_str)?;
            if length > self.max_frame_bytes {
                self.buffer.clear();
                return Err(AcpError::FrameTooLarge {
                    actual: length,
                    limit: self.max_frame_bytes,
                });
            }
            self.buffer.drain(..header_end + 4);
            self.expected_content_length = Some(length);
        }
        Ok(messages)
    }
}

fn trim_ascii_bytes(bytes: &[u8]) -> &[u8] {
    let start = bytes
        .iter()
        .position(|b| !b.is_ascii_whitespace())
        .unwrap_or(bytes.len());
    let end = bytes
        .iter()
        .rposition(|b| !b.is_ascii_whitespace())
        .map_or(start, |idx| idx + 1);
    &bytes[start..end]
}

fn find_header_terminator(buffer: &[u8]) -> Option<usize> {
    buffer.windows(4).position(|window| window == b"\r\n\r\n")
}

fn parse_content_length(headers: &str) -> Result<usize, AcpError> {
    for line in headers.split("\r\n") {
        let Some((name, value)) = line.split_once(':') else {
            continue;
        };
        if name.trim().eq_ignore_ascii_case("content-length") {
            let trimmed = value.trim();
            return trimmed
                .parse::<usize>()
                .map_err(|error| AcpError::FramingError {
                    message: format!("invalid Content-Length value '{trimmed}': {error}"),
                });
        }
    }
    Err(AcpError::FramingError {
        message: String::from("missing Content-Length header"),
    })
}
