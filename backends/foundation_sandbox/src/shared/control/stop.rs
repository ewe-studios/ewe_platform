//! The stop and kill stories and the watcher of a ready sandbox.

use std::sync::Arc;

use foundation_core::valtron::{from_future, send};

use crate::shared::control::wait_until;
use futures::future::{select, Either};

use crate::shared::control::manager::Inner;
use crate::shared::control::record::{SandboxRecord, StopAttempt};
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

/// Starts the stop work on the manager, apart from the caller.
///
/// A host with a spawner runs the work on its coroutine. A native host runs it
/// on the shared executor. The caller never runs the work itself, so a dropped
/// caller future cannot cancel it (issue #2074).
fn spawn_stop_work(
    inner: &Arc<Inner>,
    future: impl std::future::Future<Output = ()> + Send + 'static,
) {
    match inner.host_spawn() {
        Some(spawn) => spawn.spawn(Box::pin(future)),
        None => spawn_detached(future),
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
    let (attempt, started, substrate) = {
        let mut state = record
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let (attempt, started) = match state.state {
            SandboxState::Stopped | SandboxState::Failed => {
                let report = record.stop.report().or(state.exit).unwrap_or_default();
                return Ok(report);
            }
            SandboxState::Stopping => record.stop.attempt(record.persistent_publication()),
            SandboxState::Creating => return Err(SandboxError::SandboxStopped.into()),
            SandboxState::Ready => {
                state.state = SandboxState::Stopping;
                (record.stop.attempt(false).0, true)
            }
        };
        (attempt, started, state.substrate.clone())
    };
    if !started {
        return wait_for_pending_stop(&inner, &attempt, record.spec.limits.shutdown_grace).await;
    }
    let work = run_stop(
        Arc::clone(&inner),
        Arc::clone(&record),
        substrate,
        Arc::clone(&attempt),
    );
    spawn_stop_work(&inner, work);
    attempt.wait_result().await
}

/// Runs one stop to its end, apart from the caller.
///
/// The work completes the record's stop gate even when the caller future is
/// dropped (issue #2074).
async fn run_stop(
    inner: Arc<Inner>,
    record: Arc<SandboxRecord>,
    substrate: Option<Arc<dyn SubstrateHandle>>,
    attempt: Arc<StopAttempt>,
) {
    if record.persistent_publication() {
        run_publication_stop(&inner, &record, substrate.as_ref(), &attempt, false).await;
        return;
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
    } else {
        ExitReport::default()
    };

    let cleanup = match &substrate {
        Some(substrate) => Some(substrate.cleanup().await),
        None => None,
    };
    let failure = cleanup_failure(cleanup);
    if let Some(error) = &failure {
        tracing::warn!(error = %error, id = %record.id, "the sandbox stop clean-up failed");
    }
    finish(&inner, &record, &attempt, report, failure).await;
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
    let (attempt, started, substrate) = {
        let mut state = record
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let (attempt, started) = match state.state {
            SandboxState::Stopped | SandboxState::Failed => {
                let report = record.stop.report().or(state.exit).unwrap_or_default();
                return Ok(report);
            }
            SandboxState::Stopping => record.stop.attempt(record.persistent_publication()),
            SandboxState::Creating | SandboxState::Ready => {
                state.state = SandboxState::Stopping;
                (record.stop.attempt(false).0, true)
            }
        };
        (attempt, started, state.substrate.clone())
    };
    if !started {
        return wait_for_pending_stop(&inner, &attempt, record.spec.limits.shutdown_grace).await;
    }
    let work = run_kill(
        Arc::clone(&inner),
        Arc::clone(&record),
        substrate,
        Arc::clone(&attempt),
    );
    spawn_stop_work(&inner, work);
    attempt.wait_result().await
}

/// Kills one sandbox and cleans up, apart from the caller.
///
/// The work completes the record's stop gate even when the caller future is
/// dropped (issue #2074).
async fn run_kill(
    inner: Arc<Inner>,
    record: Arc<SandboxRecord>,
    substrate: Option<Arc<dyn SubstrateHandle>>,
    attempt: Arc<StopAttempt>,
) {
    if record.persistent_publication() {
        run_publication_stop(&inner, &record, substrate.as_ref(), &attempt, true).await;
        return;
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
    let failure = cleanup_failure(cleanup);
    if let Some(error) = &failure {
        tracing::warn!(error = %error, id = %record.id, "the sandbox kill clean-up failed");
    }
    finish(&inner, &record, &attempt, report, failure).await;
}

async fn run_publication_stop(
    inner: &Arc<Inner>,
    record: &Arc<SandboxRecord>,
    substrate: Option<&Arc<dyn SubstrateHandle>>,
    attempt: &StopAttempt,
    force: bool,
) {
    let _publication = record.publication.lock().await;
    inner.persist(record).await;
    let grace = record.spec.limits.shutdown_grace;
    let latest = record
        .state
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .substrate
        .clone();
    let substrate = substrate.or(latest.as_ref());
    let mut exit = None;
    let cleanup = if let Some(substrate) = substrate {
        if !force {
            let deadline = inner.ctx.clock().now() + grace;
            let grace_ms = u32::try_from(grace.as_millis()).unwrap_or(u32::MAX);
            let calls = crate::shared::control::handle::record_calls(record);
            let _ = select(
                Box::pin(calls.shutdown(grace_ms)),
                Box::pin(wait_until(deadline, &inner.ctx)),
            )
            .await;
            exit = wait_for_exit(substrate, deadline, inner).await;
        }
        let deadline = inner.ctx.clock().now() + grace;
        match select(
            substrate.cleanup(),
            Box::pin(wait_until(deadline, &inner.ctx)),
        )
        .await
        {
            Either::Left((result, _)) => result,
            Either::Right(_) => Err(unconfirmed_publication_stop().into()),
        }
    } else {
        Err(unconfirmed_publication_stop().into())
    };
    let report = ExitReport {
        substrate_exit_code: exit.and_then(|exit| exit.code),
        killed: force || exit.is_none(),
    };
    finish(
        inner,
        record,
        attempt,
        report,
        cleanup_failure(Some(cleanup)),
    )
    .await;
}

fn unconfirmed_publication_stop() -> SandboxError {
    SandboxError::Io {
        op: "stop the published Firecracker guest".into(),
        message: "guest exit and port release are unconfirmed".into(),
    }
}

/// Wait for a stop that another caller started, bounded by the shutdown grace.
///
/// The stop work normally completes the gate, even when its caller drops the
/// future. This bound stays as a fallback for a host task that is lost, so a
/// second stop during control-plane shutdown cannot wait forever (issue #1838).
async fn wait_for_pending_stop(
    inner: &Arc<Inner>,
    attempt: &StopAttempt,
    grace: std::time::Duration,
) -> SandboxResult<ExitReport> {
    let deadline = inner.ctx.clock().now() + grace;
    let stopped = Box::pin(attempt.wait_result());
    let elapsed = Box::pin(wait_until(deadline, &inner.ctx));
    match select(stopped, elapsed).await {
        Either::Left((report, _)) => report,
        Either::Right((result, _)) => {
            result?;
            Err(SandboxError::Io {
                op: "stop the sandbox".to_string(),
                message: "the sandbox did not stop within its shutdown limit".to_string(),
            }
            .into())
        }
    }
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

/// The typed error of a clean-up result.
fn cleanup_failure(cleanup: Option<SandboxResult<()>>) -> Option<SandboxError> {
    match cleanup {
        Some(Err(error)) => Some(SandboxError::Io {
            op: "cleanup".to_string(),
            message: error.to_string(),
        }),
        _ => None,
    }
}

async fn finish(
    inner: &Arc<Inner>,
    record: &Arc<SandboxRecord>,
    attempt: &StopAttempt,
    report: ExitReport,
    cleanup_error: Option<SandboxError>,
) {
    if cleanup_error.is_some() && record.persistent_publication() {
        inner.persist(record).await;
        attempt.complete_with(report, cleanup_error);
        return;
    }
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
    if let Err(error) = inner.store.remove(&record.id).await {
        tracing::warn!(error = %error, id = %record.id, "the record store did not remove the record");
    }
    attempt.complete_with(report, cleanup_error);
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
    if record.persistent_publication() {
        let attempt = {
            let mut state = record
                .state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if state.state != SandboxState::Ready {
                return;
            }
            state.state = SandboxState::Stopping;
            record.stop.attempt(false).0
        };
        run_publication_stop(inner, record, Some(substrate), &attempt, true).await;
        return;
    }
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
