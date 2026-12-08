//! The Durable Object that serves one agent instance.

use super::config::WorkerHostConfig;
use super::do_client::FORWARDED_PRINCIPAL_HEADER;
use super::object::AgentInstanceObject;
use crate::core::registry::ScopePolicy;
use futures::lock::Mutex;

use super::legacy_state;

/// The agent service backed by the Durable Object's SQL storage.
pub struct AgentDo {
    instance: AgentInstanceObject,
    env: worker::Env,
    ready: Mutex<bool>,
    migrate: bool,
    source_binding: String,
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
        }
    }

    /// Migrate the legacy state when enabled and serve the agent request.
    ///
    /// # Errors
    /// Returns a response error when migration or agent dispatch fails.
    pub async fn fetch(&self, request: worker::Request) -> worker::Result<worker::Response> {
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
