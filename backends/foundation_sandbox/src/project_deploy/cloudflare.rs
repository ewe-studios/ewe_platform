//! Apply a project plan through the existing native Cloudflare provider.

use std::sync::Arc;

use async_trait::async_trait;
use foundation_context::Ctx;
use foundation_deployment_cloudflare::deploy::{
    Binding, CloudflareDeployer, ContainerImage, DeployError, DeploymentOutcome, DeploymentPlan,
    FoundationCloudflareDeployer, PreparedWorkerBundle, Route, SecretStore,
};
use foundation_deployment_docker::client::DockerClient;
use foundation_netio::DynNetClient;

use super::{
    DURABLE_OBJECT_LOCATION_HINT_BINDING, DeploymentDefinition, PartialProviderResources,
    ProjectDeploymentProvider, ProviderFailure, ProviderResources, VerifiedDeployment,
};
use crate::host_client::{HOST_IDENTITY_BINDING, HostIdentity, HostSession, NamedHostError};
use crate::native::deploy::{
    CloudflareAccount, CloudflareProjectHost, check_control_plane_address,
    cloudflare_project_host_for_image, valid_token, worker_host_identity,
};
use crate::shared::{Secret, limits::SandboxLimits};

/// Probe and authenticate an existing Cloudflare sandbox control plane.
///
/// # Errors
/// Returns a transport, authorization, or missing identity error.
pub async fn connect_cloudflare_host(
    ctx: Ctx,
    http: DynNetClient,
    endpoint: &str,
    token: Secret,
    limits: SandboxLimits,
) -> Result<HostSession, NamedHostError> {
    crate::host_client::https::connect_https_host(ctx, http, endpoint, token, limits).await
}

/// Credentials that the project supplies for the provider and its control plane.
pub struct CloudflareRegistryCredentials {
    /// Access token scoped to the registered Cloudflare account.
    pub deployment_token: Secret,
    /// Bearer token for the control plane readiness check.
    pub control_token: Secret,
    /// Values for the project's Worker secret references.
    pub worker_secrets: Arc<dyn SecretStore>,
}

/// The verification that the provider runs after a deployment.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DeploymentVerification {
    /// The Worker serves the sandbox control plane. Probe it with the control token.
    SandboxControlPlane,
    /// The Worker serves a named preset. The preset has its own contract, so the
    /// sandbox control-plane probe does not apply.
    PresetWorker,
}

impl DeploymentVerification {
    /// Whether the provider probes the sandbox control plane.
    #[must_use]
    pub const fn probes_control_plane(self) -> bool {
        matches!(self, Self::SandboxControlPlane)
    }
}

/// Verify the deployed address with the selected mode.
///
/// The probe runs only for a sandbox control plane. A preset Worker skips the
/// probe and keeps the address, placement and image checks.
pub async fn verify_deployment_address<F>(verification: DeploymentVerification, probe: F) -> bool
where
    F: core::future::Future<Output = bool>,
{
    verify_deployment_check(verification, async {
        probe
            .await
            .then_some(())
            .ok_or("control-plane probe failed")
    })
    .await
    .is_ok()
}

async fn verify_deployment_check<F>(
    verification: DeploymentVerification,
    probe: F,
) -> Result<(), &'static str>
where
    F: core::future::Future<Output = Result<(), &'static str>>,
{
    if verification.probes_control_plane() {
        probe.await
    } else {
        Ok(())
    }
}

/// The native Cloudflare adapter for the project deployment service.
pub struct CloudflareRegistryProvider {
    engine: Option<DockerClient>,
    http: DynNetClient,
    limits: SandboxLimits,
    prepared: Option<PreparedWorkerBundle>,
    verification: DeploymentVerification,
}

impl CloudflareRegistryProvider {
    /// Use the caller's optional Docker Engine client, HTTPS transport, and limits.
    ///
    /// A digest-pinned registry image needs no Docker Engine. A local image
    /// needs the client to inspect the image before publication.
    #[must_use]
    pub fn new(engine: Option<DockerClient>, http: DynNetClient, limits: SandboxLimits) -> Self {
        Self {
            engine,
            http,
            limits,
            prepared: None,
            verification: DeploymentVerification::SandboxControlPlane,
        }
    }

    /// Select the verification that runs after the deployment.
    #[must_use]
    pub fn with_verification(mut self, verification: DeploymentVerification) -> Self {
        self.verification = verification;
        self
    }

    /// Publish a completed Worker build with the project plan.
    #[must_use]
    pub fn with_prepared_worker(mut self, bundle: PreparedWorkerBundle) -> Self {
        self.prepared = Some(bundle);
        self
    }
}

fn registered_container<'plan>(
    plan: &'plan mut DeploymentPlan,
    definition: &DeploymentDefinition,
    control_token: &Secret,
) -> Result<(Option<String>, &'plan ContainerImage), ProviderFailure> {
    let failure = || ProviderFailure {
        stage: "check the registered plan",
        diagnostic: None,
        partial: None,
    };
    let [container] = plan.containers.as_slice() else {
        return Err(failure());
    };
    if plan.worker.name != definition.worker_name
        || container.name != definition.container_name
        || !valid_token(control_token)
    {
        return Err(failure());
    }
    match plan
        .bindings
        .iter()
        .find(|binding| binding.name() == HOST_IDENTITY_BINDING)
    {
        Some(Binding::PlainText { value, .. }) if value.parse::<HostIdentity>().is_ok() => {}
        Some(_) => return Err(failure()),
        None => plan.bindings.push(Binding::PlainText {
            name: HOST_IDENTITY_BINDING.to_string(),
            value: worker_host_identity(&definition.account_id, &definition.worker_name)
                .to_string(),
        }),
    }
    if let Some(hint) = definition.durable_object_location_hint {
        plan.bindings
            .retain(|binding| binding.name() != DURABLE_OBJECT_LOCATION_HINT_BINDING);
        plan.bindings.push(Binding::PlainText {
            name: DURABLE_OBJECT_LOCATION_HINT_BINDING.into(),
            value: hint.as_str().into(),
        });
    }
    foundation_deployment_cloudflare::deploy::plan::validate(plan).map_err(|_| failure())?;
    let route = plan.routes.first().map(Route::worker_address);
    if route
        .as_deref()
        .is_some_and(|address| !safe_address(address))
    {
        return Err(failure());
    }
    if matches!(&container.image, ContainerImage::Dockerfile(_)) {
        return Err(failure());
    }
    Ok((route, &container.image))
}

#[async_trait]
impl ProjectDeploymentProvider for CloudflareRegistryProvider {
    type Plan = DeploymentPlan;
    type Credential = CloudflareRegistryCredentials;

    async fn reconcile(
        &self,
        ctx: &Ctx,
        definition: &DeploymentDefinition,
        mut plan: DeploymentPlan,
        credential: CloudflareRegistryCredentials,
    ) -> Result<VerifiedDeployment, ProviderFailure> {
        let (route, image) =
            registered_container(&mut plan, definition, &credential.control_token)?;
        let host = cloudflare_project_host_for_image(
            self.engine.clone(),
            self.http.clone(),
            CloudflareAccount {
                id: definition.account_id.clone(),
                token: credential.deployment_token,
            },
            &definition.worker_name,
            image,
        )
        .await
        .map_err(|error| ProviderFailure {
            stage: "prepare the provider and image",
            diagnostic: Some(project_diagnostic(definition, &error)),
            partial: None,
        })?;

        let mut known = preflight_resources(&host, definition).await?;
        let outcome = apply_project_plan(
            ctx,
            &host,
            plan,
            credential.worker_secrets,
            self.prepared.as_ref(),
        )
        .await;
        let outcome = match outcome {
            Ok(outcome) => outcome,
            Err(error) => {
                known.deployment_id = match &error {
                    DeployError::PostPromotion { deployment, .. }
                    | DeployError::PartialDeployment { deployment, .. } => {
                        Some(deployment.to_string())
                    }
                    _ => None,
                };
                return Err(partial_failure(
                    &host,
                    definition,
                    "apply the project plan",
                    known,
                    Some(project_diagnostic(definition, &error)),
                )
                .await);
            }
        };
        known.deployment_id = Some(outcome.id.to_string());
        let outcome = match host
            .wait_for_placement(ctx, &definition.container_name, outcome, &self.limits)
            .await
        {
            Ok(outcome) => outcome,
            Err(error) => {
                return Err(partial_failure(
                    &host,
                    definition,
                    "verify container placement",
                    known,
                    Some(project_diagnostic(definition, &error)),
                )
                .await);
            }
        };
        let expected = route.as_deref().unwrap_or(&host.worker_url);
        let verified = if outcome.worker_url == expected {
            verify_deployment_check(
                self.verification,
                check_control_plane_address(
                    ctx,
                    self.http.clone(),
                    &outcome.worker_url,
                    credential.control_token,
                    self.limits.clone(),
                ),
            )
            .await
        } else {
            Err("Cloudflare returned an unexpected Worker address")
        };
        if let Err(reason) = verified {
            let stage = match self.verification {
                DeploymentVerification::SandboxControlPlane => "verify the selected control plane",
                DeploymentVerification::PresetWorker => "verify the preset Worker address",
            };
            return Err(partial_failure(
                &host,
                definition,
                stage,
                known,
                Some(project_diagnostic(definition, &reason)),
            )
            .await);
        }
        verified_resources(&host, definition, outcome.worker_url, known).await
    }
}

async fn preflight_resources(
    host: &CloudflareProjectHost,
    definition: &DeploymentDefinition,
) -> Result<PartialProviderResources, ProviderFailure> {
    let access_failure = |stage, error: DeployError| ProviderFailure {
        stage,
        diagnostic: Some(project_diagnostic(definition, &error)),
        partial: None,
    };
    let worker_id = host
        .api
        .worker_id(&definition.worker_name)
        .await
        .map_err(|error| access_failure("read the registered Worker", error))?;
    let container_id = host
        .api
        .container_application_id(&definition.container_name)
        .await
        .map_err(|error| access_failure("read the registered container", error))?;
    Ok(PartialProviderResources {
        worker_id,
        container_id,
        deployment_id: None,
        inspection_failed: false,
    })
}

async fn apply_project_plan(
    ctx: &Ctx,
    host: &CloudflareProjectHost,
    plan: DeploymentPlan,
    secrets: Arc<dyn SecretStore>,
    prepared: Option<&PreparedWorkerBundle>,
) -> Result<DeploymentOutcome, DeployError> {
    let deployment_ctx = ctx.fork();
    deployment_ctx.store(host.deployment.clone().with_secrets(secrets));
    let deployer = FoundationCloudflareDeployer::new();
    match prepared {
        Some(bundle) => {
            deployer
                .deploy_prepared(deployment_ctx, plan, bundle.clone())
                .await
        }
        None => deployer.deploy(deployment_ctx, plan).await,
    }
}

async fn verified_resources(
    host: &CloudflareProjectHost,
    definition: &DeploymentDefinition,
    worker_address: String,
    known: PartialProviderResources,
) -> Result<VerifiedDeployment, ProviderFailure> {
    let resources = observed_resources(host, definition, known.deployment_id.clone()).await;
    let (Some(worker_id), Some(container_id)) =
        (resources.worker_id.clone(), resources.container_id.clone())
    else {
        return Err(ProviderFailure {
            stage: "read verified resource identifiers",
            diagnostic: None,
            partial: Some(with_known_resources(resources, known)),
        });
    };
    Ok(VerifiedDeployment {
        worker_address,
        resources: ProviderResources {
            worker_id,
            container_id,
            deployment_id: resources.deployment_id,
        },
    })
}

fn project_diagnostic(definition: &DeploymentDefinition, error: &impl std::fmt::Display) -> String {
    format!(
        "Cloudflare account {}, plane {}, Worker {}, container {}: {error}",
        definition.account_id,
        definition.key.name(),
        definition.worker_name,
        definition.container_name,
    )
}

async fn observed_resources(
    host: &CloudflareProjectHost,
    definition: &DeploymentDefinition,
    deployment_id: Option<String>,
) -> PartialProviderResources {
    let (worker, container) = futures::join!(
        host.api.worker_id(&definition.worker_name),
        host.api
            .container_application_id(&definition.container_name)
    );
    let inspection_failed = worker.is_err() || container.is_err();
    PartialProviderResources {
        worker_id: worker.unwrap_or(None),
        container_id: container.unwrap_or(None),
        deployment_id,
        inspection_failed,
    }
}

async fn partial_failure(
    host: &CloudflareProjectHost,
    definition: &DeploymentDefinition,
    stage: &'static str,
    known: PartialProviderResources,
    diagnostic: Option<String>,
) -> ProviderFailure {
    let partial = observed_resources(host, definition, known.deployment_id.clone()).await;
    let partial = with_known_resources(partial, known);
    ProviderFailure {
        stage,
        diagnostic,
        partial: (partial.worker_id.is_some()
            || partial.container_id.is_some()
            || partial.deployment_id.is_some()
            || partial.inspection_failed)
            .then_some(partial),
    }
}

fn safe_address(address: &str) -> bool {
    address.strip_prefix("https://").is_some_and(|rest| {
        !rest.starts_with('/')
            && !rest.is_empty()
            && rest.bytes().all(|byte| byte.is_ascii_graphic())
            && !rest.contains(['@', '?', '#', '*', '\\'])
    })
}

fn with_known_resources(
    mut observed: PartialProviderResources,
    known: PartialProviderResources,
) -> PartialProviderResources {
    observed.worker_id = observed.worker_id.or(known.worker_id);
    observed.container_id = observed.container_id.or(known.container_id);
    observed
}
