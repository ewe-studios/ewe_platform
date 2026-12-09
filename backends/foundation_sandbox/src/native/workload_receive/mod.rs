//! Verify an authenticated workload in a private virtual filesystem directory.

mod activate;
mod pending;
mod relay;
mod selection;
mod verify;

pub use activate::NativeWorkloads;
pub(crate) use activate::remember_selected_stop;
pub(crate) use pending::{activation_events, PendingWorkloads, WorkloadCaller};

#[cfg(all(target_os = "linux", feature = "firecracker"))]
pub(crate) use relay::PortReservations;

use std::pin::Pin;
use std::sync::Arc;

use foundation_connectrpc::ConnectResult;
use foundation_context::Ctx;
use foundation_nativeapis::shared::vfs::{AsyncVfsFile, AsyncVfsFileSystem, SyncFs, VfsFileSystem};
use futures::{channel::oneshot, Stream, StreamExt};
use sha2::{Digest, Sha256};

use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::guest_deploy::{WorkloadBegin, WorkloadUpload};
use crate::shared::ids::SandboxId;
use crate::shared::limits::{ArtifactLimits, SandboxLimits};

/// Decoded messages from an authenticated workload upload.
pub type DecodedUpload<'a> = Pin<Box<dyn Stream<Item = ConnectResult<WorkloadUpload>> + Send + 'a>>;

const ARCHIVE: &str = "archive.tar.gz";
const DISK: &str = "guest.ext4";
const KERNEL: &str = "vmlinux";

/// A verified workload and its private directory in the host filesystem.
pub struct StagedWorkload<F: AsyncVfsFileSystem + 'static> {
    fs: Arc<F>,
    directory: String,
    retained: bool,
    pub(super) expected_sandbox: Option<SandboxId>,
    base: Option<crate::shared::sandboxfile::BaseRef>,
}

impl<F: AsyncVfsFileSystem + 'static> StagedWorkload<F> {
    /// The archive path relative to the injected filesystem root.
    #[must_use]
    pub fn archive(&self) -> String {
        format!("{}/{ARCHIVE}", self.directory)
    }

    /// The disk and kernel paths in a guest bundle.
    #[must_use]
    pub fn guest_files(&self) -> (String, String) {
        (
            format!("{}/{DISK}", self.directory),
            format!("{}/{KERNEL}", self.directory),
        )
    }
}

impl<F: AsyncVfsFileSystem + 'static> Drop for StagedWorkload<F> {
    fn drop(&mut self) {
        if self.retained {
            return;
        }
        let fs = Arc::clone(&self.fs);
        let directory = self.directory.clone();
        if let Err(error) = foundation_core::valtron::run_background_job(move || {
            let fs = SyncFs::from_arc(fs);
            for path in [ARCHIVE, DISK, KERNEL].map(|file| format!("{directory}/{file}")) {
                if let Ok(true) = fs.exists(&path) {
                    if let Err(error) = fs.remove(&path) {
                        tracing::warn!(%error, "could not remove a staged workload file");
                    }
                }
            }
            if let Err(error) = fs.remove(&directory) {
                tracing::warn!(%error, "could not remove a staged workload directory");
            }
        }) {
            tracing::warn!(%error, "could not schedule workload cleanup");
        }
    }
}

/// Stage an upload in a private directory and verify its artifacts.
///
/// # Errors
/// Returns a stream, length, checksum, filesystem, or recipe error.
pub async fn stage_workload<F: AsyncVfsFileSystem + 'static>(
    ctx: &Ctx,
    fs: Arc<F>,
    begin: &WorkloadBegin,
    input: DecodedUpload<'_>,
    rpc_limits: &SandboxLimits,
    artifact_limits: &ArtifactLimits,
) -> SandboxResult<StagedWorkload<F>> {
    verify::check_begin(begin, artifact_limits)?;
    let directory = format!("/upload-{}", SandboxId::generate(ctx));
    let mut stage = start_stage(fs, directory).await?;
    receive_archive(ctx, &stage, begin, input, rpc_limits).await?;
    let metadata = begin.clone();
    let limits = artifact_limits.clone();
    let (send, done) = oneshot::channel();
    foundation_core::valtron::run_background_job(move || {
        let fs = SyncFs::from_arc(Arc::clone(&stage.fs));
        let (disk, kernel) = stage.guest_files();
        let result = verify::archive(&fs, &stage.archive(), &disk, &kernel, &metadata, &limits)
            .map(|base| {
                stage.base = Some(base);
                stage
            });
        let _ = send.send(result);
    })
    .map_err(|error| io("start workload verification", &error))?;
    done.await
        .map_err(|error| io("wait for workload verification", &error))?
}

async fn start_stage<F: AsyncVfsFileSystem + 'static>(
    fs: Arc<F>,
    directory: String,
) -> SandboxResult<StagedWorkload<F>> {
    let (send, done) = oneshot::channel();
    foundation_core::valtron::run_background_job(move || {
        let vfs = SyncFs::from_arc(Arc::clone(&fs));
        let result = vfs
            .mkdir(&directory)
            .map_err(|error| io("create workload directory", &error))
            .and_then(|()| {
                let stage = StagedWorkload {
                    fs,
                    directory,
                    retained: false,
                    expected_sandbox: None,
                    base: None,
                };
                vfs.chmod(&stage.directory, 0o700)
                    .map_err(|error| io("make workload directory private", &error))?;
                Ok(stage)
            });
        let _ = send.send(result);
    })
    .map_err(|error| io("start workload staging", &error))?;
    done.await
        .map_err(|error| io("wait for workload staging", &error))?
}

async fn receive_archive<F: AsyncVfsFileSystem + 'static>(
    ctx: &Ctx,
    stage: &StagedWorkload<F>,
    begin: &WorkloadBegin,
    mut input: DecodedUpload<'_>,
    limits: &SandboxLimits,
) -> SandboxResult<()> {
    let file = stage
        .fs
        .create_async(stage.archive(), 0o600)
        .await
        .map_err(|error| io("create workload archive", &error))?;
    let mut digest = Sha256::new();
    let mut written = 0u64;
    let clock = ctx.clock();
    loop {
        let received = input.next();
        let deadline =
            crate::shared::control::wait_until(clock.now() + limits.upload_idle_timeout, ctx);
        let frame = match futures::future::select(received, Box::pin(deadline)).await {
            futures::future::Either::Left((frame, _)) => frame,
            futures::future::Either::Right((elapsed, _)) => {
                elapsed?;
                return Err(invalid("the workload upload stopped sending bytes").into());
            }
        };
        let Some(frame) = frame else { break };
        let frame = frame.map_err(|error| SandboxError::from_connect(error.current_context()))?;
        let WorkloadUpload::Chunk(bytes) = frame else {
            return Err(invalid("the upload must have exactly one header").into());
        };
        let length = bytes.len();
        if length == 0 || length > limits.chunk_bytes {
            return Err(invalid("the workload chunk has an invalid size").into());
        }
        let end = written.saturating_add(length as u64);
        if end > begin.length {
            return Err(invalid("the upload exceeded its declared length").into());
        }
        digest.update(&bytes);
        let count = file
            .write_at_async(bytes, written)
            .await
            .map_err(|error| io("write workload archive", &error))?;
        if count != length {
            return Err(invalid("the workload staging write was incomplete").into());
        }
        written = end;
    }
    if written != begin.length {
        return Err(invalid("the upload ended before its declared length").into());
    }
    verify::checksum(&begin.sha256, &format!("{:x}", digest.finalize()))?;
    file.sync_data_async()
        .await
        .map_err(|error| io("close verified workload archive", &error))?;
    Ok(())
}

fn invalid(reason: &str) -> SandboxError {
    SandboxError::InvalidSpec {
        field: "workload".to_string(),
        reason: reason.to_string(),
    }
}

fn io(op: &str, error: &impl std::fmt::Display) -> foundation_errstacks::ErrorTrace<SandboxError> {
    SandboxError::Io {
        op: op.to_string(),
        message: error.to_string(),
    }
    .into()
}
