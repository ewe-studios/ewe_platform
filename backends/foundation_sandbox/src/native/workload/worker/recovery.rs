//! Reconcile a receipt before a recovery attempt can perform another write.

use super::*;
use crate::native::task_history::{history_error, TaskRecord, TaskRun};
use crate::shared::task_history::{TaskOperation, TaskRecovery};
use crate::shared::worker_workload::{WorkerPublication, WorkerWorkload};

struct PublicationCheckpoint<'a> {
    id: &'a SandboxId,
    destination: &'a WorkerPublicationDestination,
    confirmed: Option<&'a WorkerPublication>,
}

/// Reconcile a named task with its verified host and provider state.
///
/// # Errors
/// Reports missing, conflicting or unconfirmed recovery evidence.
#[allow(clippy::too_many_arguments)]
pub async fn recover_worker_task(
    ctx: &Ctx,
    task: &TaskRun,
    client: &NamedHostClient,
    host: &HostName,
    endpoint: Option<&HostEndpoint>,
    action: TaskRecovery,
    limits: &SandboxLimits,
) -> Result<(), NamedHostError> {
    let scoped = ctx.fork();
    scoped.store(task.clone());
    let ctx = &scoped;
    let record = task.current().await.map_err(history_error)?;
    let Some(name) = record.descriptor.target.workload.as_ref() else {
        return blocked(ctx, task, TaskReason::UnsupportedRecovery).await;
    };
    let route = client.workload_route(Some(host), name).await?;
    if route.endpoint.as_ref() != endpoint || route.task_scope() != record.descriptor.scope {
        return Err(NamedHostError::Sandbox(SandboxError::Unauthorized));
    }
    let provider = &*route.session.provider;
    let events = || record.client_events.iter().chain(&record.server_events);
    let cleanup_pending = record
        .client_events
        .last()
        .is_some_and(|event| event.step == TaskStep::Cleanup);
    if matches!(
        record.descriptor.operation,
        TaskOperation::Stop | TaskOperation::Kill
    ) {
        return recover_stop(ctx, task, client, name, &route, &record).await;
    }
    if record.descriptor.operation == TaskOperation::Cleanup || cleanup_pending {
        return recover_cleanup(ctx, task, client, host, name, &record, action).await;
    }
    if !matches!(
        record.descriptor.operation,
        TaskOperation::Deploy | TaskOperation::Replace
    ) {
        return blocked(ctx, task, TaskReason::UnsupportedRecovery).await;
    }
    let history = events().find_map(|entry| match entry.evidence.as_ref() {
        Some(TaskEvidence::Build { manifest }) => Some(manifest),
        _ => None,
    });
    let publication = publication_checkpoint(&record);
    let receipt_id = publication
        .as_ref()
        .map(|value| value.id.to_string())
        .or_else(|| reserved_receipt(&record));
    let Some(id) = receipt_id else {
        return blocked(ctx, task, TaskReason::ProviderOutcomeUnknown).await;
    };
    let mut receipt = WorkloadReceipt::new(id);
    let Ok(status) = provider.workload_status(receipt.clone()).await else {
        return blocked(ctx, task, TaskReason::RemoteUnavailable).await;
    };
    let script_name = history.and_then(|manifest| manifest.script_name.as_deref());
    if let WorkloadStatus::Ready(result) = status {
        if let Some(publication) = &publication {
            let scope = PublicationScope::new(&route)?;
            scope.check_destination_for_script(
                publication.id,
                publication.destination,
                script_name,
            )?;
            if !matches_publication(&result, publication) {
                return blocked(ctx, task, TaskReason::Conflict).await;
            }
        }
        client
            .save_workload_route(&route, name.clone(), result.id.clone())
            .await?;
        return finish_recovery(ctx, task, TaskState::Completed, Some(result.id)).await;
    }
    if !matches!(status, WorkloadStatus::Pending) {
        return blocked(ctx, task, TaskReason::ProviderOutcomeUnknown).await;
    }
    if let Some(manifest) = history {
        let Some(publication) = &publication else {
            return blocked(ctx, task, TaskReason::MissingArtifact).await;
        };
        let scope = PublicationScope::new(&route)?;
        let Some(confirmed) =
            verify_pending_publication(ctx, task, name, &scope, manifest, publication, action)
                .await?
        else {
            cleanup_worker(ctx, client, host, name, Some(publication.id.clone())).await?;
            return finish_recovery(ctx, task, TaskState::Canceled, None).await;
        };
        receipt.worker_destination = Some(publication.destination.clone());
        receipt.worker_publication = Some(confirmed);
    } else if action == TaskRecovery::Cancel {
        return blocked(ctx, task, TaskReason::UnsupportedRecovery).await;
    }
    activate_recovered(
        ctx,
        task,
        client,
        &route,
        name,
        receipt,
        publication.as_ref(),
        script_name,
        limits,
    )
    .await
}

#[allow(clippy::too_many_arguments)]
async fn activate_recovered(
    ctx: &Ctx,
    task: &TaskRun,
    client: &NamedHostClient,
    route: &WorkloadRoute,
    name: &SlaveName,
    receipt: WorkloadReceipt,
    publication: Option<&PublicationCheckpoint<'_>>,
    script_name: Option<&str>,
    limits: &SandboxLimits,
) -> Result<(), NamedHostError> {
    task.event(ctx, TaskStep::Select, TaskState::Recovering, None, None)
        .await
        .map_err(history_error)?;
    task.sync().await.map_err(history_error)?;
    let provider = &*route.session.provider;
    let events = provider
        .workload_activate(receipt, limits.create_timeout())
        .await?;
    let deadline = limits
        .create_timeout()
        .map(|timeout| ctx.clock().now() + timeout);
    let result = finish_activation(ctx, events, deadline, limits, Arc::new(|_| {})).await?;
    if publication.is_some_and(|publication| !matches_publication(&result, publication)) {
        return blocked(ctx, task, TaskReason::Conflict).await;
    }
    client
        .save_workload_route(route, name.clone(), result.id.clone())
        .await?;
    if publication.is_some() {
        let scope = PublicationScope::new(route)?;
        if let Err(error) = claim_cleanup(
            ctx,
            provider,
            &scope,
            name,
            None,
            Some(&result.id),
            script_name,
        )
        .await
        {
            task.event(
                ctx,
                TaskStep::Cleanup,
                TaskState::Waiting,
                Some(TaskEvidence::Selected {
                    id: result.id,
                    address: result.service_address,
                }),
                Some(TaskReason::CleanupPending),
            )
            .await
            .map_err(history_error)?;
            return Err(error);
        }
    }
    finish_recovery(ctx, task, TaskState::Completed, Some(result.id)).await
}

fn reserved_receipt(record: &TaskRecord) -> Option<String> {
    record
        .server_events
        .iter()
        .rev()
        .chain(record.client_events.iter().rev())
        .find_map(|entry| match entry.evidence.as_ref() {
            Some(TaskEvidence::Receipt { receipt }) => Some(receipt.to_string()),
            Some(TaskEvidence::NativeReceipt { receipt }) => Some(receipt.clone()),
            _ => None,
        })
}

fn publication_checkpoint(record: &TaskRecord) -> Option<PublicationCheckpoint<'_>> {
    record
        .client_events
        .iter()
        .rev()
        .chain(record.server_events.iter().rev())
        .filter(|event| {
            matches!(
                event.step,
                TaskStep::Publish | TaskStep::Reconcile | TaskStep::RecordIntent
            )
        })
        .find_map(|event| match event.evidence.as_ref() {
            Some(TaskEvidence::Provider {
                receipt,
                destination,
                publication,
            }) => Some(PublicationCheckpoint {
                id: receipt,
                destination,
                confirmed: publication.as_ref(),
            }),
            _ => None,
        })
}

fn matches_publication(result: &WorkloadResult, publication: &PublicationCheckpoint<'_>) -> bool {
    &result.id == publication.id
        && result.service_address.as_deref() == Some(publication.destination.address.as_str())
}

async fn verify_pending_publication(
    ctx: &Ctx,
    task: &TaskRun,
    name: &SlaveName,
    scope: &PublicationScope<'_>,
    manifest: &WorkerWorkload,
    checkpoint: &PublicationCheckpoint<'_>,
    action: TaskRecovery,
) -> Result<Option<WorkerPublication>, NamedHostError> {
    let id = checkpoint.id;
    let destination = checkpoint.destination;
    if &manifest.name != name || &manifest.project != scope.project {
        return blocked(ctx, task, TaskReason::Conflict).await;
    }
    scope.check_destination_for_script(id, destination, manifest.script_name.as_deref())?;
    let local = ctx
        .get::<WorkerLocalDeployment>()
        .ok_or(NamedHostError::ServicesMissing)?;
    let token = (local.credential)(scope.host)?;
    let verified = local
        .deployer
        .reconcile(
            scope.host,
            scope.endpoint,
            id,
            destination,
            manifest,
            checkpoint.confirmed,
            token.clone(),
        )
        .await;
    let confirmed = match verified {
        Ok(value) => value,
        Err(foundation_deployment_cloudflare::deploy::DeployError::Conflict { .. }) => {
            return blocked(ctx, task, TaskReason::Conflict).await;
        }
        Err(_) => return blocked(ctx, task, TaskReason::ProviderOutcomeUnknown).await,
    };
    task.event(
        ctx,
        TaskStep::Reconcile,
        TaskState::Recovering,
        Some(TaskEvidence::Provider {
            receipt: id.clone(),
            destination: destination.clone(),
            publication: Some(confirmed.clone()),
        }),
        None,
    )
    .await
    .map_err(history_error)?;
    task.sync().await.map_err(history_error)?;
    if action == TaskRecovery::Cancel {
        return Ok(None);
    }
    if let Err(error) = local
        .deployer
        .resume_route(
            scope.host,
            scope.project,
            scope.endpoint,
            id,
            destination,
            manifest.script_name.as_deref(),
            &confirmed,
            token,
        )
        .await
    {
        let reason = match error {
            foundation_deployment_cloudflare::deploy::DeployError::Conflict { .. } => {
                TaskReason::Conflict
            }
            _ => TaskReason::ProviderOutcomeUnknown,
        };
        return blocked(ctx, task, reason).await;
    }
    Ok(Some(confirmed))
}

async fn recover_cleanup(
    ctx: &Ctx,
    task: &TaskRun,
    client: &NamedHostClient,
    host: &HostName,
    name: &SlaveName,
    record: &TaskRecord,
    action: TaskRecovery,
) -> Result<(), NamedHostError> {
    let abandoned = record.client_events.iter().rev().find_map(|event| {
        if event.step != TaskStep::Cleanup {
            return None;
        }
        match event.evidence.as_ref() {
            Some(TaskEvidence::Receipt { receipt }) => Some(receipt),
            _ => None,
        }
    });
    let canceled = action == TaskRecovery::Cancel && abandoned.is_some();
    let abandon = if canceled { abandoned.cloned() } else { None };
    let pending = cleanup_worker(ctx, client, host, name, abandon).await?;
    if abandoned.is_some_and(|receipt| pending.contains(receipt)) {
        return blocked(ctx, task, TaskReason::ProviderOutcomeUnknown).await;
    }
    let state = if canceled {
        TaskState::Canceled
    } else {
        TaskState::Completed
    };
    finish_recovery(ctx, task, state, None).await
}

async fn recover_stop(
    ctx: &Ctx,
    task: &TaskRun,
    client: &NamedHostClient,
    name: &SlaveName,
    route: &WorkloadRoute,
    record: &TaskRecord,
) -> Result<(), NamedHostError> {
    let provider = &*route.session.provider;
    let saved = route
        .saved
        .as_ref()
        .ok_or(NamedHostError::Sandbox(SandboxError::Unauthorized))?;
    let stopped = record
        .client_events
        .iter()
        .chain(&record.server_events)
        .any(|event| {
            event.step == TaskStep::Stop
                && matches!(&event.evidence, Some(TaskEvidence::Removed { id } | TaskEvidence::Stopped { id, .. }) if id == &saved.id)
        });
    let worker_script = if matches!(
        route.endpoint,
        Some(HostEndpoint::CloudflarePersonal { .. } | HostEndpoint::CloudflareToken { .. })
    ) {
        let scope = PublicationScope::new(route)?;
        let status = provider
            .workload_status(WorkloadReceipt::new(saved.id.to_string()))
            .await;
        match status {
            Ok(WorkloadStatus::Inactive(result)) => {
                let Some(address) = result.service_address.as_deref() else {
                    return blocked(ctx, task, TaskReason::Conflict).await;
                };
                if result.id != saved.id {
                    return blocked(ctx, task, TaskReason::Conflict).await;
                }
                let Ok(script_name) = scope.verified_script_name_for_address(&saved.id, address)
                else {
                    return blocked(ctx, task, TaskReason::Conflict).await;
                };
                Some(script_name)
            }
            _ if stopped => None,
            _ => return blocked(ctx, task, TaskReason::ProviderOutcomeUnknown).await,
        }
    } else if stopped {
        None
    } else {
        return blocked(ctx, task, TaskReason::ProviderOutcomeUnknown).await;
    };
    if let Some(script_name) = worker_script {
        let scope = PublicationScope::new(route)?;
        claim_cleanup(
            ctx,
            provider,
            &scope,
            name,
            None,
            None,
            script_name.as_deref(),
        )
        .await?;
    }
    client.forget_workload_route(saved).await?;
    finish_recovery(ctx, task, TaskState::Completed, None).await
}

async fn finish_recovery(
    ctx: &Ctx,
    task: &TaskRun,
    state: TaskState,
    id: Option<SandboxId>,
) -> Result<(), NamedHostError> {
    task.event(
        ctx,
        TaskStep::Complete,
        state,
        id.map(|id| TaskEvidence::Selected { id, address: None }),
        None,
    )
    .await
    .map(|_| ())
    .map_err(history_error)
}

async fn blocked<T>(ctx: &Ctx, task: &TaskRun, reason: TaskReason) -> Result<T, NamedHostError> {
    task.event(
        ctx,
        TaskStep::Reconcile,
        TaskState::Blocked,
        None,
        Some(reason),
    )
    .await
    .map_err(history_error)?;
    Err(io_failure(
        "the task cannot prove a safe next action; inspect its history",
    ))
}
