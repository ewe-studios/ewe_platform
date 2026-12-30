//! Embedded directory handler — serve compile-time embedded assets under a
//! URL prefix across native, writer, browser wasm, and Cloudflare Workers.

use foundation_netio::shared::http::{
    Http11, RenderHttp, SendSafeBody, SimpleHeader, SimpleIncomingRequest, SimpleMethod,
    SimpleOutgoingResponse,
};
use foundation_nostd::embeddable::{EmbeddableDirectory, EmbeddedDirectory};
use foundation_nostd::path::PurePath;

use crate::shared::context::Ctx;
use crate::shared::serve::{
    respond_to_buffer, status_from_code, ConnectionResult, ServeError, ServeWriter,
};
use crate::shared::serve_web::WebServe;
use crate::shared::web_conn::{WebConn, WebConnectionResult};

/// Outcome of resolving an incoming request against an [`EmbeddedDirectoryHandler`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ResolvedAsset {
    Found {
        body: &'static [u8],
        content_type: &'static str,
        head_only: bool,
    },
    Forbidden,
    NotFound,
}

/// Serves an [`EmbeddedDirectory`] under a URL mount prefix.
///
/// Rejects path traversal (`..` and `\`), resolves media types via
/// `foundation_netio::shared::mime::from_pure_path`, applies configured extra
/// headers, and returns `404 Not Found` on misses. Implements [`ServeWriter`],
/// [`WebServe`], and (on native / Cloudflare targets) `Serve` and `CfServe`.
#[derive(Clone, Debug)]
pub struct EmbeddedDirectoryHandler {
    directory: EmbeddedDirectory,
    prefix: String,
    headers: Vec<(String, String)>,
}

impl EmbeddedDirectoryHandler {
    /// Create a handler serving `directory` mounted at `prefix` (for example `"/explorer-media/"`).
    #[must_use]
    pub fn new(directory: EmbeddedDirectory, prefix: impl Into<String>) -> Self {
        Self {
            directory,
            prefix: normalize_prefix(&prefix.into()),
            headers: Vec::new(),
        }
    }

    /// Create a handler directly from an [`EmbeddableDirectory`] type mounted at `prefix`.
    #[must_use]
    pub fn from_embedded<D: EmbeddableDirectory>(prefix: impl Into<String>) -> Self {
        Self::new(EmbeddedDirectory::from_embedded::<D>(), prefix)
    }

    /// Attach an extra response header (for example `Cache-Control`). Chainable.
    #[must_use]
    pub fn with_header(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.headers.push((name.into(), value.into()));
        self
    }

    /// Return the embedded directory served by this handler.
    #[must_use]
    pub const fn directory(&self) -> EmbeddedDirectory {
        self.directory
    }

    /// Return the normalized URL mount prefix (without trailing slash, or empty for root).
    #[must_use]
    pub fn prefix(&self) -> &str {
        &self.prefix
    }

    /// Return the configured extra response headers.
    #[must_use]
    pub fn headers(&self) -> &[(String, String)] {
        &self.headers
    }

    pub(crate) fn resolve(&self, req: &SimpleIncomingRequest) -> ResolvedAsset {
        let req_path = request_path(req);
        if PurePath::new(req_path).has_parent_traversal() || req_path.contains('\\') {
            return ResolvedAsset::Forbidden;
        }

        let rel = if self.prefix.is_empty() {
            req_path.strip_prefix('/').unwrap_or(req_path)
        } else if let Some(rest) = req_path.strip_prefix(&self.prefix) {
            let Some(rel) = rest.strip_prefix('/') else {
                return ResolvedAsset::NotFound;
            };
            rel
        } else {
            return ResolvedAsset::NotFound;
        };

        if rel.is_empty() {
            return ResolvedAsset::NotFound;
        }

        let Some(body) = self.directory.get(rel) else {
            return ResolvedAsset::NotFound;
        };

        let content_type = foundation_netio::shared::mime::from_pure_path(PurePath::new(rel))
            .unwrap_or(foundation_netio::shared::mime::OCTET_STREAM);

        ResolvedAsset::Found {
            body,
            content_type,
            head_only: matches!(req.method, SimpleMethod::HEAD),
        }
    }
}

fn normalize_prefix(prefix: &str) -> String {
    let trimmed = prefix.trim_matches('/');
    if trimmed.is_empty() {
        String::new()
    } else {
        format!("/{trimmed}")
    }
}

fn request_path(req: &SimpleIncomingRequest) -> &str {
    let url_path = req.request_url.path();
    if url_path.starts_with('/') {
        return url_path;
    }
    let uri_path = req.request_uri.path();
    if uri_path != "/" {
        return uri_path;
    }
    if let Some((_, rest)) = url_path.split_once("://") {
        if let Some(idx) = rest.find('/') {
            return &rest[idx..];
        }
        return "/";
    }
    uri_path
}

impl ServeWriter for EmbeddedDirectoryHandler {
    fn serve_writer(
        &self,
        _ctx: &Ctx,
        req: SimpleIncomingRequest,
        mut conn: &mut dyn std::io::Write,
    ) -> ConnectionResult {
        let result = match self.resolve(&req) {
            ResolvedAsset::Found {
                body,
                content_type,
                head_only,
            } => {
                let mut builder = SimpleOutgoingResponse::builder()
                    .with_status(status_from_code(200))
                    .add_header(SimpleHeader::CONTENT_TYPE, content_type)
                    .add_header(SimpleHeader::CONNECTION, "close");
                for (name, value) in &self.headers {
                    builder = builder.add_header(SimpleHeader::custom(name), value.as_str());
                }
                if head_only {
                    builder =
                        builder.add_header(SimpleHeader::CONTENT_LENGTH, body.len().to_string());
                }
                let outgoing_body = if head_only {
                    SendSafeBody::None
                } else {
                    SendSafeBody::Bytes(body.to_vec())
                };
                builder
                    .with_body(outgoing_body)
                    .build()
                    .map_err(|e| {
                        ServeError::InternalError {
                            status: 500,
                            reason: e.to_string(),
                        }
                        .into()
                    })
                    .and_then(|response| {
                        Http11::response(response)
                            .http_render_to_writer(&mut conn)
                            .map(|_| ())
                            .map_err(|e| {
                                ServeError::InternalError {
                                    status: 500,
                                    reason: e.to_string(),
                                }
                                .into()
                            })
                    })
            }
            ResolvedAsset::Forbidden => respond_to_buffer::text(&mut conn, 403, "Forbidden"),
            ResolvedAsset::NotFound => respond_to_buffer::not_found(&mut conn),
        };
        match result {
            Ok(()) => ConnectionResult::Keep,
            Err(err) => ConnectionResult::Close(Some(err)),
        }
    }
}

#[async_trait::async_trait(?Send)]
impl WebServe for EmbeddedDirectoryHandler {
    async fn serve_web(
        &self,
        _ctx: Ctx,
        req: SimpleIncomingRequest,
        conn: &mut WebConn,
    ) -> WebConnectionResult {
        match self.resolve(&req) {
            ResolvedAsset::Found {
                body,
                content_type,
                head_only,
            } => {
                conn.set_status(200);
                conn.set_header("content-type", content_type);
                for (name, value) in &self.headers {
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
        WebConnectionResult::Ok
    }
}
