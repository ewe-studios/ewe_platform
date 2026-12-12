//! Request ID middleware — propagates or generates X-Request-Id.

use foundation_netio::shared::http::{SimpleHeader, SimpleIncomingRequest};

use crate::shared::context::Ctx;
use crate::shared::middleware::{MiddlewareResult, RequestMiddleware};

/// Middleware that ensures every request has an X-Request-Id header.
///
/// If the client sends X-Request-Id, it's propagated. Otherwise, a new
/// UUID v4 comes from the entropy source of the request's [`Ctx`]. The ID is
/// stored in the request for downstream use.
pub struct RequestIdMiddleware;

impl RequestMiddleware for RequestIdMiddleware {
    fn handle(&self, _ctx: &Ctx, req: &mut SimpleIncomingRequest) -> MiddlewareResult {
        let has_id = req
            .headers
            .iter()
            .any(|(k, _)| format!("{k}").eq_ignore_ascii_case("x-request-id"));

        if !has_id {
            let generated = ctx
                .require_env()
                .map_err(|error| error.to_string())
                .and_then(|env| {
                    foundation_compact::uuid::UuidV4::from_entropy(|bytes| {
                        env.entropy().fill(bytes)
                    })
                    .map_err(|error| error.to_string())
                });
            match generated {
                Ok(id) => {
                    req.headers
                        .insert(SimpleHeader::custom("X-Request-Id"), vec![id.to_string()]);
                }
                // A request without an ID is still a valid request, so this is a
                // warning, not a failure. The cause is a missing effect
                // environment or an entropy source that the platform cannot
                // supply; the caller cannot fix that per request.
                Err(e) => {
                    tracing::warn!(error = %e, "Cannot generate a request ID");
                }
            }
        }

        MiddlewareResult::Continue
    }
}
