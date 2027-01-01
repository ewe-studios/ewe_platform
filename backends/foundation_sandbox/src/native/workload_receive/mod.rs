//! Verify an authenticated workload in a private virtual filesystem directory.

mod activate;
mod input;
mod pending;
mod preset;
mod relay;
mod selection;
#[cfg(feature = "systemd-deploy")]
pub mod systemd;
mod verify;

pub(crate) use activate::remember_selected_stop;
pub use activate::NativeWorkloads;
pub(crate) use pending::{
    activation_events, observe_activation, save_receipt_status, ActivationBudget, PendingWorkloads,
    WorkloadCaller,
};
pub use preset::{environment as resolve_preset_environment, WorkloadStartupSecrets};
#[cfg(feature = "systemd-deploy")]
pub use systemd::{install_systemd_runtime, SystemdDeployRuntime};

#[cfg(all(target_os = "linux", feature = "firecracker"))]
pub(crate) use relay::PortReservations;

use std::pin::Pin;
use std::sync::Arc;

use foundation_connectrpc::ConnectResult;
use foundation_context::Ctx;
use foundation_core::valtron::{from_future, send};
use foundation_nativeapis::shared::vfs::{AsyncVfsFile, AsyncVfsFileSystem, SyncFs, VfsFileSystem};
use futures::{channel::oneshot, Stream};

use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::guest_deploy::{receive_workload_bytes, WorkloadBegin, WorkloadUpload};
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
    stage_archive(ctx, fs, begin, input, rpc_limits, artifact_limits, true).await
}

#[cfg(feature = "images")]
pub(crate) async fn stage_image_context<F: AsyncVfsFileSystem + 'static>(
    ctx: &Ctx,
    fs: Arc<F>,
    begin: &WorkloadBegin,
    input: DecodedUpload<'_>,
    rpc_limits: &SandboxLimits,
    artifact_limits: &ArtifactLimits,
) -> SandboxResult<StagedWorkload<F>> {
    stage_archive(ctx, fs, begin, input, rpc_limits, artifact_limits, false).await
}

async fn stage_archive<F: AsyncVfsFileSystem + 'static>(
    ctx: &Ctx,
    fs: Arc<F>,
    begin: &WorkloadBegin,
    input: DecodedUpload<'_>,
    rpc_limits: &SandboxLimits,
    artifact_limits: &ArtifactLimits,
    require_startup: bool,
) -> SandboxResult<StagedWorkload<F>> {
    verify::check_begin(begin, artifact_limits, require_startup)?;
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
                stage.base = base;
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
    let (completed, done) = oneshot::channel();
    // Complete creation even if the request drops the result receiver.
    send(from_future(async move {
        let result = fs
            .mkdir_private_async(directory.clone())
            .await
            .map_err(|error| io("create private workload directory", &error))
            .map(|()| StagedWorkload {
                fs,
                directory,
                retained: false,
                base: None,
            });
        let _ = completed.send(result);
    }))
    .map_err(|error| io("start workload staging", &error))?;
    done.await
        .map_err(|error| io("wait for workload staging", &error))?
}

async fn receive_archive<F: AsyncVfsFileSystem + 'static>(
    ctx: &Ctx,
    stage: &StagedWorkload<F>,
    begin: &WorkloadBegin,
    input: DecodedUpload<'_>,
    limits: &SandboxLimits,
) -> SandboxResult<()> {
    let file = stage
        .fs
        .create_async(stage.archive(), 0o600)
        .await
        .map_err(|error| io("create workload archive", &error))?;
    receive_workload_bytes(ctx, begin, input, limits, |bytes, offset| {
        let file = &file;
        async move {
            let length = bytes.len();
            let count = file
                .write_at_async(bytes, offset)
                .await
                .map_err(|error| io("write workload archive", &error))?;
            if count != length {
                return Err(invalid("the workload staging write was incomplete").into());
            }
            Ok(())
        }
    })
    .await?;
    file.sync_data_async()
        .await
        .map_err(|error| io("close verified workload archive", &error))?;
    Ok(())
}

fn worker_publication_unsupported() -> foundation_errstacks::ErrorTrace<SandboxError> {
    SandboxError::UnsupportedCapability {
        capability: "this host cannot publish Workers".to_owned(),
    }
    .into()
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
