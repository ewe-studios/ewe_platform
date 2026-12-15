//! Provision a personal Worker from a project plan and its prepared modules.

use std::sync::Arc;

use crate::shared::personal_host::PersonalHostKey;
use foundation_context::Ctx;
use foundation_deployment_cloudflare::deploy::generated_api::PersonalAccessApplication;
use foundation_deployment_cloudflare::deploy::{
    validate, Binding, ContainerImage, DeployError, DeploymentPlan, FoundationCloudflareDeployer,
    PreparedWorkerBundle, SecretSource, SecretStore,
};
use foundation_deployment_docker::client::DockerClient;
use foundation_nativeapis::shared::vfs::AsyncVfsFileSystem;
use foundation_netio::DynNetClient;
use serde::{Deserialize, Serialize};

use super::{ensure_dir, DeploymentFileLocks, FileRegistry, REGISTRY};
use crate::host_client::HOST_IDENTITY_BINDING;
use crate::native::deploy::{
    cloudflare_project_host, worker_host_identity, CloudflareAccount, CloudflareDeploymentError,
};
use crate::project_deploy::{DeploymentKey, RegistryError};
use crate::shared::limits::SandboxLimits;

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
    /// Completed Worker bundle with the Access gate.
    pub bundle: PreparedWorkerBundle,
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
    /// The Cloudflare deployment operation failed.
    Deploy(DeployError),
    /// The container host could not verify its provider resources.
    Host(Box<CloudflareDeploymentError>),
}

#[derive(Deserialize, Serialize)]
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

impl<F: AsyncVfsFileSystem + DeploymentFileLocks> FileRegistry<F> {
    /// Provision or update one reserved personal Worker and return its Access endpoint.
    ///
    /// The caller authenticates and registers this endpoint after the provider check.
    ///
    /// # Errors
    /// Returns an error if the plan, provider resources, or Access identity cannot be verified.
    #[expect(
        clippy::too_many_lines,
        reason = "the provisioning steps must stay ordered for the saved receipt"
    )]
    pub async fn provision_personal_worker(
        &self,
        ctx: &Ctx,
        request: PersonalWorkerRequest<'_>,
    ) -> Result<String, PersonalWorkerError> {
        let PersonalWorkerRequest {
            key,
            host: owner,
            with_cf_access,
            expected_endpoint,
            team,
            account,
            mut plan,
            bundle,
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
        let control_token = if with_cf_access {
            None
        } else {
            Some(
                secrets
                    .get("SANDBOX_TOKEN", &SecretSource::WorkerSecret)
                    .await
                    .map_err(|_| {
                        invalid("the project must supply SANDBOX_TOKEN without --with-cf-access")
                    })?,
            )
        };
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
        self.check_key(key)?;
        let directory = record_directory(owner);
        for parent in ["/deploy", "/deploy/cf", REGISTRY] {
            ensure_dir(&self.storage.files, parent).await?;
        }
        let _lock = self.storage.lock(&directory, ".lock").await?;
        let observed = host.api.worker_tag(&worker_name).await?;
        let mut record = self
            .reserve_personal_worker(
                key,
                owner,
                team,
                with_cf_access,
                expected_endpoint,
                &directory,
                &worker_name,
                observed.as_deref(),
            )
            .await?;
        add_deployment_identity(&mut plan, &record, &host.worker_url, with_cf_access);

        let access = if with_cf_access {
            let tag = match &record.worker_tag {
                Some(saved) => saved.clone(),
                None => host.api.stage_personal_worker(ctx, &plan, &bundle).await?,
            };
            if record.worker_tag.is_none() {
                record.worker_tag = Some(tag.clone());
                self.storage
                    .write_file(&directory, RECEIPT_FILE, &record)
                    .await?;
            }

            let (access, policy) = self
                .access_for_worker(&host.api, &directory, &mut record, &tag, owner.owner())
                .await?;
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
        deployment_ctx.store(host.deployment.clone().with_secrets(secrets));
        let outcome = FoundationCloudflareDeployer::new()
            .deploy_prepared(deployment_ctx, plan, bundle)
            .await?;
        let outcome = host
            .wait_for_placement(ctx, &record.worker_name, outcome, limits)
            .await
            .map_err(Box::new)?;
        if outcome.worker_url != host.worker_url {
            return Err(invalid("Cloudflare returned an unexpected Worker address"));
        }
        if let Some(access) = access {
            host.api
                .enable_personal_worker(&record.worker_name, &access)
                .await?;
        } else if let Some(token) = control_token {
            if record.worker_tag.is_none() {
                let tag = host
                    .api
                    .worker_tag(&record.worker_name)
                    .await?
                    .ok_or_else(|| invalid("the deployed Worker has no immutable tag"))?;
                record.worker_tag = Some(tag);
                self.storage
                    .write_file(&directory, RECEIPT_FILE, &record)
                    .await?;
            }
            if !crate::native::deploy::verify_control_plane(
                ctx,
                verify_http,
                &record.worker_name,
                &outcome.worker_url,
                token,
                (*limits).clone(),
            )
            .await
            {
                return Err(invalid(
                    "the deployed Worker did not accept the control-plane token",
                ));
            }
        }
        Ok(outcome.worker_url)
    }
    async fn access_for_worker(
        &self,
        api: &foundation_deployment_cloudflare::GeneratedCloudflareApi,
        directory: &str,
        record: &mut PersonalRecord,
        tag: &str,
        email: &str,
    ) -> Result<(PersonalAccessApplication, String), PersonalWorkerError> {
        let access = if let Some(selected) = &record.access {
            selected.clone()
        } else {
            let selected = match api
                .recover_personal_access(&record.worker_name, tag)
                .await?
            {
                Some(selected) => selected,
                None => {
                    api.create_personal_access(&record.worker_name, tag, email)
                        .await?
                }
            };
            record.access = Some(selected.clone());
            self.storage
                .write_file(directory, RECEIPT_FILE, record)
                .await?;
            selected
        };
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

    async fn reserve_personal_worker(
        &self,
        key: &DeploymentKey,
        owner: &PersonalHostKey,
        team: &str,
        with_cf_access: bool,
        expected_endpoint: Option<&str>,
        directory: &str,
        worker_name: &str,
        observed_tag: Option<&str>,
    ) -> Result<PersonalRecord, PersonalWorkerError> {
        if let Some(record) = self
            .storage
            .read_file::<PersonalRecord>(format!("{directory}/{RECEIPT_FILE}"))
            .await?
        {
            if record.key != *key
                || record.with_cf_access != with_cf_access
                || record.worker_name != worker_name
                || record.team != team
                || record.host != *owner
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
        if expected_endpoint.is_some() {
            return Err(invalid(
                "this client alias has no matching personal project record",
            ));
        }
        // The full key remains in the receipt and the protected Worker bindings.
        let record = PersonalRecord {
            host: owner.clone(),
            key: key.clone(),
            team: team.into(),
            with_cf_access,
            worker_name: worker_name.into(),
            worker_tag: None,
            access: None,
            managed_policy_id: None,
        };
        self.storage
            .write_file(directory, RECEIPT_FILE, &record)
            .await?;
        Ok(record)
    }
}

fn add_deployment_identity(
    plan: &mut DeploymentPlan,
    record: &PersonalRecord,
    address: &str,
    with_cf_access: bool,
) {
    let identity = worker_host_identity(record.host.account(), &record.worker_name).to_string();
    for (name, value) in [
        (HOST_IDENTITY_BINDING, identity),
        ("EWE_SANDBOX_ACCOUNT_ID", record.host.account().to_owned()),
        ("EWE_SANDBOX_HOST_NAME", record.host.name().to_owned()),
        ("EWE_SANDBOX_OWNER_EMAIL", record.host.owner().to_owned()),
        ("AGENT_RPC_LOCAL_PRINCIPAL", record.worker_name.clone()),
        ("AGENT_RPC_PUBLIC_URL", address.to_string()),
    ] {
        set_plain_binding(plan, name, value);
    }
    if with_cf_access {
        // Access protects the Worker. Do not send the control-plane token.
        plan.secrets.retain(|secret| secret.name != "SANDBOX_TOKEN");
    }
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
    if with_cf_access {
        if !foundation_deployment_cloudflare::GeneratedCloudflareApi::is_exact_personal_email(email)
            || team.is_empty()
            || team.starts_with('-')
            || team.ends_with('-')
            || !team
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
        {
            return Err(invalid(
                "an exact email address and an Access team are required",
            ));
        }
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
