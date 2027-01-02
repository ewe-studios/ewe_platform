//! JavaScript Object Notation Remote Procedure Call (JSON-RPC) 2.0 message types and dialect decoding.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::JsonRpcCodecError;

/// Canonical JSON-RPC 2.0 protocol version token.
pub const JSONRPC_VERSION: &str = "2.0";

/// Wire dialect that controls how the decoder checks the `"jsonrpc"` version field.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum JsonRpcDialect {
    /// Standard JSON-RPC 2.0 mode. Every message must contain `"jsonrpc": "2.0"`.
    #[default]
    Strict2_0,
    /// Lenient mode. An omitted `"jsonrpc"` field defaults to `"2.0"`. Any explicit non-`"2.0"` value fails.
    OptionalVersion,
}

/// Correlation identifier on a JSON-RPC 2.0 request or response.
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
    /// Protocol version token. Must equal `"2.0"`.
    pub jsonrpc: String,
    /// Correlation identifier echoed in the response.
    pub id: JsonRpcId,
    /// Procedure name.
    pub method: String,
    /// Optional structured parameter payload.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub params: Option<Value>,
}

impl JsonRpcRequest {
    /// Creates a JSON-RPC 2.0 request with optional parameters.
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

/// Outgoing or incoming JSON-RPC 2.0 notification without an `id` field.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct JsonRpcNotification {
    /// Protocol version token. Must equal `"2.0"`.
    pub jsonrpc: String,
    /// Event method name.
    pub method: String,
    /// Optional structured parameter payload.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub params: Option<Value>,
}

impl JsonRpcNotification {
    /// Creates a JSON-RPC 2.0 notification with optional parameters.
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data: Option<Value>,
}

impl JsonRpcError {
    /// Creates a JSON-RPC 2.0 error payload without extra data.
    #[must_use]
    pub fn new(code: i64, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            data: None,
        }
    }

    /// Attaches structured detail data to this error payload.
    #[must_use]
    pub fn with_data(mut self, data: Value) -> Self {
        self.data = Some(data);
        self
    }
}

/// Incoming or outgoing JSON-RPC 2.0 response message.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct JsonRpcResponse {
    /// Protocol version token. Must equal `"2.0"`.
    pub jsonrpc: String,
    /// Correlation identifier matching the originating request.
    pub id: JsonRpcId,
    /// Successful result payload when `error` is `None`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result: Option<Value>,
    /// Failure payload when `result` is `None`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<JsonRpcError>,
}

impl JsonRpcResponse {
    /// Creates a successful JSON-RPC 2.0 response.
    #[must_use]
    pub fn ok(id: JsonRpcId, result: Value) -> Self {
        Self {
            jsonrpc: String::from(JSONRPC_VERSION),
            id,
            result: Some(result),
            error: None,
        }
    }

    /// Creates a failed JSON-RPC 2.0 response.
    #[must_use]
    pub fn err(id: JsonRpcId, error: JsonRpcError) -> Self {
        Self {
            jsonrpc: String::from(JSONRPC_VERSION),
            id,
            result: None,
            error: Some(error),
        }
    }
}

/// Unified decoded JSON-RPC 2.0 message envelope.
#[derive(Debug, Clone, PartialEq)]
pub enum JsonRpcMessage {
    /// Request that expects a response.
    Request(JsonRpcRequest),
    /// Response that matches an earlier request.
    Response(JsonRpcResponse),
    /// One-way notification without an identifier.
    Notification(JsonRpcNotification),
}

/// Ordered collection of JSON-RPC 2.0 messages carried in one batch array.
pub type JsonRpcBatch = Vec<JsonRpcMessage>;

/// Top-level JSON-RPC 2.0 wire payload: either one message or a non-empty batch array.
#[derive(Debug, Clone, PartialEq)]
pub enum JsonRpcPayload {
    /// Single JSON-RPC 2.0 message object.
    Single(JsonRpcMessage),
    /// Non-empty JSON-RPC 2.0 batch array.
    Batch(JsonRpcBatch),
}

impl JsonRpcPayload {
    /// Parses a single JSON-RPC message or a non-empty batch array from UTF-8 JSON bytes.
    ///
    /// Rejects empty arrays `[]` per JSON-RPC 2.0 and rejects batches larger than
    /// `max_batch_size`.
    ///
    /// # Errors
    ///
    /// Returns [`JsonRpcCodecError::FramingError`], [`JsonRpcCodecError::ProtocolViolation`],
    /// or [`JsonRpcCodecError::BatchTooLarge`] when the payload is invalid.
    pub fn from_json_slice_payload(
        bytes: &[u8],
        dialect: JsonRpcDialect,
        max_batch_size: usize,
    ) -> Result<Self, JsonRpcCodecError> {
        let value: Value =
            serde_json::from_slice(bytes).map_err(|error| JsonRpcCodecError::FramingError {
                message: format!("invalid JSON-RPC payload: {error}"),
            })?;

        match value {
            Value::Object(_) => Ok(Self::Single(
                JsonRpcMessage::from_json_value_with_dialect(value, dialect)?,
            )),
            Value::Array(items) => {
                if items.is_empty() {
                    return Err(JsonRpcCodecError::ProtocolViolation {
                        message: String::from("JSON-RPC batch array must not be empty"),
                    });
                }
                if items.len() > max_batch_size {
                    return Err(JsonRpcCodecError::BatchTooLarge {
                        actual: items.len(),
                        limit: max_batch_size,
                    });
                }
                let mut messages = Vec::with_capacity(items.len());
                for item in items {
                    messages.push(JsonRpcMessage::from_json_value_with_dialect(item, dialect)?);
                }
                Ok(Self::Batch(messages))
            }
            _ => Err(JsonRpcCodecError::ProtocolViolation {
                message: String::from(
                    "JSON-RPC payload must be a JSON object or non-empty JSON array",
                ),
            }),
        }
    }

    /// Serializes this payload into compact UTF-8 JSON bytes.
    ///
    /// Rejects empty batch payloads per JSON-RPC 2.0.
    ///
    /// # Errors
    ///
    /// Returns [`JsonRpcCodecError::ProtocolViolation`] for an empty batch or
    /// [`JsonRpcCodecError::FramingError`] when JSON serialization fails.
    pub fn to_json_vec_payload(&self) -> Result<Vec<u8>, JsonRpcCodecError> {
        match self {
            Self::Single(message) => message.to_json_bytes(),
            Self::Batch(messages) => {
                if messages.is_empty() {
                    return Err(JsonRpcCodecError::ProtocolViolation {
                        message: String::from("JSON-RPC batch array must not be empty"),
                    });
                }
                let mut values = Vec::with_capacity(messages.len());
                for message in messages {
                    values.push(message.to_json_value()?);
                }
                serde_json::to_vec(&values).map_err(|error| JsonRpcCodecError::FramingError {
                    message: format!("failed to serialize JSON-RPC batch: {error}"),
                })
            }
        }
    }
}

/// Parses a single JSON-RPC message or a non-empty batch array from UTF-8 JSON bytes.
///
/// # Errors
///
/// Returns [`JsonRpcCodecError::FramingError`], [`JsonRpcCodecError::ProtocolViolation`],
/// or [`JsonRpcCodecError::BatchTooLarge`] when the payload is invalid.
pub fn from_json_slice_payload(
    bytes: &[u8],
    dialect: JsonRpcDialect,
    max_batch_size: usize,
) -> Result<JsonRpcPayload, JsonRpcCodecError> {
    JsonRpcPayload::from_json_slice_payload(bytes, dialect, max_batch_size)
}

/// Serializes a [`JsonRpcPayload`] into compact UTF-8 JSON bytes.
///
/// # Errors
///
/// Returns [`JsonRpcCodecError::ProtocolViolation`] for an empty batch or
/// [`JsonRpcCodecError::FramingError`] when JSON serialization fails.
pub fn to_json_vec_payload(payload: &JsonRpcPayload) -> Result<Vec<u8>, JsonRpcCodecError> {
    payload.to_json_vec_payload()
}

impl JsonRpcMessage {
    /// Serializes this message into a [`serde_json::Value`].
    ///
    /// # Errors
    ///
    /// Returns [`JsonRpcCodecError::FramingError`] when JSON serialization fails.
    pub fn to_json_value(&self) -> Result<Value, JsonRpcCodecError> {
        let encoded = match self {
            Self::Request(req) => serde_json::to_value(req),
            Self::Response(resp) => serde_json::to_value(resp),
            Self::Notification(note) => serde_json::to_value(note),
        };
        encoded.map_err(|error| JsonRpcCodecError::FramingError {
            message: format!("failed to serialize JSON-RPC message: {error}"),
        })
    }

    /// Serializes this message into compact UTF-8 JSON bytes.
    ///
    /// # Errors
    ///
    /// Returns [`JsonRpcCodecError::FramingError`] when JSON serialization fails.
    pub fn to_json_bytes(&self) -> Result<Vec<u8>, JsonRpcCodecError> {
        let encoded = match self {
            Self::Request(req) => serde_json::to_vec(req),
            Self::Response(resp) => serde_json::to_vec(resp),
            Self::Notification(note) => serde_json::to_vec(note),
        };
        encoded.map_err(|error| JsonRpcCodecError::FramingError {
            message: format!("failed to serialize JSON-RPC message: {error}"),
        })
    }

    /// Parses one JSON-RPC 2.0 message from UTF-8 JSON bytes using [`JsonRpcDialect::Strict2_0`].
    ///
    /// # Errors
    ///
    /// Returns [`JsonRpcCodecError::FramingError`] or [`JsonRpcCodecError::ProtocolViolation`]
    /// when the payload is invalid.
    pub fn from_json_slice(bytes: &[u8]) -> Result<Self, JsonRpcCodecError> {
        Self::from_json_slice_with_dialect(bytes, JsonRpcDialect::Strict2_0)
    }

    /// Parses one JSON-RPC message from UTF-8 JSON bytes using `dialect`.
    ///
    /// Under [`JsonRpcDialect::OptionalVersion`], incoming objects that omit `"jsonrpc"`
    /// default to `"2.0"`. Any explicit non-`"2.0"` version fails in every dialect.
    ///
    /// # Errors
    ///
    /// Returns [`JsonRpcCodecError::FramingError`] or [`JsonRpcCodecError::ProtocolViolation`]
    /// when the payload is invalid.
    pub fn from_json_slice_with_dialect(
        bytes: &[u8],
        dialect: JsonRpcDialect,
    ) -> Result<Self, JsonRpcCodecError> {
        let value: Value =
            serde_json::from_slice(bytes).map_err(|error| JsonRpcCodecError::FramingError {
                message: format!("invalid JSON-RPC payload: {error}"),
            })?;
        Self::from_json_value_with_dialect(value, dialect)
    }

    /// Parses one JSON-RPC message from an already-decoded [`serde_json::Value`] using `dialect`.
    ///
    /// # Errors
    ///
    /// Returns [`JsonRpcCodecError::ProtocolViolation`] when the value is not a valid JSON-RPC object.
    pub fn from_json_value_with_dialect(
        mut value: Value,
        dialect: JsonRpcDialect,
    ) -> Result<Self, JsonRpcCodecError> {
        let Some(obj) = value.as_object_mut() else {
            return Err(JsonRpcCodecError::ProtocolViolation {
                message: String::from("JSON-RPC payload must be a JSON object"),
            });
        };

        if obj.contains_key("jsonrpc") {
            let version = obj.get("jsonrpc").and_then(Value::as_str);
            if version != Some(JSONRPC_VERSION) {
                return Err(JsonRpcCodecError::ProtocolViolation {
                    message: format!("unsupported jsonrpc version: {version:?}"),
                });
            }
        } else {
            match dialect {
                JsonRpcDialect::OptionalVersion => {
                    obj.insert(
                        String::from("jsonrpc"),
                        Value::String(String::from(JSONRPC_VERSION)),
                    );
                }
                JsonRpcDialect::Strict2_0 => {
                    return Err(JsonRpcCodecError::ProtocolViolation {
                        message: String::from("unsupported jsonrpc version: None"),
                    });
                }
            }
        }

        let has_id = obj.contains_key("id");
        let has_method = obj.contains_key("method");
        let has_result_or_error = obj.contains_key("result") || obj.contains_key("error");

        if has_method && has_id {
            let req: JsonRpcRequest = serde_json::from_value(value).map_err(|error| {
                JsonRpcCodecError::ProtocolViolation {
                    message: format!("invalid JSON-RPC request: {error}"),
                }
            })?;
            Ok(Self::Request(req))
        } else if has_method {
            let note: JsonRpcNotification = serde_json::from_value(value).map_err(|error| {
                JsonRpcCodecError::ProtocolViolation {
                    message: format!("invalid JSON-RPC notification: {error}"),
                }
            })?;
            Ok(Self::Notification(note))
        } else if has_id && has_result_or_error {
            let resp: JsonRpcResponse = serde_json::from_value(value).map_err(|error| {
                JsonRpcCodecError::ProtocolViolation {
                    message: format!("invalid JSON-RPC response: {error}"),
                }
            })?;
            Ok(Self::Response(resp))
        } else {
            Err(JsonRpcCodecError::ProtocolViolation {
                message: String::from(
                    "JSON-RPC object matches neither request, response, nor notification",
                ),
            })
        }
    }
}
