//! The named Worker export for the index Durable Object.

use foundation_sandbox::cloudflare::SandboxIndexObject;

/// The one index Durable Object.
#[worker::durable_object]
pub struct SandboxIndexDo {
    instance: IndexInstance,
}

enum IndexInstance {
    Index(Box<SandboxIndexObject>),
    #[cfg(feature = "entry")]
    Grants(foundation_sandbox::cloudflare::grants::PersonalGrantObject),
}

impl worker::DurableObject for SandboxIndexDo {
    fn new(state: worker::State, env: worker::Env) -> Self {
        #[cfg(feature = "entry")]
        if let Some(grants) = foundation_sandbox::cloudflare::grants::PersonalGrantObject::for_state(
            &state,
            &env,
            crate::limits().max_grant_attempts,
        ) {
            return Self {
                instance: IndexInstance::Grants(grants),
            };
        }
        Self {
            instance: IndexInstance::Index(Box::new(SandboxIndexObject::new(
                state,
                crate::limits(),
                crate::ctx(),
                env,
            ))),
        }
    }

    async fn fetch(&self, request: worker::Request) -> worker::Result<worker::Response> {
        match &self.instance {
            IndexInstance::Index(index) => index.fetch(request).await,
            #[cfg(feature = "entry")]
            IndexInstance::Grants(grants) => {
                grants
                    .fetch(request, crate::limits().max_error_message)
                    .await
            }
        }
    }

    async fn alarm(&self) -> worker::Result<worker::Response> {
        worker::Response::empty()
    }
}
