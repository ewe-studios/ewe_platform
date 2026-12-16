//! Native Docker Engine publication for a Cloudflare sandbox deployment.

use std::path::Path;
use std::sync::Arc;

use base64::{Engine as _, engine::general_purpose::URL_SAFE};
use foundation_context::Ctx;
use foundation_deployment_cloudflare::deploy::{
    CloudflareDeployHost, ContainerImage, DeployError, DeployFuture, DeploymentOutcome,
    GeneratedCloudflareApi, ImageBuilder,
};
use foundation_deployment_cloudflare::generated::workers::CcImageRegistryCredentialsConfiguration;
use foundation_deployment_docker::client::DockerClient;
use foundation_deployment_docker::error::DockerError;
use foundation_deployment_docker::generated::auth::AuthConfig;
use foundation_netio::DynNetClient;

use super::{
    CloudflareDeployment, CloudflareDeploymentError, cloudflare, personal_worker_name, valid_token,
};
use crate::native::driver_files::{files, path_exists};
use crate::shared::{Secret, limits::SandboxLimits};

const REGISTRY: &str = "registry.cloudflare.com";
const API: &str = "https://api.cloudflare.com/client/v4";

/// Account authorization for the Cloudflare deployment API.
#[derive(Debug, Clone)]
pub struct CloudflareAccount {
    /// The account that receives all deployment resources.
    pub id: String,
    /// The API credential of that account.
    pub token: Secret,
}

/// Deploy prepared artifacts through the configured native Docker Engine.
///
/// # Errors
/// Returns an error when the Engine, deployment, or readiness check fails.
#[expect(
    clippy::result_large_err,
    reason = "the public error keeps the deployment outcome and the provider error"
)]
pub async fn cloudflare_on_native_host(
    ctx: &Ctx,
    account: CloudflareAccount,
    request: CloudflareDeployment,
) -> Result<DeploymentOutcome, CloudflareDeploymentError> {
    let limits = SandboxLimits::default().for_cloudflare();
    let http = crate::native::deploy::deployment_http_client(&limits);
    let engine = DockerClient::connect_with_defaults()
        .map_err(|_| CloudflareDeploymentError::Input("cannot connect to Docker Engine"))?;
    cloudflare_with_docker(ctx, engine, http, account, request, limits).await
}

/// Publish a staged Docker image and a prebuilt Worker through Cloudflare.
///
/// The caller supplies the Engine client and the Cloudflare HTTP transport.
/// All control-plane credentials use authenticated HTTPS.
///
/// # Errors
/// Returns invalid input, a registry or deployment failure, or a failed service check.
#[expect(
    clippy::result_large_err,
    reason = "the public error keeps the deployment outcome and the provider error"
)]
pub async fn cloudflare_with_docker(
    ctx: &Ctx,
    engine: DockerClient,
    http: DynNetClient,
    account: CloudflareAccount,
    request: CloudflareDeployment,
    limits: SandboxLimits,
) -> Result<DeploymentOutcome, CloudflareDeploymentError> {
    let ContainerImage::LocalImage(image) = &request.image else {
        return Err(CloudflareDeploymentError::Input(
            "select a local Docker guest image",
        ));
    };
    let files = files(ctx).map_err(|_| {
        CloudflareDeploymentError::Input("the native sandbox filesystem is missing")
    })?;
    if !path_exists(&files, &request.worker_main).await {
        return Err(CloudflareDeploymentError::Input(
            "the Worker entry module is absent",
        ));
    }
    if request.identity.account() != account.id {
        return Err(CloudflareDeploymentError::Input(
            "the selected account differs from the personal identity",
        ));
    }
    if !valid_token(&request.sandbox_token) {
        return Err(CloudflareDeploymentError::Input(
            "the sandbox token must contain visible ASCII characters",
        ));
    }
    let name = personal_worker_name(&request.identity);
    let prepared = cloudflare_project_host(engine, http.clone(), account, &name, image)
        .await
        .map_err(|mut error| {
            if let CloudflareDeploymentError::Deploy { plane, .. } = &mut error {
                *plane = Some(request.identity.name().to_owned());
            }
            error
        })?;
    require_unoccupied_personal_names(&prepared.api, &request.identity, &name)
        .await
        .map_err(|error| *error)?;
    let reservation = prepared
        .api
        .reserve_personal_worker()
        .await
        .map_err(|source| CloudflareDeploymentError::Deploy {
            account: request.identity.account().to_owned(),
            plane: Some(request.identity.name().to_owned()),
            worker: name.clone(),
            source,
        })?;
    let api = Arc::new(
        prepared
            .api
            .with_personal_worker(reservation.id().to_owned()),
    );
    let outcome = cloudflare(
        ctx,
        prepared.deployment.clone().with_api(api),
        http,
        request,
        &prepared.worker_url,
        limits.clone(),
    )
    .await;
    let outcome = match outcome {
        Ok(outcome) => outcome,
        // A readiness failure already carries the deployed Worker.
        Err(
            error @ (CloudflareDeploymentError::Verify { .. }
            | CloudflareDeploymentError::Deploy {
                source: DeployError::PartialDeployment { .. } | DeployError::PostPromotion { .. },
                ..
            }),
        ) => return Err(error),
        Err(error) => {
            if let Err(source) = reservation.release_if_empty().await {
                return Err(CloudflareDeploymentError::Rollback {
                    error: Box::new(error),
                    source,
                });
            }
            return Err(error);
        }
    };
    prepared
        .wait_for_placement(ctx, &name, outcome, &limits)
        .await
}

async fn require_unoccupied_personal_names(
    api: &GeneratedCloudflareApi,
    identity: &crate::shared::personal_host::PersonalHostKey,
    name: &str,
) -> Result<(), Box<CloudflareDeploymentError>> {
    let failed = |source| {
        Box::new(CloudflareDeploymentError::Deploy {
            account: identity.account().to_owned(),
            plane: Some(identity.name().to_owned()),
            worker: name.to_owned(),
            source,
        })
    };
    if api.worker_tag(name).await.map_err(failed)?.is_some() {
        return Err(Box::new(CloudflareDeploymentError::Input(
            "a Worker already occupies the personal deployment name",
        )));
    }
    if api.application(name).await.map_err(failed)?.is_some() {
        return Err(Box::new(CloudflareDeploymentError::Input(
            "a container already occupies the personal deployment name",
        )));
    }
    Ok(())
}

/// Provider services and placement checks for a project deployment.
pub struct CloudflareProjectHost {
    /// Services to pass to the Rust Cloudflare deployer.
    pub deployment: CloudflareDeployHost,
    /// Public Worker address in the selected account.
    pub worker_url: String,
    pub(crate) api: Arc<GeneratedCloudflareApi>,
}

impl CloudflareProjectHost {
    /// Wait for Cloudflare to make a placement ready for guest creation.
    ///
    /// # Errors
    /// Returns the deployment identity when no healthy placement can be verified.
    #[expect(
        clippy::result_large_err,
        reason = "the public error keeps the deployment outcome and the provider error"
    )]
    pub async fn wait_for_placement(
        &self,
        ctx: &Ctx,
        name: &str,
        outcome: DeploymentOutcome,
        limits: &SandboxLimits,
    ) -> Result<DeploymentOutcome, CloudflareDeploymentError> {
        if limits.cloudflare_placement_timeout.is_zero()
            || limits.cloudflare_placement_poll_interval.is_zero()
        {
            return Err(CloudflareDeploymentError::Input(
                "set positive Cloudflare placement times",
            ));
        }
        let deadline = ctx.clock().now() + limits.cloudflare_placement_timeout;
        let mut previous = None;
        loop {
            let application = self.api.application(name).await.map_err(|source| {
                CloudflareDeploymentError::ContainerNotReady {
                    outcome: outcome.clone(),
                    source: Some(source),
                }
            })?;
            let expected_image = application
                .as_ref()
                .and_then(|app| app.configuration.as_ref())
                .is_some_and(|config| outcome.container_tags.contains(&config.image));
            let counts = application
                .and_then(|app| app.health)
                .and_then(|health| health.instances);
            let status = counts.map(|c| {
                (
                    c.scheduling.unwrap_or(0),
                    c.starting.unwrap_or(0),
                    c.healthy.unwrap_or(0),
                    c.failed.unwrap_or(0),
                )
            });
            if previous != Some((expected_image, status)) {
                tracing::info!(
                    application = name,
                    expected_image,
                    scheduling = status.map(|s| s.0),
                    starting = status.map(|s| s.1),
                    healthy = status.map(|s| s.2),
                    failed = status.map(|s| s.3),
                    "Cloudflare container placement"
                );
                previous = Some((expected_image, status));
            }
            if expected_image && status.is_some_and(|s| s.2 > 0) {
                return Ok(outcome);
            }
            let now = ctx.clock().now();
            if now >= deadline {
                return Err(CloudflareDeploymentError::ContainerNotReady {
                    outcome,
                    source: None,
                });
            }
            foundation_context::timer::sleep_for(
                limits
                    .cloudflare_placement_poll_interval
                    .min(deadline - now),
                ctx,
            )
            .await;
        }
    }
}

/// Build the authenticated provider host for a project-owned Worker plan.
///
/// The project supplies its secret store and applies its own typed plan.
/// The image must already exist in Docker Engine and target Linux AMD64.
///
/// # Errors
/// Returns an invalid input, a Docker Engine error, or a Cloudflare access error.
#[expect(
    clippy::result_large_err,
    reason = "the public error keeps the deployment outcome and the provider error"
)]
pub async fn cloudflare_project_host(
    engine: DockerClient,
    http: DynNetClient,
    account: CloudflareAccount,
    worker_name: &str,
    image: &str,
) -> Result<CloudflareProjectHost, CloudflareDeploymentError> {
    cloudflare_project_host_for_image(
        Some(engine),
        http,
        account,
        worker_name,
        &ContainerImage::LocalImage(image.to_owned()),
    )
    .await
}

/// Build the authenticated provider host for a typed project container image.
///
/// A local image is inspected and published from Docker Engine. A registry
/// image is pinned by its digest and needs no local image. A Dockerfile image
/// is not part of the project deployment task.
///
/// The caller supplies a Docker Engine client only when it has a local image.
/// A registry image uses no client, so the call works on a host without Docker.
///
/// # Errors
/// Returns an invalid input, a Docker Engine error, or a Cloudflare access error.
#[expect(
    clippy::result_large_err,
    reason = "the public error keeps the deployment outcome and the provider error"
)]
pub async fn cloudflare_project_host_for_image(
    engine: Option<DockerClient>,
    http: DynNetClient,
    account: CloudflareAccount,
    worker_name: &str,
    image: &ContainerImage,
) -> Result<CloudflareProjectHost, CloudflareDeploymentError> {
    if account.id.len() != 32 || !account.id.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(CloudflareDeploymentError::Input(
            "invalid CLOUDFLARE_ACCOUNT_ID",
        ));
    }
    if !valid_token(&account.token) {
        return Err(CloudflareDeploymentError::Input(
            "CLOUDFLARE_API_TOKEN must contain visible ASCII characters",
        ));
    }
    if matches!(image, ContainerImage::LocalImage(_)) && engine.is_none() {
        return Err(CloudflareDeploymentError::Input(
            "Docker Engine is required to inspect the local guest image",
        ));
    }
    let api = Arc::new(GeneratedCloudflareApi::new(
        http.clone(),
        account.id.clone(),
        worker_name.to_string(),
        API,
        account.token.clone(),
    ));
    let worker_url =
        api.account_worker_url()
            .await
            .map_err(|source| CloudflareDeploymentError::Deploy {
                account: account.id.clone(),
                plane: None,
                worker: worker_name.to_string(),
                source,
            })?;
    let mut host = CloudflareDeployHost::new().with_api(api.clone());
    match image {
        ContainerImage::LocalImage(image) => {
            if image.trim().is_empty() {
                return Err(CloudflareDeploymentError::Input(
                    "the Docker guest image is empty",
                ));
            }
            let Some(engine) = engine else {
                return Err(CloudflareDeploymentError::Input(
                    "Docker Engine is required to inspect the local guest image",
                ));
            };
            let config = engine.image_inspect(image).await.map_err(|_| {
                CloudflareDeploymentError::Input(
                    "Docker Engine cannot inspect the staged guest image",
                )
            })?;
            if config.os.as_deref() != Some("linux")
                || config.architecture.as_deref() != Some("amd64")
            {
                return Err(CloudflareDeploymentError::Input(
                    "the guest image must target linux/amd64",
                ));
            }
            let image_id = config
                .id
                .as_deref()
                .and_then(|id| id.strip_prefix("sha256:"))
                .filter(|digest| {
                    digest.len() == 64 && digest.bytes().all(|byte| byte.is_ascii_hexdigit())
                })
                .ok_or(CloudflareDeploymentError::Input(
                    "Docker Engine returned no guest image digest",
                ))?;
            let builder = Arc::new(DockerImagePublisher {
                engine,
                api: Arc::clone(&api),
                account_id: account.id,
                image_id: image_id.to_string(),
            });
            host = host.with_images(builder);
        }
        ContainerImage::Registry { tag, digest } => {
            if !registry_reference(tag, digest.as_deref()) {
                return Err(CloudflareDeploymentError::Input(
                    "the preset registry image reference is invalid",
                ));
            }
        }
        ContainerImage::Dockerfile(_) => {
            return Err(CloudflareDeploymentError::Input(
                "use a staged local image or a digest-pinned registry image",
            ));
        }
    }
    Ok(CloudflareProjectHost {
        deployment: host,
        worker_url,
        api,
    })
}

fn registry_reference(tag: &str, digest: Option<&str>) -> bool {
    let valid_repository = !tag.is_empty()
        && !tag.contains(char::is_control)
        && !tag.contains(char::is_whitespace)
        && tag.contains('/');
    let valid_digest = digest.is_none_or(|digest| {
        digest
            .strip_prefix("sha256:")
            .is_some_and(|hex| hex.len() == 64 && hex.bytes().all(|byte| byte.is_ascii_hexdigit()))
    });
    valid_repository && valid_digest
}

struct DockerImagePublisher {
    engine: DockerClient,
    image_id: String,
    api: Arc<GeneratedCloudflareApi>,
    account_id: String,
}

impl ImageBuilder for DockerImagePublisher {
    fn reference(&self, tag: &str) -> String {
        format!("{REGISTRY}/{}/{tag}:{}", self.account_id, self.image_id)
    }

    fn build(&self, _dockerfile: &Path, _tag: &str) -> DeployFuture<'_, Result<(), DeployError>> {
        Box::pin(async {
            Err(DeployError::Unsupported {
                what: "use a staged linux/amd64 guest image from Docker Engine".to_string(),
            })
        })
    }

    fn tag_local(&self, _name: &str, tag: &str) -> DeployFuture<'_, Result<(), DeployError>> {
        let name = format!("sha256:{}", self.image_id);
        let tag = tag.to_string();
        Box::pin(async move {
            let (repository, label) = split_tag(&tag)?;
            self.engine
                .image_tag(&name, Some(repository), Some(label))
                .await
                .map_err(|_| {
                    publication_failure(&tag, "Docker Engine could not tag the guest image")
                })
        })
    }

    fn push(&self, tag: &str) -> DeployFuture<'_, Result<(), DeployError>> {
        let tag = tag.to_string();
        Box::pin(async move {
            let (repository, label) = split_tag(&tag)?;
            let auth = self.registry_auth(&tag).await?;
            self.engine
                .image_push(repository, Some(label), Some(auth.expose()))
                .await
                .map_err(|error| push_failure(&tag, "starting the Docker push", error))?
                .finish()
                .await
                .map_err(|error| push_failure(&tag, "reading Docker push progress", error))
        })
    }
}

impl DockerImagePublisher {
    async fn registry_auth(&self, image: &str) -> Result<Secret, DeployError> {
        let result = self
            .api
            .registry_credentials(
                REGISTRY,
                CcImageRegistryCredentialsConfiguration {
                    expiration_minutes: 15,
                    permissions: vec!["push".to_string(), "pull".to_string()],
                },
            )
            .await?;
        if result.account_id != self.account_id || result.registry_host != REGISTRY {
            return Err(publication_failure(
                image,
                "Cloudflare returned credentials for another registry",
            ));
        }
        let password = result
            .password
            .filter(|value| !value.is_empty())
            .ok_or_else(|| {
                publication_failure(image, "Cloudflare returned no registry password")
            })?;
        let login = AuthConfig {
            username: Some(result.username),
            password: Some(password),
            serveraddress: Some(result.registry_host),
        };
        let auth = serde_json::to_vec(&login)
            .map_err(|_| publication_failure(image, "could not encode registry credentials"))?;
        Ok(Secret::new(URL_SAFE.encode(auth)))
    }
}

fn split_tag(tag: &str) -> Result<(&str, &str), DeployError> {
    tag.rsplit_once(':')
        .ok_or_else(|| publication_failure(tag, "registry tag is missing"))
}

fn push_failure(image: &str, stage: &str, error: DockerError) -> DeployError {
    // Docker details can contain signed registry URLs. Report only known categories.
    let category = match error {
        DockerError::PushFailed(details) => registry_failure(&details).to_owned(),
        DockerError::Transport(details) => {
            let details = details.to_ascii_lowercase();
            if transfer_timed_out(&details) {
                "Docker transport timed out (retryable)"
            } else if transfer_interrupted(&details) {
                "Docker transport was interrupted (retryable)"
            } else {
                "Docker transport failed"
            }
            .to_owned()
        }
        DockerError::Api { status, .. } => {
            let retryable = matches!(status, 408 | 429 | 500..=599);
            let suffix = if retryable { " (retryable)" } else { "" };
            format!("Docker Engine returned HTTP {status}{suffix}")
        }
        DockerError::JsonParse(_) => "Docker Engine sent invalid push progress".to_owned(),
        DockerError::Unavailable(_) => "Docker Engine is unavailable".to_owned(),
        DockerError::UnsupportedApiVersion { .. } => {
            "Docker Engine does not support the client API version".to_owned()
        }
        _ => "Docker Engine rejected the push".to_owned(),
    };
    publication_failure(image, &format!("{category} while {stage}"))
}

fn registry_failure(details: &str) -> &'static str {
    let details = details.to_ascii_lowercase();
    let layer_commit = details.contains("commit layer")
        || details.contains("committing layer")
        || (details.contains("put ") && details.contains("/blobs/uploads/"));
    if transfer_timed_out(&details) {
        if layer_commit {
            "the registry layer commit timed out (retryable)"
        } else {
            "the registry upload timed out (retryable)"
        }
    } else if transfer_interrupted(&details) {
        if layer_commit {
            "the registry layer commit was interrupted (retryable)"
        } else {
            "the registry upload was interrupted (retryable)"
        }
    } else if layer_commit {
        "the registry refused the layer commit"
    } else {
        "the registry refused the push"
    }
}

fn transfer_timed_out(details: &str) -> bool {
    [
        "deadline exceeded",
        "timed out",
        "i/o timeout",
        "timeout awaiting",
    ]
    .iter()
    .any(|marker| details.contains(marker))
}

fn transfer_interrupted(details: &str) -> bool {
    ["connection reset", "unexpected eof", "broken pipe"]
        .iter()
        .any(|marker| details.contains(marker))
}

fn publication_failure(image: &str, step: &str) -> DeployError {
    DeployError::Push {
        image: image.to_string(),
        message: step.to_string(),
    }
}
