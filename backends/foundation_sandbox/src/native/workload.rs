//! Package client files and deploy them through the authenticated control plane.

mod archive;
mod vfs;

#[cfg(feature = "deploy-cloudflare-cli")]
pub(crate) use archive::source_path as virtual_path;

use std::path::PathBuf;

/// Input files selected by the client.
#[derive(Clone, Debug)]
pub enum DeployInput {
    /// A project directory or a gzip-compressed program archive.
    ProjectOrArchive(PathBuf),
    /// An ext4 disk, a Linux kernel, and an optional explicit recipe path.
    Guest {
        /// The client path of the ext4 disk.
        disk: PathBuf,
        /// The client path of the kernel.
        kernel: PathBuf,
        /// The client path of the Sandboxfile.
        recipe: Option<PathBuf>,
    },
}

/// Select the name, host, and files for an upload.
#[derive(Clone, Debug)]
pub struct DeployRequest {
    /// A registered host or a uniquely resolved existing sandbox name.
    pub host: Option<crate::host_client::HostName>,
    /// The sandbox name.
    pub name: crate::shared::ids::SlaveName,
    /// The client-side files.
    pub input: DeployInput,
    /// The launch request for a prebuilt Firecracker guest.
    pub firecracker_launch: crate::shared::spec::FirecrackerLaunch,
}

use std::sync::{Arc, Mutex};

use foundation_context::Ctx;
use foundation_nativeapis::shared::vfs::{AsyncVfsFile, AsyncVfsFileSystem, OpenMode, SyncFs};
use futures::StreamExt as _;

use crate::host_client::{NamedHostClient, NamedHostError};
use crate::shared::error::SandboxError;
use crate::shared::guest_deploy::{
    GuestBundleTarget, WorkloadBegin, WorkloadKind, WorkloadRequirements, WorkloadResult,
    WorkloadUpload,
};
use crate::shared::ids::{DriverId, SandboxId};
use crate::shared::limits::SandboxLimits;

/// Delivery status on the calling client.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeployProgress {
    /// The target has accepted the requirements.
    Accepted,
    /// The archive is ready to send.
    Packaged { bytes: u64 },
    /// The number of compressed bytes yielded to the transport.
    Sending { bytes: u64, total: u64 },
    /// The host activates the verified workload.
    Activating(crate::shared::driver::CreateProgress),
}

/// Filesystem roots supplied by the calling application.
pub struct DeployFiles<S, T> {
    /// Filesystem containing the client input paths.
    pub source: Arc<S>,
    /// Private settings filesystem for temporary deployment archives.
    pub staging: Arc<T>,
}

type BuildGuest = dyn Fn(
        PathBuf,
        crate::shared::spec::GuestArch,
    ) -> crate::shared::BoxFuture<'static, Result<(), NamedHostError>>
    + Send
    + Sync;

/// Native host effect for building a project disk and kernel on a supported client.
///
/// The builder writes the portable disk and target kernel into the project build directory.
pub struct GuestBuild {
    run: Box<BuildGuest>,
}

impl GuestBuild {
    /// Supply the build capability for this client context.
    pub fn new(
        run: impl Fn(
            PathBuf,
            crate::shared::spec::GuestArch,
        ) -> crate::shared::BoxFuture<'static, Result<(), NamedHostError>>
        + Send
        + Sync
        + 'static,
    ) -> Self {
        Self { run: Box::new(run) }
    }
}

fn io_failure(error: impl std::fmt::Display) -> NamedHostError {
    NamedHostError::Sandbox(crate::shared::error::SandboxError::Io {
        op: "prepare the workload upload".to_owned(),
        message: error.to_string(),
    })
}

pub(crate) async fn background<T: Send + 'static>(
    work: impl FnOnce() -> std::io::Result<T> + Send + 'static,
) -> Result<T, NamedHostError> {
    let (send, receive) = futures::channel::oneshot::channel();
    foundation_core::valtron::run_background_job(move || {
        let _ = send.send(work());
    })
    .map_err(io_failure)?;
    receive.await.map_err(io_failure)?.map_err(io_failure)
}

struct Staging<F: AsyncVfsFileSystem + 'static> {
    filesystem: Arc<F>,
    path: Option<String>,
}

impl<F: AsyncVfsFileSystem + 'static> Staging<F> {
    async fn clear(&mut self) -> Result<(), NamedHostError> {
        if let Some(path) = &self.path {
            if self
                .filesystem
                .exists_async(path.clone())
                .await
                .map_err(io_failure)?
            {
                self.filesystem
                    .remove_async(path.clone())
                    .await
                    .map_err(io_failure)?;
            }
            self.path = None;
        }
        Ok(())
    }
}

impl<F: AsyncVfsFileSystem + 'static> Drop for Staging<F> {
    fn drop(&mut self) {
        let Some(path) = self.path.take() else { return };
        let filesystem = Arc::clone(&self.filesystem);
        let schedule = foundation_core::valtron::run_background_job(move || {
            use foundation_nativeapis::shared::vfs::VfsFileSystem as _;
            let fs = SyncFs::from_arc(filesystem);
            if fs.exists(&path).is_ok_and(|exists| exists) {
                if let Err(error) = fs.remove(&path) {
                    tracing::warn!(%error, "cannot remove the temporary workload archive");
                }
            }
        });
        if let Err(error) = schedule {
            tracing::warn!(%error, "cannot schedule workload archive cleanup");
        }
    }
}

/// A temporary archive and its checked upload metadata.
pub struct PreparedUpload<F: AsyncVfsFileSystem + 'static> {
    stage: Staging<F>,
    begin: WorkloadBegin,
    chunk_size: usize,
}

impl<F: AsyncVfsFileSystem + 'static> PreparedUpload<F> {
    /// Read the metadata for the staged archive.
    #[must_use]
    pub fn metadata(&self) -> &WorkloadBegin {
        &self.begin
    }

    /// Open a stream with one metadata frame followed by bounded chunks.
    ///
    /// # Errors
    /// Returns a failure when it cannot open the archive.
    pub async fn frames(
        &self,
        progress: Arc<dyn Fn(DeployProgress) + Send + Sync>,
    ) -> Result<
        impl futures::Stream<Item = Result<WorkloadUpload, NamedHostError>> + Send + 'static,
        NamedHostError,
    > {
        let path = self
            .stage
            .path
            .clone()
            .ok_or_else(|| io_failure("the workload archive is closed"))?;
        let file = self
            .stage
            .filesystem
            .open_async(path, OpenMode::Read)
            .await
            .map_err(io_failure)?;
        let chunk = self.chunk_size;
        let length = self.begin.length;
        let chunks =
            futures::stream::unfold(Some((file, 0_u64, progress)), move |state| async move {
                let (file, offset, progress) = state?;
                let remaining = length.checked_sub(offset)?;
                if remaining == 0 {
                    return None;
                }
                let count = usize::try_from(remaining).unwrap_or(usize::MAX).min(chunk);
                let data = match file.read_at_async(count, offset).await {
                    Ok(data) if !data.is_empty() && data.len() <= count => data,
                    Ok(_) => {
                        return Some((
                            Err(io_failure(
                                "the staged archive ended before its declared length",
                            )),
                            None,
                        ));
                    }
                    Err(error) => return Some((Err(io_failure(error)), None)),
                };
                let offset = offset + data.len() as u64;
                progress(DeployProgress::Sending {
                    bytes: offset,
                    total: length,
                });
                Some((
                    Ok(WorkloadUpload::Chunk(data)),
                    Some((file, offset, progress)),
                ))
            });
        let begin = WorkloadUpload::Begin(self.begin.clone());
        Ok(futures::stream::once(std::future::ready(Ok(begin))).chain(chunks))
    }

    /// Remove the temporary archive after all its streams finish.
    ///
    /// # Errors
    /// Returns a failure when the private staging file cannot be removed.
    pub async fn close(mut self) -> Result<(), NamedHostError> {
        self.stage.clear().await
    }
}

/// Package client files after the caller confirms the target requirements.
///
/// # Errors
/// Returns an input or filesystem error.
pub async fn prepare_upload<S, T>(
    ctx: &Ctx,
    files: DeployFiles<S, T>,
    input: DeployInput,
    requirements: WorkloadRequirements,
    limits: SandboxLimits,
) -> Result<PreparedUpload<T>, NamedHostError>
where
    S: AsyncVfsFileSystem + 'static,
    T: AsyncVfsFileSystem + 'static,
{
    let target = format!("/.ewe-workload-{}.tar.gz", SandboxId::generate(ctx));
    let stage = Staging {
        filesystem: files.staging,
        path: Some(target.clone()),
    };
    let chunk_size = limits.chunk_bytes.max(1);
    background(move || {
        let source = SyncFs::from_arc(files.source);
        let storage = SyncFs::from_arc(Arc::clone(&stage.filesystem));
        if let (DeployInput::Guest { kernel, .. }, WorkloadKind::Guest { target }) =
            (&input, requirements.kind)
        {
            if archive::guest_arch(&source, kernel)? != target.arch {
                return Err(archive::invalid(
                    "the built kernel does not match the confirmed target",
                ));
            }
        }
        let (manifest, descriptor) = archive::package(
            &source,
            &storage,
            &input,
            &target,
            requirements.kind,
            &limits,
        )?;
        let begin = WorkloadBegin {
            requirements,
            length: descriptor.length,
            sha256: descriptor.sha256,
            manifest,
        };
        Ok(PreparedUpload {
            stage,
            begin,
            chunk_size,
        })
    })
    .await
}

async fn workload_kind<F: AsyncVfsFileSystem + 'static>(
    source: Arc<F>,
    input: &DeployInput,
    builds_guest: bool,
    target_arch: crate::shared::spec::GuestArch,
    limits: &SandboxLimits,
    probe: &crate::shared::rpc::messages::ProbeResponse,
) -> Result<WorkloadKind, NamedHostError> {
    let kind = match input {
        DeployInput::Guest { kernel, .. } => {
            let arch = if builds_guest {
                target_arch
            } else {
                let kernel = kernel.clone();
                background(move || archive::guest_arch(&SyncFs::from_arc(source), &kernel)).await?
            };
            let target = GuestBundleTarget {
                driver: DriverId::Firecracker,
                arch,
            };
            target.confirm(probe)?;
            WorkloadKind::Guest { target }
        }
        DeployInput::ProjectOrArchive(path) => {
            let path = path.clone();
            let settings = limits.clone();
            let arch = background(move || {
                archive::program_arch(&SyncFs::from_arc(source), &path, &settings)
            })
            .await?
            .unwrap_or(target_arch);
            if arch != target_arch {
                return Err(io_failure(
                    "the program archive does not match the target architecture",
                ));
            }
            WorkloadKind::Program { arch }
        }
    };
    Ok(kind)
}

async fn program_runtime<S: AsyncVfsFileSystem + 'static>(
    source: &Arc<S>,
    input: &DeployInput,
    limits: &SandboxLimits,
    cloudflare: bool,
) -> Result<Option<crate::shared::guest_deploy::ProgramRuntimeRequirements>, NamedHostError> {
    if let DeployInput::ProjectOrArchive(path) = input {
        if cloudflare {
            let source = Arc::clone(source);
            let path = path.clone();
            let limits = limits.clone();
            return background(move || {
                archive::program_runtime(&SyncFs::from_arc(source), &path, &limits)
            })
            .await
            .map(Some);
        }
    }
    Ok(None)
}

/// Deploy a workload through a saved, authenticated sandbox host connection.
///
/// Paths are relative to the selected source filesystem. The operation checks the remote
/// requirements before it packages or sends the upload. The staging filesystem must be private.
///
/// # Errors
/// Returns a routing, compatibility, input, upload, or activation error.
pub async fn deploy<S, T>(
    ctx: &Ctx,
    client: &NamedHostClient,
    files: DeployFiles<S, T>,
    request: DeployRequest,
    limits: SandboxLimits,
    progress: Arc<dyn Fn(DeployProgress) + Send + Sync>,
) -> Result<WorkloadResult, NamedHostError>
where
    S: AsyncVfsFileSystem + 'static,
    T: AsyncVfsFileSystem + 'static,
{
    let route = client
        .workload_route(request.host.as_ref(), &request.name)
        .await?;
    let target_arch = route
        .session
        .probe
        .guest_arch
        .ok_or_else(|| io_failure("the target did not report a guest architecture"))?;
    let (input, build) = match request.input {
        DeployInput::ProjectOrArchive(path) => {
            let source = Arc::clone(&files.source);
            background(move || archive::project_guest(&SyncFs::from_arc(source), path, target_arch))
                .await?
        }
        input @ DeployInput::Guest { .. } => (input, None),
    };
    let kind = workload_kind(
        Arc::clone(&files.source),
        &input,
        build.is_some(),
        target_arch,
        &limits,
        &route.session.probe,
    )
    .await?;
    let cloudflare = route
        .session
        .probe
        .reports
        .iter()
        .any(|report| report.driver == DriverId::CloudflareContainer);
    let runtime = program_runtime(&files.source, &input, &limits, cloudflare).await?;
    let mut requirements = WorkloadRequirements {
        name: request.name.clone(),
        kind,
        firecracker_launch: request.firecracker_launch,
        expected_id: route.saved.as_ref().map(|saved| saved.id.clone()),
        runtime,
    };
    let preflight = route
        .session
        .provider
        .workload_preflight(requirements.clone())
        .await?;
    if preflight.guest_arch != target_arch
        || route.saved.as_ref().is_some_and(|saved| {
            preflight.existing_id.as_ref() != Some(&saved.id) && !preflight.replaces_expected
        })
    {
        return Err(io_failure(
            "the selected workload changed after registration",
        ));
    }
    if cloudflare {
        requirements.expected_id = preflight.existing_id;
    }
    progress(DeployProgress::Accepted);
    if let Some(project) = build {
        let builder = ctx.get::<GuestBuild>().ok_or_else(|| {
            io_failure(
                "this client has no compatible guest builder. Supply a prebuilt disk and kernel",
            )
        })?;
        (builder.run)(project, target_arch).await?;
    }
    let prepared = prepare_upload(ctx, files, input, requirements, limits.clone()).await?;
    progress(DeployProgress::Packaged {
        bytes: prepared.metadata().length,
    });
    let uploaded = match client.reconnect_workload(&route).await {
        Ok(session) => {
            send_and_activate(ctx, &prepared, &session.provider, &limits, progress).await
        }
        Err(error) => Err(error),
    };
    let cleanup = prepared.close().await;
    let result = uploaded.inspect_err(|_| {
        if let Err(cleanup) = &cleanup {
            tracing::warn!(%cleanup, "cannot remove the failed workload archive");
        }
    })?;
    client
        .save_workload_route(route, request.name, result.id.clone())
        .await?;
    cleanup?;
    Ok(result)
}

async fn send_and_activate<F: AsyncVfsFileSystem + 'static>(
    ctx: &Ctx,
    prepared: &PreparedUpload<F>,
    provider: &Arc<dyn crate::shared::control::SandboxProvider>,
    limits: &SandboxLimits,
    progress: Arc<dyn Fn(DeployProgress) + Send + Sync>,
) -> Result<WorkloadResult, NamedHostError> {
    let clock = ctx.clock();
    let deadline = limits.create_timeout().map(|timeout| clock.now() + timeout);
    let read_failure = Arc::new(Mutex::new(None));
    let capture = Arc::clone(&read_failure);
    let frames = prepared.frames(Arc::clone(&progress)).await?;
    let stream = frames.scan((), move |(), frame| {
        let message = match frame {
            Ok(frame) => Some(frame),
            Err(error) => {
                if let Ok(mut slot) = capture.lock() {
                    *slot = Some(error);
                }
                None
            }
        };
        std::future::ready(message)
    });
    let result = provider
        .workload_stage(Box::pin(stream), limits.create_timeout())
        .await;
    if let Some(error) = read_failure.lock().map_err(io_failure)?.take() {
        return Err(error);
    }
    let receipt = result?;
    let timeout = deadline
        .map(|due| {
            due.checked_duration_since(clock.now())
                .filter(|remaining| !remaining.is_zero())
                .ok_or_else(|| activation_timeout("total workload deadline"))
        })
        .transpose()?;
    let events = provider.workload_activate(receipt, timeout).await?;
    finish_activation(ctx, events, deadline, limits, progress).await
}

async fn finish_activation(
    ctx: &Ctx,
    mut events: crate::shared::guest_deploy::WorkloadActivationStream,
    total: Option<foundation_compact::Instant>,
    limits: &SandboxLimits,
    progress: Arc<dyn Fn(DeployProgress) + Send + Sync>,
) -> Result<WorkloadResult, NamedHostError> {
    use crate::shared::driver::{CreateArtifactStage, CreateProgress};
    use crate::shared::guest_deploy::WorkloadActivationEvent;
    use futures::future::{Either, select};

    let clock = ctx.clock();
    let mut download = None;
    loop {
        let silence = clock.now() + limits.create_silence_timeout;
        let mut deadline = (silence, "workload activation stream");
        if let Some((_, _, due)) = download {
            if due <= deadline.0 {
                deadline = (due, "workload artifact download stalled");
            }
        }
        if let Some(total) = total {
            if total <= deadline.0 {
                deadline = (total, "total workload deadline");
            }
        }
        if clock.now() >= deadline.0 {
            return Err(activation_timeout(deadline.1));
        }
        let next = select(
            events.next(),
            Box::pin(crate::shared::control::wait_until(deadline.0, ctx)),
        )
        .await;
        let event = match next {
            Either::Left((event, _)) => event
                .ok_or_else(|| foundation_errstacks::ErrorTrace::new(SandboxError::StreamLost))??,
            Either::Right((elapsed, _)) => {
                elapsed?;
                return Err(activation_timeout(deadline.1));
            }
        };
        match event {
            WorkloadActivationEvent::Ready(result) => return Ok(result),
            WorkloadActivationEvent::Progress(step) => {
                match step {
                    CreateProgress::Artifact {
                        artifact,
                        stage: CreateArtifactStage::Fetching | CreateArtifactStage::Downloading,
                        done,
                        ..
                    } => {
                        if download
                            .is_none_or(|(file, previous, _)| artifact != file || done > previous)
                        {
                            download =
                                Some((artifact, done, clock.now() + limits.create_idle_timeout));
                        }
                    }
                    CreateProgress::Heartbeat { .. } => {}
                    _ => download = None,
                }
                progress(DeployProgress::Activating(step));
            }
        }
    }
}

fn activation_timeout(stage: &str) -> NamedHostError {
    foundation_errstacks::ErrorTrace::new(SandboxError::BootTimeout {
        stage: stage.to_string(),
        log_tail: Vec::new(),
    })
    .into()
}
