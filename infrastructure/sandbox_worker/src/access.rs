//! Authenticate the personal Worker against its configured Access application.

use std::sync::OnceLock;

use foundation_auth::{AccessAssertionConfig, AccessAssertionVerifier};
use foundation_netio::HttpClientBuilder;
use foundation_sandbox::shared::error::SandboxError;
use futures::lock::Mutex;
use worker::{Env, Request, Response};

static VERIFIER: OnceLock<Option<Mutex<AccessAssertionVerifier>>> = OnceLock::new();

pub(super) async fn handle(request: Request, env: Env) -> worker::Result<Response> {
    let Some(assertion) = request.headers().get("cf-access-jwt-assertion")? else {
        return super::connect_error_response(&request, &[], SandboxError::Unauthorized);
    };
    let Some(verifier) = VERIFIER.get_or_init(|| verifier(&env)) else {
        return Response::error("personal Worker Access is not configured", 503);
    };
    if verifier.lock().await.verify(&assertion).await.is_err() {
        return super::connect_error_response(&request, &[], SandboxError::Unauthorized);
    }

    let mut request = request.clone_mut()?;
    let headers = request.headers_mut()?;
    let private: Vec<_> = headers
        .entries()
        .map(|(name, _)| name)
        .filter(|name| {
            name.starts_with("cf-access-")
                || name.starts_with("ewe-forwarded-")
                || matches!(name.as_str(), "authorization" | "cookie")
        })
        .collect();
    for name in private {
        headers.delete(&name)?;
    }
    super::handle_authorized(request, env).await
}

fn verifier(env: &Env) -> Option<Mutex<AccessAssertionVerifier>> {
    let team = env.var("EWE_SANDBOX_ACCESS_TEAM").ok()?.to_string();
    let audience = env.var("EWE_SANDBOX_ACCESS_AUDIENCE").ok()?.to_string();
    let config = AccessAssertionConfig::new(team, audience);
    let max_key_response_bytes = config.max_key_response_bytes;
    let verifier = AccessAssertionVerifier::new(
        config,
        HttpClientBuilder::new()
            .max_redirects(0)
            .max_body_size(Some(max_key_response_bytes))
            .build(),
        super::ctx(),
    )
    .ok()?;
    Some(Mutex::new(verifier))
}
