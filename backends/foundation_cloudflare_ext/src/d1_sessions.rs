//! Cloudflare D1 Sessions middleware and atomic batch abstractions.
//!
//! [`D1SessionMiddleware`] implements [`foundation_http::shared::middleware::HttpMiddleware`].
//! In `on_request`, it reads the configured bookmark header (default `x-d1-bookmark`)
//! or falls back to [`D1SessionConfig::default_constraint`], stores [`D1BookmarkState`]
//! in [`Ctx`], and opens an [`ActiveD1Session`] when a [`D1Binding`] exists in [`Ctx`].
//! In `on_response_head`, it writes the latest session bookmark back to the response
//! header before the body streams.

use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use derive_more::{Display, Error};
use foundation_context::Ctx;
use foundation_http::shared::middleware::{
    BodyTransform, BoxFuture, HttpMiddleware, RequestAction, RequestMeta, ResponseHead,
};
use foundation_netio::shared::http::{SimpleHeader, SimpleHeaders, SimpleIncomingRequest};

/// Errors produced by D1 session operations.
#[derive(Clone, Debug, PartialEq, Eq, Display, Error)]
pub enum D1SessionError {
    /// Atomic batch execution failed and rolled back.
    #[display("D1 session batch failed: {_0}")]
    BatchFailed(#[error(not(source))] String),
    /// The supplied bookmark token is invalid.
    #[display("invalid D1 session bookmark: {_0}")]
    InvalidBookmark(#[error(not(source))] String),
    /// No D1 session is available in context.
    #[display("D1 session unavailable: {_0}")]
    SessionUnavailable(#[error(not(source))] String),
}

/// Default consistency constraint when a request carries no bookmark header.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum D1Constraint {
    /// Route the first query to the primary database instance.
    FirstPrimary,
    /// Allow the first query to run on any read replica.
    #[default]
    FirstUnconstrained,
}

impl D1Constraint {
    /// Return the Cloudflare D1 session constraint token string.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::FirstPrimary => "first-primary",
            Self::FirstUnconstrained => "first-unconstrained",
        }
    }
}

/// Configuration for [`D1SessionMiddleware`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct D1SessionConfig {
    /// Hypertext Transfer Protocol (HTTP) header used to carry the D1 session bookmark.
    ///
    /// Defaults to `"x-d1-bookmark"`.
    pub header_name: String,
    /// Constraint passed to `D1Database::with_session` when no bookmark header is present.
    ///
    /// Defaults to [`D1Constraint::FirstUnconstrained`].
    pub default_constraint: D1Constraint,
}

impl Default for D1SessionConfig {
    fn default() -> Self {
        Self {
            header_name: "x-d1-bookmark".to_string(),
            default_constraint: D1Constraint::FirstUnconstrained,
        }
    }
}

impl D1SessionConfig {
    /// Create a default [`D1SessionConfig`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Override the bookmark header name.
    #[must_use]
    pub fn with_header_name(mut self, header_name: impl Into<String>) -> Self {
        self.header_name = header_name.into();
        self
    }

    /// Override the default session constraint.
    #[must_use]
    pub fn with_default_constraint(mut self, constraint: D1Constraint) -> Self {
        self.default_constraint = constraint;
        self
    }
}

/// Result of executing an atomic D1 session batch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct D1BatchResult {
    /// Number of SQL statements executed inside the atomic batch.
    pub statements_run: usize,
    /// Updated session bookmark returned after the batch committed.
    pub bookmark: Option<String>,
}

/// Per-request bookmark state stored in [`Ctx`] by [`D1SessionMiddleware`].
pub struct D1BookmarkState {
    incoming_bookmark: Option<String>,
    session_constraint: String,
    updated_bookmark: Mutex<Option<String>>,
}

impl D1BookmarkState {
    /// Create a new per-request bookmark state.
    #[must_use]
    pub fn new(incoming_bookmark: Option<String>, session_constraint: String) -> Self {
        Self {
            incoming_bookmark,
            session_constraint,
            updated_bookmark: Mutex::new(None),
        }
    }

    /// Return the bookmark header supplied by the client, if any.
    #[must_use]
    pub fn incoming_bookmark(&self) -> Option<&str> {
        self.incoming_bookmark.as_deref()
    }

    /// Return the exact bookmark or constraint token used to open the session.
    #[must_use]
    pub fn session_constraint(&self) -> &str {
        &self.session_constraint
    }

    /// Record an updated bookmark produced during request handling.
    pub fn set_bookmark(&self, bookmark: impl Into<String>) {
        let mut guard = self
            .updated_bookmark
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        *guard = Some(bookmark.into());
    }

    /// Return the recorded updated bookmark, if any.
    #[must_use]
    pub fn bookmark(&self) -> Option<String> {
        self.updated_bookmark
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }
}

/// Object-safe handle to an open Cloudflare D1 session.
#[async_trait]
pub trait D1SessionHandle: Send + Sync + 'static {
    /// Return the bookmark or constraint token used to open this session.
    fn opened_with(&self) -> &str;

    /// Return the latest bookmark token for this session, or `None`.
    fn get_bookmark(&self) -> Option<String>;

    /// Execute SQL statements atomically inside this session.
    ///
    /// # Errors
    /// Returns [`D1SessionError::BatchFailed`] when any statement fails and the
    /// batch rolls back.
    async fn batch(&self, statements: &[String]) -> Result<D1BatchResult, D1SessionError>;
}

/// Object-safe factory for opening D1 sessions from a D1 database binding.
pub trait D1SessionFactory: Send + Sync + 'static {
    /// Open a D1 session with the given bookmark or constraint token.
    fn with_session(&self, constraint_or_bookmark: &str) -> Arc<dyn D1SessionHandle>;
}

/// Wrapper stored in [`Ctx`] to expose a D1 database binding to [`D1SessionMiddleware`].
#[derive(Clone)]
pub struct D1Binding(Arc<dyn D1SessionFactory>);

impl D1Binding {
    /// Wrap a [`D1SessionFactory`] for injection into [`Ctx`].
    #[must_use]
    pub fn new(factory: Arc<dyn D1SessionFactory>) -> Self {
        Self(factory)
    }

    /// Open a D1 session using the underlying factory.
    #[must_use]
    pub fn with_session(&self, constraint_or_bookmark: &str) -> Arc<dyn D1SessionHandle> {
        self.0.with_session(constraint_or_bookmark)
    }
}

/// Active D1 session injected into [`Ctx`] by [`D1SessionMiddleware::on_request`].
#[derive(Clone)]
pub struct ActiveD1Session(Arc<dyn D1SessionHandle>);

impl ActiveD1Session {
    /// Wrap an open [`D1SessionHandle`].
    #[must_use]
    pub fn new(handle: Arc<dyn D1SessionHandle>) -> Self {
        Self(handle)
    }

    /// Return the bookmark or constraint token used to open this session.
    #[must_use]
    pub fn opened_with(&self) -> &str {
        self.0.opened_with()
    }

    /// Return the latest bookmark token for this session, or `None`.
    #[must_use]
    pub fn get_bookmark(&self) -> Option<String> {
        self.0.get_bookmark()
    }

    /// Execute SQL statements atomically inside this session.
    ///
    /// # Errors
    /// Returns [`D1SessionError::BatchFailed`] when any statement fails and the
    /// batch rolls back.
    pub async fn batch(&self, statements: &[String]) -> Result<D1BatchResult, D1SessionError> {
        self.0.batch(statements).await
    }
}

/// Protocol-safe HTTP middleware that opens a D1 session per request and
/// propagates the updated bookmark header on the response head.
#[derive(Clone, Debug, Default)]
pub struct D1SessionMiddleware {
    config: D1SessionConfig,
}

impl D1SessionMiddleware {
    /// Create a new [`D1SessionMiddleware`] with the supplied configuration.
    #[must_use]
    pub fn new(config: D1SessionConfig) -> Self {
        Self { config }
    }

    /// Return the active [`D1SessionConfig`].
    #[must_use]
    pub fn config(&self) -> &D1SessionConfig {
        &self.config
    }
}

impl HttpMiddleware for D1SessionMiddleware {
    fn on_request<'a>(
        &'a self,
        ctx: &'a Ctx,
        req: &'a mut SimpleIncomingRequest,
    ) -> BoxFuture<'a, RequestAction> {
        let incoming = find_header_ci(&req.headers, &self.config.header_name)
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty());

        let constraint = incoming
            .clone()
            .unwrap_or_else(|| self.config.default_constraint.as_str().to_string());

        ctx.insert(Arc::new(D1BookmarkState::new(incoming, constraint.clone())));

        if let Some(binding) = ctx.get::<D1Binding>() {
            let session = binding.with_session(&constraint);
            ctx.insert(Arc::new(ActiveD1Session::new(session)));
        }

        Box::pin(std::future::ready(RequestAction::Continue))
    }

    fn on_response_head(
        &self,
        ctx: &Ctx,
        _req: &RequestMeta,
        head: &mut ResponseHead,
    ) -> BodyTransform {
        let bookmark = ctx
            .get::<ActiveD1Session>()
            .and_then(|session| session.get_bookmark())
            .or_else(|| ctx.get::<D1BookmarkState>().and_then(|s| s.bookmark()))
            .filter(|v| !v.is_empty());

        if let Some(token) = bookmark {
            set_header_ci(&mut head.headers, &self.config.header_name, token);
        }

        BodyTransform::Passthrough
    }
}

fn find_header_ci(headers: &SimpleHeaders, name: &str) -> Option<String> {
    headers
        .iter()
        .find(|(k, _)| format!("{k}").eq_ignore_ascii_case(name))
        .and_then(|(_, vals)| vals.first().cloned())
}

fn set_header_ci(headers: &mut SimpleHeaders, name: &str, value: String) {
    let existing: Vec<SimpleHeader> = headers
        .keys()
        .filter(|k| format!("{k}").eq_ignore_ascii_case(name))
        .cloned()
        .collect();
    for key in existing {
        headers.remove(&key);
    }
    headers.insert(SimpleHeader::custom(name), vec![value]);
}
