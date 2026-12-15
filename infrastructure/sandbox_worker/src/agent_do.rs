//! The named Worker export for the agent Durable Object.

use foundation_ai_agentrpc::host::worker::agent_do::AgentDo as AgentObject;

use crate::{ctx, AGENT_BINDING, SANDBOX_BINDING};
use foundation_sandbox::cloudflare::personal_host_binding;

/// The agent service backed by the Durable Object's SQL storage.
#[worker::durable_object]
pub struct AgentDo {
    agent: worker::Result<AgentObject>,
}

fn bind_agent(state: worker::State, env: worker::Env) -> worker::Result<AgentObject> {
    let Some(key) = personal_host_binding(&env)? else {
        if state
            .id()
            .name()
            .is_some_and(|name| name.starts_with("ewe-ph-"))
            || env
                .var("AGENT_RPC_LOCAL_PRINCIPAL")
                .is_ok_and(|name| name.to_string().starts_with("ewe-ph-"))
        {
            return Err(worker::Error::RustError(
                "missing personal agent bindings".into(),
            ));
        }
        return Ok(AgentObject::new(state, env, SANDBOX_BINDING));
    };
    AgentObject::new(state, env, SANDBOX_BINDING).for_plane(key, AGENT_BINDING)
}

impl worker::DurableObject for AgentDo {
    fn new(state: worker::State, env: worker::Env) -> Self {
        let _ = ctx();
        Self {
            agent: bind_agent(state, env),
        }
    }

    async fn fetch(&self, request: worker::Request) -> worker::Result<worker::Response> {
        match &self.agent {
            Ok(agent) => agent.fetch(request).await,
            Err(_) => worker::Response::error("invalid agent storage binding", 503),
        }
    }

    async fn alarm(&self) -> worker::Result<worker::Response> {
        self.agent
            .as_ref()
            .map_err(|_| worker::Error::RustError("invalid agent storage binding".into()))?
            .alarm()
            .await
    }
}
