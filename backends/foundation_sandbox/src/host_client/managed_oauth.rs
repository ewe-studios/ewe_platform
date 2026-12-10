//! Native adapters for Cloudflare Access Managed OAuth.

use crate::shared::managed_oauth::{AccessClient, AccessGrant, AccessOAuthError};
use crate::shared::Secret;
use foundation_context::Ctx;

#[path = "managed_oauth_callback.rs"]
mod callback;

pub use callback::BrowserLogin;

pub(crate) fn named_oauth_error(error: AccessOAuthError) -> super::NamedHostError {
    super::NamedHostError::TransportFailure {
        reason: error.to_string(),
    }
}

use super::credentials::{credential_path, FileHostCredentials, DIRECTORY};
use super::{HostCredentials, HostEndpoint, NamedHostError};
use crate::project_deploy::RegistryFiles;
use crate::shared::limits::SandboxLimits;
use foundation_nativeapis::native::vfs::NativeFs;

pub(crate) struct NativeAccessCredentials {
    ctx: Ctx,
    private: FileHostCredentials<NativeFs>,
    registry: RegistryFiles<NativeFs>,
    oauth: AccessClient,
}

pub(crate) fn access_client(limits: &SandboxLimits) -> AccessClient {
    use foundation_netio::HttpClientBuilder;

    let http = HttpClientBuilder::new()
        .expect_continue(false)
        .default_header("User-Agent", super::CLOUDFLARE_USER_AGENT)
        .max_redirects(0)
        .read_timeout(limits.rpc_timeout)
        .build();
    AccessClient::new(http, limits.max_error_message)
}

impl NativeAccessCredentials {
    pub(crate) fn new(ctx: &Ctx, files: NativeFs, limits: &SandboxLimits) -> Self {
        let mut registry = RegistryFiles::new(ctx, files.clone());
        registry.max_record_bytes = limits.max_error_message as u64;
        Self {
            ctx: ctx.clone(),
            private: FileHostCredentials::new(files, limits),
            registry,
            oauth: access_client(limits),
        }
    }

    pub(crate) async fn replace(
        &self,
        reference: &str,
        serialized: &Secret,
    ) -> Result<(), NamedHostError> {
        credential_path(reference)?;
        let _guard = self
            .registry
            .lock(DIRECTORY, &format!(".{reference}.lock"))
            .await
            .map_err(|_| NamedHostError::CredentialFailure)?;
        self.private.read(reference).await?;
        let grant: AccessGrant = serde_json::from_str(serialized.expose())
            .map_err(|_| NamedHostError::CredentialFailure)?;
        self.registry
            .write_private_json(DIRECTORY, reference, &grant)
            .await
            .map_err(|_| NamedHostError::CredentialFailure)
    }
}

#[async_trait::async_trait]
impl HostCredentials for NativeAccessCredentials {
    async fn read(&self, reference: &str) -> Result<Secret, NamedHostError> {
        self.private.read(reference).await
    }

    async fn read_for(
        &self,
        endpoint: &HostEndpoint,
        reference: &str,
    ) -> Result<Secret, NamedHostError> {
        let HostEndpoint::CloudflareAccess { url } = endpoint else {
            return self.read(reference).await;
        };
        credential_path(reference)?;
        let _guard = self
            .registry
            .lock(DIRECTORY, &format!(".{reference}.lock"))
            .await
            .map_err(|_| NamedHostError::CredentialFailure)?;
        let saved = self.private.read(reference).await?;
        let grant: AccessGrant =
            serde_json::from_str(saved.expose()).map_err(|_| NamedHostError::CredentialFailure)?;
        grant.verify_resource(url).map_err(named_oauth_error)?;
        if !grant.expires(&self.ctx).map_err(named_oauth_error)? {
            return Ok(grant.access());
        }
        let renewed = self
            .oauth
            .refresh(&self.ctx, grant)
            .await
            .map_err(named_oauth_error)?;
        self.registry
            .write_private_json(DIRECTORY, reference, &renewed)
            .await
            .map_err(|_| NamedHostError::CredentialFailure)?;
        Ok(renewed.access())
    }
}
