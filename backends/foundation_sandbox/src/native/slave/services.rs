//! Start declared services with the slave's process runner and reaper.

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use foundation_context::Ctx;
use foundation_core::valtron::{self, from_future, timer::sleep_for};
use futures::StreamExt as _;

use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::host::HostFs;
use crate::shared::ids::ExecId;
use crate::shared::rpc::messages::{ExecEventKind, ExecRequest};
use crate::shared::services::{GuestService, GuestServiceManifest, RestartPolicy};
use crate::shared::Secret;

use super::exec::{self, SessionTable};
use super::reaper::ChildTable;
use super::state::PrepareRecord;

/// Startup and shutdown limits for the supervisor.
pub(crate) struct ServiceLimits {
    restart_min: Duration,
    restart_max: Duration,
    stop_grace: Duration,
}

impl Default for ServiceLimits {
    fn default() -> Self {
        Self {
            restart_min: Duration::from_millis(200),
            restart_max: Duration::from_secs(30),
            stop_grace: Duration::from_secs(2),
        }
    }
}

/// Validated guest service declarations and their running processes.
pub(crate) struct GuestServices {
    manifest: GuestServiceManifest,
    credential: Secret,
    limits: ServiceLimits,
    sessions: Arc<SessionTable>,
    started: AtomicBool,
    stopping: AtomicBool,
}

impl GuestServices {
    pub(crate) fn load(
        fs: &dyn HostFs,
        path: &Path,
        credential: Secret,
        max_manifest_bytes: usize,
    ) -> SandboxResult<Self> {
        if fs.file_size(path)? > max_manifest_bytes as u64 {
            return Err(SandboxError::ArtifactTooLarge {
                limit: max_manifest_bytes as u64,
                message: "the guest service manifest exceeds the configured size".into(),
            }
            .into());
        }
        let bytes = fs.read(path, max_manifest_bytes)?;
        let text = std::str::from_utf8(&bytes).map_err(|error| SandboxError::InvalidSpec {
            field: "guest service manifest".into(),
            reason: error.to_string(),
        })?;
        Ok(Self {
            manifest: GuestServiceManifest::parse_json(text)?,
            credential,
            limits: ServiceLimits::default(),
            sessions: Arc::new(SessionTable::new()),
            started: AtomicBool::new(false),
            stopping: AtomicBool::new(false),
        })
    }

    pub(crate) fn declarations(&self) -> impl Iterator<Item = &GuestService> {
        self.manifest.services()
    }

    pub(crate) fn credential(&self) -> &Secret {
        &self.credential
    }

    pub(super) fn start(
        self: &Arc<Self>,
        ctx: Ctx,
        mut prepare: PrepareRecord,
        children: Arc<ChildTable>,
    ) -> SandboxResult<()> {
        if self.started.swap(true, Ordering::AcqRel) {
            return Ok(());
        }
        prepare.request.env.clear();
        let runtime = Arc::clone(self);
        let declarations: Vec<_> = self.declarations().cloned().collect();
        let future = async move {
            let services = declarations
                .into_iter()
                .map(|declaration| runtime.supervise(&ctx, &prepare, &children, declaration));
            futures::future::join_all(services).await;
        };
        if let Err(error) = valtron::send(from_future(future)) {
            self.started.store(false, Ordering::Release);
            return Err(SandboxError::Io {
                op: "start declared guest services".into(),
                message: error.to_string(),
            }
            .into());
        }
        Ok(())
    }

    async fn supervise(
        &self,
        ctx: &Ctx,
        prepare: &PrepareRecord,
        children: &Arc<ChildTable>,
        service: GuestService,
    ) {
        let mut delay = self.limits.restart_min;
        while !self.stopping.load(Ordering::Acquire) {
            let request = ExecRequest {
                exec_id: ExecId::generate(ctx).to_string(),
                argv: service.command().to_vec(),
                env: service.env().to_vec(),
                cwd: service.cwd().map(ToOwned::to_owned),
                stdin: false,
                timeout_ms: None,
                user: service.user().map(ToOwned::to_owned),
            };
            let success = match exec::start(ctx, prepare, children, &self.sessions, &request).await
            {
                Ok((session, mut events)) => {
                    if self.stopping.load(Ordering::Acquire) {
                        signal(&session, libc::SIGKILL);
                    }
                    let mut success = false;
                    while let Some(event) = events.next().await {
                        if let ExecEventKind::Exit { code, signal } = event.event {
                            tracing::info!(
                                service = service.name(),
                                ?code,
                                ?signal,
                                "guest service exited"
                            );
                            success = code == Some(0);
                        }
                    }
                    success
                }
                Err(error) => {
                    tracing::warn!(service = service.name(), %error, "guest service did not start");
                    false
                }
            };
            if service.restart() == RestartPolicy::Never
                || (service.restart() == RestartPolicy::OnFailure && success)
                || self.stopping.load(Ordering::Acquire)
            {
                break;
            }
            sleep_for(delay, ctx).await;
            delay = delay.saturating_mul(2).min(self.limits.restart_max);
        }
    }

    pub(super) async fn stop(&self, ctx: &Ctx) {
        if self.stopping.swap(true, Ordering::AcqRel) {
            return;
        }
        let sessions = self.sessions.snapshot();
        for session in &sessions {
            signal(session, libc::SIGTERM);
        }
        if !sessions.is_empty() {
            sleep_for(self.limits.stop_grace, ctx).await;
            for session in self.sessions.snapshot() {
                signal(&session, libc::SIGKILL);
            }
        }
    }
}

fn signal(session: &exec::Session, signal: i32) {
    if let Err(error) = session.signal_group(signal) {
        if error.raw_os_error() != Some(libc::ESRCH) {
            tracing::warn!(%error, signal, "guest service signal failed");
        }
    }
}
