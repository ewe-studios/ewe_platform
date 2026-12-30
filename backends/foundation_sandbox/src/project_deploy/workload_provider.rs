//! Publish and remove receipt-bound Workers from the native client.

use std::io::Read as _;
use std::sync::Arc;

use foundation_context::Ctx;
use foundation_deployment_cloudflare::deploy::generated_api::WorkerContentDigest;
use foundation_deployment_cloudflare::deploy::wrangler::WranglerOutputLimits;
use foundation_deployment_cloudflare::deploy::{
    validate, CloudflareDeployHost, DeployError, DeploymentPlan, FoundationCloudflareDeployer,
    GeneratedCloudflareApi, PreparedWorkerBundle, WorkerDeployment,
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
        check_destination(host, &workload.project, endpoint, receipt, destination)?;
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
                name: destination.script.clone(),
                main: workload.main_module.clone().into(),
                compatibility_date: modules.compatibility_date.clone(),
                cpu_ms: None,
            },
            bindings: modules.bindings.clone(),
            migrations: modules.migrations.clone(),
            containers: Vec::new(),
            routes: Vec::new(),
            secrets: Vec::new(),
        };
        validate(&plan)?;
        let api = Arc::new(self.provider(destination, token).await?);
        let ctx = ctx.with_empty_map();
        ctx.store(CloudflareDeployHost::new().with_api(api.clone()));
        let outcome = FoundationCloudflareDeployer::new()
            .deploy_prepared(ctx, plan, modules.bundle.clone())
            .await?;
        if outcome.worker_url != destination.address || outcome.id.as_str().trim().is_empty() {
            return Err(invalid_destination(
                "the provider returned a different Worker or no deployment",
            ));
        }
        api.verify_recorded_deployment(&destination.script, &outcome.id)
            .await?;
        Ok(WorkerPublication {
            deployment: outcome.id.as_str().to_owned(),
            address: outcome.worker_url,
        })
    }

    /// Remove only the script derived from the verified plane and receipt.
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
        check_destination(host, project, endpoint, receipt, destination)?;
        self.provider(destination, token)
            .await?
            .delete_configured_script()
            .await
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
        check_destination(host, &workload.project, endpoint, receipt, destination)?;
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

        check_destination(host, project, endpoint, receipt, destination)?;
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

fn check_destination(
    host: &PersonalHostKey,
    project: &HostIdentity,
    endpoint: &str,
    receipt: &SandboxId,
    destination: &WorkerPublicationDestination,
) -> Result<(), DeployError> {
    let expected = WorkerPublicationDestination::for_receipt(host, project, endpoint, receipt)
        .map_err(|_| {
            invalid_destination("the receipt does not name this registered control plane")
        })?;
    if &expected != destination {
        return Err(invalid_destination(
            "the reserved account, script, or address differs",
        ));
    }
    Ok(())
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
