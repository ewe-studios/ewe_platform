//! Pure-Rust `Agent2Agent` (A2A) protocol types, state machine, and `ConnectRPC` JSON codec helpers.

use foundation_connectrpc::buffa::bytes::Bytes;
use foundation_connectrpc::{CodecFor, JsonCodec};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::error::A2aError;

/// Capability flags declared by a remote A2A agent in its [`AgentCard`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentCapabilities {
    /// Whether the remote agent supports streaming updates via Server-Sent Events (SSE).
    #[serde(default)]
    pub streaming: bool,
    /// Whether the remote agent supports webhook push notifications.
    #[serde(default)]
    pub push_notifications: bool,
    /// Whether the remote agent records full task state transition history.
    #[serde(default)]
    pub state_transition_history: bool,
}

/// One advertised skill exposed by a remote A2A agent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentSkill {
    /// Unique skill identifier.
    pub id: String,
    /// Display name of the skill.
    pub name: String,
    /// Short summary of what the skill performs.
    #[serde(default)]
    pub description: String,
    /// Classification tags for discovery.
    #[serde(default)]
    pub tags: Vec<String>,
    /// Example prompts illustrating the skill.
    #[serde(default)]
    pub examples: Vec<String>,
}

/// Authentication metadata declared by a remote agent's [`AgentCard`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentAuthentication {
    /// Supported authentication schemes (for example `["Bearer"]` or `["ApiKey"]`).
    #[serde(default)]
    pub schemes: Vec<String>,
    /// Optional non-secret documentation or credential hint.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credentials: Option<String>,
}

/// Remote A2A agent discovery document published at `/.well-known/agent.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentCard {
    /// Remote agent name.
    pub name: String,
    /// Description of the remote agent.
    #[serde(default)]
    pub description: String,
    /// Base service endpoint Uniform Resource Locator (URL) of the agent.
    pub url: String,
    /// Semantic version string of the remote agent.
    #[serde(default)]
    pub version: String,
    /// Advertised protocol capabilities.
    #[serde(default)]
    pub capabilities: AgentCapabilities,
    /// Advertised skills.
    #[serde(default)]
    pub skills: Vec<AgentSkill>,
    /// Optional authentication schemes declared by the agent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub authentication: Option<AgentAuthentication>,
    /// Default accepted input media types.
    #[serde(default)]
    pub default_input_modes: Vec<String>,
    /// Default produced output media types.
    #[serde(default)]
    pub default_output_modes: Vec<String>,
}

impl AgentCard {
    /// Validates mandatory fields of a parsed [`AgentCard`].
    ///
    /// # Errors
    ///
    /// Returns [`A2aError::InvalidAgentCard`] when required fields are empty or invalid.
    pub fn validate(&self) -> Result<(), A2aError> {
        if self.name.trim().is_empty() {
            return Err(A2aError::InvalidAgentCard {
                message: String::from("agent card name must not be empty"),
            });
        }
        let trimmed_url = self.url.trim();
        if trimmed_url.is_empty()
            || !(trimmed_url.starts_with("http://") || trimmed_url.starts_with("https://"))
        {
            return Err(A2aError::InvalidAgentCard {
                message: format!(
                    "agent card url must use http:// or https://, got '{trimmed_url}'"
                ),
            });
        }
        Ok(())
    }

    /// Parses and validates an [`AgentCard`] from UTF-8 JSON bytes using [`foundation_connectrpc::JsonCodec`].
    ///
    /// # Errors
    ///
    /// Returns [`A2aError::InvalidAgentCard`] when decoding or validation fails.
    pub fn from_json_bytes(bytes: &[u8]) -> Result<Self, A2aError> {
        let card: Self = decode_connect_json(bytes).map_err(|err| A2aError::InvalidAgentCard {
            message: err.to_string(),
        })?;
        card.validate()?;
        Ok(card)
    }
}

/// Monotonic lifecycle states for one remote A2A task.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum A2aTaskState {
    /// Task was accepted and queued by the remote agent.
    Submitted,
    /// Remote agent is actively executing the task.
    Working,
    /// Remote agent requires additional caller input before continuing.
    InputRequired,
    /// Task finished successfully.
    Completed,
    /// Task stopped due to cancellation.
    Canceled,
    /// Task terminated with an error.
    Failed,
}

impl A2aTaskState {
    /// Returns `true` when this state is terminal and accepts no further transitions.
    #[must_use]
    pub const fn is_terminal(self) -> bool {
        matches!(self, Self::Completed | Self::Canceled | Self::Failed)
    }

    /// Checks whether transitioning from `self` to `next` obeys the A2A task state machine.
    #[must_use]
    pub const fn can_transition_to(self, next: Self) -> bool {
        match self {
            Self::Submitted => matches!(
                next,
                Self::Submitted
                    | Self::Working
                    | Self::InputRequired
                    | Self::Completed
                    | Self::Canceled
                    | Self::Failed
            ),
            Self::Working => matches!(
                next,
                Self::Working
                    | Self::InputRequired
                    | Self::Completed
                    | Self::Canceled
                    | Self::Failed
            ),
            Self::InputRequired => matches!(
                next,
                Self::InputRequired
                    | Self::Working
                    | Self::Completed
                    | Self::Canceled
                    | Self::Failed
            ),
            Self::Completed | Self::Canceled | Self::Failed => false,
        }
    }

    /// Validates a transition from `self` to `next`.
    ///
    /// # Errors
    ///
    /// Returns [`A2aError::InvalidStateTransition`] when the transition is illegal.
    pub const fn validate_transition(self, next: Self) -> Result<Self, A2aError> {
        if self.can_transition_to(next) {
            Ok(next)
        } else {
            Err(A2aError::InvalidStateTransition {
                from: self,
                to: next,
            })
        }
    }
}

/// One typed content part inside an [`A2aMessage`] or [`A2aArtifact`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum A2aPart {
    /// Plain text content part.
    Text {
        /// UTF-8 text payload.
        text: String,
    },
    /// Structured JSON data part.
    Data {
        /// Structured JSON object or value.
        data: Value,
    },
    /// File reference or inline base64-encoded file bytes.
    File {
        /// Optional file name.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        name: Option<String>,
        /// Optional Multipurpose Internet Mail Extensions (MIME) type.
        #[serde(default, rename = "mimeType", skip_serializing_if = "Option::is_none")]
        mime_type: Option<String>,
        /// Optional inline Base64 content.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        bytes: Option<String>,
        /// Optional Uniform Resource Identifier (URI) pointer.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        uri: Option<String>,
    },
}

/// One message exchanged between caller (`"user"`) and remote agent (`"agent"`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct A2aMessage {
    /// Sender role (`"user"` or `"agent"`).
    pub role: String,
    /// Ordered content parts.
    pub parts: Vec<A2aPart>,
    /// Optional auxiliary JSON metadata.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Value>,
}

impl A2aMessage {
    /// Creates a user text message.
    #[must_use]
    pub fn user_text(text: impl Into<String>) -> Self {
        Self {
            role: String::from("user"),
            parts: vec![A2aPart::Text { text: text.into() }],
            metadata: None,
        }
    }

    /// Creates an agent text message.
    #[must_use]
    pub fn agent_text(text: impl Into<String>) -> Self {
        Self {
            role: String::from("agent"),
            parts: vec![A2aPart::Text { text: text.into() }],
            metadata: None,
        }
    }

    /// Extracts concatenated text from all [`A2aPart::Text`] entries.
    #[must_use]
    pub fn extract_text(&self) -> String {
        self.parts
            .iter()
            .filter_map(|part| match part {
                A2aPart::Text { text } => Some(text.as_str()),
                A2aPart::Data { .. } | A2aPart::File { .. } => None,
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

/// Incremental or complete output artifact produced by a remote A2A task.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct A2aArtifact {
    /// Optional artifact name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Optional artifact description.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Ordered content parts.
    #[serde(default)]
    pub parts: Vec<A2aPart>,
    /// Zero-based artifact index.
    #[serde(default)]
    pub index: usize,
    /// Whether this chunk appends to an earlier artifact at the same `index`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub append: Option<bool>,
    /// Whether this chunk ends the artifact stream.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_chunk: Option<bool>,
}

impl A2aArtifact {
    /// Extracts concatenated text from all [`A2aPart::Text`] entries in this artifact.
    #[must_use]
    pub fn extract_text(&self) -> String {
        self.parts
            .iter()
            .filter_map(|part| match part {
                A2aPart::Text { text } => Some(text.as_str()),
                A2aPart::Data { .. } | A2aPart::File { .. } => None,
            })
            .collect::<Vec<_>>()
            .join("")
    }
}

/// Current status snapshot of a remote A2A task.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct A2aTaskStatus {
    /// Current lifecycle state.
    pub state: A2aTaskState,
    /// Optional message attached to this status update.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<A2aMessage>,
    /// Optional RFC 3339 timestamp string supplied by the remote agent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<String>,
}

/// Complete snapshot of one remote A2A task returned by `tasks/send`, `tasks/get`, or `tasks/cancel`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct A2aTask {
    /// Unique task identifier.
    pub id: String,
    /// Optional remote session identifier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
    /// Latest task status.
    pub status: A2aTaskStatus,
    /// Produced artifacts.
    #[serde(default)]
    pub artifacts: Vec<A2aArtifact>,
    /// Optional message history.
    #[serde(default)]
    pub history: Vec<A2aMessage>,
}

impl A2aTask {
    /// Extracts combined text from task artifacts or the final status message.
    #[must_use]
    pub fn extract_text(&self) -> String {
        let artifact_text: String = self
            .artifacts
            .iter()
            .map(A2aArtifact::extract_text)
            .filter(|s| !s.is_empty())
            .collect();
        if !artifact_text.is_empty() {
            return artifact_text;
        }
        self.status
            .message
            .as_ref()
            .map_or_default(A2aMessage::extract_text)
    }
}

/// One incremental event received over an A2A `tasks/sendSubscribe` SSE stream.
#[derive(Debug, Clone, PartialEq)]
pub enum A2aStreamEvent {
    /// Task lifecycle status update.
    StatusUpdate {
        /// Task identifier.
        id: String,
        /// Updated task status.
        status: A2aTaskStatus,
        /// Whether the remote agent marked this status event as final.
        final_event: bool,
    },
    /// Incremental or complete task artifact update.
    ArtifactUpdate {
        /// Task identifier.
        id: String,
        /// Artifact chunk payload.
        artifact: A2aArtifact,
    },
}

/// Parses one raw SSE `data` JSON frame into an [`A2aStreamEvent`].
///
/// Supports both JSON-RPC 2.0 wrapped events (`{"jsonrpc":"2.0","id":...,"result":{...}}`)
/// and direct A2A event objects (`{"id":...,"status":...}` or `{"id":...,"artifact":...}`).
///
/// # Errors
///
/// Returns [`A2aError::JsonRpc`] when the frame carries a JSON-RPC error object, or
/// [`A2aError::ProtocolViolation`] when the payload does not match any A2A stream event.
pub fn parse_a2a_sse_data(data: &str) -> Result<A2aStreamEvent, A2aError> {
    let value: Value =
        decode_connect_json(data.as_bytes()).map_err(|error| A2aError::ProtocolViolation {
            message: format!("invalid A2A SSE JSON payload: {error}"),
        })?;
    let Some(root_obj) = value.as_object() else {
        return Err(A2aError::ProtocolViolation {
            message: String::from("A2A SSE payload must be a JSON object"),
        });
    };

    if let Some(error_obj) = root_obj.get("error").and_then(Value::as_object) {
        let code = error_obj
            .get("code")
            .and_then(Value::as_i64)
            .unwrap_or(-32000);
        let message = error_obj
            .get("message")
            .and_then(Value::as_str)
            .unwrap_or("A2A remote error")
            .to_string();
        return Err(A2aError::JsonRpc { code, message });
    }

    let payload = root_obj.get("result").unwrap_or(&value);
    let Some(obj) = payload.as_object() else {
        return Err(A2aError::ProtocolViolation {
            message: String::from("A2A SSE event result must be a JSON object"),
        });
    };
    let id = obj
        .get("id")
        .and_then(Value::as_str)
        .ok_or_else(|| A2aError::ProtocolViolation {
            message: String::from("A2A SSE event missing string id field"),
        })?
        .to_string();

    if let Some(status_val) = obj.get("status") {
        let status: A2aTaskStatus =
            serde_json::from_value(status_val.clone()).map_err(|error| {
                A2aError::ProtocolViolation {
                    message: format!("invalid A2A status update: {error}"),
                }
            })?;
        let final_event = obj
            .get("final")
            .or_else(|| obj.get("finalEvent"))
            .and_then(Value::as_bool)
            .unwrap_or_else(|| status.state.is_terminal());
        return Ok(A2aStreamEvent::StatusUpdate {
            id,
            status,
            final_event,
        });
    }

    if let Some(artifact_val) = obj.get("artifact") {
        let artifact: A2aArtifact =
            serde_json::from_value(artifact_val.clone()).map_err(|error| {
                A2aError::ProtocolViolation {
                    message: format!("invalid A2A artifact update: {error}"),
                }
            })?;
        return Ok(A2aStreamEvent::ArtifactUpdate { id, artifact });
    }

    Err(A2aError::ProtocolViolation {
        message: String::from("A2A SSE event contains neither status nor artifact"),
    })
}

/// JSON-RPC 2.0 request envelope for A2A methods (`tasks/send`, `tasks/sendSubscribe`, `tasks/get`, `tasks/cancel`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct A2aJsonRpcRequest {
    /// Must equal `"2.0"`.
    pub jsonrpc: String,
    /// Correlation identifier.
    pub id: String,
    /// A2A RPC method name.
    pub method: String,
    /// Method parameter payload.
    pub params: Value,
}

impl A2aJsonRpcRequest {
    /// Builds a JSON-RPC 2.0 request envelope for an A2A method.
    #[must_use]
    pub fn new(id: impl Into<String>, method: impl Into<String>, params: Value) -> Self {
        Self {
            jsonrpc: String::from("2.0"),
            id: id.into(),
            method: method.into(),
            params,
        }
    }
}

/// JSON-RPC 2.0 response envelope returned by an A2A endpoint.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct A2aJsonRpcResponse {
    /// Protocol version `"2.0"`.
    pub jsonrpc: String,
    /// Correlation identifier.
    #[serde(default)]
    pub id: Option<Value>,
    /// Successful result payload.
    #[serde(default)]
    pub result: Option<A2aTask>,
    /// Structured JSON-RPC error object.
    #[serde(default)]
    pub error: Option<A2aJsonRpcError>,
}

/// Error object carried inside an [`A2aJsonRpcResponse`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct A2aJsonRpcError {
    /// Numeric JSON-RPC 2.0 error code.
    pub code: i64,
    /// Error summary message.
    pub message: String,
    /// Optional structured error details.
    #[serde(default)]
    pub data: Option<Value>,
}

/// Serializes any A2A payload via [`foundation_connectrpc::JsonCodec`].
///
/// # Errors
///
/// Returns [`A2aError::ProtocolViolation`] when serialization fails.
pub fn encode_connect_json<T: Serialize + serde::de::DeserializeOwned>(
    value: &T,
) -> Result<Bytes, A2aError> {
    JsonCodec
        .marshal(value)
        .map_err(|error| A2aError::ProtocolViolation {
            message: format!("ConnectRPC JSON encode failed: {error}"),
        })
}

/// Deserializes any A2A payload via [`foundation_connectrpc::JsonCodec`].
///
/// # Errors
///
/// Returns [`A2aError::ProtocolViolation`] when deserialization fails.
pub fn decode_connect_json<T: Serialize + serde::de::DeserializeOwned>(
    bytes: &[u8],
) -> Result<T, A2aError> {
    JsonCodec
        .unmarshal(Bytes::copy_from_slice(bytes))
        .map_err(|error| A2aError::ProtocolViolation {
            message: format!("ConnectRPC JSON decode failed: {error}"),
        })
}
