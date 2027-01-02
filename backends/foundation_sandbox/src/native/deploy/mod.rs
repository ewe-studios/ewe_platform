//! Deploy a sandbox control plane through the Rust Cloudflare provider.

mod docker;

pub(crate) use docker::cloudflare_project_host_without_container;
pub use docker::{
    cloudflare_on_native_host, cloudflare_project_host, cloudflare_project_host_for_image,
    cloudflare_with_docker, CloudflareAccount, CloudflareProjectHost,
};

use std::path::PathBuf;
use std::sync::Arc;

use foundation_connectrpc::H1Transport;
use foundation_context::Ctx;
use foundation_deployment_cloudflare::deploy::{
    Binding, CloudflareDeployHost, ContainerImage, DeployError, DeployFuture, DeploymentOutcome,
    DeploymentPlan, FoundationCloudflareDeployer, PreparedWorkerBundle, PreparedWorkerModule,
    SecretSource, SecretStore, WorkerModuleKind,
};
use sha2::{Digest, Sha256};

use crate::host_client::{HostIdentity, HOST_IDENTITY_BINDING};
use crate::shared::control::{SandboxProvider, SandboxRpcClient};
use crate::shared::error::SandboxError;
use crate::shared::limits::SandboxLimits;
use crate::shared::personal_host::PersonalHostKey;
use crate::shared::Secret;
use foundation_netio::{DynNetClient, HttpClientBuilder};

struct DirectProvisioning {
    journal: Arc<crate::project_deploy::ProvisioningJournal>,
    image_id: Option<String>,
    api: Arc<foundation_deployment_cloudflare::GeneratedCloudflareApi>,
}

pub(crate) async fn provisioning_fingerprint(
    ctx: &Ctx,
    plan: &DeploymentPlan,
    image_id: Option<&str>,
    bundle: Option<&foundation_deployment_cloudflare::deploy::PreparedWorkerBundle>,
) -> Result<String, DeployError> {
    let mut digest = Sha256::new();
    let plan_bytes = serde_json::to_vec(&(plan, image_id)).map_err(|_| DeployError::Io {
        op: "encode provisioning inputs".into(),
        message: "invalid deployment plan".into(),
    })?;
    digest.update(plan_bytes);
    let files =
        crate::native::driver_files::files(ctx).map_err(|_| DeployError::HostNotConfigured {
            entry: "native filesystem".into(),
        })?;
    if let Some(bundle) = bundle {
        let mut modules = bundle.modules.iter().collect::<Vec<_>>();
        modules.sort_by_key(|module| &module.name);
        for module in modules {
            let (hash, _) = crate::native::publication::hash_output(&files, &module.path)
                .await
                .map_err(|_| DeployError::Io {
                    op: "hash provisioning inputs".into(),
                    message: "cannot read a Worker module".into(),
                })?;
            digest.update((module.name.len() as u64).to_be_bytes());
            digest.update(module.name.as_bytes());
            digest.update(module.kind.content_type().as_bytes());
            digest.update(hash.as_bytes());
        }
    } else {
        let (hash, _) = crate::native::publication::hash_output(&files, &plan.worker.main)
            .await
            .map_err(|_| DeployError::Io {
                op: "hash provisioning inputs".into(),
                message: "cannot read the Worker entry module".into(),
            })?;
        digest.update(hash.as_bytes());
    }
    Ok(format!("{:x}", digest.finalize()))
}

async fn direct_worker_bundle(
    ctx: &Ctx,
    entry: &std::path::Path,
) -> Result<PreparedWorkerBundle, DeployError> {
    use foundation_nativeapis::shared::vfs::VfsFileType;

    let unavailable = || DeployError::Io {
        op: "read the direct Worker bundle".into(),
        message: "cannot read the selected modules".into(),
    };
    let files = crate::native::driver_files::files(ctx).map_err(|_| unavailable())?;
    let root = entry.parent().ok_or_else(unavailable)?;
    let name = |path: &std::path::Path| -> Result<String, DeployError> {
        let relative = path.strip_prefix(root).map_err(|_| unavailable())?;
        let relative = relative.to_str().ok_or_else(unavailable)?;
        Ok(relative.replace('\\', "/"))
    };
    let mut directories = vec![root.to_owned()];
    let mut modules = Vec::new();
    while let Some(directory) = directories.pop() {
        for path in files
            .list_paths_async(directory)
            .await
            .map_err(|_| unavailable())?
        {
            let kind = files
                .symlink_metadata_async(path.to_str().ok_or_else(unavailable)?.to_owned())
                .await
                .map_err(|_| unavailable())?
                .file_type;
            if kind == VfsFileType::Directory {
                directories.push(path);
            } else if kind == VfsFileType::Regular {
                let kind = match path.extension().and_then(std::ffi::OsStr::to_str) {
                    Some("js" | "mjs") => WorkerModuleKind::EsModule,
                    Some("wasm") => WorkerModuleKind::Wasm,
                    _ => continue,
                };
                modules.push(PreparedWorkerModule {
                    name: name(&path)?,
                    kind,
                    path,
                });
            }
        }
    }
    Ok(PreparedWorkerBundle {
        main_module: name(entry)?,
        modules,
    })
}

/// Apply the Cloudflare deployment budget to its native HTTP client.
pub(crate) fn deployment_http_client(limits: &SandboxLimits) -> DynNetClient {
    let read_timeout = limits
        .create_timeout()
        .unwrap_or(limits.boot_timeout)
        .max(limits.boot_timeout);
    HttpClientBuilder::new()
        .max_redirects(0)
        .read_timeout(read_timeout)
        .build()
}

/// Source files and credentials for one Cloudflare sandbox service.
#[derive(Debug, Clone)]
pub struct CloudflareDeployment {
    /// Immutable account, owner, and plane of the new deployment.
    pub identity: PersonalHostKey,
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
    #[display("Cloudflare account {account}{}, Worker {worker}: {source}", plane.as_ref().map_or_else(String::new, |name| format!(", plane {name}")))]
    Deploy {
        /// Selected provider account.
        account: String,
        /// Personal plane when the operation has a verified personal identity.
        plane: Option<String>,
        /// Name to use to inspect any resources created.
        worker: String,
        /// Provider error for the failed step.
        source: DeployError,
    },
    /// Both the deployment and its reservation cleanup fail.
    #[display("{error}. Cannot release the Worker reservation ({source})")]
    Rollback {
        /// The initial deployment error.
        error: Box<CloudflareDeploymentError>,
        /// The cleanup error.
        source: DeployError,
    },
    /// The Worker exists. The application has no verified healthy placement.
    #[display("Cloudflare deployment {} exists at {} but its container is not ready{}", outcome.id, outcome.worker_url, source.as_ref().map_or_else(String::new, |error| format!(": {error}")))]
    ContainerNotReady {
        /// Deployment that the operator can inspect or remove.
        outcome: DeploymentOutcome,
        /// Account API error, when the placement lookup fails.
        source: Option<DeployError>,
    },
    /// The provider reports a deployment, but the control plane check fails.
    #[display("Cloudflare deployment {} exists at {} but control-plane verification failed: {reason}", outcome.id, outcome.worker_url)]
    Verify {
        /// Deployment that the operator can inspect or remove.
        outcome: DeploymentOutcome,
        /// A diagnostic that contains no provider response body.
        reason: &'static str,
    },
}

fn apply_control_plane_bindings(
    plan: &mut DeploymentPlan,
    identity: &PersonalHostKey,
    worker: &str,
    expected_url: &str,
) {
    let host_id = worker_host_identity(identity.account(), worker);
    for (name, value) in [
        ("SANDBOX_CONTROL_ONLY", "1".to_owned()),
        (HOST_IDENTITY_BINDING, host_id.to_string()),
        ("EWE_SANDBOX_ACCOUNT_ID", identity.account().to_owned()),
        ("EWE_SANDBOX_OWNER_EMAIL", identity.owner().to_owned()),
        ("EWE_SANDBOX_HOST_NAME", identity.name().to_owned()),
        ("AGENT_RPC_LOCAL_PRINCIPAL", worker.to_owned()),
        ("AGENT_RPC_PUBLIC_URL", expected_url.to_owned()),
    ] {
        plan.bindings.push(Binding::PlainText {
            name: name.to_owned(),
            value,
        });
    }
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
    expected_url: &str,
    limits: SandboxLimits,
) -> Result<DeploymentOutcome, CloudflareDeploymentError> {
    let worker = personal_worker_name(&request.identity);
    if !valid_token(&request.sandbox_token) {
        return Err(CloudflareDeploymentError::Input(
            "the sandbox token must contain visible ASCII characters",
        ));
    }
    let mut plan = DeploymentPlan::sandbox_worker();
    plan.worker.name.clone_from(&worker);
    plan.worker.main = request.worker_main;
    apply_control_plane_bindings(&mut plan, &request.identity, &worker, expected_url);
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
    container.name.clone_from(&worker);
    container.image = request.image;

    let deploy_ctx = ctx.fork();
    let outcome = async {
        deploy_ctx.store(host.with_secrets(Arc::new(SandboxToken(request.sandbox_token.clone()))));
        let attempt =
            ctx.get::<DirectProvisioning>()
                .ok_or_else(|| DeployError::HostNotConfigured {
                    entry: "verified direct provisioning receipt".into(),
                })?;
        let bundle = direct_worker_bundle(ctx, &plan.worker.main).await?;
        plan.worker.main = bundle.main_module.clone().into();
        let fingerprint =
            provisioning_fingerprint(ctx, &plan, attempt.image_id.as_deref(), Some(&bundle))
                .await?;
        if let Some(saved) = attempt.journal.verified_outcome(&fingerprint).await? {
            attempt
                .api
                .verify_recorded_deployment(&worker, &saved.id)
                .await?;
            return Ok(saved);
        }
        deploy_ctx.store(attempt.journal.begin(fingerprint).await?);
        FoundationCloudflareDeployer::new()
            .deploy_prepared(deploy_ctx, plan, bundle)
            .await
    }
    .await
    .map_err(|source| CloudflareDeploymentError::Deploy {
        account: request.identity.account().to_owned(),
        plane: Some(request.identity.name().to_owned()),
        worker: worker.clone(),
        source,
    })?;

    let verified = if outcome.worker_url == expected_url {
        check_personal_control_plane(
            ctx,
            http,
            &request.identity,
            expected_url,
            request.sandbox_token,
            limits,
        )
        .await
    } else {
        Err("Cloudflare returned an unexpected Worker address")
    };
    match verified {
        Ok(()) => Ok(outcome),
        Err(reason) => Err(CloudflareDeploymentError::Verify { outcome, reason }),
    }
}

/// Verify the address and reported identity of one personal bearer control plane.
pub async fn verify_personal_control_plane(
    ctx: &Ctx,
    http: DynNetClient,
    key: &PersonalHostKey,
    address: &str,
    token: Secret,
    limits: SandboxLimits,
) -> bool {
    check_personal_control_plane(ctx, http, key, address, token, limits)
        .await
        .is_ok()
}

pub(crate) async fn check_personal_control_plane(
    ctx: &Ctx,
    http: DynNetClient,
    key: &PersonalHostKey,
    address: &str,
    token: Secret,
    limits: SandboxLimits,
) -> Result<(), &'static str> {
    let worker = personal_worker_name(key);
    let account = address
        .strip_prefix("https://")
        .and_then(|host| host.strip_prefix(&worker))
        .and_then(|host| host.strip_prefix('.'))
        .and_then(|host| host.strip_suffix(".workers.dev"));
    if !account.is_some_and(|value| {
        !value.is_empty()
            && value
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
    }) {
        return Err("the Worker address does not match the selected personal plane");
    }
    let identity = worker_host_identity(key.account(), &worker);
    verify_control_plane_probe(ctx, http, address, token, limits, Some((key, &identity))).await
}

pub(crate) async fn check_control_plane_address(
    ctx: &Ctx,
    http: DynNetClient,
    address: &str,
    token: Secret,
    limits: SandboxLimits,
) -> Result<(), &'static str> {
    verify_control_plane_probe(ctx, http, address, token, limits, None).await
}

async fn verify_control_plane_probe(
    ctx: &Ctx,
    http: DynNetClient,
    address: &str,
    token: Secret,
    limits: SandboxLimits,
    expected: Option<(&PersonalHostKey, &HostIdentity)>,
) -> Result<(), &'static str> {
    let deadline = ctx.clock().now() + limits.boot_timeout;
    let retry = limits.start_retry_backoff;
    let transport = Arc::new(H1Transport::new(http));
    let client =
        SandboxRpcClient::with_authority(ctx.clone(), transport, limits, address).with_token(token);
    loop {
        let result = async {
            if let Some((key, identity)) = expected {
                let probe = client.probe_info().await?;
                if probe.personal_host.as_ref() != Some(key)
                    || probe.host_identity.as_ref() != Some(identity)
                {
                    return Ok(false);
                }
            }
            client.list().await.map(|_| true)
        }
        .await;
        match result {
            Ok(true) => return Ok(()),
            Ok(false) => return Err("the Worker reported a different personal identity"),
            Err(error) if matches!(error.current_context(), SandboxError::Unauthorized) => {
                return Err(
                    "the control plane rejected its token; verify the selected token and retry",
                );
            }
            Err(error)
                if matches!(
                    error.current_context(),
                    SandboxError::Rpc { code, .. } if code == "unauthenticated" || code == "permission_denied"
                ) =>
            {
                return Err(
                    "the control-plane check was denied; verify the selected credential and retry",
                );
            }
            Err(_) if ctx.clock().now() >= deadline => {
                return Err("sandbox list did not succeed before the verification deadline");
            }
            Err(_) => foundation_context::timer::sleep_for(retry, ctx).await,
        }
    }
}

pub(crate) fn valid_token(token: &Secret) -> bool {
    let value = token.expose();
    !value.is_empty() && value.bytes().all(|byte| byte.is_ascii_graphic())
}

pub(crate) fn personal_worker_name(key: &PersonalHostKey) -> String {
    format!("ewe-ph-{}", &key.digest()[..56])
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
