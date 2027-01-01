//! Model Context Protocol (MCP) HTTP JSON-RPC 2.0 handler and `HttpApp::enable_mcp` mount.
//!
//! Serves JSON-RPC 2.0 single and batch POST requests through an embedded
//! [`McpServiceScope`](foundation_mcp::McpServiceScope) across native `Serve`,
//! in-memory `ServeWriter`, browser `WebServe`, and Cloudflare Workers `CfServe`.

use std::sync::{Arc, PoisonError, RwLock};
#[cfg(target_family = "wasm")]
use std::task::{Context, Poll, Waker};

use foundation_core::io::readers::Data;
use foundation_mcp::{McpError, McpServiceScope};
use foundation_netio::shared::http::{
    ChunkedData, Http11, RenderHttp, SendSafeBody, SimpleHeader, SimpleIncomingRequest,
    SimpleMethod, SimpleOutgoingResponse,
};
use serde_json::json;

use crate::shared::app::HttpApp;
use crate::shared::context::Ctx;
use crate::shared::router::{RouteOp, RouteResult};
use crate::shared::serve::{status_from_code, ConnectionResult, ServeError, ServeWriter};
use crate::shared::serve_web::WebServe;
use crate::shared::web_conn::{WebConn, WebConnectionResult};

#[cfg(not(target_family = "wasm"))]
use crate::native::serve::{Connection, Serve};
#[cfg(all(any(target_family = "wasm", feature = "wasm-test"), feature = "wasm-bindgen-http"))]
use crate::wasm::cf_conn::{CfConn, CfConnectionResult};
#[cfg(all(any(target_family = "wasm", feature = "wasm-test"), feature = "wasm-bindgen-http"))]
use crate::wasm::serve_cf::CfServe;

struct McpHttpResponse {
    status: u16,
    content_type: &'static str,
    body: Vec<u8>,
}

enum BodyReadError {
    PayloadTooLarge { limit: usize },
    ReadFailed(String),
}

/// HTTP handler exposing an [`McpServiceScope`] over JSON-RPC 2.0 POST requests.
#[derive(Clone, Debug)]
pub struct McpHttpHandler {
    scope: Arc<RwLock<McpServiceScope>>,
}

impl McpHttpHandler {
    /// Creates a new [`McpHttpHandler`] sharing the given MCP service scope handle.
    #[must_use]
    pub fn new(scope: Arc<RwLock<McpServiceScope>>) -> Self {
        Self { scope }
    }

    /// Returns the shared [`McpServiceScope`] handle.
    #[must_use]
    pub fn scope(&self) -> &Arc<RwLock<McpServiceScope>> {
        &self.scope
    }

    async fn handle_request(&self, ctx: Ctx, req: SimpleIncomingRequest) -> McpHttpResponse {
        let snapshot = {
            let guard = self.scope.read().unwrap_or_else(PoisonError::into_inner);
            guard.clone()
        };
        let max_bytes = snapshot.config().max_body_bytes;

        let body = match read_bounded_body(req.body, max_bytes) {
            Ok(bytes) => bytes,
            Err(BodyReadError::PayloadTooLarge { limit }) => {
                return McpHttpResponse {
                    status: 413,
                    content_type: "text/plain",
                    body: format!("MCP payload exceeds limit of {limit} bytes").into_bytes(),
                };
            }
            Err(BodyReadError::ReadFailed(reason)) => {
                return jsonrpc_error_response(400, -32700, &reason);
            }
        };

        match snapshot.handle_json_bytes(ctx, &body).await {
            Ok(Some(json_bytes)) => McpHttpResponse {
                status: 200,
                content_type: "application/json",
                body: json_bytes,
            },
            Ok(None) => McpHttpResponse {
                status: 202,
                content_type: "text/plain",
                body: Vec::new(),
            },
            Err(trace) => match trace.current_context() {
                McpError::PayloadTooLarge { .. } => McpHttpResponse {
                    status: 413,
                    content_type: "text/plain",
                    body: trace.to_string().into_bytes(),
                },
                McpError::Protocol { code, message } => {
                    jsonrpc_error_response(400, *code, message)
                }
                _ => jsonrpc_error_response(400, -32700, &trace.to_string()),
            },
        }
    }
}

impl ServeWriter for McpHttpHandler {
    fn serve_writer(
        &self,
        ctx: &Ctx,
        req: SimpleIncomingRequest,
        mut conn: &mut dyn std::io::Write,
    ) -> ConnectionResult {
        let response = resolve_writer_response(self.handle_request(ctx.clone(), req));
        match write_response_to_writer(&mut conn, &response) {
            Ok(()) => ConnectionResult::Keep,
            Err(err) => ConnectionResult::Close(Some(err)),
        }
    }
}

#[async_trait::async_trait(?Send)]
impl WebServe for McpHttpHandler {
    async fn serve_web(
        &self,
        ctx: Ctx,
        req: SimpleIncomingRequest,
        conn: &mut WebConn,
    ) -> WebConnectionResult {
        let response = self.handle_request(ctx, req).await;
        conn.set_status(response.status);
        conn.set_header("content-type", response.content_type);
        conn.set_body(response.body);
        WebConnectionResult::Ok
    }
}

#[cfg(all(any(target_family = "wasm", feature = "wasm-test"), feature = "wasm-bindgen-http"))]
#[async_trait::async_trait(?Send)]
impl CfServe for McpHttpHandler {
    async fn serve_cf(
        &self,
        ctx: Ctx,
        req: SimpleIncomingRequest,
        conn: &mut CfConn,
    ) -> CfConnectionResult {
        let response = self.handle_request(ctx, req).await;
        conn.set_status(response.status);
        conn.set_header("content-type", response.content_type);
        conn.set_body(response.body);
        CfConnectionResult::Ok
    }
}

#[cfg(not(target_family = "wasm"))]
impl Serve for McpHttpHandler {
    fn serve(&self, ctx: Ctx, req: SimpleIncomingRequest, conn: Connection) -> ConnectionResult {
        let handler = self.clone();
        ConnectionResult::Async(Box::pin(async move {
            let response = handler.handle_request(ctx.clone(), req).await;
            match crate::native::writer::send_bytes(
                conn,
                response.status,
                response.content_type,
                response.body,
                &ctx,
            )
            .split()
            {
                Ok(fut) => fut.await,
                Err(outcome) => outcome,
            }
        }))
    }
}

/// Trait allowing [`HttpApp::enable_mcp`] to mount [`McpHttpHandler`] on any app kind.
pub trait McpMountable: Sized {
    /// Converts an [`McpHttpHandler`] into the app's stored handler representation.
    fn from_mcp_handler(handler: McpHttpHandler) -> Self;
}

impl McpMountable for Arc<dyn ServeWriter> {
    fn from_mcp_handler(handler: McpHttpHandler) -> Self {
        Arc::new(handler)
    }
}

impl McpMountable for Arc<dyn WebServe> {
    fn from_mcp_handler(handler: McpHttpHandler) -> Self {
        Arc::new(handler)
    }
}

#[cfg(all(any(target_family = "wasm", feature = "wasm-test"), feature = "wasm-bindgen-http"))]
impl McpMountable for Arc<dyn CfServe> {
    fn from_mcp_handler(handler: McpHttpHandler) -> Self {
        Arc::new(handler)
    }
}

#[cfg(not(target_family = "wasm"))]
impl McpMountable for Arc<dyn Serve> {
    fn from_mcp_handler(handler: McpHttpHandler) -> Self {
        Arc::new(handler)
    }
}

impl<S> HttpApp<S> {
    /// Mounts the Model Context Protocol (MCP) JSON-RPC 2.0 POST endpoint at `path`.
    ///
    /// # Errors
    /// Returns [`RouteOp::InvalidSegment`] when `path` does not start with `/`.
    pub fn enable_mcp(&mut self, path: &str) -> RouteResult<&mut Self>
    where
        S: McpMountable + Clone + 'static,
    {
        if !path.starts_with('/') {
            return Err(RouteOp::InvalidSegment);
        }
        let handler = S::from_mcp_handler(McpHttpHandler::new(Arc::clone(&self.mcp_scope)));
        self.router.add_route(SimpleMethod::POST, path, handler);
        Ok(self)
    }
}

fn jsonrpc_error_response(status: u16, code: i64, message: &str) -> McpHttpResponse {
    let body = serde_json::to_vec(&json!({
        "jsonrpc": "2.0",
        "id": null,
        "error": {
            "code": code,
            "message": message,
        }
    }))
    .unwrap_or_else(|_| b"{\"jsonrpc\":\"2.0\",\"id\":null,\"error\":{\"code\":-32603,\"message\":\"internal error\"}}".to_vec());
    McpHttpResponse {
        status,
        content_type: "application/json",
        body,
    }
}

fn read_bounded_body(
    body: Option<SendSafeBody>,
    max_bytes: usize,
) -> Result<Vec<u8>, BodyReadError> {
    match body {
        None | Some(SendSafeBody::None) => Ok(Vec::new()),
        Some(SendSafeBody::Bytes(bytes)) => {
            if bytes.len() > max_bytes {
                return Err(BodyReadError::PayloadTooLarge { limit: max_bytes });
            }
            Ok(bytes)
        }
        Some(SendSafeBody::Text(text)) => {
            if text.len() > max_bytes {
                return Err(BodyReadError::PayloadTooLarge { limit: max_bytes });
            }
            Ok(text.into_bytes())
        }
        Some(SendSafeBody::Stream(Some(mut iter))) => {
            let mut buf = Vec::new();
            for item in iter.by_ref() {
                match item {
                    Ok(Data::Bytes(chunk)) => {
                        if buf.len().saturating_add(chunk.len()) > max_bytes {
                            return Err(BodyReadError::PayloadTooLarge { limit: max_bytes });
                        }
                        buf.extend_from_slice(&chunk);
                    }
                    Ok(Data::Retry) => {
                        return Err(BodyReadError::ReadFailed(String::from(
                            "request body stream is not ready",
                        )));
                    }
                    Err(err) => return Err(BodyReadError::ReadFailed(err.to_string())),
                }
            }
            Ok(buf)
        }
        Some(SendSafeBody::ChunkedStream(Some(mut iter))) => {
            let mut buf = Vec::new();
            for item in iter.by_ref() {
                match item {
                    Ok(ChunkedData::Data(chunk, _)) => {
                        if buf.len().saturating_add(chunk.len()) > max_bytes {
                            return Err(BodyReadError::PayloadTooLarge { limit: max_bytes });
                        }
                        buf.extend_from_slice(&chunk);
                    }
                    Ok(ChunkedData::DataEnded) => break,
                    Ok(_) => {}
                    Err(err) => return Err(BodyReadError::ReadFailed(err.to_string())),
                }
            }
            Ok(buf)
        }
        Some(_) => Ok(Vec::new()),
    }
}

fn resolve_writer_response<F: std::future::Future<Output = McpHttpResponse>>(
    fut: F,
) -> McpHttpResponse {
    #[cfg(not(target_family = "wasm"))]
    {
        foundation_core::valtron::block_on_future_scoped(fut)
    }
    #[cfg(target_family = "wasm")]
    {
        let mut fut = Box::pin(fut);
        let waker = Waker::noop();
        let mut cx = Context::from_waker(waker);
        match fut.as_mut().poll(&mut cx) {
            Poll::Ready(resp) => resp,
            Poll::Pending => jsonrpc_error_response(
                500,
                -32603,
                "synchronous ServeWriter cannot await pending async MCP tool",
            ),
        }
    }
}

fn write_response_to_writer(
    conn: &mut impl std::io::Write,
    response: &McpHttpResponse,
) -> Result<(), foundation_errstacks::ErrorTrace<ServeError>> {
    let outgoing = SimpleOutgoingResponse::builder()
        .with_status(status_from_code(response.status))
        .add_header(SimpleHeader::CONTENT_TYPE, response.content_type)
        .add_header(SimpleHeader::CONNECTION, "close")
        .with_body(if response.body.is_empty() {
            SendSafeBody::None
        } else {
            SendSafeBody::Bytes(response.body.clone())
        })
        .build()
        .map_err(|e| ServeError::InternalError {
            status: 500,
            reason: e.to_string(),
        })?;

    Http11::response(outgoing)
        .http_render_to_writer(conn)
        .map(|_| ())
        .map_err(|e| {
            ServeError::InternalError {
                status: 500,
                reason: e.to_string(),
            }
            .into()
        })
}
