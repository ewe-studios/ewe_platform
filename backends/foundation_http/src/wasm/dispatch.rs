//! wasm-specific dispatch logic for `HttpApp`.
//!
//! WHY: `dispatch_cf` and `dispatch_web` return `web_sys::Response` and
//! depend on wasm-specific types (`CfConn`, `WebConn`), so they live in the
//! wasm module rather than `shared/app` to avoid polluting shared code with
//! target-specific logic.
//!
//! WHAT: Extension traits `HttpAppCfDispatch` and `HttpAppWebDispatch` that add
//! `dispatch_cf` and `dispatch_web` methods to `HttpApp<Arc<dyn CfServe>>` and
//! `HttpApp<Arc<dyn WebServe>>` respectively.

use std::sync::Arc;

use foundation_netio::shared::http::{
    Extensions, SendSafeBody, SimpleHeader, SimpleHeaders, SimpleIncomingRequest,
};

use crate::shared::app::HttpApp;
use crate::shared::context::Ctx;
use crate::shared::middleware::{
    apply_response_head_hooks, notify_response_complete, RequestAction, RequestMeta, ResponseHead,
    ResponseSummary,
};
use crate::shared::router::RouteMiss;
use crate::shared::serve::{status_from_code, ServeError};
use crate::shared::serve_web::WebServe;
use crate::shared::web_conn::{WebConn, WebConnectionResult};
use crate::wasm::cf_conn::{CfConn, CfConnectionResult};
use crate::wasm::serve_cf::CfServe;

/// Build a `web_sys::Response` that carries only a status and a short text body.
pub(crate) fn web_status_response(
    status: u16,
    text: &str,
) -> Result<web_sys::Response, foundation_errstacks::ErrorTrace<ServeError>> {
    let mut conn = WebConn::new();
    conn.set_status(status);
    conn.set_header("content-type", "text/plain");
    conn.set_body(text.as_bytes().to_vec());
    conn.into_response().map_err(|e| {
        ServeError::InternalError {
            status: 500,
            reason: format!("{e:?}"),
        }
        .into()
    })
}

/// Build a 405 `web_sys::Response` that names the allowed methods.
fn web_method_not_allowed(
    allowed: &[String],
) -> Result<web_sys::Response, foundation_errstacks::ErrorTrace<ServeError>> {
    let mut conn = WebConn::new();
    conn.set_status(405);
    conn.set_header("content-type", "text/plain");
    conn.set_header("allow", &allowed.join(", "));
    conn.set_body(b"Method Not Allowed".to_vec());
    conn.into_response().map_err(|e| {
        ServeError::InternalError {
            status: 500,
            reason: format!("{e:?}"),
        }
        .into()
    })
}

/// Build a 405 `web_sys::Response` for the Cloudflare entry.
fn cf_method_not_allowed(
    allowed: &[String],
) -> Result<web_sys::Response, foundation_errstacks::ErrorTrace<ServeError>> {
    let mut conn = CfConn::new();
    conn.set_status(405);
    conn.set_header("content-type", "text/plain");
    conn.set_header("allow", &allowed.join(", "));
    conn.set_body(b"Method Not Allowed".to_vec());
    conn.into_response().map_err(|e| {
        ServeError::InternalError {
            status: 500,
            reason: format!("{e:?}"),
        }
        .into()
    })
}

/// Build a `web_sys::Response` that carries only a status and a short text body
/// for the Cloudflare entry.
pub(crate) fn cf_status_response(
    status: u16,
    text: &str,
) -> Result<web_sys::Response, foundation_errstacks::ErrorTrace<ServeError>> {
    let mut conn = CfConn::new();
    conn.set_status(status);
    conn.set_header("content-type", "text/plain");
    conn.set_body(text.as_bytes().to_vec());
    conn.into_response().map_err(|e| {
        ServeError::InternalError {
            status: 500,
            reason: format!("{e:?}"),
        }
        .into()
    })
}

fn headers_to_simple(headers: &[(String, String)]) -> SimpleHeaders {
    let mut out = SimpleHeaders::new();
    for (k, v) in headers {
        out.entry(SimpleHeader::custom(k)).or_default().push(v.clone());
    }
    out
}

fn simple_to_headers(headers: &SimpleHeaders) -> Vec<(String, String)> {
    headers
        .iter()
        .map(|(k, vals)| (k.to_string(), vals.join(", ")))
        .collect()
}

/// Extension trait for dispatching `HttpApp<Arc<dyn CfServe>>`.
pub trait HttpAppCfDispatch {
    /// Dispatch a request through middleware and router, returning a `web_sys::Response`.
    fn dispatch_cf(
        &self,
        ctx: Ctx,
        req: SimpleIncomingRequest,
    ) -> impl std::future::Future<
        Output = Result<web_sys::Response, foundation_errstacks::ErrorTrace<ServeError>>,
    > + '_;
}

impl HttpAppCfDispatch for HttpApp<Arc<dyn CfServe>> {
    async fn dispatch_cf(
        &self,
        ctx: Ctx,
        mut req: SimpleIncomingRequest,
    ) -> Result<web_sys::Response, foundation_errstacks::ErrorTrace<ServeError>> {
        let start = ctx.clock().now();
        let method = req.method.clone();
        let path = req.request_uri.path().to_string();

        // Run async HttpMiddleware::on_request chain
        for (idx, mw) in self.middleware_chain().iter().enumerate() {
            match mw.on_request(&ctx, &mut req).await {
                RequestAction::Continue | RequestAction::Interim(_) => {}
                RequestAction::ShortCircuit(mut response) => {
                    let req_meta = RequestMeta::from_request(&req);
                    let mut head = ResponseHead {
                        status: response.status.clone(),
                        headers: response.headers.clone(),
                    };
                    let _ = apply_response_head_hooks(
                        &self.middleware_chain()[..idx],
                        &ctx,
                        &req_meta,
                        &mut head,
                    );
                    response.status = head.status.clone();
                    response.headers = head.headers;

                    let status_code: usize = response.status.clone().into();
                    let body_bytes = match &response.body {
                        Some(SendSafeBody::Text(s)) => s.as_bytes().to_vec(),
                        Some(SendSafeBody::Bytes(b)) => b.clone(),
                        _ => Vec::new(),
                    };
                    let bytes_written = body_bytes.len() as u64;
                    let mut conn = CfConn::new();
                    conn.set_status(status_code as u16);
                    for (k, vals) in &response.headers {
                        conn.set_header(&k.to_string(), &vals.join(", "));
                    }
                    conn.set_body(body_bytes);

                    let elapsed_ms = u64::try_from(
                        ctx.clock()
                            .now()
                            .saturating_duration_since(start)
                            .as_millis(),
                    )
                    .unwrap_or(u64::MAX);
                    notify_response_complete(
                        self.middleware_chain(),
                        &ctx,
                        &ResponseSummary {
                            status: head.status,
                            bytes_written,
                            elapsed_ms,
                            error: None,
                        },
                    );

                    return conn.into_response().map_err(|e| {
                        ServeError::InternalError {
                            status: 500,
                            reason: format!("{e:?}"),
                        }
                        .into()
                    });
                }
            }
        }

        let req_meta = RequestMeta::from_request(&req);

        // Dispatch to router and preserve RouteParams in req.extensions.
        let (handler, params) = match self.router.lookup_with_params(&method, &path) {
            Ok(matched) => matched,
            Err(RouteMiss::MethodNotAllowed(allowed)) => {
                return cf_method_not_allowed(&allowed);
            }
            Err(_) => return cf_status_response(404, "Not Found"),
        };
        req.extensions
            .get_or_insert_with(Extensions::default)
            .insert(params);

        // Execute handler (async)
        let mut conn = CfConn::new();
        let result = handler.serve_cf(ctx.clone(), req, &mut conn).await;

        match result {
            CfConnectionResult::Ok => {
                if !self.middleware_chain().is_empty() {
                    let mut head = ResponseHead {
                        status: status_from_code(conn.status),
                        headers: headers_to_simple(&conn.headers),
                    };
                    if let Some(mut encoder) =
                        apply_response_head_hooks(self.middleware_chain(), &ctx, &req_meta, &mut head)
                    {
                        if let Some(body) = conn.body.take() {
                            let mut encoded = encoder.encode(&body).map_err(|e| {
                                ServeError::InternalError {
                                    status: 500,
                                    reason: e.to_string(),
                                }
                            })?;
                            let tail = encoder.finish().map_err(|e| ServeError::InternalError {
                                status: 500,
                                reason: e.to_string(),
                            })?;
                            encoded.extend_from_slice(&tail);
                            conn.body = Some(encoded);
                        }
                    }
                    conn.status = u16::try_from(head.status.clone().into_usize()).unwrap_or(conn.status);
                    conn.headers = simple_to_headers(&head.headers);
                    let bytes_written = conn.body.as_ref().map_or(0, |b| b.len() as u64);
                    let elapsed_ms = u64::try_from(
                        ctx.clock()
                            .now()
                            .saturating_duration_since(start)
                            .as_millis(),
                    )
                    .unwrap_or(u64::MAX);
                    notify_response_complete(
                        self.middleware_chain(),
                        &ctx,
                        &ResponseSummary {
                            status: head.status,
                            bytes_written,
                            elapsed_ms,
                            error: None,
                        },
                    );
                }
                conn.into_response().map_err(|e| {
                    ServeError::InternalError {
                        status: 500,
                        reason: format!("{e:?}"),
                    }
                    .into()
                })
            }
            CfConnectionResult::Close(err) => Err(err.unwrap_or_else(|| {
                ServeError::InternalError {
                    status: 500,
                    reason: "handler closed connection".into(),
                }
                .into()
            })),
        }
    }
}

/// Extension trait for dispatching `HttpApp<Arc<dyn WebServe>>`.
pub trait HttpAppWebDispatch {
    /// Dispatch a request through middleware and router, returning a `web_sys::Response`.
    fn dispatch_web(
        &self,
        ctx: Ctx,
        req: SimpleIncomingRequest,
    ) -> impl std::future::Future<
        Output = Result<web_sys::Response, foundation_errstacks::ErrorTrace<ServeError>>,
    > + '_;
}

impl HttpAppWebDispatch for HttpApp<Arc<dyn WebServe>> {
    async fn dispatch_web(
        &self,
        ctx: Ctx,
        mut req: SimpleIncomingRequest,
    ) -> Result<web_sys::Response, foundation_errstacks::ErrorTrace<ServeError>> {
        let start = ctx.clock().now();
        let method = req.method.clone();
        let path = req.request_uri.path().to_string();

        // Run async HttpMiddleware::on_request chain
        for (idx, mw) in self.middleware_chain().iter().enumerate() {
            match mw.on_request(&ctx, &mut req).await {
                RequestAction::Continue | RequestAction::Interim(_) => {}
                RequestAction::ShortCircuit(mut response) => {
                    let req_meta = RequestMeta::from_request(&req);
                    let mut head = ResponseHead {
                        status: response.status.clone(),
                        headers: response.headers.clone(),
                    };
                    let _ = apply_response_head_hooks(
                        &self.middleware_chain()[..idx],
                        &ctx,
                        &req_meta,
                        &mut head,
                    );
                    response.status = head.status.clone();
                    response.headers = head.headers;

                    let status_code: usize = response.status.clone().into();
                    let body_bytes = match &response.body {
                        Some(SendSafeBody::Text(s)) => s.as_bytes().to_vec(),
                        Some(SendSafeBody::Bytes(b)) => b.clone(),
                        _ => Vec::new(),
                    };
                    let bytes_written = body_bytes.len() as u64;
                    let mut conn = WebConn::new();
                    conn.set_status(status_code as u16);
                    for (k, vals) in &response.headers {
                        conn.set_header(&k.to_string(), &vals.join(", "));
                    }
                    conn.set_body(body_bytes);

                    let elapsed_ms = u64::try_from(
                        ctx.clock()
                            .now()
                            .saturating_duration_since(start)
                            .as_millis(),
                    )
                    .unwrap_or(u64::MAX);
                    notify_response_complete(
                        self.middleware_chain(),
                        &ctx,
                        &ResponseSummary {
                            status: head.status,
                            bytes_written,
                            elapsed_ms,
                            error: None,
                        },
                    );

                    return conn.into_response().map_err(|e| {
                        ServeError::InternalError {
                            status: 500,
                            reason: format!("{e:?}"),
                        }
                        .into()
                    });
                }
            }
        }

        let req_meta = RequestMeta::from_request(&req);

        // Dispatch to router and preserve RouteParams in req.extensions.
        let (handler, params) = match self.router.lookup_with_params(&method, &path) {
            Ok(matched) => matched,
            Err(RouteMiss::MethodNotAllowed(allowed)) => {
                return web_method_not_allowed(&allowed);
            }
            Err(_) => return web_status_response(404, "Not Found"),
        };
        req.extensions
            .get_or_insert_with(Extensions::default)
            .insert(params);

        // Execute handler (async)
        let mut conn = WebConn::new();
        let result = handler.serve_web(ctx.clone(), req, &mut conn).await;

        match result {
            WebConnectionResult::Ok => {
                if !self.middleware_chain().is_empty() {
                    let mut head = ResponseHead {
                        status: status_from_code(conn.status),
                        headers: headers_to_simple(&conn.headers),
                    };
                    if let Some(mut encoder) =
                        apply_response_head_hooks(self.middleware_chain(), &ctx, &req_meta, &mut head)
                    {
                        if let Some(body) = conn.body.take() {
                            let mut encoded = encoder.encode(&body).map_err(|e| {
                                ServeError::InternalError {
                                    status: 500,
                                    reason: e.to_string(),
                                }
                            })?;
                            let tail = encoder.finish().map_err(|e| ServeError::InternalError {
                                status: 500,
                                reason: e.to_string(),
                            })?;
                            encoded.extend_from_slice(&tail);
                            conn.body = Some(encoded);
                        }
                    }
                    conn.status = u16::try_from(head.status.clone().into_usize()).unwrap_or(conn.status);
                    conn.headers = simple_to_headers(&head.headers);
                    let bytes_written = conn.body.as_ref().map_or(0, |b| b.len() as u64);
                    let elapsed_ms = u64::try_from(
                        ctx.clock()
                            .now()
                            .saturating_duration_since(start)
                            .as_millis(),
                    )
                    .unwrap_or(u64::MAX);
                    notify_response_complete(
                        self.middleware_chain(),
                        &ctx,
                        &ResponseSummary {
                            status: head.status,
                            bytes_written,
                            elapsed_ms,
                            error: None,
                        },
                    );
                }
                conn.into_response().map_err(|e| {
                    ServeError::InternalError {
                        status: 500,
                        reason: format!("{e:?}"),
                    }
                    .into()
                })
            }
            WebConnectionResult::Close(err) => Err(err.unwrap_or_else(|| {
                ServeError::InternalError {
                    status: 500,
                    reason: "handler closed connection".into(),
                }
                .into()
            })),
        }
    }
}
