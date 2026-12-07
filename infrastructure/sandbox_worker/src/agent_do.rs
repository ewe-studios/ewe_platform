//! The Durable Object that serves one agent instance.

use foundation_ai_agentrpc::core::registry::ScopePolicy;
use foundation_ai_agentrpc::host::worker::config::WorkerHostConfig;
use foundation_ai_agentrpc::host::worker::do_client::FORWARDED_PRINCIPAL_HEADER;
use foundation_ai_agentrpc::host::worker::object::AgentInstanceObject;
use futures::lock::Mutex;

use crate::agent_state;

/// The agent service backed by the Durable Object's SQL storage.
#[worker::durable_object]
pub struct AgentDo {
    instance: AgentInstanceObject,
    env: worker::Env,
    ready: Mutex<bool>,
    migrate: bool,
}

impl worker::DurableObject for AgentDo {
    fn new(state: worker::State, env: worker::Env) -> Self {
        let _ = crate::ctx();
        let migrate = env
            .var("AGENT_RPC_MIGRATE_SANDBOX_STATE")
            .is_ok_and(|value| value.to_string() == "1");
        Self {
            instance: AgentInstanceObject::new(state, env.clone()),
            env,
            ready: Mutex::new(false),
            migrate,
        }
    }

    async fn fetch(&self, request: worker::Request) -> worker::Result<worker::Response> {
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
                    .map_err(crate::worker_error_from_sandbox)?;
                // JSON can expand a text column when it escapes control bytes.
                let row_limit = config.max_request_bytes.saturating_mul(6);
                let scope = ScopePolicy::PerOwner.scope_for_subject(&subject);
                let imported =
                    agent_state::import(state, &self.env, &source, scope.as_key(), row_limit)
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

    async fn alarm(&self) -> worker::Result<worker::Response> {
        self.instance.alarm().await
    }
}
