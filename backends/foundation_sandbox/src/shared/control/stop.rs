//! The stop and kill stories and the watcher of a ready sandbox.

use std::sync::Arc;

use foundation_core::valtron::{from_future, send};

use crate::shared::control::wait_until;
use futures::future::{join_all, select, Either};

use crate::shared::control::manager::Inner;
use crate::shared::control::record::SandboxRecord;
use crate::shared::control::ExitReport;
use crate::shared::control::SandboxState;
use crate::shared::driver::{SubstrateExit, SubstrateHandle};
use crate::shared::error::{SandboxError, SandboxResult};

/// Starts one background future and does not wait for it.
///
/// The task runs on the shared executor. A failure to schedule it is logged;
/// the caller cannot do more at that point.
pub fn spawn_detached<F>(future: F)
where
    F: std::future::Future<Output = ()> + Send + 'static,
{
    if let Err(error) = send(from_future(future)) {
        tracing::warn!(error = %error, "could not start a background task");
    }
}

/// Stop or kill a sandbox at the request of its caller.
pub(crate) async fn explicit_stop(
    inner: Arc<Inner>,
    record: Arc<SandboxRecord>,
    force: bool,
) -> SandboxResult<ExitReport> {
    #[cfg(all(not(target_family = "wasm"), feature = "workload-delivery"))]
    let _exclusive = inner.name_changes.lock().await;
    #[cfg(all(not(target_family = "wasm"), feature = "workload-delivery"))]
    if let Some(name) = record.selected_workload_name() {
        crate::native::workload_receive::remember_selected_stop(&inner.ctx, &name, &record.id)
            .await?;
    }
    if force {
        kill_record(Arc::clone(&inner), record).await
    } else {
        stop_record(Arc::clone(&inner), record).await
    }
}

/// Stops one sandbox: `Shutdown`, the grace wait, then force if needed.
///
/// # Errors
/// [`SandboxError::SandboxStopped`] when the sandbox is still starting, or
/// [`SandboxError::Io`] when the clean-up failed. The first `ExitReport` is
/// kept for later calls.
pub async fn stop_record(
    inner: Arc<Inner>,
    record: Arc<SandboxRecord>,
) -> SandboxResult<ExitReport> {
    if record.external_slave {
        return Ok(detach_external_slave(&inner, &record));
    }
    // The children of a parent stop first (feature 11, invariant I3).
    stop_children(&inner, &record).await;
    let mut wait_for_stop = false;
    let mut nested = false;
    let substrate = {
        let mut state = record
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        match state.state {
            SandboxState::Stopped | SandboxState::Failed => {
                let report = record.stop.report().or(state.exit).unwrap_or_default();
                return Ok(report);
            }
            SandboxState::Stopping => {
                wait_for_stop = true;
                None
            }
            SandboxState::Creating => return Err(SandboxError::SandboxStopped.into()),
            SandboxState::Ready => {
                state.state = SandboxState::Stopping;
                nested = state.calls.is_some();
                state.substrate.clone()
            }
        }
    };
    if wait_for_stop {
        return Ok(record.stop.wait().await);
    }
    inner.persist(&record).await;

    let grace = record.spec.limits.shutdown_grace;
    let deadline = inner.ctx.clock().now() + grace;
    let grace_ms = u32::try_from(grace.as_millis()).unwrap_or(u32::MAX);
    // Use the record's calls: a Cloudflare host runs `Shutdown` directly. A
    // failed `Shutdown` is not an error: the slave may already be gone.
    let _ = crate::shared::control::handle::record_calls(&record)
        .shutdown(grace_ms)
        .await;

    let report = if let Some(substrate) = &substrate {
        if nested {
            // A nested child has no slave client of this control plane: its
            // `terminate` sends the stop to the parent's inner control plane
            // (feature 11, section 6.2).
            if let Ok(exit) = substrate.terminate(grace).await {
                ExitReport {
                    substrate_exit_code: exit.code,
                    killed: exit.forced,
                }
            } else {
                let forced = force_exit(substrate, &inner).await;
                ExitReport {
                    substrate_exit_code: forced.code,
                    killed: true,
                }
            }
        } else {
            let exit = wait_for_exit(substrate, deadline, &inner).await;
            if let Some(exit) = exit {
                ExitReport {
                    substrate_exit_code: exit.code,
                    killed: false,
                }
            } else {
                let forced = force_exit(substrate, &inner).await;
                ExitReport {
                    substrate_exit_code: forced.code,
                    killed: true,
                }
            }
        }
    } else {
        ExitReport::default()
    };

    let cleanup = match &substrate {
        Some(substrate) => Some(substrate.cleanup().await),
        None => None,
    };
    finish(&inner, &record, report).await;
    match cleanup {
        Some(Err(error)) => Err(SandboxError::Io {
            op: "cleanup".to_string(),
            message: error.to_string(),
        }
        .into()),
        _ => Ok(report),
    }
}

/// Kills one sandbox and cleans up.
///
/// # Errors
/// The error of the clean-up.
pub async fn kill_record(
    inner: Arc<Inner>,
    record: Arc<SandboxRecord>,
) -> SandboxResult<ExitReport> {
    if record.external_slave {
        return Ok(detach_external_slave(&inner, &record));
    }
    // The children of a parent stop first (feature 11, invariant I3).
    kill_children(&inner, &record).await;
    let mut wait_for_stop = false;
    let substrate = {
        let mut state = record
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        match state.state {
            SandboxState::Stopped | SandboxState::Failed => {
                let report = record.stop.report().or(state.exit).unwrap_or_default();
                return Ok(report);
            }
            SandboxState::Stopping => {
                wait_for_stop = true;
                None
            }
            SandboxState::Creating | SandboxState::Ready => {
                state.state = SandboxState::Stopping;
                state.substrate.clone()
            }
        }
    };
    if wait_for_stop {
        return Ok(record.stop.wait().await);
    }
    let exit = match &substrate {
        Some(substrate) => substrate.kill().await.ok(),
        None => None,
    };
    let cleanup = match &substrate {
        Some(substrate) => Some(substrate.cleanup().await),
        None => None,
    };
    let report = ExitReport {
        substrate_exit_code: exit.and_then(|exit| exit.code),
        killed: true,
    };
    finish(&inner, &record, report).await;
    match cleanup {
        Some(Err(error)) => Err(SandboxError::Io {
            op: "cleanup".to_string(),
            message: error.to_string(),
        }
        .into()),
        _ => Ok(report),
    }
}

/// Stops every child of a parent, in parallel.
///
/// A record with no child does nothing. A child is a record whose `spec.parent`
/// is this record; a child has no child of its own (one level only).
async fn stop_children(inner: &Arc<Inner>, parent: &Arc<SandboxRecord>) {
    if parent.spec.parent.is_some() {
        return;
    }
    let children: Vec<Arc<SandboxRecord>> = inner
        .records()
        .into_iter()
        .filter(|record| record.spec.parent.as_ref() == Some(&parent.id))
        .collect();
    if children.is_empty() {
        return;
    }
    let futures = children.into_iter().map(|child| {
        let inner = Arc::clone(inner);
        async move {
            let _ = stop_record(inner, child).await;
        }
    });
    join_all(futures).await;
}

/// Kills every child of a parent, in parallel.
async fn kill_children(inner: &Arc<Inner>, parent: &Arc<SandboxRecord>) {
    if parent.spec.parent.is_some() {
        return;
    }
    let children: Vec<Arc<SandboxRecord>> = inner
        .records()
        .into_iter()
        .filter(|record| record.spec.parent.as_ref() == Some(&parent.id))
        .collect();
    if children.is_empty() {
        return;
    }
    let futures = children.into_iter().map(|child| {
        let inner = Arc::clone(inner);
        async move {
            let _ = kill_record(inner, child).await;
        }
    });
    join_all(futures).await;
}

/// Waits for the substrate exit, up to `grace`.
async fn wait_for_exit(
    substrate: &Arc<dyn SubstrateHandle>,
    deadline: foundation_compact::Instant,
    inner: &Arc<Inner>,
) -> Option<SubstrateExit> {
    let sleep = Box::pin(async move {
        let _ = wait_until(deadline, &inner.ctx).await;
    });
    match select(substrate.exited(), sleep).await {
        Either::Left((exit, _sleep)) => Some(exit),
        Either::Right(((), _exit)) => None,
    }
}

/// Forces the substrate down, with `terminate` and then `kill`.
async fn force_exit(substrate: &Arc<dyn SubstrateHandle>, inner: &Arc<Inner>) -> SubstrateExit {
    match substrate.terminate(inner.config.terminate_grace).await {
        Ok(exit) => exit,
        Err(_) => substrate.kill().await.unwrap_or(SubstrateExit {
            code: None,
            signal: Some(9),
            forced: true,
        }),
    }
}

/// Moves the record to `Stopped`, removes it and keeps the report.
fn detach_external_slave(inner: &Inner, record: &SandboxRecord) -> ExitReport {
    let mut state = record
        .state
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let report = ExitReport::default();
    state.state = SandboxState::Stopped;
    state.exit = Some(report);
    drop(state);
    inner.remember_exit(record.id.clone(), report);
    inner.remove(&record.id);
    report
}

async fn finish(inner: &Arc<Inner>, record: &Arc<SandboxRecord>, report: ExitReport) {
    {
        let mut state = record
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        state.exit = Some(report);
        state.state = SandboxState::Stopped;
    }
    inner.remove(&record.id);
    inner.remember_exit(record.id.clone(), report);
    record.stop.complete(report);
    if let Err(error) = inner.store.remove(&record.id).await {
        tracing::warn!(error = %error, id = %record.id, "the record store did not remove the record");
    }
}

/// Watches a ready sandbox: a substrate exit moves it to `Failed`, then
/// `Stopped`, and cleans up.
///
/// The exit promise and the cleanup settle on the host coroutine. On a host
/// that installs a spawner the watch runs there; a native host runs it on the
/// shared executor, where its own store and substrate settle.
///
/// A host that reaps the exit itself (see [`HostSpawn::reaps_exits`]) starts no
/// watch: it calls [`reap_exited`] on each request and each alarm instead.
///
/// [`HostSpawn::reaps_exits`]: crate::shared::control::HostSpawn::reaps_exits
pub fn start_watcher(inner: Arc<Inner>, record: Arc<SandboxRecord>) {
    let substrate = {
        let state = record
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        state.substrate.clone()
    };
    let Some(substrate) = substrate else {
        return;
    };
    let spawn = inner.host_spawn();
    if spawn.as_ref().is_some_and(|spawn| spawn.reaps_exits()) {
        return;
    }
    let watch = async move { watch_ready(inner, record, substrate).await };
    match spawn {
        Some(spawn) => spawn.spawn(Box::pin(watch)),
        None => spawn_detached(watch),
    }
}

/// Reaps every ready sandbox whose substrate stopped on its own.
///
/// A host with [`reaps_exits`](crate::shared::control::HostSpawn::reaps_exits)
/// calls this method on each request and each alarm, because it cannot keep a
/// long-lived exit watch. A sandbox that is not ready, that has no substrate,
/// or whose container state the host cannot read, is left alone.
pub async fn reap_exited(inner: &Arc<Inner>) {
    for record in inner.records() {
        let (ready, substrate) = {
            let state = record
                .state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            (state.state == SandboxState::Ready, state.substrate.clone())
        };
        if !ready {
            continue;
        }
        let Some(substrate) = substrate else {
            continue;
        };
        let Some(container) = substrate.container() else {
            continue;
        };
        let status = container.info().status;
        if !matches!(
            status,
            crate::shared::container::ContainerStatus::Stopped
                | crate::shared::container::ContainerStatus::Failed
        ) {
            continue;
        }
        let exit = SubstrateExit {
            code: None,
            signal: None,
            forced: false,
        };
        fail_ready(inner, &record, &substrate, exit).await;
    }
}

/// One ready-sandbox watch. Its store input/output runs where the caller runs.
async fn watch_ready(
    inner: Arc<Inner>,
    record: Arc<SandboxRecord>,
    substrate: Arc<dyn SubstrateHandle>,
) {
    let exit = substrate.exited().await;
    fail_ready(&inner, &record, &substrate, exit).await;
}

/// Moves a ready sandbox that exited to `Failed`, then `Stopped`, and cleans
/// up.
async fn fail_ready(
    inner: &Arc<Inner>,
    record: &Arc<SandboxRecord>,
    substrate: &Arc<dyn SubstrateHandle>,
    exit: SubstrateExit,
) {
    {
        let mut state = record
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if state.state != SandboxState::Ready {
            return;
        }
        state.state = SandboxState::Failed;
    }
    inner.persist(record).await;
    let cleanup = substrate.cleanup().await;
    let report = ExitReport {
        substrate_exit_code: exit.code,
        killed: false,
    };
    {
        let mut state = record
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        state.exit = Some(report);
        state.state = SandboxState::Stopped;
    }
    inner.remove(&record.id);
    inner.remember_exit(record.id.clone(), report);
    record.stop.complete(report);
    if let Err(error) = inner.store.remove(&record.id).await {
        tracing::warn!(error = %error, id = %record.id, "the record store did not remove the failed record");
    }
    if let Err(error) = cleanup {
        tracing::warn!(error = %error, id = %record.id, "the driver could not clean up a failed sandbox");
    }
}
