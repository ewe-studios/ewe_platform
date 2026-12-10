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
        })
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
        let chunks = futures::stream::unfold(Some((bytes, Arc::clone(&failure))), |state| async {
            let (mut bytes, failure) = state?;
            match bytes.next().await? {
                Ok(chunk) => Some((WorkerPublicationInput::Chunk(chunk), Some((bytes, failure)))),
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
