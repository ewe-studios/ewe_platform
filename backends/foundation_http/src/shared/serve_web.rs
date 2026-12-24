//! `WebServe` — web/browser handler trait.
//!
//! Implement this trait to handle requests with structured response fields
//! instead of writing HTTP wire bytes.

use std::sync::Arc;

use foundation_netio::shared::http::{SimpleIncomingRequest, SimpleMethod};

use crate::shared::app::HttpApp;
use crate::shared::context::Ctx;
use crate::shared::router::IntoHandler;
use crate::shared::web_conn::{WebConn, WebConnectionResult};

/// Identifies a [`WebServe`] handler during `IntoHandler` type inference.
pub struct Web;

impl<T: WebServe + 'static> IntoHandler<Web, Arc<dyn WebServe>> for T {
    fn into_handler(self) -> Arc<dyn WebServe> {
        Arc::new(self)
    }
}

/// Web/browser handler — receives a typed `WebConn` for building
/// structured responses without HTTP wire format.
#[async_trait::async_trait(?Send)]
pub trait WebServe: Sync + 'static {
    /// Handle an incoming request, writing the response to `conn`.
    async fn serve_web(
        &self,
        ctx: Ctx,
        req: SimpleIncomingRequest,
        conn: &mut WebConn,
    ) -> WebConnectionResult;
}

/// Factory trait for creating `WebServe` handler instances.
pub trait WebServeFactory: WebServe + Sized {
    /// Create a new instance of this handler.
    fn create(ctx: &Ctx) -> Self;
}

// ---------------------------------------------------------------------------
// HttpApp<Arc<dyn WebServe>> convenience methods

impl HttpApp<Arc<dyn WebServe>> {
    /// Create a new empty `HttpApp` for `WebServe` handlers.
    ///
    /// This is a host entry point: it uses the real host clock. Use
    /// [`HttpApp::with_ctx`] in a deterministic test.
    #[must_use]
    pub fn new_web() -> Self {
        Self::with_ctx(host_ctx())
    }

    /// Register a web handler for a specific HTTP method and path.
    pub fn route_web<H: WebServeFactory>(&mut self, method: SimpleMethod, path: &str) -> &mut Self {
        let handler = H::create(&self.ctx);
        self.router.add_route_web(method, path, Arc::new(handler));
        self
    }

    /// Register a web handler for all HTTP methods on a path.
    pub fn route_any_web<H: WebServeFactory>(&mut self, path: &str) -> &mut Self {
        let handler: Arc<dyn WebServe> = Arc::new(H::create(&self.ctx));
        self.router.add_route_any_web(path, &handler);
        self
    }
}

fn host_ctx() -> foundation_context::Ctx {
    foundation_core::env::host()
}
