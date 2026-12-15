//! Route verified owner requests to the single Durable Object for each managed policy.

use std::sync::Arc;

use foundation_deployment_cloudflare::personal_policy::{
    PersonalPolicyClient, PersonalPolicyError,
};
use foundation_netio::HttpClientBuilder;
use worker::{Env, Method, Request, RequestInit, Response, State};

use crate::shared::{
    cloudflare::personal_grants::{GrantCoordinator, GrantError, GrantPolicy},
    personal_host::{PersonalGrant, PersonalHostKey, GRANT_PATH},
    Secret,
};

const VERIFIED_USER: &str = "ewe-grant-owner";

fn binding(env: &Env, name: &str) -> worker::Result<String> {
    Ok(env.var(name)?.to_string())
}

fn host(env: &Env) -> worker::Result<PersonalHostKey> {
    PersonalHostKey::new(
        &binding(env, "EWE_SANDBOX_ACCOUNT_ID")?,
        &binding(env, "EWE_SANDBOX_OWNER_EMAIL")?,
        &binding(env, "EWE_SANDBOX_HOST_NAME")?,
    )
    .map_err(|_| worker::Error::RustError("invalid personal host bindings".into()))
}

fn object_name(env: &Env) -> worker::Result<String> {
    let application = binding(env, "EWE_SANDBOX_ACCESS_APPLICATION")?;
    let policy = binding(env, "EWE_SANDBOX_GRANT_POLICY")?;
    Ok(format!("personal-grants/{application}/{policy}"))
}

/// Submit the verified user's request to the managed policy's private Durable Object.
///
/// # Errors
/// Returns an error if routing or the Durable Object request fails.
pub async fn forward(
    env: &Env,
    mut request: Request,
    user: &str,
    limit: usize,
) -> worker::Result<Response> {
    if request.method() != Method::Post {
        return Response::error("use POST to grant access", 405);
    }
    if !user.eq_ignore_ascii_case(host(env)?.owner()) {
        return Response::error("only the personal Worker owner can grant access", 403);
    }
    let Ok(bytes) = super::read_bounded_body(&mut request, limit).await else {
        return Response::error("invalid grant request body", 400);
    };
    let Ok(name) = object_name(env) else {
        return Response::error("configure the personal grant coordinator", 503);
    };
    let headers = worker::Headers::new();
    headers.set(VERIFIED_USER, user)?;
    let mut init = RequestInit::new();
    init.with_method(Method::Post)
        .with_headers(headers)
        .with_body(Some(
            worker::js_sys::Uint8Array::from(bytes.as_slice()).into(),
        ));
    let forwarded = Request::new_with_init(&format!("https://sandbox.rpc{GRANT_PATH}"), &init)?;
    env.durable_object(super::INDEX_BINDING)?
        .get_by_name(&name)?
        .fetch_with_request(forwarded)
        .await
}

/// Durable state for one policy shared by all authorized clients.
pub struct PersonalGrantObject {
    coordinator: GrantCoordinator,
    env: Env,
}

impl PersonalGrantObject {
    /// Select this handler only for the private instance assigned to the configured policy.
    #[must_use]
    pub fn for_state(state: &State, env: &Env, max_reconcile_rounds: usize) -> Option<Self> {
        let namespace = env.durable_object(super::INDEX_BINDING).ok()?;
        let id = namespace.id_from_name(&object_name(env).ok()?).ok()?;
        if id.to_string() != state.id().to_string() {
            return None;
        }
        Some(Self {
            coordinator: GrantCoordinator::new(
                Arc::new(super::WorkerStorage::new(state.storage())),
                max_reconcile_rounds,
            ),
            env: env.clone(),
        })
    }

    /// Apply the grant and return only after Cloudflare confirms the policy.
    ///
    /// # Errors
    /// Returns an error for missing bindings or an invalid response.
    pub async fn fetch(&self, mut req: Request, limit: usize) -> worker::Result<Response> {
        if req.method() != Method::Post || req.path() != GRANT_PATH {
            return Response::error("unknown grant operation", 404);
        }
        let Some(user) = req.headers().get(VERIFIED_USER)? else {
            return Response::error("missing verified owner", 403);
        };
        let owner = host(&self.env)?;
        if !user.eq_ignore_ascii_case(owner.owner()) {
            return Response::error("only the personal Worker owner can grant access", 403);
        }
        let Ok(bytes) = super::read_bounded_body(&mut req, limit).await else {
            return Response::error("invalid grant payload", 400);
        };
        let Ok(mut grant) = serde_json::from_slice::<PersonalGrant>(&bytes) else {
            return Response::error("supply one exact email", 400);
        };
        grant.email.make_ascii_lowercase();
        let Ok(secret) = self.env.secret("EWE_SANDBOX_GRANT_POLICY_TOKEN") else {
            return Response::error("configure the scoped policy credential", 503);
        };
        let client = PersonalPolicyClient {
            account: owner.account(),
            application: &binding(&self.env, "EWE_SANDBOX_ACCESS_APPLICATION")?,
            audience: &binding(&self.env, "EWE_SANDBOX_ACCESS_AUDIENCE")?,
            worker_tag: &binding(&self.env, "EWE_SANDBOX_GRANT_WORKER_TAG")?,
            policy: &binding(&self.env, "EWE_SANDBOX_GRANT_POLICY")?,
            token: &Secret::new(secret.to_string()),
            base_url: "https://api.cloudflare.com/client/v4",
            http: HttpClientBuilder::new().max_redirects(0).build(),
        };
        match self
            .coordinator
            .grant(&owner, &user, &grant.email, &client)
            .await
        {
            Ok(()) => Response::from_json(&grant),
            Err(GrantError::Forbidden) => Response::error("grant denied", 403),
            Err(GrantError::InvalidEmail) => Response::error("invalid email", 400),
            Err(GrantError::Storage | GrantError::Provider | GrantError::Conflict) => {
                Response::error("grant verification failed", 503)
            }
        }
    }
}

impl GrantPolicy for PersonalPolicyClient<'_> {
    async fn ensure_emails(&self, emails: &[String]) -> Result<(), GrantError> {
        PersonalPolicyClient::ensure_emails(self, emails)
            .await
            .map_err(|error| match error {
                PersonalPolicyError::Verification | PersonalPolicyError::PolicyChanged => {
                    GrantError::Conflict
                }
                _ => GrantError::Provider,
            })
    }
}
