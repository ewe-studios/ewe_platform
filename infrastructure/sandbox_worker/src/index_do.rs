//! The named Worker export for the index Durable Object.

use foundation_sandbox::cloudflare::SandboxIndexObject;

/// The one index Durable Object.
#[worker::durable_object]
pub struct SandboxIndexDo {
    index: SandboxIndexObject,
}

impl worker::DurableObject for SandboxIndexDo {
    fn new(state: worker::State, env: worker::Env) -> Self {
        Self {
            index: SandboxIndexObject::new(state, crate::limits(), crate::ctx(), env),
        }
    }

    async fn fetch(&self, request: worker::Request) -> worker::Result<worker::Response> {
        self.index.fetch(request).await
    }

    async fn alarm(&self) -> worker::Result<worker::Response> {
        worker::Response::empty()
    }
}
