//! The Durable Object that serves one agent instance.

use super::config::WorkerHostConfig;
use super::do_client::FORWARDED_PRINCIPAL_HEADER;
use super::object::AgentInstanceObject;
use crate::core::registry::ScopePolicy;
use crate::host::storage::verify_principal;
use foundation_sandbox::shared::personal_host::PersonalHostKey;
use futures::lock::Mutex;

use super::legacy_state;

/// The agent service backed by the Durable Object's SQL storage.
pub struct AgentDo {
    instance: AgentInstanceObject,
    env: worker::Env,
    ready: Mutex<bool>,
    migrate: bool,
    source_binding: String,
    principal: Option<String>,
}

impl AgentDo {
    /// Use the object state and the binding of the legacy sandbox class.
    #[must_use]
    pub fn new(state: worker::State, env: worker::Env, source_binding: impl Into<String>) -> Self {
        let migrate = env
            .var("AGENT_RPC_MIGRATE_SANDBOX_STATE")
            .is_ok_and(|value| value.to_string() == "1");
        Self {
            instance: AgentInstanceObject::new(state, env.clone()),
            env,
            ready: Mutex::new(false),
            migrate,
            source_binding: source_binding.into(),
            principal: None,
        }
    }

    /// Require the verified plane and its existing principal for every request.
    ///
    /// # Errors
    /// Reject a principal or object address that differs from this plane.
    pub fn for_plane(mut self, key: PersonalHostKey, binding: &str) -> worker::Result<Self> {
        if self.migrate {
            return Err(worker::Error::RustError(
                "a personal agent cannot import an older object".into(),
            ));
        }
        let principal = self.env.var("AGENT_RPC_LOCAL_PRINCIPAL")?.to_string();
        verify_principal(&key, &principal)
            .map_err(|error| worker::Error::RustError(error.to_string()))?;
        let namespace = self.env.durable_object(binding)?;
        if namespace.id_from_name(&principal)? != self.instance.state().id() {
            return Err(worker::Error::RustError("incorrect agent object".into()));
        }
        self.instance.bind_plane(key);
        self.principal = Some(principal);
        Ok(self)
    }

    /// Migrate the legacy state when enabled and serve the agent request.
    ///
    /// # Errors
    /// Returns a response error when migration or agent dispatch fails.
    pub async fn fetch(&self, request: worker::Request) -> worker::Result<worker::Response> {
        if let Some(principal) = &self.principal {
            if request.headers().get(FORWARDED_PRINCIPAL_HEADER)?.as_ref() != Some(principal) {
                return worker::Response::error(
                    "the agent principal does not match this plane",
                    403,
                );
            }
        }
        if self.migrate {
            let Some(subject) = request.headers().get(FORWARDED_PRINCIPAL_HEADER)? else {
                return worker::Response::error("the forwarded principal is absent", 401);
            };
            let mut ready = self.ready.lock().await;
            if !*ready {
                let state = self.instance.state();
                let source = state.id().name().ok_or_else(|| {
                    worker::Error::RustError("the agent object has no name".to_string())
                })?;
                self.instance.prepare().await?;
                let config = WorkerHostConfig::from_bindings(&self.env)
                    .map_err(|error| worker::Error::RustError(error.to_string()))?;
                // JSON can expand a text column when it escapes control bytes.
                let row_limit = config.max_request_bytes.saturating_mul(6);
                let scope = ScopePolicy::PerOwner.scope_for_subject(&subject);
                let imported = legacy_state::import(
                    state,
                    &self.env,
                    &self.source_binding,
                    &source,
                    scope.as_key(),
                    row_limit,
                )
                .await?;
                if !imported {
                    return worker::Response::error("the old agent belongs to another owner", 403);
                }
                self.instance.restore_subject(&subject).await?;
                *ready = true;
            }
        }
        self.instance.fetch(request).await
    }

    /// Run the scheduled agent object operation.
    ///
    /// # Errors
    /// Returns an error when the instance alarm fails.
    pub async fn alarm(&self) -> worker::Result<worker::Response> {
        self.instance.alarm().await
    }
}
