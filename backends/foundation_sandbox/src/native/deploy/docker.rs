//! Native Docker Engine publication for a Cloudflare sandbox deployment.

use std::path::Path;
use std::sync::Arc;

use base64::{engine::general_purpose::URL_SAFE, Engine as _};
use foundation_context::Ctx;
use foundation_deployment_cloudflare::deploy::{
    CloudflareDeployHost, ContainerImage, DeployError, DeployFuture, DeploymentOutcome,
    GeneratedCloudflareApi, ImageBuilder,
};
use foundation_deployment_cloudflare::generated::workers::CcImageRegistryCredentialsConfiguration;
use foundation_deployment_docker::client::DockerClient;
use foundation_deployment_docker::error::DockerError;
use foundation_deployment_docker::generated::auth::AuthConfig;
use foundation_deployment_docker::generated::json::{
    distribution_inspect_request, DistributionInspectArgs,
};
use foundation_netio::shared::http::SimpleHeader;
use foundation_netio::DynNetClient;

use super::{
    cloudflare, personal_worker_name, valid_token, CloudflareDeployment, CloudflareDeploymentError,
};
use crate::native::driver_files::{files, path_exists};
use crate::shared::{limits::SandboxLimits, Secret};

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
    provision_direct(ctx, prepared, http, request, limits).await
}

#[expect(
    clippy::result_large_err,
    reason = "the public error preserves the outcome"
)]
async fn provision_direct(
    ctx: &Ctx,
    prepared: CloudflareProjectHost,
    http: DynNetClient,
    request: CloudflareDeployment,
    limits: SandboxLimits,
) -> Result<DeploymentOutcome, CloudflareDeploymentError> {
    use crate::project_deploy::ProvisioningJournal;

    let name = personal_worker_name(&request.identity);
    let host_key = request.identity.clone();
    let failed = |source| CloudflareDeploymentError::Deploy {
        account: host_key.account().to_owned(),
        plane: Some(host_key.name().to_owned()),
        worker: name.clone(),
        source,
    };
    let storage_error = |error: crate::project_deploy::RegistryError| DeployError::Io {
        op: "open or update the verified provisioning receipt".into(),
        message: error.to_string(),
    };
    let observed = prepared.api.worker_tag(&name).await.map_err(&failed)?;
    let application = prepared.api.application(&name).await.map_err(&failed)?;
    if observed.is_none() && application.is_some() {
        return Err(CloudflareDeploymentError::Input(
            "a container already occupies the personal deployment name",
        ));
    }
    let host = crate::shared::host::SandboxHost::from_ctx(ctx)
        .map_err(|_| CloudflareDeploymentError::Input("the configured sandbox host is missing"))?;
    let files = files(ctx).map_err(|_| {
        CloudflareDeploymentError::Input("the native sandbox filesystem is missing")
    })?;
    let registry = files
        .open_owned_directory_async(host.config.registry_dir.clone(), true, 0o077)
        .await
        .map_err(|_| CloudflareDeploymentError::Input("cannot open the private host registry"))?
        .ok_or(CloudflareDeploymentError::Input(
            "the private host registry is missing",
        ))?;
    let (journal, _lock) =
        ProvisioningJournal::open_direct(ctx, registry, &host_key, &name, observed.is_some())
            .await
            .map_err(storage_error)
            .map_err(&failed)?;
    let live = prepared.api.worker_tag(&name).await.map_err(&failed)?;
    let saved = journal.reservation().await;
    let reservation_matches = match (&live, &saved) {
        (None, None) => true,
        (Some(live_tag), Some(saved_tag)) => live_tag == saved_tag,
        (None, Some(saved_tag)) => {
            let undeployed = !prepared
                .api
                .personal_worker_deployed(saved_tag)
                .await
                .map_err(&failed)?;
            if undeployed {
                journal
                    .clear_confirmed_undeployed_worker()
                    .await
                    .map_err(storage_error)
                    .map_err(&failed)?;
            }
            undeployed
        }
        (Some(_), None) => false,
    };
    if !reservation_matches {
        return Err(CloudflareDeploymentError::Input(
            "the Worker name has no matching verified reservation",
        ));
    }
    if let Some(application) = application {
        if journal.known_container(&name).await.as_deref() != Some(&application.id) {
            return Err(CloudflareDeploymentError::Input(
                "the container application has no verified identifier in the receipt",
            ));
        }
    }
    let tag = reconcile_direct_reservation(&prepared.api, &journal, &host_key, &name, saved)
        .await
        .map_err(|error| *error)?;
    let api = Arc::new(prepared.api.with_personal_worker(tag));
    let deploy_ctx = ctx.fork();
    deploy_ctx.store(super::DirectProvisioning {
        journal: journal.clone(),
        image_id: prepared.image_id.clone(),
        api: api.clone(),
    });
    let outcome = cloudflare(
        &deploy_ctx,
        prepared.deployment.clone().with_api(api),
        http,
        request,
        &prepared.worker_url,
        limits.clone(),
    )
    .await?;
    let outcome = prepared
        .wait_for_placement(ctx, &name, outcome, &limits)
        .await?;
    journal.verify(&outcome).await.map_err(failed)?;
    Ok(outcome)
}

async fn reconcile_direct_reservation(
    api: &GeneratedCloudflareApi,
    journal: &crate::project_deploy::ProvisioningJournal,
    host: &crate::shared::personal_host::PersonalHostKey,
    name: &str,
    saved: Option<String>,
) -> Result<String, Box<CloudflareDeploymentError>> {
    use crate::project_deploy::PersonalMutation;
    let failed = |source| CloudflareDeploymentError::Deploy {
        account: host.account().to_owned(),
        plane: Some(host.name().to_owned()),
        worker: name.to_owned(),
        source,
    };
    let tag = if let Some(saved) = saved {
        api.personal_worker_deployed(&saved)
            .await
            .map_err(|source| Box::new(failed(source)))?;
        saved
    } else {
        let reservation = journal
            .mutate(
                PersonalMutation::ReserveWorker,
                api.reserve_personal_worker(),
            )
            .await
            .map_err(|source| Box::new(failed(source)))?;
        let tag = reservation.id().to_owned();
        if let Err(write) = journal.reserve(&tag).await {
            let error = failed(DeployError::Io {
                op: "save the Worker reservation".into(),
                message: format!("Worker {tag}: {write}"),
            });
            let cleanup = match reservation.release_confirmed_empty().await {
                Ok(true) => journal
                    .finish_mutation(PersonalMutation::ReserveWorker)
                    .await
                    .map_err(|error| DeployError::Io {
                        op: "record the confirmed reservation deletion".into(),
                        message: error.to_string(),
                    }),
                Ok(false) => Ok(()),
                Err(error) => Err(error),
            };
            if let Err(source) = cleanup {
                return Err(Box::new(CloudflareDeploymentError::Rollback {
                    error: Box::new(error),
                    source,
                }));
            }
            return Err(Box::new(error));
        }
        tag
    };
    Ok(tag)
}

/// Provider services and placement checks for a project deployment.
pub struct CloudflareProjectHost {
    /// Services to pass to the Rust Cloudflare deployer.
    pub deployment: CloudflareDeployHost,
    /// Public Worker address in the selected account.
    pub worker_url: String,
    pub(crate) api: Arc<GeneratedCloudflareApi>,
    pub(crate) image_id: Option<String>,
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

/// Build the authenticated provider host for a Worker-only project plan.
///
/// The plan has no container image, so the call opens no Docker Engine client.
///
/// # Errors
/// Returns an invalid input or a Cloudflare access error.
#[expect(
    clippy::result_large_err,
    reason = "the public error keeps the deployment outcome and the provider error"
)]
pub(crate) async fn cloudflare_project_host_without_container(
    http: DynNetClient,
    account: CloudflareAccount,
    worker_name: &str,
) -> Result<CloudflareProjectHost, CloudflareDeploymentError> {
    cloudflare_project_host_with_optional_image(None, http, account, worker_name, None).await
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
    cloudflare_project_host_with_optional_image(engine, http, account, worker_name, Some(image))
        .await
}

#[expect(
    clippy::result_large_err,
    reason = "the public error keeps the deployment outcome and the provider error"
)]
async fn cloudflare_project_host_with_optional_image(
    engine: Option<DockerClient>,
    http: DynNetClient,
    account: CloudflareAccount,
    worker_name: &str,
    image: Option<&ContainerImage>,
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
    if matches!(image, Some(ContainerImage::LocalImage(_))) && engine.is_none() {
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
    let mut prepared_image_id = None;
    if let Some(image) = image {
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
                prepared_image_id = Some(image_id.to_owned());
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
    }
    Ok(CloudflareProjectHost {
        deployment: host,
        worker_url,
        api,
        image_id: prepared_image_id,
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
            self.start_push(&tag)
                .await?
                .finish()
                .await
                .map_err(|error| push_failure(&tag, "reading Docker push progress", error))
        })
    }

    fn push_tracked(&self, tag: &str) -> DeployFuture<'_, Result<String, DeployError>> {
        let tag = tag.to_owned();
        Box::pin(async move {
            let (repository, label) = split_tag(&tag)?;
            let digest = self
                .start_push(&tag)
                .await?
                .push_digest(label)
                .await
                .map_err(|error| push_failure(&tag, "verifying Docker push completion", error))?;
            Ok(format!("{repository}@{digest}"))
        })
    }

    fn confirm_image(
        &self,
        tag: &str,
        saved_reference: Option<&str>,
    ) -> DeployFuture<'_, Result<String, DeployError>> {
        let tag = tag.to_owned();
        let saved_reference = saved_reference.map(str::to_owned);
        Box::pin(async move {
            let (repository, _) = split_tag(&tag)?;
            let auth = self.registry_auth(&tag, false).await?;
            let endpoint = self
                .engine
                .api_url()
                .await
                .map_err(|error| push_failure(&tag, "opening the Docker Engine", error))?;
            let response = distribution_inspect_request(
                self.engine.api(),
                &DistributionInspectArgs { name: tag.clone() },
                &endpoint,
                Some(|builder: &mut foundation_netio::PreparedRequestBuilder| {
                    builder.set_header(SimpleHeader::custom("X-Registry-Auth"), auth.expose());
                }),
            )
            .await
            .map_err(|_| {
                publication_failure(&tag, "could not verify the published registry image")
            })?;
            if !(200..300).contains(&response.status) {
                return Err(publication_failure(
                    &tag,
                    "the registry denied the image lookup",
                ));
            }
            let digest = response
                .body
                .descriptor
                .digest
                .as_deref()
                .filter(|digest| registry_reference(repository, Some(digest)))
                .ok_or_else(|| {
                    publication_failure(&tag, "the registry did not return an immutable digest")
                })?;
            let verified = format!("{repository}@{digest}");
            if saved_reference
                .as_deref()
                .is_some_and(|saved| saved != verified)
            {
                return Err(publication_failure(
                    &tag,
                    "the registry image digest changed",
                ));
            }
            let source = format!("sha256:{}", self.image_id);
            let image =
                self.engine.image_inspect(&tag).await.map_err(|error| {
                    push_failure(&tag, "checking the pushed Docker image", error)
                })?;
            if image.id.as_deref() != Some(&source)
                || !image.repo_digests.unwrap_or_default().contains(&verified)
            {
                return Err(publication_failure(
                    &tag,
                    "the registry digest does not identify the pushed image",
                ));
            }
            Ok(verified)
        })
    }
}

impl DockerImagePublisher {
    async fn start_push(
        &self,
        tag: &str,
    ) -> Result<
        foundation_deployment_docker::client::body::ProgressStream<
            foundation_deployment_docker::generated::push::PushImageInfo,
        >,
        DeployError,
    > {
        let (repository, label) = split_tag(tag)?;
        let auth = self.registry_auth(tag, true).await.map_err(|source| {
            if matches!(
                source,
                DeployError::Api {
                    status: 401 | 403,
                    ..
                }
            ) {
                DeployError::MutationRejected {
                    source: Box::new(source),
                }
            } else {
                source
            }
        })?;
        self.engine
            .image_push(repository, Some(label), Some(auth.expose()))
            .await
            .map_err(|error| push_failure(tag, "starting the Docker push", error))
    }

    async fn registry_auth(&self, image: &str, push: bool) -> Result<Secret, DeployError> {
        let mut permissions = vec!["pull".to_string()];
        if push {
            permissions.insert(0, "push".to_string());
        }
        let result = self
            .api
            .registry_credentials(
                REGISTRY,
                CcImageRegistryCredentialsConfiguration {
                    expiration_minutes: 15,
                    permissions,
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
