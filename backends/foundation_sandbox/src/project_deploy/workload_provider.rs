//! Publish and remove receipt-bound Workers from the native client.

use std::collections::BTreeSet;
use std::io::Read as _;
use std::sync::Arc;

use foundation_context::Ctx;
use foundation_deployment_cloudflare::deploy::generated_api::WorkerContentDigest;
use foundation_deployment_cloudflare::deploy::wrangler::WranglerOutputLimits;
use foundation_deployment_cloudflare::deploy::{
    validate, CloudflareDeployHost, DeployError, DeploymentPlan, FoundationCloudflareDeployer,
    GeneratedCloudflareApi, PreparedWorkerBundle, SecretRef, SecretSource, SecretStore,
    WorkerDeployment,
};
use foundation_nativeapis::native::vfs::NativeFs;
use foundation_nativeapis::shared::vfs::OpenMode;
use foundation_netio::DynNetClient;
use sha2::{Digest as _, Sha256};

use crate::host_client::HostIdentity;
use crate::shared::ids::SandboxId;
use crate::shared::personal_host::PersonalHostKey;
use crate::shared::worker_workload::{
    WorkerPublication, WorkerPublicationDestination, WorkerWorkload,
};
use crate::shared::Secret;

use super::workload_build::PreparedWorkloadModules;

/// Local-only options applied directly when publishing a receipt-bound Worker.
#[derive(Clone, Default)]
pub struct WorkerPublishOptions {
    /// Declared Worker secret names to bind from `secret_store`.
    pub secrets: Vec<String>,
    /// Local secret store used to resolve values for `secrets`.
    pub secret_store: Option<Arc<dyn SecretStore>>,
    /// Protect the published Worker script with Cloudflare Access.
    pub with_cf_access: bool,
    /// Additional exact email addresses allowed by the workload Access policy.
    pub allow_emails: Vec<String>,
}

impl std::fmt::Debug for WorkerPublishOptions {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("WorkerPublishOptions")
            .field("secrets", &self.secrets)
            .field("secret_store", &self.secret_store.is_some())
            .field("with_cf_access", &self.with_cf_access)
            .field("allow_emails", &self.allow_emails)
            .finish()
    }
}

/// Local provider operations for a verified personal control plane.
pub struct WorkerWorkloadDeployer {
    http: DynNetClient,
    bundle_limits: WranglerOutputLimits,
}

impl WorkerWorkloadDeployer {
    /// Use the injected provider transport and prepared module limits.
    #[must_use]
    pub fn new(http: DynNetClient, bundle_limits: WranglerOutputLimits) -> Self {
        Self {
            http,
            bundle_limits,
        }
    }

    /// Verify the local modules and upload them to the exact reserved script.
    ///
    /// # Errors
    /// Returns a destination, module verification, or provider error.
    #[allow(
        clippy::too_many_arguments,
        reason = "the caller supplies the verified receipt and the local build"
    )]
    pub async fn publish(
        &self,
        ctx: &Ctx,
        host: &PersonalHostKey,
        endpoint: &str,
        receipt: &SandboxId,
        destination: &WorkerPublicationDestination,
        workload: &WorkerWorkload,
        modules: &PreparedWorkloadModules,
        token: Secret,
    ) -> Result<WorkerPublication, DeployError> {
        self.publish_with_options(
            ctx,
            host,
            endpoint,
            receipt,
            destination,
            workload,
            modules,
            token,
            &WorkerPublishOptions::default(),
        )
        .await
    }

    /// Verify the local modules, bind declared local secrets, and apply optional Cloudflare Access protection.
    ///
    /// # Errors
    /// Returns a destination, option validation, module verification, or provider error.
    #[allow(
        clippy::too_many_arguments,
        reason = "the caller supplies the verified receipt, local build, and publication options"
    )]
    pub async fn publish_with_options(
        &self,
        ctx: &Ctx,
        host: &PersonalHostKey,
        endpoint: &str,
        receipt: &SandboxId,
        destination: &WorkerPublicationDestination,
        workload: &WorkerWorkload,
        modules: &PreparedWorkloadModules,
        token: Secret,
        options: &WorkerPublishOptions,
    ) -> Result<WorkerPublication, DeployError> {
        check_destination(
            host,
            &workload.project,
            endpoint,
            receipt,
            destination,
            modules.script_name(),
        )?;
        let effective_destination = if let Some(script) = modules.script_name() {
            WorkerPublicationDestination::for_receipt_with_name(
                host,
                &workload.project,
                endpoint,
                receipt,
                Some(script),
            )
            .map_err(|_| invalid_destination("the declared Worker script name is invalid"))?
        } else {
            destination.clone()
        };
        let (secret_refs, allowed_emails) = validate_publish_options(host, modules, options)?;
        if modules.tool != workload.tool {
            return Err(invalid_bundle(
                "the build tool differs from its declaration",
            ));
        }
        workload
            .validate(
                self.bundle_limits.max_part_bytes,
                self.bundle_limits.max_artifact_bytes,
                self.bundle_limits.max_modules,
            )
            .map_err(|_| invalid_bundle("the module declaration is invalid or exceeds a limit"))?;
        let files = ctx
            .get::<NativeFs>()
            .ok_or_else(|| DeployError::HostNotConfigured {
                entry: "Worker publication filesystem".into(),
            })?;
        verify_modules(&files, workload, &modules.bundle).await?;
        let plan = DeploymentPlan {
            worker: WorkerDeployment {
                name: effective_destination.script.clone(),
                main: workload.main_module.clone().into(),
                compatibility_date: modules.compatibility_date.clone(),
                cpu_ms: None,
            },
            bindings: modules.bindings.clone(),
            migrations: modules.migrations.clone(),
            containers: Vec::new(),
            routes: Vec::new(),
            secrets: secret_refs,
        };
        validate(&plan)?;
        let api = Arc::new(self.provider(&effective_destination, token).await?);
        let mut deploy_host = CloudflareDeployHost::new().with_api(api.clone());
        if let Some(store) = &options.secret_store {
            deploy_host = deploy_host.with_secrets(Arc::clone(store));
        }
        let ctx = ctx.with_empty_map();
        ctx.store(deploy_host);
        let outcome = FoundationCloudflareDeployer::new()
            .deploy_prepared(ctx, plan, modules.bundle.clone())
            .await?;
        if outcome.worker_url != effective_destination.address
            || outcome.id.as_str().trim().is_empty()
        {
            return Err(invalid_destination(
                "the provider returned a different Worker or no deployment",
            ));
        }
        api.verify_recorded_deployment(&effective_destination.script, &outcome.id)
            .await?;
        if let Some(emails) = allowed_emails {
            let worker_tag = api
                .worker_tag(&effective_destination.script)
                .await?
                .ok_or_else(|| DeployError::Conflict {
                    message: "the published Worker has no immutable tag for Cloudflare Access"
                        .into(),
                })?;
            api.ensure_worker_access(&effective_destination.script, &worker_tag, &emails)
                .await?;
        }
        Ok(WorkerPublication {
            deployment: outcome.id.as_str().to_owned(),
            address: outcome.worker_url,
        })
    }

    /// Remove only the script and any scoped Access application derived from the verified plane and receipt.
    ///
    /// # Errors
    /// Returns a destination or provider error.
    pub async fn cleanup(
        &self,
        host: &PersonalHostKey,
        project: &HostIdentity,
        endpoint: &str,
        receipt: &SandboxId,
        destination: &WorkerPublicationDestination,
        token: Secret,
    ) -> Result<(), DeployError> {
        check_destination(host, project, endpoint, receipt, destination, None)?;
        let api = self.provider(destination, token).await?;
        api.delete_worker_access_applications(&destination.script)
            .await?;
        api.delete_configured_script().await
    }

    /// Recover the deployment from exact provider content after an interrupted publication.
    ///
    /// # Errors
    /// Rejects a different account, script, active deployment, or module bundle.
    #[allow(clippy::too_many_arguments)]
    pub async fn reconcile(
        &self,
        host: &PersonalHostKey,
        endpoint: &str,
        receipt: &SandboxId,
        destination: &WorkerPublicationDestination,
        workload: &WorkerWorkload,
        publication: Option<&WorkerPublication>,
        token: Secret,
    ) -> Result<WorkerPublication, DeployError> {
        check_destination(
            host,
            &workload.project,
            endpoint,
            receipt,
            destination,
            workload.script_name.as_deref(),
        )?;
        if publication.is_some_and(|known| known.address != destination.address) {
            return Err(invalid_destination(
                "the saved publication has a different address",
            ));
        }
        workload
            .validate(
                self.bundle_limits.max_part_bytes,
                self.bundle_limits.max_artifact_bytes,
                self.bundle_limits.max_modules,
            )
            .map_err(|_| invalid_bundle("the saved module declaration is invalid"))?;
        let modules: Vec<_> = workload
            .modules
            .iter()
            .map(|module| WorkerContentDigest {
                name: &module.name,
                media: &module.content_type,
                length: module.artifact.length,
                sha256: &module.artifact.sha256,
            })
            .collect();
        let api = self.provider(destination, token).await?;
        let active = api
            .reconcile_worker_content(
                &destination.script,
                publication.map(|known| known.deployment.as_str()),
                &modules,
                self.bundle_limits,
            )
            .await?;
        Ok(WorkerPublication {
            deployment: active.as_str().to_owned(),
            address: destination.address.clone(),
        })
    }

    /// Continue route setup for a confirmed publication.
    ///
    /// # Errors
    /// Rejects a different account, script, address or deployment.
    #[allow(clippy::too_many_arguments)]
    pub async fn resume_route(
        &self,
        host: &PersonalHostKey,
        project: &HostIdentity,
        endpoint: &str,
        receipt: &SandboxId,
        destination: &WorkerPublicationDestination,
        publication: &WorkerPublication,
        token: Secret,
    ) -> Result<(), DeployError> {
        use foundation_deployment_cloudflare::deploy::DeploymentId;

        check_destination(host, project, endpoint, receipt, destination, None)?;
        if publication.address != destination.address || publication.deployment.is_empty() {
            return Err(invalid_destination(
                "the recovered publication differs from its route",
            ));
        }
        let api = self.provider(destination, token).await?;
        api.allow_reconciled_address(
            &destination.script,
            DeploymentId::new(publication.deployment.clone()),
            &destination.address,
        )
        .await
    }

    async fn provider(
        &self,
        destination: &WorkerPublicationDestination,
        token: Secret,
    ) -> Result<GeneratedCloudflareApi, DeployError> {
        let api = GeneratedCloudflareApi::new(
            self.http.clone(),
            &destination.account,
            &destination.script,
            "https://api.cloudflare.com/client/v4",
            token,
        );
        if api.account_worker_url().await? != destination.address {
            return Err(invalid_destination(
                "the provider account returned a different subdomain",
            ));
        }
        Ok(api)
    }
}

fn validate_publish_options(
    host: &PersonalHostKey,
    modules: &PreparedWorkloadModules,
    options: &WorkerPublishOptions,
) -> Result<(Vec<SecretRef>, Option<Vec<String>>), DeployError> {
    let mut secret_names = BTreeSet::new();
    for name in &options.secrets {
        if name.eq_ignore_ascii_case("CLOUDFLARE_API_TOKEN") {
            return Err(DeployError::InvalidPlan {
                field: "secrets".into(),
                reason: "the account management token cannot be a Worker secret".into(),
            });
        }
        let valid = !name.is_empty()
            && !name.as_bytes()[0].is_ascii_digit()
            && name
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_');
        if !valid {
            return Err(DeployError::InvalidPlan {
                field: "secrets".into(),
                reason: format!("invalid Worker secret name: {name}"),
            });
        }
        if modules
            .bindings
            .iter()
            .any(|binding| binding.name() == name)
        {
            return Err(DeployError::InvalidPlan {
                field: "secrets".into(),
                reason: format!("the Worker secret {name} conflicts with a declared binding"),
            });
        }
        secret_names.insert(name.clone());
    }
    if !secret_names.is_empty() && options.secret_store.is_none() {
        return Err(DeployError::HostNotConfigured {
            entry: "secrets".into(),
        });
    }
    if !options.with_cf_access && !options.allow_emails.is_empty() {
        return Err(DeployError::InvalidPlan {
            field: "access.allow_emails".into(),
            reason: "--allow-email requires --with-cf-access".into(),
        });
    }
    let allowed_emails = if options.with_cf_access {
        let mut emails = BTreeSet::new();
        let owner = host.owner().trim().to_ascii_lowercase();
        if !GeneratedCloudflareApi::is_exact_personal_email(&owner) {
            return Err(DeployError::InvalidPlan {
                field: "access.allow_emails".into(),
                reason: "the personal host owner email is invalid for Cloudflare Access".into(),
            });
        }
        emails.insert(owner);
        for raw in &options.allow_emails {
            let email = raw.trim().to_ascii_lowercase();
            if !GeneratedCloudflareApi::is_exact_personal_email(&email) {
                return Err(DeployError::InvalidPlan {
                    field: "access.allow_emails".into(),
                    reason: format!("invalid Cloudflare Access email address: {raw}"),
                });
            }
            emails.insert(email);
        }
        Some(emails.into_iter().collect())
    } else {
        None
    };
    let secret_refs = secret_names
        .into_iter()
        .map(|name| SecretRef {
            name,
            source: SecretSource::WorkerSecret,
        })
        .collect();
    Ok((secret_refs, allowed_emails))
}

fn check_destination(
    host: &PersonalHostKey,
    project: &HostIdentity,
    endpoint: &str,
    receipt: &SandboxId,
    destination: &WorkerPublicationDestination,
    script_name: Option<&str>,
) -> Result<(), DeployError> {
    let expected = WorkerPublicationDestination::for_receipt(host, project, endpoint, receipt)
        .map_err(|_| {
            invalid_destination("the receipt does not name this registered control plane")
        })?;
    if &expected == destination {
        return Ok(());
    }
    if let Some(script) = script_name {
        let named = WorkerPublicationDestination::for_receipt_with_name(
            host,
            project,
            endpoint,
            receipt,
            Some(script),
        )
        .map_err(|_| {
            invalid_destination("the receipt does not name this registered control plane")
        })?;
        if &named == destination {
            return Ok(());
        }
    }
    Err(invalid_destination(
        "the reserved account, script, or address differs",
    ))
}

fn invalid_destination(reason: &str) -> DeployError {
    DeployError::InvalidPlan {
        field: "Worker publication destination".into(),
        reason: reason.into(),
    }
}

pub(super) async fn verify_modules(
    files: &NativeFs,
    workload: &WorkerWorkload,
    bundle: &PreparedWorkerBundle,
) -> Result<(), DeployError> {
    if bundle.main_module != workload.main_module || bundle.modules.len() != workload.modules.len()
    {
        return Err(invalid_bundle(
            "the prepared module list differs from its declaration",
        ));
    }
    for (module, declared) in bundle.modules.iter().zip(&workload.modules) {
        if module.name != declared.name || module.kind.content_type() != declared.content_type {
            return Err(invalid_bundle(
                "the module name or format differs from its declaration",
            ));
        }
        let file = files
            .open_path_async(module.path.clone(), OpenMode::Read)
            .await
            .map_err(module_file_error)?;
        let maximum = declared.artifact.length.saturating_add(1);
        let (length, digest) = file
            .read_with_async(move |reader| {
                let mut digest = Sha256::new();
                let length = std::io::copy(&mut reader.take(maximum), &mut digest)?;
                Ok((length, format!("{:x}", digest.finalize())))
            })
            .await
            .map_err(module_file_error)?;
        if length != declared.artifact.length || digest != declared.artifact.sha256 {
            return Err(invalid_bundle(
                "the module length or checksum differs from its declaration",
            ));
        }
    }
    Ok(())
}

fn invalid_bundle(reason: &str) -> DeployError {
    DeployError::InvalidPlan {
        field: "worker.modules".into(),
        reason: reason.into(),
    }
}

fn module_file_error(error: impl std::fmt::Display) -> DeployError {
    DeployError::Io {
        op: "read a prepared Worker module".into(),
        message: error.to_string(),
    }
}
