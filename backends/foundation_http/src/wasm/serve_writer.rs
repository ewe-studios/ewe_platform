//! Wasm request dispatch — routes `SimpleIncomingRequest` through
//! middleware and handler, returning a structured `WasmResponse`.

use std::borrow::Borrow;
use std::future::Future;
use std::sync::Arc;
#[cfg(target_family = "wasm")]
use std::task::{Context, Poll, Waker};

use foundation_errstacks::ErrorTrace;
use foundation_netio::shared::http::{
    Extensions, SendSafeBody, SimpleHeader, SimpleHeaders, SimpleIncomingRequest,
};

use crate::shared::app::HttpApp;
use crate::shared::context::Ctx;
use crate::shared::middleware::{
    apply_response_head_hooks, encode_in_memory_body, notify_response_complete, RequestAction,
    RequestMeta, ResponseHead, ResponseSummary,
};
use crate::shared::router::RouteMiss;
use crate::shared::serve::{status_from_code, ConnectionResult, ServeError, ServeWriter};
use crate::wasm::response::WasmResponse;
use crate::wasm::stream::WasmStream;

/// Poll an `HttpMiddleware::on_request` future to completion in the synchronous
/// writer path.
///
/// On native targets, uses `foundation_core::valtron::block_on_future_scoped` so
/// async middlewares resolve properly. On wasm targets, polls immediately once
/// without spinning.
fn resolve_request_action<F: Future<Output = RequestAction>>(fut: F) -> RequestAction {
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
            Poll::Ready(action) => action,
            Poll::Pending => RequestAction::ShortCircuit(
                foundation_netio::shared::http::SimpleOutgoingResponse::builder()
                    .with_status(foundation_netio::shared::http::Status::InternalServerError)
                    .with_body(SendSafeBody::Text(
                        "synchronous ServeWriter cannot await pending async middleware".into(),
                    ))
                    .build()
                    .expect("valid 500 response"),
            ),
        }
    }
}

/// The declared length of a sized request body, or `None` for a stream.
fn declared_body_len(body: Option<&SendSafeBody>) -> Option<usize> {
    match body {
        Some(SendSafeBody::Bytes(bytes)) => Some(bytes.len()),
        Some(SendSafeBody::Text(text)) => Some(text.len()),
        _ => None,
    }
}

/// A plain-text `WasmResponse` for a status.
fn status_response(status: u16, text: &str) -> WasmResponse {
    WasmResponse::new(status)
        .with_header("content-type", "text/plain")
        .with_body(text.as_bytes().to_vec())
}

/// Dispatch a request through the app's middleware and router,
/// returning a structured `WasmResponse` (status, body, headers).
///
/// # Errors
/// Returns a handler error or an error for an unsupported continuation.
pub fn handle_request(
    app: &HttpApp<Arc<dyn ServeWriter>>,
    req: SimpleIncomingRequest,
) -> Result<WasmResponse, ErrorTrace<ServeError>> {
    handle_request_with_bag(app.context(), app, req)
}

/// Apply response-phase middleware hooks (`on_response_head`, body encoding,
/// and `on_response_complete`) to a `WasmResponse`.
fn finalize_wasm_response(
    app: &HttpApp<Arc<dyn ServeWriter>>,
    ctx: &Ctx,
    req_meta: &RequestMeta,
    start: foundation_context::Instant,
    mut response: WasmResponse,
) -> Result<WasmResponse, ErrorTrace<ServeError>> {
    if !app.middleware_chain().is_empty() {
        let mut simple_headers = SimpleHeaders::new();
        for (k, v) in &response.headers {
            simple_headers
                .entry(SimpleHeader::custom(k))
                .or_default()
                .push(v.clone());
        }
        let mut head = ResponseHead {
            status: status_from_code(response.status),
            headers: simple_headers,
        };
        if let Some(encoder) =
            apply_response_head_hooks(app.middleware_chain(), ctx, req_meta, &mut head)
        {
            let raw_body = response.body.take().unwrap_or_default();
            let encoded = encode_in_memory_body(Some(encoder), raw_body).map_err(|e| {
                ServeError::InternalError {
                    status: 500,
                    reason: e.to_string(),
                }
            })?;
            response.body = Some(encoded);
        }
        response.status =
            u16::try_from(head.status.clone().into_usize()).unwrap_or(response.status);
        response.headers = head
            .headers
            .iter()
            .map(|(k, vals)| (k.to_string(), vals.join(", ")))
            .collect();
        let bytes_written = response.body.as_ref().map_or(0, |b| b.len() as u64);
        let elapsed_ms = u64::try_from(
            ctx.clock()
                .now()
                .saturating_duration_since(start)
                .as_millis(),
        )
        .unwrap_or(u64::MAX);
        notify_response_complete(
            app.middleware_chain(),
            ctx,
            &ResponseSummary {
                status: head.status,
                bytes_written,
                elapsed_ms,
                error: None,
            },
        );
    }
    Ok(response)
}

/// Dispatch a request with a custom context.
///
/// # Errors
/// Returns a handler error or an error for an unsupported continuation.
pub fn handle_request_with_bag(
    ctx: impl Borrow<Ctx>,
    app: &HttpApp<Arc<dyn ServeWriter>>,
    req: SimpleIncomingRequest,
) -> Result<WasmResponse, ErrorTrace<ServeError>> {
    let ctx = ctx.borrow();
    let start = ctx.clock().now();

    // The in-memory writer path refuses a sized body above its configured limit.
    if let Some(len) = declared_body_len(req.body.as_ref()) {
        if len > app.max_writer_body_bytes {
            return Ok(status_response(413, "Payload Too Large"));
        }
    }

    // Run middleware chain
    let (mut req, short_circuit) = run_middleware_writer(app, ctx, req);
    if let Some(response) = short_circuit {
        return Ok(response);
    }

    let method = req.method.clone();
    // Route on the path, not the full URL, exactly as the web and Cloudflare
    // bridges do. Read after `on_request` so middleware rewrites take effect.
    let path = req.request_uri.path().to_string();
    let req_meta = RequestMeta::from_request(&req);

    // Dispatch to router and preserve extracted RouteParams in req.extensions.
    let (handler, params) = match app.router.lookup_with_params(&method, &path) {
        Ok(matched) => matched,
        Err(RouteMiss::MethodNotAllowed(allowed)) => {
            let resp = status_response(405, "Method Not Allowed")
                .with_header("allow", allowed.join(", "));
            return finalize_wasm_response(app, ctx, &req_meta, start, resp);
        }
        Err(_) => {
            let resp = status_response(404, "Not Found");
            return finalize_wasm_response(app, ctx, &req_meta, start, resp);
        }
    };
    req.extensions
        .get_or_insert_with(Extensions::default)
        .insert(params);

    // Execute handler via serve_writer
    let mut stream = WasmStream::new();
    let result = handler.serve_writer(ctx, req, &mut stream);

    match result {
        ConnectionResult::Keep | ConnectionResult::Take => {
            let response = stream.into_wasm_response();
            finalize_wasm_response(app, ctx, &req_meta, start, response)
        }
        ConnectionResult::Close(err) => Err(err.unwrap_or_else(|| {
            ServeError::InternalError {
                status: 500,
                reason: "handler closed connection".into(),
            }
            .into()
        })),
        // The wasm path is synchronous: it cannot drive an async continuation.
        ConnectionResult::Async(_) => Err(ServeError::InternalError {
            status: 500,
            reason: "a handler returned ConnectionResult::Async, which the synchronous wasm path cannot drive".into(),
        }.into()),
    }
}

/// Run the middleware chain, returning the (possibly modified) request and an optional
/// short-circuit response. If `Some(WasmResponse)`, the caller should return it immediately.
#[must_use]
pub fn run_middleware_writer(
    app: &HttpApp<Arc<dyn ServeWriter>>,
    ctx: impl Borrow<Ctx>,
    mut req: SimpleIncomingRequest,
) -> (SimpleIncomingRequest, Option<WasmResponse>) {
    let ctx = ctx.borrow();
    let start = ctx.clock().now();
    for (idx, mw) in app.middleware_chain().iter().enumerate() {
        match resolve_request_action(mw.on_request(ctx, &mut req)) {
            RequestAction::Continue | RequestAction::Interim(_) => {}
            RequestAction::ShortCircuit(mut response) => {
                let req_meta = RequestMeta::from_request(&req);
                let mut head = ResponseHead {
                    status: response.status.clone(),
                    headers: response.headers.clone(),
                };
                let encoder = apply_response_head_hooks(
                    &app.middleware_chain()[..idx],
                    ctx,
                    &req_meta,
                    &mut head,
                );
                response.status = head.status.clone();
                response.headers = head.headers;

                let status_code: usize = response.status.clone().into();
                let raw_body = match &response.body {
                    Some(SendSafeBody::Text(s)) => s.as_bytes().to_vec(),
                    Some(SendSafeBody::Bytes(b)) => b.clone(),
                    _ => Vec::new(),
                };
                let (final_status, body_bytes, final_headers, encode_err) =
                    match encode_in_memory_body(encoder, raw_body) {
                        Ok(encoded) => (
                            u16::try_from(status_code).unwrap_or(500),
                            encoded,
                            response
                                .headers
                                .iter()
                                .map(|(k, v)| (k.to_string(), v.join(", ")))
                                .collect(),
                            None,
                        ),
                        Err(err) => {
                            let msg = err.to_string();
                            (
                                500,
                                msg.as_bytes().to_vec(),
                                vec![("content-type".to_string(), "text/plain".to_string())],
                                Some(msg),
                            )
                        }
                    };
                let bytes_written = body_bytes.len() as u64;
                let elapsed_ms = u64::try_from(
                    ctx.clock()
                        .now()
                        .saturating_duration_since(start)
                        .as_millis(),
                )
                .unwrap_or(u64::MAX);
                notify_response_complete(
                    app.middleware_chain(),
                    ctx,
                    &ResponseSummary {
                        status: if encode_err.is_some() {
                            foundation_netio::shared::http::Status::InternalServerError
                        } else {
                            head.status
                        },
                        bytes_written,
                        elapsed_ms,
                        error: encode_err,
                    },
                );
                return (
                    req,
                    Some(WasmResponse {
                        status: final_status,
                        body: Some(body_bytes),
                        headers: final_headers,
                    }),
                );
            }
        }
    }

    (req, None)
}
