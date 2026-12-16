//! Provision a personal Worker from a project plan and its prepared modules.

use std::path::PathBuf;
use std::sync::Arc;

use crate::shared::personal_host::PersonalHostKey;
use foundation_context::Ctx;
use foundation_deployment_cloudflare::deploy::generated_api::PersonalAccessApplication;
use foundation_deployment_cloudflare::deploy::wrangler::{
    WranglerOutputLimits, prepare_wrangler_output,
};
use foundation_deployment_cloudflare::deploy::{
    Binding, ContainerImage, DeployError, DeploymentPlan, FoundationCloudflareDeployer,
    SecretStore, validate,
};
use foundation_deployment_docker::client::DockerClient;
use foundation_nativeapis::native::vfs::NativeFs;
use foundation_netio::DynNetClient;
use serde::{Deserialize, Serialize};

use super::{FileRegistry, REGISTRY, ensure_dir};
use crate::host_client::HOST_IDENTITY_BINDING;
use crate::native::deploy::{
    CloudflareAccount, CloudflareDeploymentError, cloudflare_project_host, worker_host_identity,
};
use crate::project_deploy::{
    DeploymentKey, RegistryError,
    storage::{DeploymentManager, DeploymentStore, DeploymentStoreProvider},
};
use crate::shared::{Secret, ids::SandboxId, limits::SandboxLimits};

const RECEIPT_FILE: &str = "personal.toml";

/// The project inputs and provider services for a personal Worker.
pub struct PersonalWorkerRequest<'a> {
    /// Local project and deployment alias.
    pub key: &'a DeploymentKey,
    /// Immutable identity in both authentication modes.
    pub host: &'a PersonalHostKey,
    /// Protect the deployment with Cloudflare Access.
    pub with_cf_access: bool,
    /// An endpoint already saved under this alias on this client, if present.
    pub expected_endpoint: Option<&'a str>,
    /// Cloudflare Access organization label.
    pub team: &'a str,
    /// Account and its management credential.
    pub account: CloudflareAccount,
    /// Project-owned plan. The operation assigns isolated resource names.
    pub plan: DeploymentPlan,
    /// Verified path to the prepared Worker upload in the project.
    pub worker_upload: PathBuf,
    /// Project secret resolver.
    pub secrets: Arc<dyn SecretStore>,
    /// Docker Engine that holds the prepared guest image.
    pub engine: DockerClient,
    /// Network client used by the provider operations.
    pub http: DynNetClient,
    /// Readiness limits.
    pub limits: &'a SandboxLimits,
}

/// Failure while preparing or looking up a personal Worker.
#[derive(Debug, derive_more::Display, derive_more::Error, derive_more::From)]
pub enum PersonalWorkerError {
    /// The request or saved identity is invalid.
    #[display("{_0}")]
    Input(#[error(not(source))] &'static str),
    /// The project registry could not complete the operation.
    Registry(RegistryError),
    /// The provider cannot release an empty Worker after the receipt write fails.
    #[display("cannot save the Worker receipt ({write}) or release its reservation ({source})")]
    Rollback {
        /// The local write error.
        write: RegistryError,
        /// The provider cleanup error.
        source: DeployError,
    },
    /// The Cloudflare deployment operation failed.
    Deploy(DeployError),
    /// Provisioning failed for the selected account and plane.
    #[display("Cloudflare account {account}, plane {plane}: {source}")]
    Scoped {
        /// The account selected for this operation.
        account: String,
        /// The personal plane selected for this operation.
        plane: String,
        /// The original failure and any recovery detail.
        source: Box<PersonalWorkerError>,
    },
    /// The container host could not verify its provider resources.
    Host(Box<CloudflareDeploymentError>),
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct PersonalRecord {
    host: PersonalHostKey,
    key: DeploymentKey,
    team: String,
    with_cf_access: bool,
    worker_name: String,
    worker_tag: Option<String>,
    access: Option<PersonalAccessApplication>,
    managed_policy_id: Option<String>,
}

fn record_directory(owner: &PersonalHostKey) -> String {
    format!("{REGISTRY}/{}", owner.digest())
}

impl FileRegistry<NativeFs> {
    /// Provision or update one reserved personal Worker and return its endpoint and optional token.
    ///
    /// The caller authenticates and registers this endpoint after the provider check.
    ///
    /// # Errors
    /// Returns an error if the plan, provider resources, or Access identity cannot be verified.
    pub async fn provision_personal_worker(
        &self,
        ctx: &Ctx,
        request: PersonalWorkerRequest<'_>,
    ) -> Result<(String, Option<Secret>), PersonalWorkerError> {
        let account = request.host.account().to_owned();
        let plane = request.host.name().to_owned();
        self.provision_personal_worker_inner(ctx, request)
            .await
            .map_err(|source| match source {
                PersonalWorkerError::Deploy(_)
                | PersonalWorkerError::Host(_)
                | PersonalWorkerError::Rollback { .. } => PersonalWorkerError::Scoped {
                    account,
                    plane,
                    source: Box::new(source),
                },
                other => other,
            })
    }

    #[expect(
        clippy::too_many_lines,
        reason = "the provisioning steps must stay ordered for the saved receipt"
    )]
    async fn provision_personal_worker_inner(
        &self,
        ctx: &Ctx,
        request: PersonalWorkerRequest<'_>,
    ) -> Result<(String, Option<Secret>), PersonalWorkerError> {
        let PersonalWorkerRequest {
            key,
            host: owner,
            with_cf_access,
            expected_endpoint,
            team,
            account,
            mut plan,
            worker_upload,
            secrets,
            engine,
            http,
            limits,
        } = request;
        if owner.account() != account.id || owner.name() != key.name() {
            return Err(invalid(
                "the selected account or plane differs from the personal identity",
            ));
        }
        validate_personal_inputs(with_cf_access, owner.owner(), team, &plan)?;
        let digest = owner.digest();
        let worker_name = format!("ewe-ph-{}", &digest[..56]);
        plan.worker.name.clone_from(&worker_name);
        let [container] = plan.containers.as_mut_slice() else {
            return Err(invalid(
                "a personal Worker plan must name one sandbox container",
            ));
        };
        container.name.clone_from(&worker_name);
        let ContainerImage::LocalImage(image) = &container.image else {
            return Err(invalid("the personal Worker needs a prepared Docker image"));
        };
        let verify_http = http.clone();
        let host = cloudflare_project_host(engine, http, account, &worker_name, image)
            .await
            .map_err(Box::new)?;
        if expected_endpoint.is_some_and(|expected| expected != host.worker_url) {
            return Err(invalid(
                "this client alias belongs to a different control plane",
            ));
        }
        add_deployment_identity(
            &mut plan,
            owner,
            &worker_name,
            &host.worker_url,
            with_cf_access,
        )?;

        self.check_key(key)?;
        let observed = host.api.worker_tag(&worker_name).await?;
        if expected_endpoint.is_some() && observed.is_none() {
            return Err(invalid("the saved Worker identity changed"));
        }
        let manager = DeploymentManager::client(
            ctx,
            key.project(),
            self.storage.files.clone(),
            owner.clone(),
        )?;
        let paired = if expected_endpoint.is_some() || observed.is_some() {
            manager.open(owner.clone()).await?
        } else {
            manager.initialize().await?
        };
        let repository = paired.repository();
        let directory = record_directory(owner);
        for parent in ["/deploy", "/deploy/cf", REGISTRY] {
            ensure_dir(&repository.storage.files, parent).await?;
        }
        let _lock = repository.storage.lock(&directory, ".lock").await?;
        let observed = host.api.worker_tag(&worker_name).await?;
        let mut record = repository
            .prepare_personal_receipt(
                &directory,
                PersonalRecord {
                    host: owner.clone(),
                    key: key.clone(),
                    team: team.into(),
                    with_cf_access,
                    worker_name: worker_name.clone(),
                    worker_tag: None,
                    access: None,
                    managed_policy_id: None,
                },
                expected_endpoint.is_some(),
                observed.as_deref(),
            )
            .await?;

        let deployed = if let Some(tag) = &record.worker_tag {
            let deployed = host.api.personal_worker_deployed(tag).await?;
            if !deployed && expected_endpoint.is_some() {
                return Err(invalid("the registered Worker has no deployment"));
            }
            deployed
        } else {
            false
        };
        if host.api.application(&worker_name).await?.is_some() && record.worker_tag.is_none() {
            return Err(invalid(
                "a container already occupies the personal deployment name",
            ));
        }
        let existing_access = if with_cf_access {
            repository
                .verify_existing_personal_access(&host.api, &directory, &mut record, deployed)
                .await?
        } else {
            None
        };

        let mut control_token = None;
        for reference in &plan.secrets {
            let value = secrets.get(&reference.name, &reference.source).await?;
            if reference.name == "SANDBOX_TOKEN" {
                control_token = Some(value);
            }
        }
        if !with_cf_access && control_token.is_none() {
            return Err(invalid(
                "the project must supply SANDBOX_TOKEN without --with-cf-access",
            ));
        }

        let stage_name = format!(".worker-upload-{}", SandboxId::generate(ctx));
        let stage = paired
            .files()
            .create_staging_directory_async(stage_name.clone().into(), 0o700)
            .await
            .map_err(|_| RegistryError::Storage)?;
        let bundle = prepare_wrangler_output(
            &worker_upload,
            &paired.files().root().join(stage_name),
            &plan,
            WranglerOutputLimits::default(),
        )
        .await?;
        let tag = if let Some(saved) = &record.worker_tag {
            saved.clone()
        } else {
            // The provider rejects a second creator even when the clients use separate stores.
            let reservation = host.api.reserve_personal_worker().await?;
            let tag = reservation.id().to_owned();
            record.worker_tag = Some(tag.clone());
            if let Err(write) = repository
                .storage
                .write_file(&directory, RECEIPT_FILE, &record)
                .await
            {
                if let Err(source) = reservation.release_if_empty().await {
                    return Err(PersonalWorkerError::Rollback { write, source });
                }
                return Err(write.into());
            }
            tag
        };
        let api = Arc::new(host.api.with_personal_worker(tag.clone()));
        let access = if with_cf_access {
            let (access, policy) = if let Some(existing) = existing_access {
                existing
            } else {
                api.stage_personal_worker(ctx, &plan, &bundle).await?;
                let access = host
                    .api
                    .create_personal_access(&worker_name, &tag, owner.owner())
                    .await?;
                repository
                    .save_verified_personal_access(&host.api, &directory, &mut record, access, &tag)
                    .await?
            };
            set_plain_binding(
                &mut plan,
                "EWE_SANDBOX_ACCESS_APPLICATION",
                access.app_id.clone(),
            );
            for (name, value) in [
                ("EWE_SANDBOX_GRANT_WORKER_TAG", tag.clone()),
                ("EWE_SANDBOX_GRANT_POLICY", policy),
            ] {
                set_plain_binding(&mut plan, name, value);
            }
            plan = host.api.personal_plan(plan, team, &access).await?;
            Some(access)
        } else {
            None
        };
        let deployment_ctx = ctx.fork();
        deployment_ctx.store(host.deployment.clone().with_api(api).with_secrets(secrets));
        let outcome = FoundationCloudflareDeployer::new()
            .deploy_prepared(deployment_ctx, plan, bundle)
            .await?;
        let outcome = host
            .wait_for_placement(ctx, &record.worker_name, outcome, limits)
            .await
            .map_err(Box::new)?;
        if outcome.worker_url != host.worker_url {
            return Err(Box::new(CloudflareDeploymentError::Verify {
                outcome,
                reason: "Cloudflare returned an unexpected Worker address",
            })
            .into());
        }
        if let Some(access) = access {
            host.api
                .enable_personal_worker(&record.worker_name, &access)
                .await
                .map_err(|source| DeployError::PartialDeployment {
                    deployment: outcome.id.clone(),
                    source: Box::new(source),
                })?;
        } else if let Some(token) = &control_token {
            crate::native::deploy::check_personal_control_plane(
                ctx,
                verify_http,
                owner,
                &outcome.worker_url,
                token.clone(),
                (*limits).clone(),
            )
            .await
            .map_err(|reason| {
                Box::new(CloudflareDeploymentError::Verify {
                    outcome: outcome.clone(),
                    reason,
                })
            })?;
        }
        drop(stage);
        Ok((outcome.worker_url, control_token))
    }
    async fn verify_existing_personal_access(
        &self,
        api: &foundation_deployment_cloudflare::GeneratedCloudflareApi,
        directory: &str,
        record: &mut PersonalRecord,
        deployed: bool,
    ) -> Result<Option<(PersonalAccessApplication, String)>, PersonalWorkerError> {
        let Some(tag) = record.worker_tag.clone() else {
            api.check_personal_access_name(&record.worker_name).await?;
            return Ok(None);
        };
        let selected = match &record.access {
            Some(saved) => Some(saved.clone()),
            None => {
                api.recover_personal_access(&record.worker_name, &tag)
                    .await?
            }
        };
        match selected {
            Some(access) => self
                .save_verified_personal_access(api, directory, record, access, &tag)
                .await
                .map(Some),
            None if deployed || record.managed_policy_id.is_some() => Err(invalid(
                "the personal Worker has no verified Access application",
            )),
            None => Ok(None),
        }
    }

    async fn save_verified_personal_access(
        &self,
        api: &foundation_deployment_cloudflare::GeneratedCloudflareApi,
        directory: &str,
        record: &mut PersonalRecord,
        access: PersonalAccessApplication,
        tag: &str,
    ) -> Result<(PersonalAccessApplication, String), PersonalWorkerError> {
        if access.worker_tag != tag {
            return Err(invalid(
                "the saved Access application names a different Worker",
            ));
        }
        if record.access.is_none() {
            record.access = Some(access.clone());
            self.storage
                .write_file(directory, RECEIPT_FILE, record)
                .await?;
        }
        let policy = api.personal_policy_id(&access).await?;
        if record
            .managed_policy_id
            .as_ref()
            .is_some_and(|saved| saved != &policy)
        {
            return Err(invalid("the managed policy identity changed"));
        }
        if record.managed_policy_id.is_none() {
            record.managed_policy_id = Some(policy.clone());
            self.storage
                .write_file(directory, RECEIPT_FILE, record)
                .await?;
        }
        Ok((access, policy))
    }

    async fn prepare_personal_receipt(
        &self,
        directory: &str,
        requested: PersonalRecord,
        has_expected_endpoint: bool,
        observed_tag: Option<&str>,
    ) -> Result<PersonalRecord, PersonalWorkerError> {
        if let Some(record) = self
            .storage
            .read_file::<PersonalRecord>(format!("{directory}/{RECEIPT_FILE}"))
            .await?
        {
            if record.key != requested.key
                || record.with_cf_access != requested.with_cf_access
                || record.worker_name != requested.worker_name
                || record.team != requested.team
                || record.host != requested.host
            {
                return Err(invalid(
                    "the saved personal deployment identity does not match",
                ));
            }
            if record.worker_tag.as_deref() != observed_tag {
                return Err(invalid("the saved Worker identity changed"));
            }
            return Ok(record);
        }
        if observed_tag.is_some() {
            return Err(invalid(
                "the provider name exists without a verified Worker receipt",
            ));
        }
        if has_expected_endpoint {
            return Err(invalid(
                "this client alias has no matching personal project record",
            ));
        }
        // The full key remains in the receipt and the protected Worker bindings.
        Ok(requested)
    }
}

fn add_deployment_identity(
    plan: &mut DeploymentPlan,
    host: &PersonalHostKey,
    worker: &str,
    address: &str,
    with_cf_access: bool,
) -> Result<(), PersonalWorkerError> {
    let identity = worker_host_identity(host.account(), worker).to_string();
    for (name, value) in [
        (HOST_IDENTITY_BINDING, identity),
        ("EWE_SANDBOX_ACCOUNT_ID", host.account().to_owned()),
        ("EWE_SANDBOX_HOST_NAME", host.name().to_owned()),
        ("EWE_SANDBOX_OWNER_EMAIL", host.owner().to_owned()),
        ("AGENT_RPC_LOCAL_PRINCIPAL", worker.to_owned()),
        ("AGENT_RPC_PUBLIC_URL", address.to_owned()),
    ] {
        if plan.bindings.iter().any(|binding| {
            binding.name() == name
                && !matches!(binding, Binding::PlainText { value: supplied, .. } if supplied == &value)
        }) {
            return Err(invalid("the project plan has a conflicting Worker identity binding"));
        }
        set_plain_binding(plan, name, value);
    }
    if with_cf_access {
        // Access protects the Worker. Do not send the control-plane token.
        plan.secrets.retain(|secret| secret.name != "SANDBOX_TOKEN");
    }
    Ok(())
}

fn set_plain_binding(plan: &mut DeploymentPlan, name: &str, value: String) {
    plan.bindings.retain(|binding| binding.name() != name);
    plan.bindings.push(Binding::PlainText {
        name: name.into(),
        value,
    });
}

fn validate_personal_inputs(
    with_cf_access: bool,
    email: &str,
    team: &str,
    plan: &DeploymentPlan,
) -> Result<(), PersonalWorkerError> {
    if with_cf_access
        && (!foundation_deployment_cloudflare::GeneratedCloudflareApi::is_exact_personal_email(
            email,
        ) || team.is_empty()
            || team.starts_with('-')
            || team.ends_with('-')
            || !team
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-'))
    {
        return Err(invalid(
            "an exact email address and an Access team are required",
        ));
    }
    if !plan.routes.is_empty()
        || plan.bindings.iter().any(|binding| {
            matches!(
                binding,
                Binding::D1 { .. }
                    | Binding::Kv { .. }
                    | Binding::R2 { .. }
                    | Binding::Service { .. }
            )
        })
    {
        return Err(invalid(
            "a personal plan cannot attach pre-existing routes or shared storage",
        ));
    }
    if !matches!(plan.containers.as_slice(), [container] if matches!(container.image, ContainerImage::LocalImage(_)))
    {
        return Err(invalid(
            "the personal Worker needs one prepared Docker image",
        ));
    }
    validate(plan).map_err(Into::into)
}

fn invalid(message: &'static str) -> PersonalWorkerError {
    PersonalWorkerError::Input(message)
}
