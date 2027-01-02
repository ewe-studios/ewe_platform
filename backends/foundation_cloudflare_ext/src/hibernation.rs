//! Typed WebSocket (WS) hibernation support for Cloudflare Durable Objects (DO).
//!
//! [`HibernatingWsHub`] stores and restores typed per-socket attachments across
//! isolate sleep and wake cycles while enforcing a configurable byte cap.

use std::marker::PhantomData;
use std::sync::{Arc, Mutex};

use derive_more::{Display, Error};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

/// Errors produced by hibernating WebSocket operations.
#[derive(Clone, Debug, PartialEq, Eq, Display, Error)]
pub enum HibernationError {
    /// Serialized attachment exceeds the configured byte limit.
    #[display("attachment size {bytes} bytes exceeds limit of {max_bytes} bytes")]
    AttachmentTooLarge { bytes: usize, max_bytes: usize },
    /// Failed to serialize a typed socket attachment.
    #[display("failed to encode socket attachment: {_0}")]
    AttachmentEncode(#[error(not(source))] String),
    /// Failed to deserialize stored attachment bytes.
    #[display("failed to decode socket attachment: {_0}")]
    AttachmentDecode(#[error(not(source))] String),
    /// Underlying Durable Object or WebSocket runtime error.
    #[display("hibernation runtime error: {_0}")]
    Runtime(#[error(not(source))] String),
}

/// Configuration for [`HibernatingWsHub`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HibernationConfig {
    /// Maximum serialized byte size of one socket attachment.
    ///
    /// Defaults to 2048 bytes to match the Cloudflare Durable Objects
    /// per-socket attachment limit.
    pub max_attachment_bytes: usize,
}

impl Default for HibernationConfig {
    fn default() -> Self {
        Self {
            max_attachment_bytes: 2048,
        }
    }
}

impl HibernationConfig {
    /// Create a configuration with default limits.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the maximum serialized attachment byte size.
    #[must_use]
    pub fn with_max_attachment_bytes(mut self, max_bytes: usize) -> Self {
        self.max_attachment_bytes = max_bytes;
        self
    }
}

/// Marker trait for typed per-socket hibernation attachments.
pub trait WsAttachment: Serialize + DeserializeOwned + Send + Sync + 'static {}

impl<T: Serialize + DeserializeOwned + Send + Sync + 'static> WsAttachment for T {}

/// Port trait abstracting one hibernating WebSocket connection.
pub trait HibernatingSocket: Send + Sync {
    /// Persist raw attachment bytes on this WebSocket.
    ///
    /// # Errors
    /// Returns [`HibernationError::Runtime`] when storage fails.
    fn serialize_attachment_bytes(&self, bytes: &[u8]) -> Result<(), HibernationError>;

    /// Read raw attachment bytes from this WebSocket.
    ///
    /// # Errors
    /// Returns [`HibernationError::Runtime`] when retrieval fails.
    fn deserialize_attachment_bytes(&self) -> Result<Option<Vec<u8>>, HibernationError>;

    /// Send a binary frame on this WebSocket.
    ///
    /// # Errors
    /// Returns [`HibernationError::Runtime`] when transmission fails.
    fn send_bytes(&self, data: &[u8]) -> Result<(), HibernationError>;

    /// Send a UTF-8 text frame on this WebSocket.
    ///
    /// # Errors
    /// Returns [`HibernationError::Runtime`] when transmission fails.
    fn send_text(&self, text: &str) -> Result<(), HibernationError>;
}

/// Port trait abstracting Cloudflare Durable Object WebSocket hibernation state.
pub trait HibernatingState: Send + Sync {
    /// Concrete WebSocket handle managed by this state.
    type Socket: HibernatingSocket + Clone + 'static;

    /// Register an automatic edge request-response pair that replies without waking the isolate.
    ///
    /// # Errors
    /// Returns [`HibernationError::Runtime`] when the runtime rejects the pair.
    fn set_auto_response(&self, request: &str, response: &str) -> Result<(), HibernationError>;

    /// Accept a WebSocket into hibernation storage with zero or more lookup tags.
    ///
    /// # Errors
    /// Returns [`HibernationError::Runtime`] when acceptance fails.
    fn accept_websocket_with_tags(
        &self,
        socket: &Self::Socket,
        tags: &[&str],
    ) -> Result<(), HibernationError>;

    /// Return all accepted `WebSockets` currently held by this Durable Object.
    fn get_websockets(&self) -> Vec<Self::Socket>;

    /// Return all accepted `WebSockets` matching `tag`.
    fn get_websockets_with_tag(&self, tag: &str) -> Vec<Self::Socket>;
}

/// Typed hub for managing hibernating `WebSockets` inside a Durable Object.
pub struct HibernatingWsHub<'a, S: HibernatingState, A: WsAttachment> {
    state: &'a S,
    config: HibernationConfig,
    _marker: PhantomData<A>,
}

impl<'a, S: HibernatingState, A: WsAttachment> HibernatingWsHub<'a, S, A> {
    /// Create a hub with the default [`HibernationConfig`].
    #[must_use]
    pub fn new(state: &'a S) -> Self {
        Self::with_config(state, HibernationConfig::default())
    }

    /// Create a hub with an explicit [`HibernationConfig`].
    #[must_use]
    pub fn with_config(state: &'a S, config: HibernationConfig) -> Self {
        Self {
            state,
            config,
            _marker: PhantomData,
        }
    }

    /// Return the active [`HibernationConfig`].
    #[must_use]
    pub fn config(&self) -> &HibernationConfig {
        &self.config
    }

    /// Configure an automatic edge request-response pair.
    ///
    /// # Errors
    /// Returns [`HibernationError::Runtime`] when the state rejects the pair.
    pub fn set_auto_response(
        &self,
        request: &str,
        response: &str,
    ) -> Result<(), HibernationError> {
        self.state.set_auto_response(request, response)
    }

    /// Accept a WebSocket with tags and store its initial typed attachment.
    ///
    /// Validates the serialized size before accepting the socket so an
    /// oversized attachment never mutates Durable Object state.
    ///
    /// # Errors
    /// Returns [`HibernationError::AttachmentTooLarge`],
    /// [`HibernationError::AttachmentEncode`], or [`HibernationError::Runtime`].
    pub fn accept_with_attachment(
        &self,
        socket: &S::Socket,
        tags: &[&str],
        attachment: &A,
    ) -> Result<(), HibernationError> {
        let bytes = self.encode_checked(attachment)?;
        self.state.accept_websocket_with_tags(socket, tags)?;
        socket.serialize_attachment_bytes(&bytes)
    }

    /// Deserialize the typed attachment stored on `socket`.
    ///
    /// # Errors
    /// Returns [`HibernationError::AttachmentDecode`] when stored bytes are
    /// corrupt, or [`HibernationError::Runtime`] when storage lookup fails.
    pub fn attachment(&self, socket: &S::Socket) -> Result<Option<A>, HibernationError> {
        let Some(bytes) = socket.deserialize_attachment_bytes()? else {
            return Ok(None);
        };
        let value = serde_json::from_slice(&bytes)
            .map_err(|err| HibernationError::AttachmentDecode(err.to_string()))?;
        Ok(Some(value))
    }

    /// Serialize and persist a new typed attachment on `socket`.
    ///
    /// Checks `max_attachment_bytes` before overwriting so a rejected write
    /// leaves the previous attachment unchanged.
    ///
    /// # Errors
    /// Returns [`HibernationError::AttachmentTooLarge`],
    /// [`HibernationError::AttachmentEncode`], or [`HibernationError::Runtime`].
    pub fn save_attachment(
        &self,
        socket: &S::Socket,
        attachment: &A,
    ) -> Result<(), HibernationError> {
        let bytes = self.encode_checked(attachment)?;
        socket.serialize_attachment_bytes(&bytes)
    }

    /// Send a binary payload to every WebSocket carrying `tag`.
    ///
    /// Returns the number of matching sockets that received the frame.
    ///
    /// # Errors
    /// Returns [`HibernationError::Runtime`] if sending to any socket fails.
    pub fn broadcast_tagged(&self, tag: &str, payload: &[u8]) -> Result<usize, HibernationError> {
        let sockets = self.state.get_websockets_with_tag(tag);
        let mut sent = 0usize;
        for socket in &sockets {
            socket.send_bytes(payload)?;
            sent += 1;
        }
        Ok(sent)
    }

    /// Send a UTF-8 text payload to every WebSocket carrying `tag`.
    ///
    /// Returns the number of matching sockets that received the frame.
    ///
    /// # Errors
    /// Returns [`HibernationError::Runtime`] if sending to any socket fails.
    pub fn broadcast_text_tagged(&self, tag: &str, text: &str) -> Result<usize, HibernationError> {
        let sockets = self.state.get_websockets_with_tag(tag);
        let mut sent = 0usize;
        for socket in &sockets {
            socket.send_text(text)?;
            sent += 1;
        }
        Ok(sent)
    }

    /// Return the count of connected sockets, optionally filtered by `tag`.
    #[must_use]
    pub fn connected_count(&self, tag: Option<&str>) -> usize {
        match tag {
            Some(t) => self.state.get_websockets_with_tag(t).len(),
            None => self.state.get_websockets().len(),
        }
    }

    /// Return the connected sockets, optionally filtered by `tag`.
    #[must_use]
    pub fn sockets(&self, tag: Option<&str>) -> Vec<S::Socket> {
        match tag {
            Some(t) => self.state.get_websockets_with_tag(t),
            None => self.state.get_websockets(),
        }
    }

    fn encode_checked(&self, attachment: &A) -> Result<Vec<u8>, HibernationError> {
        let bytes = serde_json::to_vec(attachment)
            .map_err(|err| HibernationError::AttachmentEncode(err.to_string()))?;
        if bytes.len() > self.config.max_attachment_bytes {
            return Err(HibernationError::AttachmentTooLarge {
                bytes: bytes.len(),
                max_bytes: self.config.max_attachment_bytes,
            });
        }
        Ok(bytes)
    }
}

/// Typed hibernation attachment for `ConnectRPC` WebSocket streams.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConnectWsAttachment {
    /// Target `ConnectRPC` procedure path (for example `/demo.v1.Echo/Stream`).
    pub procedure: String,
    /// Wire codec media type (for example `application/connect+proto`).
    pub codec: String,
    /// Active stream identifier.
    pub stream_id: String,
    /// Initial request headers preserved across hibernation.
    pub headers: Vec<(String, String)>,
}

// ===========================================================================
// In-memory doubles for native deterministic simulation testing (DST)
// ===========================================================================

#[derive(Default)]
struct MockSocketInner {
    attachment: Option<Vec<u8>>,
    sent_bytes: Vec<Vec<u8>>,
    sent_texts: Vec<String>,
}

/// In-memory [`HibernatingSocket`] double for native tests.
#[derive(Clone)]
pub struct MockHibernatingSocket {
    id: String,
    inner: Arc<Mutex<MockSocketInner>>,
}

impl MockHibernatingSocket {
    /// Create a new mock WebSocket with an identifier.
    #[must_use]
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            inner: Arc::new(Mutex::new(MockSocketInner::default())),
        }
    }

    /// Return the mock socket identifier.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Overwrite the stored raw attachment bytes directly (for corrupt-data tests).
    pub fn overwrite_raw_attachment(&self, bytes: &[u8]) {
        let mut guard = self
            .inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        guard.attachment = Some(bytes.to_vec());
    }

    /// Return all binary frames sent to this socket.
    #[must_use]
    pub fn sent_bytes(&self) -> Vec<Vec<u8>> {
        self.inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .sent_bytes
            .clone()
    }

    /// Return all text frames sent to this socket.
    #[must_use]
    pub fn sent_texts(&self) -> Vec<String> {
        self.inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .sent_texts
            .clone()
    }
}

impl HibernatingSocket for MockHibernatingSocket {
    fn serialize_attachment_bytes(&self, bytes: &[u8]) -> Result<(), HibernationError> {
        let mut guard = self
            .inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        guard.attachment = Some(bytes.to_vec());
        Ok(())
    }

    fn deserialize_attachment_bytes(&self) -> Result<Option<Vec<u8>>, HibernationError> {
        let guard = self
            .inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        Ok(guard.attachment.clone())
    }

    fn send_bytes(&self, data: &[u8]) -> Result<(), HibernationError> {
        let mut guard = self
            .inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        guard.sent_bytes.push(data.to_vec());
        Ok(())
    }

    fn send_text(&self, text: &str) -> Result<(), HibernationError> {
        let mut guard = self
            .inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        guard.sent_texts.push(text.to_string());
        Ok(())
    }
}

struct AcceptedEntry {
    socket: MockHibernatingSocket,
    tags: Vec<String>,
}

#[derive(Default)]
struct MockStateInner {
    sockets: Vec<AcceptedEntry>,
    auto_response: Option<(String, String)>,
}

/// In-memory [`HibernatingState`] double for native tests.
#[derive(Clone, Default)]
pub struct MockHibernatingState {
    inner: Arc<Mutex<MockStateInner>>,
}

impl MockHibernatingState {
    /// Create a fresh empty mock Durable Object state.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Return the configured automatic edge request-response pair, if any.
    #[must_use]
    pub fn auto_response(&self) -> Option<(String, String)> {
        self.inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .auto_response
            .clone()
    }

    /// Simulate an incoming edge text frame against the configured auto-response pair.
    ///
    /// Returns `Some(response)` when `frame` matches the configured request string.
    #[must_use]
    pub fn simulate_incoming_text(&self, frame: &str) -> Option<String> {
        let guard = self
            .inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        guard
            .auto_response
            .as_ref()
            .filter(|(req, _)| req == frame)
            .map(|(_, resp)| resp.clone())
    }
}

impl HibernatingState for MockHibernatingState {
    type Socket = MockHibernatingSocket;

    fn set_auto_response(&self, request: &str, response: &str) -> Result<(), HibernationError> {
        let mut guard = self
            .inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        guard.auto_response = Some((request.to_string(), response.to_string()));
        Ok(())
    }

    fn accept_websocket_with_tags(
        &self,
        socket: &Self::Socket,
        tags: &[&str],
    ) -> Result<(), HibernationError> {
        let mut guard = self
            .inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        guard.sockets.push(AcceptedEntry {
            socket: socket.clone(),
            tags: tags.iter().map(|t| (*t).to_string()).collect(),
        });
        Ok(())
    }

    fn get_websockets(&self) -> Vec<Self::Socket> {
        let guard = self
            .inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        guard.sockets.iter().map(|e| e.socket.clone()).collect()
    }

    fn get_websockets_with_tag(&self, tag: &str) -> Vec<Self::Socket> {
        let guard = self
            .inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        guard
            .sockets
            .iter()
            .filter(|e| e.tags.iter().any(|t| t == tag))
            .map(|e| e.socket.clone())
            .collect()
    }
}
