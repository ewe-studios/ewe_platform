//! The named Worker export for the agent Durable Object.

use foundation_ai_agentrpc::host::worker::agent_do::AgentDo as AgentObject;

use crate::{ctx, SANDBOX_BINDING};

/// The agent service backed by the Durable Object's SQL storage.
#[worker::durable_object]
pub struct AgentDo {
    agent: AgentObject,
}

impl worker::DurableObject for AgentDo {
    fn new(state: worker::State, env: worker::Env) -> Self {
        let _ = ctx();
        Self {
            agent: AgentObject::new(state, env, SANDBOX_BINDING),
        }
    }

    async fn fetch(&self, request: worker::Request) -> worker::Result<worker::Response> {
        self.agent.fetch(request).await
    }

    async fn alarm(&self) -> worker::Result<worker::Response> {
        self.agent.alarm().await
    }
}
