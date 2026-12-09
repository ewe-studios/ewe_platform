//! The named Worker export for the sandbox Durable Object.

use foundation_sandbox::cloudflare::SandboxObject;

use crate::{ctx, limits};
#[cfg(feature = "agent")]
use foundation_ai_agentrpc::host::worker::legacy_state;

/// The Durable Object of one sandbox.
#[worker::durable_object]
pub struct SandboxDo {
    sandbox: SandboxObject,
}

impl worker::DurableObject for SandboxDo {
    fn new(state: worker::State, env: worker::Env) -> Self {
        Self {
            sandbox: SandboxObject::new(state, env, ctx(), limits()),
        }
    }

    async fn fetch(&self, request: worker::Request) -> worker::Result<worker::Response> {
        #[cfg(feature = "agent")]
        if request.path() == legacy_state::LEGACY_AGENT_STATE_PATH {
            return legacy_state::export(self.sandbox.state(), &request);
        }
        self.sandbox.fetch(request).await
    }

    async fn alarm(&self) -> worker::Result<worker::Response> {
        self.sandbox.alarm().await
    }
}
