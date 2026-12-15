//! Deploy a sandbox control plane through the Rust Cloudflare provider.

mod docker;

pub use docker::{
    cloudflare_on_native_host, cloudflare_project_host, cloudflare_project_host_for_image,
    cloudflare_with_docker, CloudflareAccount, CloudflareProjectHost,
};

use std::path::PathBuf;
use std::sync::Arc;

use foundation_connectrpc::H1Transport;
use foundation_context::Ctx;
use foundation_deployment_cloudflare::deploy::{
    Binding, CloudflareDeployHost, CloudflareDeployer, ContainerImage, DeployError, DeployFuture,
    DeploymentOutcome, DeploymentPlan, FoundationCloudflareDeployer, SecretSource, SecretStore,
};
use sha2::{Digest, Sha256};

use crate::host_client::{HostIdentity, HOST_IDENTITY_BINDING};
use crate::shared::control::{SandboxProvider, SandboxRpcClient};
use crate::shared::error::SandboxError;
use crate::shared::limits::SandboxLimits;
use crate::shared::Secret;
use foundation_netio::{DynNetClient, HttpClientBuilder};

/// Apply the Cloudflare deployment budget to its native HTTP client.
pub(crate) fn deployment_http_client(limits: &SandboxLimits) -> DynNetClient {
    HttpClientBuilder::new()
        .max_redirects(0)
        .read_timeout(limits.boot_timeout)
        .build()
}

/// Source files and credentials for one Cloudflare sandbox service.
#[derive(Debug, Clone)]
pub struct CloudflareDeployment {
    /// Name of the Worker and its container application.
    pub name: String,
    /// JavaScript entry of the packaged Worker.
    pub worker_main: PathBuf,
    /// Source of the guest image.
    pub image: ContainerImage,
    /// Token for sandbox calls.
    pub sandbox_token: Secret,
    /// Optional runtime capability in the prepared project image.
    pub program_runtime: Option<crate::shared::guest_deploy::CloudflareProgramRuntime>,
}

/// Failure stages for a Cloudflare deployment.
#[derive(Debug, derive_more::Display, derive_more::Error)]
pub enum CloudflareDeploymentError {
    /// The request fails before deployment.
    #[display("invalid Cloudflare deployment input: {_0}")]
    Input(#[error(not(source))] &'static str),
    /// The provider fails to complete the deployment.
    #[display("Cloudflare deployment of {worker} failed: {source}")]
    Deploy {
        /// Name to use to inspect any resources created.
        worker: String,
        /// Provider error for the failed step.
        source: DeployError,
    },
    /// The Worker exists. The application has no verified healthy placement.
    #[display("Cloudflare deployment {} exists at {} but its container is not ready", outcome.id, outcome.worker_url)]
    ContainerNotReady {
        /// Deployment that the operator can inspect or remove.
        outcome: DeploymentOutcome,
        /// Account API error, when the placement lookup fails.
        source: Option<DeployError>,
    },
    /// The provider reports a deployment, but the control plane check fails.
    #[display("Cloudflare deployment {} exists at {} but sandbox list failed", outcome.id, outcome.worker_url)]
    Verify {
        /// Deployment that the operator can inspect or remove.
        outcome: DeploymentOutcome,
    },
}

/// Deploy and check an authenticated sandbox control plane.
///
/// The host supplies the Cloudflare API, image builder, and command runner.
/// The operation uses the same sandbox plan for the Worker and guest class as the provider.
///
/// # Errors
/// Returns the failed stage. An unsuccessful check retains the deployment identifier.
#[expect(
    clippy::result_large_err,
    reason = "the public error keeps the deployment outcome and the provider error"
)]
pub async fn cloudflare(
    ctx: &Ctx,
    host: CloudflareDeployHost,
    http: DynNetClient,
    request: CloudflareDeployment,
    limits: SandboxLimits,
) -> Result<DeploymentOutcome, CloudflareDeploymentError> {
    let first = request.name.as_bytes().first().copied();
    let last = request.name.as_bytes().last().copied();
    if request.name.len() > 63
        || !first.is_some_and(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
        || !last.is_some_and(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
        || !request
            .name
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
    {
        return Err(CloudflareDeploymentError::Input("use a valid Worker name"));
    }
    if !valid_token(&request.sandbox_token) {
        return Err(CloudflareDeploymentError::Input(
            "the sandbox token must contain visible ASCII characters",
        ));
    }
    let mut plan = DeploymentPlan::sandbox_worker();
    plan.worker.name.clone_from(&request.name);
    plan.worker.main = request.worker_main;
    plan.bindings.push(Binding::PlainText {
        name: "SANDBOX_CONTROL_ONLY".to_string(),
        value: "1".to_string(),
    });
    if let Some(identity) = ctx.get::<HostIdentity>() {
        plan.bindings.push(Binding::PlainText {
            name: HOST_IDENTITY_BINDING.to_string(),
            value: identity.to_string(),
        });
    }
    if let Some(runtime) = request.program_runtime {
        let value = serde_json::to_string(&runtime).map_err(|_| {
            CloudflareDeploymentError::Input("cannot encode the program runtime capability")
        })?;
        plan.bindings.push(Binding::PlainText {
            name: crate::shared::guest_deploy::PROGRAM_RUNTIME_BINDING.into(),
            value,
        });
    }
    let container = plan
        .containers
        .first_mut()
        .ok_or(CloudflareDeploymentError::Input(
            "the sandbox deployment plan has no container",
        ))?;
    container.name.clone_from(&request.name);
    container.image = request.image;

    let deploy_ctx = ctx.fork();
    deploy_ctx.store(host.with_secrets(Arc::new(SandboxToken(request.sandbox_token.clone()))));
    let outcome = FoundationCloudflareDeployer::new()
        .deploy(deploy_ctx, plan)
        .await
        .map_err(|source| CloudflareDeploymentError::Deploy {
            worker: request.name.clone(),
            source,
        })?;

    if verify_control_plane(
        ctx,
        http,
        &request.name,
        &outcome.worker_url,
        request.sandbox_token,
        limits,
    )
    .await
    {
        Ok(outcome)
    } else {
        Err(CloudflareDeploymentError::Verify { outcome })
    }
}

pub(crate) async fn verify_control_plane(
    ctx: &Ctx,
    http: DynNetClient,
    worker: &str,
    address: &str,
    token: Secret,
    limits: SandboxLimits,
) -> bool {
    let account = address
        .strip_prefix("https://")
        .and_then(|host| host.strip_prefix(worker))
        .and_then(|host| host.strip_prefix('.'))
        .and_then(|host| host.strip_suffix(".workers.dev"));
    if !account.is_some_and(|value| {
        !value.is_empty()
            && value
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
    }) {
        return false;
    }
    verify_control_plane_address(ctx, http, address, token, limits).await
}

pub(crate) async fn verify_control_plane_address(
    ctx: &Ctx,
    http: DynNetClient,
    address: &str,
    token: Secret,
    limits: SandboxLimits,
) -> bool {
    let deadline = ctx.clock().now() + limits.boot_timeout;
    let retry = limits.start_retry_backoff;
    let transport = Arc::new(H1Transport::new(http));
    let client =
        SandboxRpcClient::with_authority(ctx.clone(), transport, limits, address).with_token(token);
    loop {
        match client.list().await {
            Ok(_) => return true,
            Err(error) if matches!(error.current_context(), SandboxError::Unauthorized) => {
                return false;
            }
            Err(_) if ctx.clock().now() >= deadline => return false,
            Err(_) => foundation_context::timer::sleep_for(retry, ctx).await,
        }
    }
}

pub(crate) fn valid_token(token: &Secret) -> bool {
    let value = token.expose();
    !value.is_empty() && value.bytes().all(|byte| byte.is_ascii_graphic())
}

pub(crate) fn worker_host_identity(account: &str, worker: &str) -> HostIdentity {
    let fingerprint = Sha256::new()
        .chain_update(account.to_ascii_lowercase())
        .chain_update([0_u8])
        .chain_update(worker.as_bytes())
        .finalize();
    HostIdentity::new(fingerprint.into())
}

struct SandboxToken(Secret);

impl SecretStore for SandboxToken {
    fn get(
        &self,
        name: &str,
        source: &SecretSource,
    ) -> DeployFuture<'_, Result<Secret, DeployError>> {
        let supported = name == "SANDBOX_TOKEN" && *source == SecretSource::WorkerSecret;
        Box::pin(async move {
            if !supported {
                return Err(DeployError::InvalidPlan {
                    field: "secrets".to_string(),
                    reason: "unknown sandbox secret reference".to_string(),
                });
            }
            Ok(self.0.clone())
        })
    }
}
