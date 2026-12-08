//! Apply a project plan through the existing native Cloudflare provider.

use std::sync::Arc;

use async_trait::async_trait;
use foundation_connectrpc::H1Transport;
use foundation_context::Ctx;
use foundation_core::url::Uri;
use foundation_deployment_cloudflare::deploy::{
    Binding, CloudflareDeployer, ContainerImage, DeployError, DeploymentPlan,
    FoundationCloudflareDeployer, PreparedWorkerBundle, SecretStore,
};
use foundation_deployment_docker::client::DockerClient;
use foundation_netio::DynNetClient;

use super::{
    DeploymentDefinition, PartialProviderResources, ProjectDeploymentProvider, ProviderFailure,
    ProviderResources, VerifiedDeployment, DURABLE_OBJECT_LOCATION_HINT_BINDING,
};
use crate::host_client::{HostIdentity, HostSession, NamedHostError, HOST_IDENTITY_BINDING};
use crate::native::deploy::{
    cloudflare_project_host, valid_token, verify_control_plane_address, worker_host_identity,
    CloudflareAccount, CloudflareProjectHost,
};
use crate::shared::{control::SandboxRpcClient, limits::SandboxLimits, Secret};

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
    let invalid_endpoint = || NamedHostError::TransportFailure {
        reason: "the control plane needs an HTTPS address without embedded credentials".to_string(),
    };
    let uri = Uri::parse(endpoint).map_err(|_| invalid_endpoint())?;
    if uri.scheme().as_str() != "https"
        || !uri
            .authority
            .as_ref()
            .is_some_and(|authority| authority.userinfo().is_none())
        || uri.query().is_some()
        || uri.fragment.is_some()
    {
        return Err(invalid_endpoint());
    }
    if !valid_token(&token) {
        return Err(NamedHostError::CredentialFailure);
    }
    let client =
        SandboxRpcClient::with_authority(ctx, Arc::new(H1Transport::new(http)), limits, endpoint)
            .with_token(token);
    let probe = client.probe_info().await?;
    let identity = probe
        .host_identity
        .clone()
        .ok_or(NamedHostError::HostIdentityMissing)?;
    Ok(HostSession {
        identity,
        probe,
        provider: Arc::new(client),
    })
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

/// The native Cloudflare adapter for the project deployment service.
pub struct CloudflareRegistryProvider {
    engine: DockerClient,
    http: DynNetClient,
    limits: SandboxLimits,
    prepared: Option<PreparedWorkerBundle>,
}

impl CloudflareRegistryProvider {
    /// Use the caller's Docker Engine client, HTTPS transport, and limits.
    #[must_use]
    pub fn new(engine: DockerClient, http: DynNetClient, limits: SandboxLimits) -> Self {
        Self {
            engine,
            http,
            limits,
            prepared: None,
        }
    }

    /// Publish a completed Worker build with the project plan.
    #[must_use]
    pub fn with_prepared_worker(mut self, bundle: PreparedWorkerBundle) -> Self {
        self.prepared = Some(bundle);
        self
    }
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
        let failure = || ProviderFailure {
            stage: "check the registered plan",
            partial: None,
        };
        let [container] = plan.containers.as_slice() else {
            return Err(failure());
        };
        if plan.worker.name != definition.worker_name
            || container.name != definition.container_name
            || !valid_token(&credential.control_token)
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
        foundation_deployment_cloudflare::deploy::plan::validate(&plan).map_err(|_| failure())?;
        let route = plan.routes.first().map(|route| route.worker_address());
        if route
            .as_deref()
            .is_some_and(|address| !safe_address(address))
        {
            return Err(failure());
        }
        let ContainerImage::LocalImage(image) = &container.image else {
            return Err(failure());
        };
        let host = cloudflare_project_host(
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
        .map_err(|_| ProviderFailure {
            stage: "prepare the provider and image",
            partial: None,
        })?;

        let deployment_ctx = ctx.fork();
        deployment_ctx.store(
            host.deployment
                .clone()
                .with_secrets(credential.worker_secrets),
        );
        let deployer = FoundationCloudflareDeployer::new();
        let outcome = match &self.prepared {
            Some(bundle) => {
                deployer
                    .deploy_prepared(deployment_ctx, plan, bundle.clone())
                    .await
            }
            None => deployer.deploy(deployment_ctx, plan).await,
        };
        let outcome = match outcome {
            Ok(outcome) => outcome,
            Err(error) => {
                let deployment_id = match error {
                    DeployError::PostPromotion { deployment, .. } => Some(deployment.to_string()),
                    _ => None,
                };
                return Err(partial_failure(
                    &host,
                    definition,
                    "apply the project plan",
                    deployment_id,
                )
                .await);
            }
        };
        let deployment_id = Some(outcome.id.to_string());
        let outcome = match host
            .wait_for_placement(ctx, &definition.container_name, outcome, &self.limits)
            .await
        {
            Ok(outcome) => outcome,
            Err(_) => {
                return Err(partial_failure(
                    &host,
                    definition,
                    "verify container placement",
                    deployment_id,
                )
                .await)
            }
        };
        let expected = route.as_deref().unwrap_or(&host.worker_url);
        if outcome.worker_url != expected
            || !verify_control_plane_address(
                ctx,
                self.http.clone(),
                &outcome.worker_url,
                credential.control_token,
                self.limits.clone(),
            )
            .await
        {
            return Err(partial_failure(
                &host,
                definition,
                "verify the selected control plane",
                deployment_id,
            )
            .await);
        }
        let resources = observed_resources(&host, definition, deployment_id).await;
        let (Some(worker_id), Some(container_id)) =
            (resources.worker_id.clone(), resources.container_id.clone())
        else {
            return Err(ProviderFailure {
                stage: "read verified resource identifiers",
                partial: Some(resources),
            });
        };
        Ok(VerifiedDeployment {
            worker_address: outcome.worker_url,
            resources: ProviderResources {
                worker_id,
                container_id,
                deployment_id: resources.deployment_id,
            },
        })
    }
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
    deployment_id: Option<String>,
) -> ProviderFailure {
    let partial = observed_resources(host, definition, deployment_id).await;
    ProviderFailure {
        stage,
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
