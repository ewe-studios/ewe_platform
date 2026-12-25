//! `CfServe` — Cloudflare Workers handler trait.
//!
//! Implement this trait to handle requests with structured response fields
//! instead of writing HTTP wire bytes.

use std::sync::Arc;

use foundation_netio::shared::http::{SimpleIncomingRequest, SimpleMethod};

use crate::shared::app::HttpApp;
use crate::shared::context::Ctx;
use crate::shared::handlers::embedded_directory::ResolvedAsset;
use crate::shared::handlers::EmbeddedDirectoryHandler;
use crate::shared::router::IntoHandler;
use crate::wasm::cf_conn::{CfConn, CfConnectionResult};

/// Identifies a [`CfServe`] handler during `IntoHandler` type inference.
pub struct Cf;

impl<T: CfServe + 'static> IntoHandler<Cf, Arc<dyn CfServe>> for T {
    fn into_handler(self) -> Arc<dyn CfServe> {
        Arc::new(self)
    }
}

/// Cloudflare Workers handler — receives a typed `CfConn` for building
/// structured responses without HTTP wire format.
#[async_trait::async_trait(?Send)]
pub trait CfServe: Sync + 'static {
    /// Handle an incoming request, writing the response to `conn`.
    async fn serve_cf(
        &self,
        ctx: Ctx,
        req: SimpleIncomingRequest,
        conn: &mut CfConn,
    ) -> CfConnectionResult;
}

/// Factory trait for creating `CfServe` handler instances.
pub trait CfServeFactory: CfServe + Sized {
    /// Create a new instance of this handler.
    fn create(ctx: &Ctx) -> Self;
}

// ---------------------------------------------------------------------------
// HttpApp<Arc<dyn CfServe>> convenience methods

impl HttpApp<Arc<dyn CfServe>> {
    /// Create a new empty `HttpApp` for `CfServe` handlers.
    ///
    /// This is a host entry point: it uses the real host clock. Use
    /// [`HttpApp::with_ctx`] in a deterministic test.
    #[must_use]
    pub fn new_cf() -> Self {
        Self::with_ctx(host_ctx())
    }

    /// Register a CF handler for a specific HTTP method and path.
    pub fn route_cf<H: CfServeFactory>(&mut self, method: SimpleMethod, path: &str) -> &mut Self {
        let handler = H::create(&self.ctx);
        self.router.add_route_cf(method, path, Arc::new(handler));
        self
    }

    /// Register a CF handler for all HTTP methods on a path.
    pub fn route_any_cf<H: CfServeFactory>(&mut self, path: &str) -> &mut Self {
        let handler: Arc<dyn CfServe> = Arc::new(H::create(&self.ctx));
        self.router.add_route_any_cf(path, &handler);
        self
    }
}

fn host_ctx() -> foundation_context::Ctx {
    foundation_core::env::host()
}

#[async_trait::async_trait(?Send)]
impl CfServe for EmbeddedDirectoryHandler {
    async fn serve_cf(
        &self,
        _ctx: Ctx,
        req: SimpleIncomingRequest,
        conn: &mut CfConn,
    ) -> CfConnectionResult {
        match self.resolve(&req) {
            ResolvedAsset::Found {
                body,
                content_type,
                head_only,
            } => {
                conn.set_status(200);
                conn.set_header("content-type", content_type);
                for (name, value) in self.headers() {
                    conn.append_header(name, value);
                }
                if head_only {
                    conn.set_header("content-length", &body.len().to_string());
                } else {
                    conn.set_body(body.to_vec());
                }
            }
            ResolvedAsset::Forbidden => {
                conn.set_status(403);
                conn.set_header("content-type", "text/plain");
                conn.set_body(b"Forbidden".to_vec());
            }
            ResolvedAsset::NotFound => {
                conn.set_status(404);
                conn.set_header("content-type", "text/plain");
                conn.set_body(b"Not Found".to_vec());
            }
        }
        CfConnectionResult::Ok
    }
}
