//! Provision a personal Worker from a project plan and its prepared modules.

use std::sync::Arc;

use crate::shared::personal_host::PersonalHostKey;
use foundation_context::Ctx;
use foundation_deployment_cloudflare::deploy::generated_api::PersonalAccessApplication;
use foundation_deployment_cloudflare::deploy::{
    validate, Binding, ContainerImage, DeployError, DeploymentPlan, FoundationCloudflareDeployer,
    PreparedWorkerBundle, SecretStore,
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
    /// Initial exact allow address. Access owns every later policy change.
    pub email: &'a str,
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
    account: String,
    team: String,
    worker_name: String,
    worker_tag: Option<String>,
    access: Option<PersonalAccessApplication>,
    managed_policy_id: Option<String>,
}

impl<F: AsyncVfsFileSystem + DeploymentFileLocks> FileRegistry<F> {
    /// Grant one email on the personal deployment registered under this key.
    ///
    /// # Errors
    /// Returns an error for an unregistered host, changed identity, or rejected policy update.
    pub async fn grant_personal_email(
        &self,
        key: &DeploymentKey,
        owner: &PersonalHostKey,
        account: CloudflareAccount,
        expected_endpoint: Option<&str>,
        email: &str,
        http: DynNetClient,
    ) -> Result<(), PersonalWorkerError> {
        if !foundation_deployment_cloudflare::GeneratedCloudflareApi::is_exact_personal_email(email)
        {
            return Err(invalid("an exact email address is required"));
        }
        let _guard = self.lock(key).await?;
        let directory = format!("{REGISTRY}/{}", owner.digest());
        let mut record = self
            .storage
            .read_file::<PersonalRecord>(format!("{directory}/{RECEIPT_FILE}"))
            .await?
            .ok_or_else(|| invalid("the host has no registered personal deployment"))?;
        if record.key != *key || record.account != account.id || &record.host != owner {
            return Err(invalid("account or deployment alias mismatch"));
        }
        let app = record
            .access
            .as_ref()
            .ok_or_else(|| invalid("the registered deployment has no Access application"))?;
        if record.worker_tag.as_deref() != Some(app.worker_tag.as_str()) {
            return Err(invalid(
                "the receipt and application identify different Workers",
            ));
        }
        let api = foundation_deployment_cloudflare::GeneratedCloudflareApi::new(
            http,
            account.id,
            record.worker_name.clone(),
            "https://api.cloudflare.com/client/v4",
            account.token,
        );
        if api.worker_tag(&record.worker_name).await? != record.worker_tag {
            return Err(invalid("the registered Worker identity changed"));
        }
        let endpoint = api.account_worker_url().await?;
        if expected_endpoint.is_some_and(|expected| expected != endpoint) {
            return Err(invalid("the registered host points to a different Worker"));
        }
        let policy_id = api.personal_policy_id(app).await?;
        if let Some(saved) = &record.managed_policy_id {
            if *saved != policy_id {
                return Err(invalid("the managed policy identity changed"));
            }
        } else {
            record.managed_policy_id = Some(policy_id.clone());
            self.storage
                .write_file(&directory, RECEIPT_FILE, &record)
                .await?;
        }
        api.grant_personal_email(app, &policy_id, email).await?;
        Ok(())
    }

    /// Provision or update one reserved personal Worker and return its Access endpoint.
    ///
    /// The caller authenticates and registers this endpoint after the provider check.
    ///
    /// # Errors
    /// Returns an error if the plan, provider resources, or Access identity cannot be verified.
    pub async fn provision_personal_worker(
        &self,
        ctx: &Ctx,
        request: PersonalWorkerRequest<'_>,
    ) -> Result<String, PersonalWorkerError> {
        let PersonalWorkerRequest {
            key,
            email,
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
        validate_personal_inputs(email, team, &account.id, &plan)?;
        let _lock = self.lock(key).await?;
        let owner = PersonalHostKey::new(key.name(), email)
            .map_err(|_| invalid("the personal host identity is invalid"))?;
        let directory = format!("{REGISTRY}/{}", owner.digest());
        ensure_dir(&self.storage.files, &directory).await?;
        let mut record = self
            .reserve_personal_worker(
                key,
                &owner,
                &account.id,
                team,
                expected_endpoint,
                &directory,
            )
            .await?;
        plan.worker.name.clone_from(&record.worker_name);
        let [container] = plan.containers.as_mut_slice() else {
            return Err(invalid(
                "a personal Worker plan must name one sandbox container",
            ));
        };
        container.name.clone_from(&record.worker_name);
        let ContainerImage::LocalImage(image) = &container.image else {
            return Err(invalid("the personal Worker needs a prepared Docker image"));
        };
        let host = cloudflare_project_host(engine, http, account, &record.worker_name, image)
            .await
            .map_err(Box::new)?;
        if expected_endpoint.is_some_and(|expected| expected != host.worker_url) {
            return Err(invalid(
                "this client alias belongs to a different control plane",
            ));
        }
        add_deployment_identity(&mut plan, &record, &host.worker_url);

        let observed = host.api.worker_tag(&record.worker_name).await?;
        let tag = match (&record.worker_tag, observed) {
            (Some(saved), Some(current)) if saved == &current => current,
            (Some(_), _) => return Err(invalid("the saved Worker identity changed")),
            (None, Some(_)) => {
                return Err(invalid(
                    "the provider name exists without a verified Worker receipt",
                ))
            }
            (None, None) => host.api.stage_personal_worker(ctx, &plan, &bundle).await?,
        };
        if record.worker_tag.is_none() {
            record.worker_tag = Some(tag.clone());
            self.storage
                .write_file(&directory, RECEIPT_FILE, &record)
                .await?;
        }

        let access = if let Some(selected) = &record.access {
            selected.clone()
        } else {
            let selected = match host
                .api
                .recover_personal_access(&record.worker_name, &tag)
                .await?
            {
                Some(selected) => selected,
                None => {
                    host.api
                        .create_personal_access(&record.worker_name, &tag, email)
                        .await?
                }
            };
            record.access = Some(selected.clone());
            self.storage
                .write_file(&directory, RECEIPT_FILE, &record)
                .await?;
            selected
        };
        set_plain_binding(
            &mut plan,
            "EWE_SANDBOX_ACCESS_APPLICATION",
            access.app_id.clone(),
        );
        let plan = host.api.personal_plan(plan, team, &access).await?;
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
        host.api
            .enable_personal_worker(&record.worker_name, &access)
            .await?;
        Ok(outcome.worker_url)
    }
    async fn reserve_personal_worker(
        &self,
        key: &DeploymentKey,
        owner: &PersonalHostKey,
        account: &str,
        team: &str,
        expected_endpoint: Option<&str>,
        directory: &str,
    ) -> Result<PersonalRecord, PersonalWorkerError> {
        if let Some(record) = self
            .storage
            .read_file::<PersonalRecord>(format!("{directory}/{RECEIPT_FILE}"))
            .await?
        {
            if record.key != *key
                || record.account != account
                || record.team != team
                || &record.host != owner
            {
                return Err(invalid(
                    "the saved personal deployment identity does not match",
                ));
            }
            return Ok(record);
        }
        if expected_endpoint.is_some() {
            return Err(invalid(
                "this client alias has no matching personal project record",
            ));
        }
        // The full key remains in the receipt and the protected Worker bindings.
        let digest = owner.digest();
        let record = PersonalRecord {
            host: owner.clone(),
            key: key.clone(),
            account: account.into(),
            team: team.into(),
            worker_name: format!("ewe-ph-{}", &digest[..56]),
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

fn add_deployment_identity(plan: &mut DeploymentPlan, record: &PersonalRecord, address: &str) {
    let identity = worker_host_identity(&record.account, &record.worker_name).to_string();
    for (name, value) in [
        (HOST_IDENTITY_BINDING, identity),
        ("EWE_SANDBOX_HOST_NAME", record.host.name().to_owned()),
        ("EWE_SANDBOX_OWNER_EMAIL", record.host.owner().to_owned()),
        ("AGENT_RPC_LOCAL_PRINCIPAL", record.worker_name.clone()),
        ("AGENT_RPC_PUBLIC_URL", address.to_string()),
    ] {
        set_plain_binding(plan, name, value);
    }
    plan.secrets.retain(|secret| secret.name != "SANDBOX_TOKEN");
}

fn set_plain_binding(plan: &mut DeploymentPlan, name: &str, value: String) {
    plan.bindings.retain(|binding| binding.name() != name);
    plan.bindings.push(Binding::PlainText {
        name: name.into(),
        value,
    });
}

fn validate_personal_inputs(
    email: &str,
    team: &str,
    account: &str,
    plan: &DeploymentPlan,
) -> Result<(), PersonalWorkerError> {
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
    if account.len() != 32 || !account.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(invalid("the Cloudflare account identifier is invalid"));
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
