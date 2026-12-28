//! Plain Hypertext Transfer Protocol (HTTP) and JavaScript Object Notation (JSON) router.

use crate::core::server::PromiseServer;
use foundation_core::durable::promises::shared::PromiseStore;
use std::sync::Arc;

/// Structured response returned by [`PromiseJsonRouter::handle_request`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HttpJsonResponse {
    /// HTTP status code (for example `200`, `400`, `404`, `409`, `413`).
    pub status: u16,
    /// Response `Content-Type` header value.
    pub content_type: String,
    /// Encoded JSON response body bytes.
    pub body: Vec<u8>,
}

/// Representational State Transfer (REST) JSON router backed by [`PromiseServer`].
pub struct PromiseJsonRouter<S: PromiseStore + 'static> {
    server: Arc<PromiseServer<S>>,
}

impl<S: PromiseStore + 'static> PromiseJsonRouter<S> {
    /// Builds a new [`PromiseJsonRouter`] backed by `server`.
    #[must_use]
    pub const fn new(server: Arc<PromiseServer<S>>) -> Self {
        Self { server }
    }

    /// Returns a shared reference to the underlying [`PromiseServer`].
    #[must_use]
    pub const fn server(&self) -> &Arc<PromiseServer<S>> {
        &self.server
    }

    /// Dispatches one HTTP/JSON request to the authoritative [`PromiseServer`].
    #[allow(clippy::unused_async)]
    pub async fn handle_request(
        &self,
        _method: &str,
        _path: &str,
        _query: Option<&str>,
        _body: &[u8],
    ) -> HttpJsonResponse {
        todo!("Story 7 Step 2")
    }
}
