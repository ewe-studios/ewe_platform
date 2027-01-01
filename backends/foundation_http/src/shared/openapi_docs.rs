//! Interactive OpenAPI documentation handler and `HttpApp::enable_openapi` mount.
//!
//! Serves `/openapi.json` and interactive Scalar or Swagger UI HTML across
//! native `Serve`, in-memory `ServeWriter`, browser `WebServe`, and Cloudflare
//! Workers `CfServe` applications.

use std::sync::Arc;

use foundation_netio::shared::http::{SimpleIncomingRequest, SimpleMethod};

use crate::shared::app::HttpApp;
use crate::shared::context::Ctx;
use crate::shared::router::{RouteOp, RouteResult};
use crate::shared::serve::{respond_to_buffer, ConnectionResult, ServeWriter};
use crate::shared::serve_web::WebServe;
use crate::shared::web_conn::{WebConn, WebConnectionResult};

#[cfg(not(target_family = "wasm"))]
use crate::native::serve::{Connection, Serve};
#[cfg(all(any(target_family = "wasm", feature = "wasm-test"), feature = "wasm-bindgen-http"))]
use crate::wasm::cf_conn::{CfConn, CfConnectionResult};
#[cfg(all(any(target_family = "wasm", feature = "wasm-test"), feature = "wasm-bindgen-http"))]
use crate::wasm::serve_cf::CfServe;

/// Interactive documentation UI renderer selection.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DocsUi {
    /// Scalar API Reference UI.
    #[default]
    Scalar,
    /// Swagger UI.
    Swagger,
    /// Disable the interactive HTML UI (serve only the OpenAPI JSON spec).
    None,
}

/// Optional access-control predicate evaluated before serving OpenAPI docs.
pub type OpenApiAccessGuard = Arc<dyn Fn(&Ctx, &SimpleIncomingRequest) -> bool + Send + Sync>;

/// Configuration for [`OpenApiDocsHandler`] and [`HttpApp::enable_openapi`].
#[derive(Clone)]
pub struct OpenApiConfig {
    /// Document title shown in the interactive UI page `<title>`.
    pub title: String,
    /// API version label.
    pub version: String,
    /// Route path serving the OpenAPI JSON specification (default `"/openapi.json"`).
    pub spec_path: String,
    /// Route path serving the interactive HTML UI (default `"/docs"`).
    pub docs_path: String,
    /// Selected documentation UI renderer (default [`DocsUi::Scalar`]).
    pub ui: DocsUi,
    /// Optional access guard; when it returns `false`, the handler answers `403 Forbidden`.
    pub allow: Option<OpenApiAccessGuard>,
}

impl std::fmt::Debug for OpenApiConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OpenApiConfig")
            .field("title", &self.title)
            .field("version", &self.version)
            .field("spec_path", &self.spec_path)
            .field("docs_path", &self.docs_path)
            .field("ui", &self.ui)
            .field("has_allow_guard", &self.allow.is_some())
            .finish()
    }
}

impl Default for OpenApiConfig {
    fn default() -> Self {
        Self::new("API Documentation", "0.1.0")
    }
}

impl OpenApiConfig {
    /// Create a configuration with a title and version using default paths and Scalar UI.
    #[must_use]
    pub fn new(title: impl Into<String>, version: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            version: version.into(),
            spec_path: "/openapi.json".to_string(),
            docs_path: "/docs".to_string(),
            ui: DocsUi::Scalar,
            allow: None,
        }
    }

    /// Override the OpenAPI JSON specification path.
    #[must_use]
    pub fn with_spec_path(mut self, spec_path: impl Into<String>) -> Self {
        self.spec_path = normalize_path(&spec_path.into());
        self
    }

    /// Override the interactive HTML documentation path.
    #[must_use]
    pub fn with_docs_path(mut self, docs_path: impl Into<String>) -> Self {
        self.docs_path = normalize_path(&docs_path.into());
        self
    }

    /// Select the interactive UI renderer ([`DocsUi::Scalar`], [`DocsUi::Swagger`], or [`DocsUi::None`]).
    #[must_use]
    pub const fn with_ui(mut self, ui: DocsUi) -> Self {
        self.ui = ui;
        self
    }

    /// Attach an access guard predicate evaluated per incoming request.
    #[must_use]
    pub fn with_allow<F>(mut self, guard: F) -> Self
    where
        F: Fn(&Ctx, &SimpleIncomingRequest) -> bool + Send + Sync + 'static,
    {
        self.allow = Some(Arc::new(guard));
        self
    }
}

/// Resolved response produced by [`OpenApiDocsHandler`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DocsResolution {
    /// OpenAPI JSON payload.
    SpecJson(Arc<String>),
    /// Interactive documentation HTML payload.
    DocsHtml(String),
    /// Request rejected by the configured access guard.
    Forbidden,
    /// Path did not match or UI is disabled.
    NotFound,
}

/// Handler serving an OpenAPI specification and optional Scalar or Swagger UI HTML.
#[derive(Clone, Debug)]
pub struct OpenApiDocsHandler {
    spec_json: Arc<String>,
    config: OpenApiConfig,
}

impl OpenApiDocsHandler {
    /// Create a handler from a pre-serialized OpenAPI JSON string.
    #[must_use]
    pub fn new(spec_json: impl Into<String>, config: OpenApiConfig) -> Self {
        Self {
            spec_json: Arc::new(spec_json.into()),
            config,
        }
    }

    /// Create a handler by serializing a [`serde_json::Value`] OpenAPI document.
    ///
    /// # Errors
    /// Returns a `serde_json::Error` if serialization fails.
    pub fn from_value(
        spec: &serde_json::Value,
        config: OpenApiConfig,
    ) -> Result<Self, serde_json::Error> {
        let json = serde_json::to_string(spec)?;
        Ok(Self::new(json, config))
    }

    /// Return the active [`OpenApiConfig`].
    #[must_use]
    pub const fn config(&self) -> &OpenApiConfig {
        &self.config
    }

    /// Render the interactive documentation HTML for the configured [`DocsUi`].
    #[must_use]
    pub fn render_docs_html(&self) -> Option<String> {
        let escaped_title = escape_html(&self.config.title);
        let escaped_spec = escape_html(&self.config.spec_path);
        match self.config.ui {
            DocsUi::Scalar => Some(format!(
                "<!doctype html>\n\
                 <html lang=\"en\">\n\
                 <head>\n\
                   <meta charset=\"utf-8\">\n\
                   <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
                   <title>{escaped_title}</title>\n\
                 </head>\n\
                 <body>\n\
                   <script id=\"api-reference\" data-url=\"{escaped_spec}\"></script>\n\
                   <script src=\"https://cdn.jsdelivr.net/npm/@scalar/api-reference\"></script>\n\
                 </body>\n\
                 </html>\n"
            )),
            DocsUi::Swagger => Some(format!(
                "<!doctype html>\n\
                 <html lang=\"en\">\n\
                 <head>\n\
                   <meta charset=\"utf-8\">\n\
                   <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
                   <title>{escaped_title}</title>\n\
                   <link rel=\"stylesheet\" href=\"https://unpkg.com/swagger-ui-dist@5/swagger-ui.css\">\n\
                 </head>\n\
                 <body>\n\
                   <div id=\"swagger-ui\"></div>\n\
                   <script src=\"https://unpkg.com/swagger-ui-dist@5/swagger-ui-bundle.js\"></script>\n\
                   <script>\n\
                     window.onload = function() {{\n\
                       SwaggerUIBundle({{ url: \"{escaped_spec}\", dom_id: \"#swagger-ui\" }});\n\
                     }};\n\
                   </script>\n\
                 </body>\n\
                 </html>\n"
            )),
            DocsUi::None => None,
        }
    }

    /// Resolve an incoming request against the configured paths and access guard.
    #[must_use]
    pub fn resolve(&self, ctx: &Ctx, req: &SimpleIncomingRequest) -> DocsResolution {
        if let Some(guard) = &self.config.allow {
            if !guard(ctx, req) {
                return DocsResolution::Forbidden;
            }
        }

        let path = request_path(req);
        if path == self.config.spec_path {
            return DocsResolution::SpecJson(Arc::clone(&self.spec_json));
        }
        if path == self.config.docs_path {
            if let Some(html) = self.render_docs_html() {
                return DocsResolution::DocsHtml(html);
            }
        }
        DocsResolution::NotFound
    }
}

impl ServeWriter for OpenApiDocsHandler {
    fn serve_writer(
        &self,
        ctx: &Ctx,
        req: SimpleIncomingRequest,
        mut conn: &mut dyn std::io::Write,
    ) -> ConnectionResult {
        let result = match self.resolve(ctx, &req) {
            DocsResolution::SpecJson(json) => {
                // Write raw JSON bytes with application/json content-type.
                write_raw_json_to_writer(&mut conn, json.as_bytes())
            }
            DocsResolution::DocsHtml(html) => respond_to_buffer::html(&mut conn, 200, &html),
            DocsResolution::Forbidden => respond_to_buffer::text(&mut conn, 403, "Forbidden"),
            DocsResolution::NotFound => respond_to_buffer::not_found(&mut conn),
        };
        match result {
            Ok(()) => ConnectionResult::Keep,
            Err(err) => ConnectionResult::Close(Some(err)),
        }
    }
}

#[async_trait::async_trait(?Send)]
impl WebServe for OpenApiDocsHandler {
    async fn serve_web(
        &self,
        ctx: Ctx,
        req: SimpleIncomingRequest,
        conn: &mut WebConn,
    ) -> WebConnectionResult {
        match self.resolve(&ctx, &req) {
            DocsResolution::SpecJson(json) => {
                conn.set_status(200);
                conn.set_header("content-type", "application/json");
                conn.set_body(json.as_bytes().to_vec());
            }
            DocsResolution::DocsHtml(html) => {
                conn.set_status(200);
                conn.set_header("content-type", "text/html; charset=utf-8");
                conn.set_body(html.into_bytes());
            }
            DocsResolution::Forbidden => {
                conn.set_status(403);
                conn.set_header("content-type", "text/plain");
                conn.set_body(b"Forbidden".to_vec());
            }
            DocsResolution::NotFound => {
                conn.set_status(404);
                conn.set_header("content-type", "text/plain");
                conn.set_body(b"Not Found".to_vec());
            }
        }
        WebConnectionResult::Ok
    }
}

#[cfg(all(any(target_family = "wasm", feature = "wasm-test"), feature = "wasm-bindgen-http"))]
#[async_trait::async_trait(?Send)]
impl CfServe for OpenApiDocsHandler {
    async fn serve_cf(
        &self,
        ctx: Ctx,
        req: SimpleIncomingRequest,
        conn: &mut CfConn,
    ) -> CfConnectionResult {
        match self.resolve(&ctx, &req) {
            DocsResolution::SpecJson(json) => {
                conn.set_status(200);
                conn.set_header("content-type", "application/json");
                conn.set_body(json.as_bytes().to_vec());
            }
            DocsResolution::DocsHtml(html) => {
                conn.set_status(200);
                conn.set_header("content-type", "text/html; charset=utf-8");
                conn.set_body(html.into_bytes());
            }
            DocsResolution::Forbidden => {
                conn.set_status(403);
                conn.set_header("content-type", "text/plain");
                conn.set_body(b"Forbidden".to_vec());
            }
            DocsResolution::NotFound => {
                conn.set_status(404);
                conn.set_header("content-type", "text/plain");
                conn.set_body(b"Not Found".to_vec());
            }
        }
        CfConnectionResult::Ok
    }
}

#[cfg(not(target_family = "wasm"))]
impl Serve for OpenApiDocsHandler {
    fn serve(&self, ctx: Ctx, req: SimpleIncomingRequest, conn: Connection) -> ConnectionResult {
        match self.resolve(&ctx, &req) {
            DocsResolution::SpecJson(json) => crate::native::writer::send_bytes(
                conn,
                200,
                "application/json",
                json.as_bytes().to_vec(),
                &ctx,
            ),
            DocsResolution::DocsHtml(html) => {
                crate::native::writer::send_html(conn, 200, &html, &ctx)
            }
            DocsResolution::Forbidden => {
                crate::native::writer::send_text(conn, 403, "Forbidden", &ctx)
            }
            DocsResolution::NotFound => crate::native::writer::send_not_found(conn, &ctx),
        }
    }
}

/// Trait allowing [`HttpApp::enable_openapi`] to mount [`OpenApiDocsHandler`] on any app kind.
pub trait OpenApiMountable: Sized {
    /// Convert an [`OpenApiDocsHandler`] into the app's stored handler representation.
    fn from_openapi_handler(handler: OpenApiDocsHandler) -> Self;
}

impl OpenApiMountable for Arc<dyn ServeWriter> {
    fn from_openapi_handler(handler: OpenApiDocsHandler) -> Self {
        Arc::new(handler)
    }
}

impl OpenApiMountable for Arc<dyn WebServe> {
    fn from_openapi_handler(handler: OpenApiDocsHandler) -> Self {
        Arc::new(handler)
    }
}

#[cfg(all(any(target_family = "wasm", feature = "wasm-test"), feature = "wasm-bindgen-http"))]
impl OpenApiMountable for Arc<dyn CfServe> {
    fn from_openapi_handler(handler: OpenApiDocsHandler) -> Self {
        Arc::new(handler)
    }
}

#[cfg(not(target_family = "wasm"))]
impl OpenApiMountable for Arc<dyn Serve> {
    fn from_openapi_handler(handler: OpenApiDocsHandler) -> Self {
        Arc::new(handler)
    }
}

impl<S> HttpApp<S> {
    /// Mount OpenAPI JSON and optional interactive Scalar or Swagger UI endpoints.
    ///
    /// # Errors
    /// Returns [`RouteOp::InvalidSegment`] when a configured path does not start with `/`.
    pub fn enable_openapi(
        &mut self,
        spec_json: impl Into<String>,
        config: OpenApiConfig,
    ) -> RouteResult<&mut Self>
    where
        S: OpenApiMountable + Clone + 'static,
    {
        if !config.spec_path.starts_with('/') || !config.docs_path.starts_with('/') {
            return Err(RouteOp::InvalidSegment);
        }
        let spec_path = config.spec_path.clone();
        let docs_path = config.docs_path.clone();
        let mount_ui = config.ui != DocsUi::None;

        let handler = S::from_openapi_handler(OpenApiDocsHandler::new(spec_json, config));
        self.router
            .add_route(SimpleMethod::GET, &spec_path, handler.clone());
        if mount_ui {
            self.router.add_route(SimpleMethod::GET, &docs_path, handler);
        }
        Ok(self)
    }
}

fn write_raw_json_to_writer(
    conn: &mut impl std::io::Write,
    body: &[u8],
) -> Result<(), foundation_errstacks::ErrorTrace<crate::shared::serve::ServeError>> {
    use foundation_netio::shared::http::{
        Http11, RenderHttp, SendSafeBody, SimpleHeader, SimpleOutgoingResponse,
    };

    let response = SimpleOutgoingResponse::builder()
        .with_status(crate::shared::serve::status_from_code(200))
        .add_header(SimpleHeader::CONTENT_TYPE, "application/json")
        .add_header(SimpleHeader::CONNECTION, "close")
        .with_body(SendSafeBody::Bytes(body.to_vec()))
        .build()
        .map_err(|e| crate::shared::serve::ServeError::InternalError {
            status: 500,
            reason: e.to_string(),
        })?;

    Http11::response(response)
        .http_render_to_writer(conn)
        .map(|_| ())
        .map_err(|e| {
            crate::shared::serve::ServeError::InternalError {
                status: 500,
                reason: e.to_string(),
            }
            .into()
        })
}

fn normalize_path(path: &str) -> String {
    if path.starts_with('/') {
        path.to_string()
    } else {
        format!("/{path}")
    }
}

fn request_path(req: &SimpleIncomingRequest) -> &str {
    let raw = req.request_url.url.as_str();
    let without_query = raw.split('?').next().unwrap_or(raw);
    if without_query.starts_with('/') {
        return without_query;
    }
    let uri_path = req.request_uri.path();
    uri_path.split('?').next().unwrap_or(uri_path)
}

fn escape_html(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            other => out.push(other),
        }
    }
    out
}
