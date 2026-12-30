use std::sync::Arc;

use foundation_core::io::ioutils::SharedByteBufferStream;
use foundation_core::io::readers::Data;
use foundation_core::valtron::{collect_one, execute, from_future};
use foundation_errstacks::ErrorTrace;
use foundation_http::native::serve::{Serve, ServeFactory};
use foundation_http::shared::context::Ctx;
use foundation_http::shared::serve::{ConnectionResult, ServeError};
use foundation_http::{RawStream, SimpleIncomingRequest};
use foundation_netio::shared::http::{
    ChunkedData, Http11, RenderHttp, SendSafeBody, SimpleHeader, SimpleOutgoingResponse, Status,
};

use super::super::config::IdpConfig;
use super::super::services::{AuditSink, ProviderService, SecurityEventPublisher};
use super::super::storage::HandlerStorage;
use super::core::{HandlerResponse, IdpError, IdpHandlerCore};
use crate::shared::auth_session::memory::MemoryAuthSessionStore;
use foundation_db::{KeyValueStore, MemoryStorage, QueryStore};

/// Write JSON response with optional extra headers.
fn json_with_headers(
    conn: &mut impl std::io::Write,
    status: u16,
    body: &impl serde::Serialize,
    extra_headers: &[(String, String)],
) -> Result<(), ErrorTrace<ServeError>> {
    let bytes = serde_json::to_vec(body).map_err(|e| {
        ErrorTrace::new(ServeError::InternalError {
            status: 500,
            reason: e.to_string(),
        })
    })?;

    let mut builder = SimpleOutgoingResponse::builder()
        .with_status(status_code(status))
        .add_header(SimpleHeader::CONTENT_TYPE, "application/json");

    for (name, value) in extra_headers {
        builder = builder.add_header(name.clone(), value.clone());
    }

    let response = builder
        .with_body(SendSafeBody::Bytes(bytes))
        .build()
        .map_err(|e| {
            ErrorTrace::new(ServeError::InternalError {
                status: 500,
                reason: e.to_string(),
            })
        })?;

    Http11::response(response)
        .http_render_to_writer(conn)
        .map(|_| ())
        .map_err(|e| {
            ErrorTrace::new(ServeError::InternalError {
                status: 500,
                reason: e.to_string(),
            })
        })
}

fn status_code(code: u16) -> Status {
    match code {
        200 => Status::OK,
        202 => Status::Accepted,
        204 => Status::NoContent,
        206 => Status::PartialContent,
        302 => Status::Found,
        400 => Status::BadRequest,
        401 => Status::Unauthorized,
        403 => Status::Forbidden,
        404 => Status::NotFound,
        409 => Status::Conflict,
        413 => Status::Numbered(413, "Payload Too Large".into()),
        423 => Status::Numbered(423, "Locked".into()),
        429 => Status::TooManyRequests,
        500 => Status::InternalServerError,
        503 => Status::Numbered(503, "Service Unavailable".into()),
        n => Status::Numbered(n as usize, String::new()),
    }
}

/// The path prefix the OIDC routes are registered under. [`IdpServer`] stores
/// it in the app `Ctx` before it registers the routes, so
/// [`ServeAdapter::create`] can hand it to the handler core. The handlers build
/// the upstream callback URL from this value.
///
/// [`IdpServer`]: crate::server::IdpServer
#[derive(Clone, Debug)]
pub(crate) struct RoutePrefix(pub(crate) String);

/// Marker stored in the app `Ctx` to enable KV-backed social login routes.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SocialLoginEnabled(pub(crate) bool);

/// Serves the `IdP` routes over the handlers in [`IdpHandlerCore`].
///
/// `KV` is the cache type of the [`HandlerStorage`] the app's `Ctx`
/// holds (as `Arc<HandlerStorage<KV>>`, which is how [`IdpServer::http_app`]
/// stores it).
///
/// [`IdpServer::http_app`]: crate::server::IdpServer::http_app
pub struct ServeAdapter<KV: KeyValueStore + Clone + 'static = MemoryStorage> {
    core: Arc<IdpHandlerCore<KV>>,
}

impl<KV: KeyValueStore + Clone + 'static> Serve for ServeAdapter<KV> {
    // One dispatch function: reading the body, routing and writing the response
    // stay together so the flow is read top to bottom.
    #[allow(clippy::too_many_lines)]
    fn serve(
        &self,
        _ctx: Ctx,
        mut req: SimpleIncomingRequest,
        mut conn: SharedByteBufferStream<RawStream>,
    ) -> ConnectionResult {
        // The handlers parse whole form/JSON bodies, so read the (lazily
        // streamed) body here, bounded by the configured limit.
        let limit = self.core.config().max_request_body_bytes;
        let result = match read_body_bounded(req.body.take(), limit) {
            Ok(bytes) => {
                req.body = Some(SendSafeBody::Bytes(bytes));
                run_sync(self.core.clone(), req)
            }
            Err(e) => Err(e),
        };

        match result {
            Ok(HandlerResponse {
                status,
                body,
                headers,
            }) => {
                let err_body: serde_json::Value = body;
                match json_with_headers(&mut conn, status, &err_body, &headers) {
                    Ok(()) => ConnectionResult::Keep,
                    Err(e) => ConnectionResult::Close(Some(e)),
                }
            }
            Err(IdpError::BadRequest(msg)) => {
                let err = serde_json::json!({
                    "error": "bad_request",
                    "error_description": msg,
                });
                match json_with_headers(&mut conn, 400, &err, &[]) {
                    Ok(()) => ConnectionResult::Keep,
                    Err(e) => ConnectionResult::Close(Some(e)),
                }
            }
            Err(IdpError::Unauthorized(msg)) => {
                let err = serde_json::json!({
                    "error": "invalid_token",
                    "error_description": msg,
                });
                match json_with_headers(&mut conn, 401, &err, &[]) {
                    Ok(()) => ConnectionResult::Keep,
                    Err(e) => ConnectionResult::Close(Some(e)),
                }
            }
            Err(IdpError::Forbidden(msg)) => {
                let err = serde_json::json!({
                    "error": "forbidden",
                    "error_description": msg,
                });
                match json_with_headers(&mut conn, 403, &err, &[]) {
                    Ok(()) => ConnectionResult::Keep,
                    Err(e) => ConnectionResult::Close(Some(e)),
                }
            }
            Err(IdpError::NotFound(msg)) => {
                let err = serde_json::json!({
                    "error": "not_found",
                    "error_description": msg,
                });
                match json_with_headers(&mut conn, 404, &err, &[]) {
                    Ok(()) => ConnectionResult::Keep,
                    Err(e) => ConnectionResult::Close(Some(e)),
                }
            }
            Err(IdpError::Conflict(msg)) => {
                let err = serde_json::json!({
                    "error": "conflict",
                    "error_description": msg,
                });
                match json_with_headers(&mut conn, 409, &err, &[]) {
                    Ok(()) => ConnectionResult::Keep,
                    Err(e) => ConnectionResult::Close(Some(e)),
                }
            }
            Err(IdpError::Locked(retry_not_before)) => {
                let err = serde_json::json!({
                    "error": "account_locked",
                    "error_description": format!("Account locked until {retry_not_before}"),
                });
                let headers = vec![(
                    "x-retry-not-before".to_string(),
                    retry_not_before.to_string(),
                )];
                match json_with_headers(&mut conn, 423, &err, &headers) {
                    Ok(()) => ConnectionResult::Keep,
                    Err(e) => ConnectionResult::Close(Some(e)),
                }
            }
            Err(IdpError::TooManyRequests(retry_not_before)) => {
                let err = serde_json::json!({
                    "error": "too_many_requests",
                    "error_description": format!("Retry after {retry_not_before}"),
                });
                let headers = vec![(
                    "x-retry-not-before".to_string(),
                    retry_not_before.to_string(),
                )];
                match json_with_headers(&mut conn, 429, &err, &headers) {
                    Ok(()) => ConnectionResult::Keep,
                    Err(e) => ConnectionResult::Close(Some(e)),
                }
            }
            Err(IdpError::PayloadTooLarge(limit)) => {
                let err = serde_json::json!({
                    "error": "payload_too_large",
                    "error_description": format!("Request body larger than {limit} bytes"),
                });
                match json_with_headers(&mut conn, 413, &err, &[]) {
                    Ok(()) => ConnectionResult::Close(None),
                    Err(e) => ConnectionResult::Close(Some(e)),
                }
            }
            Err(IdpError::Internal(msg)) => {
                let err = serde_json::json!({
                    "error": "server_error",
                    "error_description": msg,
                });
                match json_with_headers(&mut conn, 500, &err, &[]) {
                    Ok(()) => ConnectionResult::Keep,
                    Err(e) => ConnectionResult::Close(Some(e)),
                }
            }
            Err(IdpError::AuditUnavailable(msg)) => {
                let err = serde_json::json!({
                    "error": "audit_unavailable",
                    "error_description": msg,
                });
                match json_with_headers(&mut conn, 503, &err, &[]) {
                    Ok(()) => ConnectionResult::Keep,
                    Err(e) => ConnectionResult::Close(Some(e)),
                }
            }
            Err(IdpError::ServiceUnavailable(msg)) => {
                let err = serde_json::json!({
                    "error": "service_unavailable",
                    "error_description": msg,
                });
                match json_with_headers(&mut conn, 503, &err, &[]) {
                    Ok(()) => ConnectionResult::Keep,
                    Err(e) => ConnectionResult::Close(Some(e)),
                }
            }
        }
    }
}

impl<KV: KeyValueStore + Clone + 'static> ServeFactory for ServeAdapter<KV> {
    /// # Panics
    ///
    /// If the `Ctx` holds no `IdpConfig` or no
    /// `Arc<HandlerStorage<KV>>` (a misconfigured app; serving without storage
    /// would answer every request as if the database were empty).
    fn create(ctx: &Ctx) -> Self {
        let config = ctx
            .get::<IdpConfig>()
            .expect("IdpConfig must be in the Ctx");
        // The ctx keys values by type and wraps each in its own `Arc`, so the
        // stored `Arc<HandlerStorage<KV>>` comes back as `Arc<Arc<…>>`.
        let storage = ctx
            .get::<Arc<HandlerStorage<KV>>>()
            .map(|stored| Arc::clone(&*stored))
            .expect("Arc<HandlerStorage<KV>> must be in the Ctx");
        // The core keeps this ctx, so every `IdP` read uses the clock the host
        // chose. Sessions live in the shared cache with the configured key, so
        // every route sees the same sessions.
        let mut core = IdpHandlerCore::new(config, storage, ctx.clone());
        if let Some(prefix) = ctx.get::<RoutePrefix>() {
            core = core.with_route_prefix(prefix.0.clone());
        }
        if let Some(social) = ctx.get::<Arc<MemoryAuthSessionStore>>() {
            core = core.with_social_login(Arc::clone(&*social));
        }
        if let Some(enabled) = ctx.get::<SocialLoginEnabled>() {
            if enabled.0 {
                core = core.with_social_login_enabled(true);
            }
        }
        if let Some(sink) = ctx.get::<Arc<dyn AuditSink>>() {
            core = core.with_audit_sink(Arc::clone(&*sink));
        }
        if let Some(publisher) = ctx.get::<Arc<dyn SecurityEventPublisher>>() {
            core = core.with_security_event_publisher(Arc::clone(&*publisher));
        }
        if let Some(service) = ctx.get::<Arc<ProviderService<dyn QueryStore>>>() {
            core = core.with_provider_service(Arc::clone(&*service));
        }
        if let Some(sender) = ctx.get::<Arc<dyn foundation_email::EmailSender>>() {
            core = core.with_email_sender(Arc::clone(&*sender));
        }
        Self {
            core: Arc::new(core),
        }
    }
}

/// `Serve::serve` is sync (`foundation_http`'s trait), so this is a sync
/// boundary: it runs the async dispatch on valtron and waits for its result.
fn run_sync<KV: KeyValueStore + Clone + 'static>(
    core: Arc<IdpHandlerCore<KV>>,
    req: SimpleIncomingRequest,
) -> Result<HandlerResponse, IdpError> {
    // The dispatch ctx is the core's ctx, so it reads the same injected clock.
    let ctx = core.ctx();
    let task = from_future(async move { core.dispatch(&ctx, &req).await });
    let stream = execute(task, None).map_err(|e| IdpError::Internal(format!("valtron: {e}")))?;
    // The handler's own `IdpError` is the response; only a missing result is
    // an executor failure.
    collect_one(stream).ok_or_else(|| IdpError::Internal("future produced no result".into()))?
}

/// Read a request body into memory, refusing more than `limit` bytes.
///
/// `IdP` bodies are small forms and JSON documents the handlers parse whole.
/// The streamed variants are read chunk by chunk and abandoned as soon as the
/// limit is passed.
fn read_body_bounded(body: Option<SendSafeBody>, limit: usize) -> Result<Vec<u8>, IdpError> {
    fn push(buf: &mut Vec<u8>, chunk: &[u8], limit: usize) -> Result<(), IdpError> {
        if buf.len() + chunk.len() > limit {
            return Err(IdpError::PayloadTooLarge(limit));
        }
        buf.extend_from_slice(chunk);
        Ok(())
    }
    let read_err = |e: &dyn std::fmt::Display| {
        IdpError::BadRequest(format!("failed to read request body: {e}"))
    };

    let mut buf = Vec::new();
    match body {
        None | Some(SendSafeBody::None) => {}
        Some(SendSafeBody::Text(t)) => push(&mut buf, t.as_bytes(), limit)?,
        Some(SendSafeBody::Bytes(b)) => push(&mut buf, &b, limit)?,
        Some(SendSafeBody::Stream(mut iter)) => {
            for item in iter.take().into_iter().flatten() {
                match item.map_err(|e| read_err(&e))? {
                    Data::Bytes(bytes) => push(&mut buf, &bytes, limit)?,
                    Data::Retry => {}
                }
            }
        }
        Some(SendSafeBody::ChunkedStream(mut iter)) => {
            for item in iter.take().into_iter().flatten() {
                match item.map_err(|e| read_err(&e))? {
                    ChunkedData::Data(bytes, _) => push(&mut buf, &bytes, limit)?,
                    ChunkedData::Trailers(_) | ChunkedData::DataEnded => {}
                }
            }
        }
        Some(SendSafeBody::LineFeedStream(_) | SendSafeBody::SseStream(_)) => {
            return Err(IdpError::BadRequest(
                "unsupported request body encoding".into(),
            ));
        }
    }
    Ok(buf)
}
