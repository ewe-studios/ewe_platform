//! Stream prepared modules from the control plane to its scoped publisher.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use foundation_connectrpc::{ClientOptions, Request, RpcCtx, Transport};
use foundation_context::Ctx;
use futures::StreamExt as _;

use super::error::{SandboxError, SandboxResult};
use super::rpc::worker_publication::{
    WorkerPublicationBegin, WorkerPublicationCleanup, WorkerPublicationInput,
    WorkerPublicationServiceClient,
};
use super::worker_workload::{WorkerPublication, WorkerPublicationTarget};
use super::{BoxByteStream, Secret};

/// Transport to one project-configured publication authority.
pub struct WorkerPublisher {
    context: Ctx,
    client: WorkerPublicationServiceClient,
    timeout: Duration,
    upload_idle_timeout: Duration,
}

impl WorkerPublisher {
    /// Configure a trusted project transport. The credential belongs to the control plane.
    ///
    /// # Errors
    /// Returns an error when the request client cannot use the supplied transport.
    pub fn new(
        context: Ctx,
        transport: Arc<dyn Transport>,
        address: &str,
        project_credential: &Secret,
        timeout: Duration,
    ) -> SandboxResult<Self> {
        let credential = foundation_auth::server_credential::bearer_header(project_credential);
        let client = WorkerPublicationServiceClient::new(
            transport,
            address.trim_end_matches('/'),
            ClientOptions::new()
                .with_codec("json")
                .with_header("AUTHORIZATION".to_string(), credential),
        )
        .map_err(|_| SandboxError::HostNotConfigured)?;
        Ok(Self {
            context,
            client,
            timeout,
            upload_idle_timeout: super::limits::SandboxLimits::default().upload_idle_timeout,
        })
    }

    /// Set the longest wait for the program source to produce another module chunk.
    #[must_use]
    pub fn with_upload_idle_timeout(mut self, timeout: Duration) -> Self {
        self.upload_idle_timeout = timeout;
        self
    }

    fn call_context(&self) -> RpcCtx {
        RpcCtx::client(self.context.clone()).with_deadline(self.timeout)
    }

    /// Check project scope and exact tool before staging any module data.
    ///
    /// # Errors
    /// Returns an authentication, policy, or connection error.
    pub async fn preflight(&self, target: WorkerPublicationTarget) -> SandboxResult<()> {
        self.client
            .preflight(self.call_context(), Request::new(target))
            .await
            .map(|_| ())
            .map_err(|error| SandboxError::from_connect(error.current_context()).into())
    }

    /// Send one verified module stream and return the receipt's publication.
    ///
    /// # Errors
    /// Reports stream errors and provider failures.
    pub async fn publish(
        &self,
        begin: WorkerPublicationBegin,
        bytes: BoxByteStream,
    ) -> SandboxResult<WorkerPublication> {
        let failure = Arc::new(Mutex::new(None));
        let state = Some((bytes, Arc::clone(&failure), self.context.clone()));
        let idle = self.upload_idle_timeout;
        let chunks = futures::stream::unfold(state, move |state| async move {
            let (mut bytes, failure, ctx) = state?;
            let next = next_module_chunk(&mut bytes, &ctx, idle).await?;
            match next {
                Ok(chunk) => Some((
                    WorkerPublicationInput::Chunk(chunk),
                    Some((bytes, failure, ctx)),
                )),
                Err(error) => {
                    *failure
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(error);
                    Some((WorkerPublicationInput::Abort, None))
                }
            }
        });
        let header = WorkerPublicationInput::Begin(Box::new(begin));
        let stream = futures::stream::iter([header]).chain(chunks);
        let result = self.client.publish(self.call_context(), stream).await;
        if let Some(error) = failure
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .take()
        {
            return Err(error);
        }
        result
            .map(|response| response.msg)
            .map_err(|error| SandboxError::from_connect(error.current_context()).into())
    }

    /// Remove the provider script that belongs to one receipt.
    ///
    /// # Errors
    /// Returns an authentication, policy, or provider error.
    pub async fn cleanup(&self, target: WorkerPublicationCleanup) -> SandboxResult<()> {
        self.client
            .cleanup(self.call_context(), Request::new(target))
            .await
            .map(|_| ())
            .map_err(|error| SandboxError::from_connect(error.current_context()).into())
    }
}

async fn next_module_chunk(
    source: &mut BoxByteStream,
    ctx: &Ctx,
    idle: Duration,
) -> Option<SandboxResult<Vec<u8>>> {
    let deadline = crate::shared::control::wait_until(ctx.clock().now() + idle, ctx);
    futures::pin_mut!(deadline);
    match futures::future::select(source.next(), deadline).await {
        futures::future::Either::Left((chunk, _)) => chunk,
        futures::future::Either::Right((timer, _)) => Some(timer.and_then(|()| {
            Err(SandboxError::Rpc {
                code: foundation_connectrpc::Code::DeadlineExceeded
                    .as_str()
                    .into(),
                message: "the prepared module source stopped sending bytes".into(),
            }
            .into())
        })),
    }
}
