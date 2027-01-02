//! Publish a named Worker with the local Deployer.

mod recovery;
pub use recovery::recover_worker_task;

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::Arc;

use foundation_context::Ctx;
use foundation_deployment_cloudflare::deploy::SecretStore;
use foundation_tasks::Cancellation;
use futures::StreamExt as _;

use crate::host_client::{
    HostEndpoint, HostIdentity, HostName, NamedHostClient, NamedHostError, WorkloadRoute,
};
use crate::native::task_history::{record_cleanup, record_outcome, record_step};
use crate::project_deploy::workload_provider::{WorkerPublishOptions, WorkerWorkloadDeployer};
use crate::shared::control::{ExitReport, SandboxProvider};
use crate::shared::error::SandboxError;
use crate::shared::guest_deploy::{
    WorkloadBegin, WorkloadKind, WorkloadManifest, WorkloadReceipt, WorkloadRequirements,
    WorkloadResult, WorkloadStatus, WorkloadUpload,
};
use crate::shared::ids::{DriverId, SandboxId, SlaveName};
use crate::shared::limits::SandboxLimits;
use crate::shared::personal_host::PersonalHostKey;
use crate::shared::sandboxfile::WorkerBase;
use crate::shared::task_history::{TaskEvidence, TaskReason, TaskState, TaskStep};
use crate::shared::worker_workload::{
    WorkerCleanupAck, WorkerCleanupRequest, WorkerPublicationDestination, WorkerPublicationTarget,
};
use crate::shared::Secret;

use super::{
    finish_activation, io_failure, stage_upload, workload_time_remaining, DeployProgress,
    DeployRequest, WorkerBuild,
};

type ProviderCredential = dyn Fn(&PersonalHostKey) -> Result<Secret, NamedHostError> + Send + Sync;

/// The local Deployer and credential source for named Worker operations.
pub struct WorkerLocalDeployment {
    deployer: WorkerWorkloadDeployer,
    credential: Box<ProviderCredential>,
    secrets: Option<Arc<dyn SecretStore>>,
}

impl WorkerLocalDeployment {
    /// Supply a local credential source that can use the verified personal plane.
    #[must_use]
    pub fn new(
        deployer: WorkerWorkloadDeployer,
        credential: impl Fn(&PersonalHostKey) -> Result<Secret, NamedHostError> + Send + Sync + 'static,
    ) -> Self {
        Self {
            deployer,
            credential: Box::new(credential),
            secrets: None,
        }
    }

    /// Attach a local secret store for declared Worker secrets.
    #[must_use]
    pub fn with_secrets(mut self, secrets: Arc<dyn SecretStore>) -> Self {
        self.secrets = Some(secrets);
        self
    }
}

struct PublicationScope<'a> {
    host: &'a PersonalHostKey,
    project: &'a HostIdentity,
    endpoint: &'a str,
}

impl<'a> PublicationScope<'a> {
    fn new(route: &'a WorkloadRoute) -> Result<Self, NamedHostError> {
        let (host, endpoint) = route
            .endpoint
            .as_ref()
            .and_then(HostEndpoint::personal_plane)
            .ok_or_else(|| {
                io_failure("Worker publication requires a verified personal Cloudflare host")
            })?;
        Ok(Self {
            host,
            project: &route.session.identity,
            endpoint,
        })
    }

    fn check_destination_for_script(
        &self,
        receipt: &SandboxId,
        supplied: &WorkerPublicationDestination,
        script_name: Option<&str>,
    ) -> Result<(), NamedHostError> {
        let expected = WorkerPublicationDestination::for_receipt_with_name(
            self.host,
            self.project,
            self.endpoint,
            receipt,
            script_name,
        )?;
        if supplied == &expected {
            return Ok(());
        }
        Err(NamedHostError::Sandbox(SandboxError::Unauthorized))
    }

    fn verified_script_name_for_address(
        &self,
        receipt: &SandboxId,
        address: &str,
    ) -> Result<Option<String>, NamedHostError> {
        WorkerPublicationDestination::script_name_for_address(
            self.host,
            self.project,
            self.endpoint,
            receipt,
            address,
        )
        .map_err(NamedHostError::from)
    }

    fn verified_cleanup_script_name(
        &self,
        receipt: &SandboxId,
        supplied: &WorkerPublicationDestination,
        expected_script: Option<&str>,
    ) -> Result<Option<String>, NamedHostError> {
        WorkerPublicationDestination::verify_cleanup_destination(
            self.host,
            self.project,
            self.endpoint,
            receipt,
            supplied,
            expected_script,
        )
        .map_err(NamedHostError::from)
    }
}

#[expect(
    clippy::too_many_lines,
    reason = "receipt verification, local publication and selection share one sequence"
)]
pub(super) async fn deploy_worker(
    ctx: &Ctx,
    client: &NamedHostClient,
    route: &WorkloadRoute,
    request: &DeployRequest,
    project: (PathBuf, WorkerBase),
    limits: &SandboxLimits,
    progress: Arc<dyn Fn(DeployProgress) + Send + Sync>,
) -> Result<WorkloadResult, NamedHostError> {
    let scope = PublicationScope::new(route)?;
    let (project, tool) = project;
    let worker_options = request
        .worker_options
        .normalized()
        .map_err(NamedHostError::Sandbox)?;
    request.firecracker_launch.validate(None)?;
    let advertised = route.session.probe.workload_capabilities.as_ref();
    if let Some(capabilities) = advertised {
        capabilities.confirm_worker_recipe(&tool)?;
    }
    let mut requirements = WorkloadRequirements {
        name: request.name.clone(),
        expected_id: route.saved.as_ref().map(|saved| saved.id.clone()),
        kind: WorkloadKind::Worker { tool: tool.clone() },
        firecracker_launch: request.firecracker_launch,
        runtime: None,
        preset: None,
    };
    let preflight = route
        .session
        .provider
        .workload_preflight(requirements.clone())
        .await?;
    if preflight.guest_arch.is_some()
        || route.saved.as_ref().is_some_and(|saved| {
            preflight.existing_id.as_ref() != Some(&saved.id) && !preflight.replaces_expected
        })
    {
        return Err(io_failure("the selected host cannot activate this Worker"));
    }
    let previous = preflight.existing_id;
    requirements.expected_id.clone_from(&previous);
    record_step(
        ctx,
        TaskStep::Build,
        previous.clone().map(|id| TaskEvidence::Previous { id }),
    )
    .await?;
    let builder = ctx
        .get::<WorkerBuild>()
        .ok_or_else(|| io_failure("the client has no Worker builder"))?;
    let local = ctx
        .get::<WorkerLocalDeployment>()
        .ok_or(NamedHostError::ServicesMissing)?;
    if !worker_options.secrets.is_empty() && local.secrets.is_none() {
        return Err(io_failure("the client has no local Worker secret store"));
    }
    let publish_options = WorkerPublishOptions {
        secrets: worker_options.secrets,
        secret_store: local.secrets.clone(),
        with_cf_access: worker_options.with_cf_access,
        allow_emails: worker_options.allow_emails,
    };
    progress(DeployProgress::Accepted);
    let prepared = (builder.run)(
        ctx.clone(),
        project,
        WorkerPublicationTarget {
            project: scope.project.clone(),
            name: request.name.clone(),
            tool: tool.clone(),
        },
    )
    .await?;
    if &prepared.manifest.project != scope.project
        || prepared.manifest.name != request.name
        || prepared.manifest.tool != tool
    {
        return Err(NamedHostError::Sandbox(SandboxError::Unauthorized));
    }
    if let Some(capabilities) = advertised {
        capabilities.confirm_worker_bundle(&prepared.manifest)?;
    }
    check_cancellation(ctx)?;
    record_step(
        ctx,
        TaskStep::Stage,
        Some(TaskEvidence::Build {
            manifest: prepared.manifest.clone(),
        }),
    )
    .await?;
    let length = prepared.archive.length;
    let header = WorkloadBegin {
        requirements,
        length,
        sha256: prepared.archive.sha256,
        manifest: WorkloadManifest {
            sandboxfile_sha256: prepared.manifest.sandboxfile_sha256.clone(),
            startup: Vec::new(),
            service_port: None,
            guest: None,
            worker: Some(prepared.manifest.clone()),
        },
    };
    progress(DeployProgress::Packaged { bytes: length });
    let upload_progress = Arc::clone(&progress);
    let mut sent = 0_u64;
    let chunks = prepared.bytes.map(move |data| {
        let data = data.map_err(NamedHostError::from)?;
        sent = sent.saturating_add(data.len() as u64);
        upload_progress(DeployProgress::Sending {
            bytes: sent,
            total: length,
        });
        Ok(WorkloadUpload::Chunk(data))
    });
    let session = client.reconnect_workload(route).await?;
    if let Some(capabilities) =
        super::workload_capabilities_for_stage(&route.session.probe, &session.probe)?
    {
        capabilities.confirm_worker_bundle(&prepared.manifest)?;
    }
    let frames = futures::stream::iter([Ok(WorkloadUpload::Begin(header))]).chain(chunks);
    let deadline = limits
        .create_timeout()
        .map(|timeout| ctx.clock().now() + timeout);
    let mut receipt = stage_upload(frames, &session.provider, limits.create_timeout()).await?;
    let id: SandboxId = receipt.id.parse().map_err(NamedHostError::Sandbox)?;
    let destination = receipt
        .worker_destination
        .as_ref()
        .filter(|_| receipt.worker_publication.is_none())
        .ok_or(NamedHostError::Sandbox(SandboxError::Unauthorized))?;
    scope.check_destination_for_script(&id, destination, prepared.modules.script_name())?;
    record_step(
        ctx,
        TaskStep::Publish,
        Some(TaskEvidence::Provider {
            receipt: id.clone(),
            destination: destination.clone(),
            publication: None,
        }),
    )
    .await?;
    progress(DeployProgress::WorkerReserved {
        receipt: id.clone(),
    });

    let token = check_cancellation(ctx)
        .and_then(|()| workload_time_remaining(ctx, deadline))
        .and_then(|_| (local.credential)(scope.host));
    let token = match token {
        Ok(token) => token,
        Err(error) => {
            return Err(with_cleanup(
                error,
                claim_cleanup(
                    ctx,
                    &*session.provider,
                    &scope,
                    &request.name,
                    Some(id),
                    previous.as_ref(),
                    prepared.modules.script_name(),
                )
                .await,
            ));
        }
    };
    let published = local
        .deployer
        .publish_with_options(
            ctx,
            scope.host,
            scope.endpoint,
            &id,
            destination,
            &prepared.manifest,
            &prepared.modules,
            token,
            &publish_options,
        )
        .await;
    let publication = match published {
        Ok(publication) => publication,
        Err(error) => {
            record_outcome(
                ctx,
                TaskStep::Publish,
                TaskState::Blocked,
                None,
                Some(TaskReason::ProviderOutcomeUnknown),
            )
            .await?;
            return Err(worker_error(
                "publish the Worker",
                format_args!("{error}. Receipt {id} requires confirmation before cleanup"),
            ));
        }
    };
    record_outcome(
        ctx,
        TaskStep::Publish,
        TaskState::Running,
        Some(TaskEvidence::Provider {
            receipt: id.clone(),
            destination: destination.clone(),
            publication: Some(publication.clone()),
        }),
        None,
    )
    .await?;
    record_step(ctx, TaskStep::Select, None).await?;
    receipt.worker_publication = Some(publication);

    let result = complete(
        ctx,
        &*session.provider,
        &scope,
        &request.name,
        &receipt,
        &id,
        previous.as_ref(),
        prepared.modules.script_name(),
        deadline,
        limits,
        progress,
    )
    .await?;
    record_outcome(
        ctx,
        TaskStep::Select,
        TaskState::Running,
        Some(TaskEvidence::Selected {
            id: result.id.clone(),
            address: result.service_address.clone(),
        }),
        None,
    )
    .await?;
    client
        .save_workload_route(route, request.name.clone(), result.id.clone())
        .await?;
    claim_cleanup(
        ctx,
        &*session.provider,
        &scope,
        &request.name,
        None,
        Some(&result.id),
        prepared.modules.script_name(),
    )
    .await?;
    Ok(result)
}

#[allow(clippy::too_many_arguments)]
async fn complete(
    ctx: &Ctx,
    provider: &dyn SandboxProvider,
    scope: &PublicationScope<'_>,
    name: &SlaveName,
    receipt: &WorkloadReceipt,
    id: &SandboxId,
    previous: Option<&SandboxId>,
    script_name: Option<&str>,
    deadline: Option<foundation_compact::Instant>,
    limits: &SandboxLimits,
    progress: Arc<dyn Fn(DeployProgress) + Send + Sync>,
) -> Result<WorkloadResult, NamedHostError> {
    let timeout = check_cancellation(ctx).and_then(|()| workload_time_remaining(ctx, deadline));
    let attempted = timeout.is_ok();
    let selected = async {
        let events = provider
            .workload_activate(receipt.clone(), timeout?)
            .await?;
        finish_activation(ctx, events, deadline, limits, progress).await
    };
    let selected = if let Some(cancel) = ctx.get::<Cancellation>().filter(|_| attempted) {
        use futures::future::{select, Either};

        match select(Box::pin(selected), Box::pin(cancel.cancelled())).await {
            Either::Left((result, _)) => result,
            Either::Right(((), _)) => Err(canceled()),
        }
    } else {
        selected.await
    };
    let result = match selected {
        Ok(result) => result,
        Err(error) => {
            let status = if attempted {
                match provider
                    .workload_status(WorkloadReceipt::new(receipt.id.clone()))
                    .await
                {
                    Ok(status) => status,
                    Err(status_error) => {
                        return Err(worker_error(
                            "confirm Worker selection",
                            format_args!(
                                "{error}. The receipt status is unavailable. {status_error}"
                            ),
                        ));
                    }
                }
            } else {
                WorkloadStatus::Pending
            };
            match status {
                WorkloadStatus::Ready(result) => result,
                WorkloadStatus::Pending | WorkloadStatus::Expired | WorkloadStatus::Failed => {
                    let cleanup = claim_cleanup(
                        ctx,
                        provider,
                        scope,
                        name,
                        Some(id.clone()),
                        previous,
                        script_name,
                    )
                    .await;
                    return Err(with_cleanup(error, cleanup));
                }
                _ => return Err(error),
            }
        }
    };
    if &result.id != id
        || result.service_address.as_deref()
            != receipt
                .worker_destination
                .as_ref()
                .map(|destination| destination.address.as_str())
    {
        return Err(NamedHostError::Sandbox(SandboxError::Unauthorized));
    }
    Ok(result)
}

fn check_cancellation(ctx: &Ctx) -> Result<(), NamedHostError> {
    if ctx
        .get::<Cancellation>()
        .is_some_and(|signal| signal.is_cancelled())
    {
        return Err(canceled());
    }
    Ok(())
}

fn canceled() -> NamedHostError {
    NamedHostError::Sandbox(SandboxError::Rpc {
        code: foundation_connectrpc::Code::Canceled.as_str().to_owned(),
        message: "the Worker deployment was canceled".into(),
    })
}

/// Remove inactive Worker resources and return the remaining pending receipts.
///
/// Supply an exact receipt to abandon after its provider upload settles.
///
/// # Errors
/// Reports an invalid host, an unverified candidate or an incomplete cleanup.
pub async fn cleanup_worker(
    ctx: &Ctx,
    client: &NamedHostClient,
    host: &HostName,
    name: &SlaveName,
    abandon: Option<SandboxId>,
) -> Result<Vec<SandboxId>, NamedHostError> {
    let route = client.worker_workload_route(Some(host), name).await?;
    let scope = PublicationScope::new(&route)?;
    let provider = &*route.session.provider;
    if let Some(id) = &abandon {
        let status = provider
            .workload_status(WorkloadReceipt::new(id.to_string()))
            .await?;
        if matches!(
            status,
            WorkloadStatus::Ready(_) | WorkloadStatus::Activating
        ) {
            return Err(NamedHostError::Sandbox(SandboxError::Unauthorized));
        }
    }
    let protected = route.saved.as_ref().map(|saved| &saved.id);
    claim_cleanup(ctx, provider, &scope, name, abandon, protected, None).await
}

/// Stop a named sandbox and remove any inactive Worker resources.
///
/// # Errors
/// Reports a failed stop, cleanup or route update.
pub async fn stop_workload(
    ctx: &Ctx,
    client: &NamedHostClient,
    host: Option<&HostName>,
    name: &SlaveName,
    kill: bool,
) -> Result<ExitReport, NamedHostError> {
    let route = client.saved_workload_route(host, name).await?;
    let saved = route
        .saved
        .as_ref()
        .ok_or_else(|| NamedHostError::UnknownSandbox { name: name.clone() })?;
    let provider = &*route.session.provider;
    let owns_plane = match route.endpoint.as_ref() {
        Some(HostEndpoint::CloudflarePersonal { session, .. }) => session
            .signed_in_email
            .eq_ignore_ascii_case(session.host.owner()),
        Some(HostEndpoint::CloudflareToken { .. }) => true,
        _ => false,
    };
    let worker_scope = if owns_plane {
        let scope = PublicationScope::new(&route)?;
        is_worker_stop(provider, &scope, &saved.id)
            .await?
            .map(|script_name| (scope, script_name))
    } else {
        None
    };
    record_step(
        ctx,
        TaskStep::Stop,
        Some(TaskEvidence::Previous {
            id: saved.id.clone(),
        }),
    )
    .await?;
    let report = if kill {
        provider.kill(saved.id.clone()).await?
    } else {
        provider.stop(saved.id.clone()).await?
    };
    record_outcome(
        ctx,
        TaskStep::Stop,
        TaskState::Running,
        Some(TaskEvidence::Removed {
            id: saved.id.clone(),
        }),
        None,
    )
    .await?;
    if let Some((scope, script_name)) = worker_scope {
        match claim_cleanup(
            ctx,
            provider,
            &scope,
            name,
            None,
            None,
            script_name.as_deref(),
        )
        .await
        {
            Ok(_) | Err(NamedHostError::Sandbox(SandboxError::UnsupportedCapability { .. })) => {}
            Err(NamedHostError::Sandbox(SandboxError::Rpc { code, .. }))
                if code == foundation_connectrpc::Code::Unimplemented.as_str() => {}
            Err(error) => return Err(error),
        }
    }
    client.forget_workload_route(saved).await?;
    Ok(report)
}

async fn is_worker_stop(
    provider: &dyn SandboxProvider,
    scope: &PublicationScope<'_>,
    id: &SandboxId,
) -> Result<Option<Option<String>>, NamedHostError> {
    match provider.get(id.clone()).await {
        Ok(handle) => {
            let info = handle.info();
            if info.id != id.as_str() {
                return Err(NamedHostError::Sandbox(SandboxError::Unauthorized));
            }
            if info.driver != DriverId::CloudflareWorker {
                return Ok(None);
            }
            let script_name = match info.labels.get("ewe.worker-address") {
                Some(address) => scope.verified_script_name_for_address(id, address)?,
                None => None,
            };
            return Ok(Some(script_name));
        }
        Err(error) if matches!(error.current_context(), SandboxError::NotFound { .. }) => {}
        Err(error) => return Err(error.into()),
    }
    // The previous stop can retire the Worker before its provider cleanup ends.
    let status = provider
        .workload_status(WorkloadReceipt::new(id.to_string()))
        .await;
    match status {
        Ok(WorkloadStatus::Inactive(result)) => {
            if result.id != *id {
                return Ok(None);
            }
            let Some(address) = result.service_address.as_deref() else {
                return Ok(None);
            };
            match scope.verified_script_name_for_address(id, address) {
                Ok(script_name) => Ok(Some(script_name)),
                Err(_) => Ok(None),
            }
        }
        Ok(_) => Ok(None),
        Err(error)
            if matches!(
                error.current_context(),
                SandboxError::Unauthorized | SandboxError::NotFound { .. }
            ) =>
        {
            Ok(None)
        }
        Err(error) => Err(error.into()),
    }
}

struct VerifiedCleanupBatch {
    candidates: Vec<(
        crate::shared::worker_workload::WorkerCleanupCandidate,
        Option<String>,
    )>,
    pending: Vec<SandboxId>,
}

fn verify_cleanup_batch(
    scope: &PublicationScope<'_>,
    batch: crate::shared::worker_workload::WorkerCleanupBatch,
    protected: Option<&SandboxId>,
    script_name: Option<&str>,
) -> Result<VerifiedCleanupBatch, NamedHostError> {
    let mut verified = BTreeSet::new();
    let mut candidates = Vec::with_capacity(batch.candidates.len());
    for candidate in batch.candidates {
        if Some(&candidate.receipt) == protected || !verified.insert(candidate.receipt.clone()) {
            return Err(NamedHostError::Sandbox(SandboxError::Unauthorized));
        }
        let candidate_script = scope.verified_cleanup_script_name(
            &candidate.receipt,
            &candidate.destination,
            script_name,
        )?;
        candidates.push((candidate, candidate_script));
    }
    for candidate in &batch.pending {
        if !verified.insert(candidate.receipt.clone()) {
            return Err(NamedHostError::Sandbox(SandboxError::Unauthorized));
        }
        scope.verified_cleanup_script_name(
            &candidate.receipt,
            &candidate.destination,
            script_name,
        )?;
    }
    let pending = batch
        .pending
        .into_iter()
        .map(|candidate| candidate.receipt)
        .collect();
    Ok(VerifiedCleanupBatch {
        candidates,
        pending,
    })
}

async fn claim_cleanup(
    ctx: &Ctx,
    provider: &dyn SandboxProvider,
    scope: &PublicationScope<'_>,
    name: &SlaveName,
    abandon: Option<SandboxId>,
    protected: Option<&SandboxId>,
    script_name: Option<&str>,
) -> Result<Vec<SandboxId>, NamedHostError> {
    record_cleanup(
        ctx,
        abandon
            .clone()
            .map(|receipt| TaskEvidence::Receipt { receipt }),
    )
    .await?;
    let batch = provider
        .worker_cleanup_claim(WorkerCleanupRequest {
            name: name.clone(),
            abandon,
        })
        .await?;
    let VerifiedCleanupBatch {
        candidates: verified_candidates,
        pending,
    } = verify_cleanup_batch(scope, batch, protected, script_name)?;
    if verified_candidates.is_empty() {
        return Ok(pending);
    }
    let local = ctx
        .get::<WorkerLocalDeployment>()
        .ok_or(NamedHostError::ServicesMissing)?;
    let token = (local.credential)(scope.host)?;
    for (candidate, candidate_script) in verified_candidates {
        record_cleanup(
            ctx,
            Some(TaskEvidence::Provider {
                receipt: candidate.receipt.clone(),
                destination: candidate.destination.clone(),
                publication: None,
            }),
        )
        .await?;
        let result = async {
            local
                .deployer
                .cleanup(
                    scope.host,
                    scope.project,
                    scope.endpoint,
                    &candidate.receipt,
                    &candidate.destination,
                    candidate_script.as_deref(),
                    token.clone(),
                )
                .await
                .map_err(|error| worker_error("remove the inactive Worker", error))?;
            provider
                .worker_cleanup_ack(WorkerCleanupAck {
                    name: name.clone(),
                    receipt: candidate.receipt.clone(),
                })
                .await
                .map_err(NamedHostError::from)
        }
        .await;
        if let Err(error) = result {
            record_outcome(
                ctx,
                TaskStep::Cleanup,
                TaskState::Waiting,
                None,
                Some(TaskReason::CleanupPending),
            )
            .await?;
            return Err(error);
        }
        record_outcome(
            ctx,
            TaskStep::Cleanup,
            TaskState::Running,
            Some(TaskEvidence::Removed {
                id: candidate.receipt,
            }),
            None,
        )
        .await?;
    }
    Ok(pending)
}

fn with_cleanup(
    error: NamedHostError,
    cleanup: Result<Vec<SandboxId>, NamedHostError>,
) -> NamedHostError {
    match cleanup {
        Ok(_) => error,
        Err(cleanup) => worker_error(
            "finish the failed Worker deployment",
            format_args!("{error}. Cleanup requires a retry. {cleanup}"),
        ),
    }
}

fn worker_error(operation: &str, error: impl std::fmt::Display) -> NamedHostError {
    NamedHostError::Sandbox(SandboxError::Io {
        op: operation.to_owned(),
        message: error.to_string(),
    })
}
