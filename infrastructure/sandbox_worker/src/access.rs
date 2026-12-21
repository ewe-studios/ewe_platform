//! Authenticate the personal Worker against its configured Access application.

use std::sync::OnceLock;

use foundation_auth::client_auth::AuthMethod;
use foundation_auth::{AccessAssertionConfig, AccessAssertionVerifier};
use foundation_netio::HttpClientBuilder;
use foundation_sandbox::host_client::{HostIdentity, HOST_IDENTITY_BINDING};
use foundation_sandbox::shared::cloudflare::routing::{forwards_exec_caller, EXEC_CALLER_HEADER};
use foundation_sandbox::shared::cloudflare::workload::WorkloadOwner;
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
    let Ok(user) = verifier.lock().await.verify_user(&assertion).await else {
        return super::connect_error_response(&request, &[], SandboxError::Unauthorized);
    };

    use foundation_sandbox::shared::personal_host::PersonalHostSession;
    let Ok(host) = super::personal_host_key(&env) else {
        return Response::error("the deployment has no verified owner binding", 503);
    };

    if request.path() == foundation_sandbox::shared::personal_host::GRANT_PATH {
        return foundation_sandbox::cloudflare::grants::forward(
            &env,
            request,
            &user.email,
            super::limits().max_error_message,
        )
        .await;
    }
    if request.path() == foundation_sandbox::shared::personal_host::SESSION_PATH {
        if request.method() != worker::Method::Get {
            return Response::error("use GET to read the session identity", 405);
        }
        let (Ok(application), Ok(audience)) = (
            env.var("EWE_SANDBOX_ACCESS_APPLICATION"),
            env.var("EWE_SANDBOX_ACCESS_AUDIENCE"),
        ) else {
            return Response::error("the deployment has no verified owner binding", 503);
        };
        let mut response = Response::from_json(&PersonalHostSession {
            host,
            signed_in_email: user.email.to_ascii_lowercase(),
            application: application.to_string(),
            audience: audience.to_string(),
        })?;
        response.headers_mut().set("Cache-Control", "no-store")?;
        return Ok(response);
    }

    let is_owner = host.owner().eq_ignore_ascii_case(&user.email);
    #[cfg(feature = "agent")]
    if super::is_agent_path(&request.path()) && !is_owner {
        return super::connect_error_response(&request, &[], SandboxError::Unauthorized);
    }

    let mut request = request.clone_mut()?;
    let command_caller = forwards_exec_caller(&request.path());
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
    let caller = if is_owner || command_caller {
        let AuthMethod::Jwt { issuer } = &user.principal.method else {
            return super::connect_error_response(&request, &[], SandboxError::Unauthorized);
        };
        let project = env
            .var(HOST_IDENTITY_BINDING)?
            .to_string()
            .parse::<HostIdentity>()
            .map_err(|error| worker::Error::RustError(error.to_string()))?;
        Some(WorkloadOwner::from_access(
            project,
            issuer,
            &user.principal.subject,
        ))
    } else {
        None
    };
    if command_caller {
        if let Some(caller) = &caller {
            headers.set(EXEC_CALLER_HEADER, &serde_json::to_string(caller)?)?;
        }
    }
    let owner = if is_owner { caller.as_ref() } else { None };
    super::handle_authorized(request, env, owner).await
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
