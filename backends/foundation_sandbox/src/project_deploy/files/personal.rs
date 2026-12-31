//! Provision a personal Worker from a project plan and its prepared modules.

use std::path::PathBuf;
use std::sync::Arc;

use crate::shared::personal_host::PersonalHostKey;
use foundation_context::Ctx;
use foundation_deployment_cloudflare::deploy::generated_api::PersonalAccessApplication;
use foundation_deployment_cloudflare::deploy::wrangler::{
    prepare_wrangler_output, WranglerOutputLimits,
};
use foundation_deployment_cloudflare::deploy::{
    validate, Binding, ContainerImage, DeployError, DeploymentId, DeploymentPlan,
    FoundationCloudflareDeployer, SecretStore,
};
use foundation_deployment_docker::client::DockerClient;
use foundation_nativeapis::native::vfs::NativeFs;
use foundation_netio::DynNetClient;
use serde::{Deserialize, Serialize};

use super::{
    ensure_dir,
    provisioning::{PersonalMutation, ProvisioningJournal},
    FileRegistry, REGISTRY,
};
use crate::host_client::HOST_IDENTITY_BINDING;
use crate::native::deploy::{
    cloudflare_project_host, cloudflare_project_host_without_container, provisioning_fingerprint,
    worker_host_identity, CloudflareAccount, CloudflareDeploymentError,
};
use crate::project_deploy::{
    storage::{DeploymentManager, DeploymentStore, DeploymentStoreProvider},
    DeploymentKey, RegistryError,
};
use crate::shared::{ids::SandboxId, limits::SandboxLimits, Secret};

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
    /// Docker Engine that holds the prepared guest image when the plan names a container.
    pub engine: Option<DockerClient>,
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
    #[display("cannot save Worker {id} ({write}) or complete reservation recovery ({source})")]
    Rollback {
        /// The confirmed Worker identifier.
        id: String,
        /// The local write error.
        write: RegistryError,
        /// The provider cleanup error.
        source: DeployError,
    },
    /// The Cloudflare deployment operation failed.
    Deploy(DeployError),
    /// A confirmed provider resource cannot be saved in the local receipt.
    #[display("cannot record the confirmed {resource} {id}: {source}")]
    Checkpoint {
        /// The provider resource kind.
        resource: &'static str,
        /// The provider resource identifier.
        id: String,
        /// The failed storage operation.
        source: RegistryError,
    },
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

pub(crate) struct PersonalWorkerCandidate {
    pub(crate) endpoint: String,
    pub(crate) control_token: Option<Secret>,
    #[cfg(feature = "deploy-cloudflare-cli")]
    pub(crate) deployment: DeploymentId,
    #[cfg(feature = "deploy-cloudflare-cli")]
    host: PersonalHostKey,
    #[cfg(feature = "deploy-cloudflare-cli")]
    provider: foundation_deployment_cloudflare::GeneratedCloudflareApi,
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
        let candidate = self
            .provision_personal_worker_candidate(ctx, request, None)
            .await?;
        Ok((candidate.endpoint, candidate.control_token))
    }

    /// Resume a protected Worker after confirming that a preliminary container read failed.
    ///
    /// The caller must confirm the failed read for this exact application from the original attempt.
    ///
    /// # Errors
    /// Returns an error if the attempt, application, or provider state cannot be verified.
    pub async fn recover_personal_worker_container(
        &self,
        ctx: &Ctx,
        request: PersonalWorkerRequest<'_>,
        name: &str,
    ) -> Result<(String, Option<Secret>), PersonalWorkerError> {
        let candidate = self
            .provision_personal_worker_candidate(ctx, request, Some(name))
            .await?;
        Ok((candidate.endpoint, candidate.control_token))
    }

    pub(crate) async fn provision_personal_worker_candidate(
        &self,
        ctx: &Ctx,
        request: PersonalWorkerRequest<'_>,
        recovery: Option<&str>,
    ) -> Result<PersonalWorkerCandidate, PersonalWorkerError> {
        let account = request.host.account().to_owned();
        let plane = request.host.name().to_owned();
        self.provision_personal_worker_inner(ctx, request, recovery)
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
        recovery: Option<&str>,
    ) -> Result<PersonalWorkerCandidate, PersonalWorkerError> {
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
        let has_container = !plan.containers.is_empty();
        if recovery.is_some() && !has_container {
            return Err(invalid(
                "container recovery does not apply to a Worker-only plan with no container",
            ));
        }
        if recovery.is_some_and(|name| !with_cf_access || name != worker_name) {
            return Err(invalid(
                "confirm the exact protected Worker container application",
            ));
        }
        plan.worker.name.clone_from(&worker_name);
        let container_image = match plan.containers.as_mut_slice() {
            [] => None,
            [container] => {
                container.name.clone_from(&worker_name);
                let ContainerImage::LocalImage(image) = &container.image else {
                    return Err(invalid("the personal Worker needs a prepared Docker image"));
                };
                Some(image.clone())
            }
            _ => {
                return Err(invalid(
                    "a personal Worker plan accepts zero or one sandbox container",
                ));
            }
        };
        let verify_http = http.clone();
        let host = match container_image.as_deref() {
            Some(image) => {
                let Some(engine) = engine else {
                    return Err(invalid(
                        "Docker Engine is required to inspect the local guest image",
                    ));
                };
                cloudflare_project_host(engine, http, account, &worker_name, image)
                    .await
                    .map_err(Box::new)?
            }
            None => cloudflare_project_host_without_container(http, account, &worker_name)
                .await
                .map_err(Box::new)?,
        };
        if recovery.is_some() && host.image_id.is_none() {
            return Err(invalid(
                "container recovery needs the original immutable local image",
            ));
        }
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
        if (recovery.is_some() || expected_endpoint.is_some()) && observed.is_none() {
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

        let journal =
            ProvisioningJournal::open(ctx, repository, &directory, owner, &worker_name).await?;
        let bootstrap = journal.bootstrap().await;
        if recovery.is_some()
            && (record.worker_tag.is_none()
                || record.access.is_none()
                || record.managed_policy_id.is_none())
        {
            return Err(invalid(
                "recovery requires the saved Worker and Access receipts",
            ));
        }
        let deployed = if let Some(tag) = &record.worker_tag {
            let deployed = host.api.personal_worker_deployed(tag).await?;
            if !deployed && expected_endpoint.is_some() {
                return Err(invalid("the registered Worker has no deployment"));
            }
            deployed
        } else {
            false
        };
        if has_container {
            if let Some(application) = host.api.application(&worker_name).await? {
                if recovery.is_some() {
                    return Err(invalid(
                        "a container application already occupies the recovery name",
                    ));
                }
                if journal.known_container(&worker_name).await.as_deref() != Some(&application.id) {
                    return Err(invalid(
                        "a container already occupies the personal deployment name without a verified receipt; inspect the provider resource before retrying",
                    ));
                }
            }
        }
        let existing_access = if with_cf_access {
            repository
                .verify_existing_personal_access(
                    &host.api,
                    &directory,
                    &mut record,
                    deployed && bootstrap.is_none(),
                )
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
        let fingerprint =
            provisioning_fingerprint(ctx, &plan, host.image_id.as_deref(), Some(&bundle)).await?;
        let (resume, recovery_deployment) = if let Some(name) = recovery {
            let (resume, deployment) = journal
                .begin_container_recovery(&fingerprint, name, record.worker_tag.as_deref())
                .await?;
            (resume, Some(deployment))
        } else {
            (journal.begin(fingerprint).await?, None)
        };
        let tag = if let Some(saved) = &record.worker_tag {
            saved.clone()
        } else {
            // The provider rejects a second creator even when the clients use separate stores.
            let reservation = journal
                .mutate(PersonalMutation::ReserveWorker, async {
                    if with_cf_access {
                        host.api.reserve_protected_personal_worker().await
                    } else {
                        host.api.reserve_personal_worker().await
                    }
                })
                .await?;
            let tag = reservation.id().to_owned();
            record.worker_tag = Some(tag.clone());
            if let Err(write) = repository
                .storage
                .write_file(&directory, RECEIPT_FILE, &record)
                .await
            {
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
                    return Err(PersonalWorkerError::Rollback {
                        id: tag,
                        write,
                        source,
                    });
                }
                return Err(PersonalWorkerError::Checkpoint {
                    resource: "Worker reservation",
                    id: tag,
                    source: write,
                });
            }
            tag
        };
        journal.reserve(&tag).await?;
        let mut provider = host.api.with_personal_worker(tag.clone());
        let access = if with_cf_access {
            provider = provider.defer_public_address();
            provider
                .verify_personal_address_gate(&tag, existing_access.is_some())
                .await?;
            let (access, policy) = if let Some(existing) = existing_access {
                journal
                    .finish_mutation(PersonalMutation::CreateAccess)
                    .await?;
                existing
            } else {
                let deployment = if let Some(saved) = bootstrap {
                    saved
                } else {
                    let id = journal
                        .mutate(
                            PersonalMutation::UploadBootstrap,
                            provider.upload_personal_bootstrap(ctx, &plan, &bundle),
                        )
                        .await?;
                    journal.save_bootstrap(&id).await.map_err(|error| {
                        DeployError::PartialDeployment {
                            deployment: id.clone(),
                            source: Box::new(DeployError::Io {
                                op: "save the Access bootstrap deployment".into(),
                                message: error.to_string(),
                            }),
                        }
                    })?;
                    id
                };
                provider
                    .close_personal_bootstrap(&worker_name, &deployment)
                    .await?;
                journal
                    .verify_closed_bootstrap(&deployment)
                    .await
                    .map_err(|source| PersonalWorkerError::Checkpoint {
                        resource: "closed Access bootstrap",
                        id: deployment.to_string(),
                        source,
                    })?;
                let access = journal
                    .mutate(
                        PersonalMutation::CreateAccess,
                        host.api.create_personal_access_unverified(
                            &worker_name,
                            &tag,
                            owner.owner(),
                        ),
                    )
                    .await?;
                let confirmed = repository
                    .save_verified_personal_access(&host.api, &directory, &mut record, access, &tag)
                    .await?;
                journal
                    .finish_mutation(PersonalMutation::CreateAccess)
                    .await?;
                confirmed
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
        deployment_ctx.store(resume);
        deployment_ctx.store(
            host.deployment
                .clone()
                .with_api(Arc::new(provider.clone()))
                .with_secrets(secrets),
        );
        let worker_publisher = FoundationCloudflareDeployer::new();
        if let (Some(name), Some(deployment)) = (recovery, recovery_deployment) {
            worker_publisher
                .recover_container_prewrite(&deployment_ctx, &plan, name, &deployment)
                .await?;
        }
        let outcome = worker_publisher
            .deploy_prepared(deployment_ctx.clone(), plan, bundle)
            .await?;
        let outcome = if has_container {
            host.wait_for_placement(ctx, &record.worker_name, outcome, limits)
                .await
                .map_err(Box::new)?
        } else {
            outcome
        };
        if outcome.worker_url != host.worker_url {
            return Err(Box::new(CloudflareDeploymentError::Verify {
                outcome,
                reason: "Cloudflare returned an unexpected Worker address",
            })
            .into());
        }
        if let Some(access) = access {
            let progress = deployment_ctx
                .get::<foundation_deployment_cloudflare::deploy::DeploymentResume>()
                .ok_or_else(|| invalid("the scoped deployment progress is missing"))?
                .snapshot();
            provider
                .enable_verified_personal_worker(
                    &record.worker_name,
                    &outcome.id,
                    progress.worker.as_ref(),
                    &access,
                    &[
                        ("EWE_SANDBOX_ACCOUNT_ID", record.host.account()),
                        ("EWE_SANDBOX_HOST_NAME", record.host.name()),
                        ("EWE_SANDBOX_OWNER_EMAIL", record.host.owner()),
                    ],
                    record.managed_policy_id.as_deref(),
                )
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
        if with_cf_access {
            journal.await_registration(&outcome).await?;
        } else {
            journal.verify(&outcome).await?;
        }
        Ok(PersonalWorkerCandidate {
            endpoint: outcome.worker_url,
            control_token,
            #[cfg(feature = "deploy-cloudflare-cli")]
            deployment: outcome.id,
            #[cfg(feature = "deploy-cloudflare-cli")]
            host: owner.clone(),
            #[cfg(feature = "deploy-cloudflare-cli")]
            provider,
        })
    }

    /// Check that the selected host still has this deployment awaiting registration.
    /// # Errors
    /// Returns an error for a different host, address or deployment.
    pub async fn check_personal_worker_candidate(
        &self,
        ctx: &Ctx,
        key: &DeploymentKey,
        owner: &PersonalHostKey,
        endpoint: &str,
        deployment: &DeploymentId,
    ) -> Result<(), PersonalWorkerError> {
        let (journal, _lock) = self.open_personal_registration(ctx, key, owner).await?;
        journal.registration_candidate(endpoint, deployment).await?;
        Ok(())
    }

    #[cfg(feature = "deploy-cloudflare-cli")]
    pub(crate) async fn confirm_personal_worker_registration(
        &self,
        ctx: &Ctx,
        key: &DeploymentKey,
        owner: &PersonalHostKey,
        candidate: &PersonalWorkerCandidate,
    ) -> Result<(), PersonalWorkerError> {
        if &candidate.host != owner {
            return Err(invalid(
                "the registration belongs to a different personal host",
            ));
        }
        let (journal, _lock) = self.open_personal_registration(ctx, key, owner).await?;
        let outcome = journal
            .registration_candidate(&candidate.endpoint, &candidate.deployment)
            .await?;
        let worker = crate::native::deploy::personal_worker_name(owner);
        candidate
            .provider
            .verify_recorded_deployment(&worker, &candidate.deployment)
            .await?;
        journal.verify(&outcome).await?;
        Ok(())
    }

    async fn open_personal_registration(
        &self,
        ctx: &Ctx,
        key: &DeploymentKey,
        owner: &PersonalHostKey,
    ) -> Result<
        (
            Arc<ProvisioningJournal>,
            foundation_nativeapis::native::vfs::native_fs::NativeFileLock,
        ),
        PersonalWorkerError,
    > {
        self.check_key(key)?;
        if key.name() != owner.name() {
            return Err(invalid("the registration names a different personal plane"));
        }
        let manager = DeploymentManager::client(
            ctx,
            key.project(),
            self.storage.files.clone(),
            owner.clone(),
        )?;
        let paired = manager.open(owner.clone()).await?;
        let repository = paired.repository();
        let directory = record_directory(owner);
        let lock = repository.storage.lock(&directory, ".lock").await?;
        let worker = crate::native::deploy::personal_worker_name(owner);
        let journal =
            ProvisioningJournal::open(ctx, repository, &directory, owner, &worker).await?;
        Ok((journal, lock))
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
        let selected = if let Some(saved) = &record.access {
            Some(saved.clone())
        } else {
            api.check_personal_access_name(&record.worker_name).await?;
            None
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
                .await
                .map_err(|source| PersonalWorkerError::Checkpoint {
                    resource: "Access application",
                    id: access.app_id.clone(),
                    source,
                })?;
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
                .await
                .map_err(|source| PersonalWorkerError::Checkpoint {
                    resource: "Access policy",
                    id: policy.clone(),
                    source,
                })?;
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
    match plan.containers.as_slice() {
        [] => {}
        [container] if matches!(container.image, ContainerImage::LocalImage(_)) => {}
        [_] => {
            return Err(invalid("the personal Worker needs a prepared Docker image"));
        }
        _ => {
            return Err(invalid(
                "a personal Worker plan accepts zero or one sandbox container",
            ));
        }
    }
    validate(plan).map_err(Into::into)
}

fn invalid(message: &'static str) -> PersonalWorkerError {
    PersonalWorkerError::Input(message)
}
