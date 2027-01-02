//! Pure-Rust JavaScript Object Notation Remote Procedure Call (JSON-RPC) 2.0 codec and incremental
//! framing adapters for the Agent Client Protocol (ACP).
//!
//! Shared JSON-RPC 2.0 message types, dialect rules, and stream framing live in
//! `foundation_jsonrpc`. This module adapts ACP framing, dialect, and error types to that crate
//! and parses ACP-specific `session/update` notifications.

use serde_json::Value;

pub use foundation_jsonrpc::{
    JsonRpcCodecError, JsonRpcDialect, JsonRpcError, JsonRpcFramingMode, JsonRpcId, JsonRpcMessage,
    JsonRpcNotification, JsonRpcRequest, JsonRpcResponse, JSONRPC_VERSION,
};

use super::config::{AcpFramingMode, AcpProtocolDialect};
use super::error::AcpError;

impl From<AcpFramingMode> for JsonRpcFramingMode {
    fn from(mode: AcpFramingMode) -> Self {
        match mode {
            AcpFramingMode::Ndjson => Self::Ndjson,
            AcpFramingMode::ContentLength => Self::ContentLength,
        }
    }
}

impl From<AcpProtocolDialect> for JsonRpcDialect {
    fn from(dialect: AcpProtocolDialect) -> Self {
        match dialect {
            AcpProtocolDialect::Acp => Self::Strict2_0,
            AcpProtocolDialect::CodexAppServer => Self::OptionalVersion,
        }
    }
}

impl From<JsonRpcCodecError> for AcpError {
    fn from(error: JsonRpcCodecError) -> Self {
        match error {
            JsonRpcCodecError::FrameTooLarge { actual, limit } => {
                Self::FrameTooLarge { actual, limit }
            }
            JsonRpcCodecError::FramingError { message } => Self::FramingError { message },
            JsonRpcCodecError::ProtocolViolation { message } => Self::ProtocolViolation { message },
            JsonRpcCodecError::BatchTooLarge { actual, limit } => Self::ProtocolViolation {
                message: format!("JSON-RPC batch size {actual} exceeds limit {limit}"),
            },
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
        foundation_jsonrpc::FrameEncoder::encode(framing.into(), message, max_frame_bytes)
            .map_err(AcpError::from)
    }
}

/// Incremental streaming frame decoder for JSON-RPC 2.0 over `stdio`.
///
/// Delegates wire buffering and parsing to [`foundation_jsonrpc::IncrementalFrameDecoder`]
/// and maps codec errors into [`AcpError`].
#[derive(Debug)]
pub struct IncrementalFrameDecoder {
    inner: foundation_jsonrpc::IncrementalFrameDecoder,
}

impl IncrementalFrameDecoder {
    /// Creates a decoder bounded by `max_frame_bytes` using the strict ACP dialect.
    #[must_use]
    pub fn new(framing: AcpFramingMode, max_frame_bytes: usize) -> Self {
        Self::new_with_dialect(framing, max_frame_bytes, AcpProtocolDialect::Acp)
    }

    /// Creates a decoder bounded by `max_frame_bytes` using the selected [`AcpProtocolDialect`].
    #[must_use]
    pub fn new_with_dialect(
        framing: AcpFramingMode,
        max_frame_bytes: usize,
        dialect: AcpProtocolDialect,
    ) -> Self {
        Self {
            inner: foundation_jsonrpc::IncrementalFrameDecoder::new_with_dialect(
                framing.into(),
                max_frame_bytes,
                dialect.into(),
            ),
        }
    }

    /// Feeds incoming wire bytes and extracts zero or more complete JSON-RPC 2.0 messages.
    ///
    /// # Errors
    ///
    /// Returns [`AcpError::FrameTooLarge`], [`AcpError::FramingError`], or
    /// [`AcpError::ProtocolViolation`].
    pub fn push_bytes(&mut self, chunk: &[u8]) -> Result<Vec<JsonRpcMessage>, AcpError> {
        self.inner.push_bytes(chunk).map_err(AcpError::from)
    }

    /// Returns the number of buffered trailing bytes awaiting frame completion.
    #[must_use]
    pub fn buffered_len(&self) -> usize {
        self.inner.buffered_len()
    }
}
