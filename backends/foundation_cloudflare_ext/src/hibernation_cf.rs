//! Cloudflare Workers `wasm32` bindings for [`crate::hibernation`].

use worker::{State, WebSocket, WebSocketRequestResponsePair};

use crate::hibernation::{HibernatingSocket, HibernatingState, HibernationError};

/// Wrapper around `worker::WebSocket` implementing [`HibernatingSocket`] on `wasm32`.
#[derive(Clone)]
pub struct CfHibernatingSocket(WebSocket);

// Safety: wasm32-unknown-unknown runs on a single thread with no shared memory.
unsafe impl Send for CfHibernatingSocket {}
unsafe impl Sync for CfHibernatingSocket {}

impl CfHibernatingSocket {
    /// Wrap a Cloudflare Workers [`WebSocket`].
    #[must_use]
    pub fn new(socket: WebSocket) -> Self {
        Self(socket)
    }

    /// Borrow the inner [`WebSocket`].
    #[must_use]
    pub fn inner(&self) -> &WebSocket {
        &self.0
    }
}

impl HibernatingSocket for CfHibernatingSocket {
    fn serialize_attachment_bytes(&self, bytes: &[u8]) -> Result<(), HibernationError> {
        self.0
            .serialize_attachment(bytes.to_vec())
            .map_err(|err| HibernationError::Runtime(err.to_string()))
    }

    fn deserialize_attachment_bytes(&self) -> Result<Option<Vec<u8>>, HibernationError> {
        self.0
            .deserialize_attachment::<Vec<u8>>()
            .map_err(|err| HibernationError::AttachmentDecode(err.to_string()))
    }

    fn send_bytes(&self, data: &[u8]) -> Result<(), HibernationError> {
        self.0
            .send_with_bytes(data)
            .map_err(|err| HibernationError::Runtime(err.to_string()))
    }

    fn send_text(&self, text: &str) -> Result<(), HibernationError> {
        self.0
            .send_with_str(text)
            .map_err(|err| HibernationError::Runtime(err.to_string()))
    }
}

/// Wrapper around `&worker::State` implementing [`HibernatingState`] on `wasm32`.
pub struct CfHibernatingState<'a>(&'a State);

// Safety: wasm32-unknown-unknown runs on a single thread with no shared memory.
unsafe impl Send for CfHibernatingState<'_> {}
unsafe impl Sync for CfHibernatingState<'_> {}

impl<'a> CfHibernatingState<'a> {
    /// Wrap a Cloudflare Durable Object [`State`] reference.
    #[must_use]
    pub fn new(state: &'a State) -> Self {
        Self(state)
    }
}

impl HibernatingState for CfHibernatingState<'_> {
    type Socket = CfHibernatingSocket;

    fn set_auto_response(&self, request: &str, response: &str) -> Result<(), HibernationError> {
        let pair = WebSocketRequestResponsePair::new(request, response)
            .map_err(|err| HibernationError::Runtime(format!("{err:?}")))?;
        self.0.set_websocket_auto_response(&pair);
        Ok(())
    }

    fn accept_websocket_with_tags(
        &self,
        socket: &Self::Socket,
        tags: &[&str],
    ) -> Result<(), HibernationError> {
        self.0.accept_websocket_with_tags(socket.inner(), tags);
        Ok(())
    }

    fn get_websockets(&self) -> Vec<Self::Socket> {
        self.0
            .get_websockets()
            .into_iter()
            .map(CfHibernatingSocket::new)
            .collect()
    }

    fn get_websockets_with_tag(&self, tag: &str) -> Vec<Self::Socket> {
        self.0
            .get_websockets_with_tag(tag)
            .into_iter()
            .map(CfHibernatingSocket::new)
            .collect()
    }
}
