//! Package client files and deploy them through the authenticated control plane.

mod archive;
mod preset;
mod vfs;
#[cfg(feature = "deploy-cloudflare-cli")]
mod worker;
#[cfg(feature = "deploy-cloudflare-cli")]
pub use worker::recover_worker_task;
#[cfg(feature = "deploy-cloudflare-cli")]
pub use worker::{cleanup_worker, stop_workload, WorkerLocalDeployment};

#[cfg(feature = "deploy-cloudflare")]
pub use crate::project_deploy::CloudflarePresetDeployment;
pub use preset::target_for_driver as preset_target_for_driver;

#[cfg(feature = "deploy-cloudflare-cli")]
pub(crate) use archive::source_path as virtual_path;

use std::collections::BTreeSet;
use std::path::PathBuf;

/// Local-only deployment options for a published Cloudflare Worker workload.
///
/// The client applies these options directly against Cloudflare and never sends them to the control plane.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WorkerDeployOptions {
    /// Declared Worker secret names to read from the local secret store.
    pub secrets: Vec<String>,
    /// Protect the published Worker script with a Cloudflare Access application.
    pub with_cf_access: bool,
    /// Additional exact email addresses allowed by the workload Access policy.
    pub allow_emails: Vec<String>,
}

impl WorkerDeployOptions {
    /// Return `true` when no local Worker secret or Access option is set.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.secrets.is_empty() && !self.with_cf_access && self.allow_emails.is_empty()
    }

    /// Validate, normalize, and deduplicate local Worker options before any network call.
    ///
    /// # Errors
    /// Rejects invalid secret names, provider management tokens, invalid emails, or emails without Access.
    pub fn normalized(&self) -> Result<Self, crate::shared::error::SandboxError> {
        let mut secrets = BTreeSet::new();
        for name in &self.secrets {
            validate_worker_secret_name(name)?;
            secrets.insert(name.clone());
        }
        if !self.with_cf_access && !self.allow_emails.is_empty() {
            return Err(crate::shared::error::SandboxError::InvalidSpec {
                field: "allow_emails".into(),
                reason: "--allow-email requires --with-cf-access".into(),
            });
        }
        let mut allow_emails = BTreeSet::new();
        for raw in &self.allow_emails {
            let email = raw.trim().to_ascii_lowercase();
            if !crate::shared::personal_host::valid_email(&email) {
                return Err(crate::shared::error::SandboxError::InvalidSpec {
                    field: "allow_emails".into(),
                    reason: format!("invalid Cloudflare Access email address: {raw}"),
                });
            }
            allow_emails.insert(email);
        }
        Ok(Self {
            secrets: secrets.into_iter().collect(),
            with_cf_access: self.with_cf_access,
            allow_emails: allow_emails.into_iter().collect(),
        })
    }
}

pub(crate) fn validate_worker_secret_name(
    name: &str,
) -> Result<(), crate::shared::error::SandboxError> {
    if name.eq_ignore_ascii_case("CLOUDFLARE_API_TOKEN") {
        return Err(crate::shared::error::SandboxError::InvalidSpec {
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
        return Err(crate::shared::error::SandboxError::InvalidSpec {
            field: "secrets".into(),
            reason: format!("invalid Worker secret name: {name}"),
        });
    }
    Ok(())
}

/// Input files selected by the client.
#[derive(Clone, Debug)]
pub enum DeployInput {
    /// A project directory or a gzip-compressed program archive.
    ProjectOrArchive(PathBuf),
    /// A service manifest and an exact preset or release base.
    Preset {
        /// Directory containing the preset service manifest.
        project: PathBuf,
        /// The CLI alias or exact versioned recipe base.
        selector: String,
    },
    /// An ext4 disk, a Linux kernel, and an optional explicit recipe path.
    Guest {
        /// The client path of the ext4 disk.
        disk: PathBuf,
        /// The client path of the kernel.
        kernel: PathBuf,
        /// The client path of the Sandboxfile.
        recipe: Option<PathBuf>,
    },
    /// A directory or archive payload for a native Linux `systemd` service.
    Systemd {
        /// The client path of the directory or `.tar.gz` archive.
        source: PathBuf,
        /// The service unit specification.
        spec: crate::shared::guest_deploy::SystemdServiceSpec,
    },
}

impl DeployInput {
    /// Validate a `systemd` service specification and build a deployment input.
    ///
    /// # Errors
    /// Rejects invalid service names, unsafe paths, or newline-bearing directives.
    pub fn systemd(
        source: PathBuf,
        spec: crate::shared::guest_deploy::SystemdServiceSpec,
    ) -> crate::shared::error::SandboxResult<Self> {
        spec.validate()?;
        Ok(Self::Systemd { source, spec })
    }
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
    /// Local-only Worker secret and Cloudflare Access options.
    pub worker_options: WorkerDeployOptions,
}

use std::sync::{Arc, Mutex};

use foundation_context::Ctx;
use foundation_nativeapis::shared::vfs::{AsyncVfsFile, AsyncVfsFileSystem, OpenMode, SyncFs};
use futures::StreamExt as _;

use crate::host_client::{HostEndpoint, NamedHostClient, NamedHostError};
use crate::shared::error::SandboxError;
use crate::shared::guest_deploy::{
    GuestBundleTarget, WorkloadBegin, WorkloadKind, WorkloadRequirements, WorkloadResult,
    WorkloadUpload,
};
use crate::shared::ids::{DriverId, SandboxId};
use crate::shared::limits::SandboxLimits;

/// Delivery status on the calling client.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DeployProgress {
    /// The host accepted this exact preset release.
    PresetSelected { base: String },
    /// The target has accepted the requirements.
    Accepted,
    /// The archive is ready to send.
    Packaged { bytes: u64 },
    /// The number of compressed bytes yielded to the transport.
    Sending { bytes: u64, total: u64 },
    /// The personal plane saves this receipt before publication starts.
    WorkerReserved { receipt: SandboxId },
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

/// Prepared modules and the matching bounded upload stream.
pub struct PreparedWorkerUpload {
    /// Verified source and module identity.
    pub manifest: crate::shared::worker_workload::WorkerWorkload,
    /// Length and digest of the concatenated module stream.
    pub archive: crate::shared::guest_deploy::WorkloadMember,
    /// Module bytes in manifest order.
    pub bytes: crate::shared::BoxByteStream,
    /// The verified modules and their private staging directory.
    #[cfg(feature = "deployment-project-task")]
    pub modules: crate::project_deploy::workload_build::PreparedWorkloadModules,
}

#[cfg(feature = "deploy-cloudflare-cli")]
type BuildWorker = dyn Fn(
        Ctx,
        PathBuf,
        crate::shared::worker_workload::WorkerPublicationTarget,
    ) -> crate::shared::BoxFuture<'static, Result<PreparedWorkerUpload, NamedHostError>>
    + Send
    + Sync;

/// Native client capability for building a Worker from a private source snapshot.
#[cfg(feature = "deploy-cloudflare-cli")]
pub struct WorkerBuild {
    run: Box<BuildWorker>,
}

#[cfg(feature = "deploy-cloudflare-cli")]
impl WorkerBuild {
    /// Supply a locked Worker builder to the native deployment client.
    pub fn new(
        run: impl Fn(
                Ctx,
                PathBuf,
                crate::shared::worker_workload::WorkerPublicationTarget,
            )
                -> crate::shared::BoxFuture<'static, Result<PreparedWorkerUpload, NamedHostError>>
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
            (&input, &requirements.kind)
        {
            if archive::guest_arch(&source, kernel)? != target.arch {
                return Err(archive::invalid(
                    "the built kernel does not match the confirmed target",
                ));
            }
        }
        let (manifest, descriptor) =
            archive::package(&source, &storage, &input, &target, &requirements, &limits)?;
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
        DeployInput::Preset { .. } => WorkloadKind::Program { arch: target_arch },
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
        DeployInput::Systemd { spec, .. } => WorkloadKind::Systemd(spec.clone()),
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
    mut request: DeployRequest,
    limits: SandboxLimits,
    progress: Arc<dyn Fn(DeployProgress) + Send + Sync>,
) -> Result<WorkloadResult, NamedHostError>
where
    S: AsyncVfsFileSystem + 'static,
    T: AsyncVfsFileSystem + 'static,
{
    if let DeployInput::ProjectOrArchive(path) = &request.input {
        let source = Arc::clone(&files.source);
        let project = path.clone();
        if let Some(selector) =
            background(move || archive::preset_base(&SyncFs::from_arc(source), &project)).await?
        {
            request.input = DeployInput::Preset {
                project: path.clone(),
                selector,
            };
        }
    }
    if let DeployInput::ProjectOrArchive(path) = &request.input {
        let source = Arc::clone(&files.source);
        let path = path.clone();
        let recipe = path.clone();
        if let Some(tool) =
            background(move || archive::worker_tool(&SyncFs::from_arc(source), &recipe)).await?
        {
            #[cfg(feature = "deploy-cloudflare-cli")]
            {
                let route = client
                    .worker_workload_route(request.host.as_ref(), &request.name)
                    .await?;
                return worker::deploy_worker(
                    ctx,
                    client,
                    &route,
                    &request,
                    (path, tool),
                    &limits,
                    progress,
                )
                .await;
            }
            #[cfg(not(feature = "deploy-cloudflare-cli"))]
            {
                let _ = (path, tool);
                return Err(io_failure(
                    "this operator has no local Worker deployment path",
                ));
            }
        }
    }
    if matches!(request.input, DeployInput::Systemd { .. }) {
        let route = client
            .workload_route(request.host.as_ref(), &request.name)
            .await?;
        return deploy_systemd(ctx, client, route, files, request, limits, progress).await;
    }
    let route = client
        .workload_route(request.host.as_ref(), &request.name)
        .await?;
    deploy_program_or_guest(ctx, client, route, files, request, limits, progress).await
}

async fn deploy_systemd<S, T>(
    ctx: &Ctx,
    client: &NamedHostClient,
    route: crate::host_client::WorkloadRoute,
    files: DeployFiles<S, T>,
    request: DeployRequest,
    limits: SandboxLimits,
    progress: Arc<dyn Fn(DeployProgress) + Send + Sync>,
) -> Result<WorkloadResult, NamedHostError>
where
    S: AsyncVfsFileSystem + 'static,
    T: AsyncVfsFileSystem + 'static,
{
    let DeployInput::Systemd { ref spec, .. } = request.input else {
        return Err(io_failure("expected a systemd service deployment input"));
    };
    spec.validate()?;
    let requirements = WorkloadRequirements {
        name: request.name.clone(),
        kind: WorkloadKind::Systemd(spec.clone()),
        firecracker_launch: crate::shared::spec::FirecrackerLaunch::HostDefault,
        expected_id: route.saved.as_ref().map(|saved| saved.id.clone()),
        runtime: None,
        preset: None,
    };
    let _preflight = route
        .session
        .provider
        .workload_preflight(requirements.clone())
        .await?;
    progress(DeployProgress::Accepted);
    let prepared = prepare_upload(ctx, files, request.input, requirements, limits.clone()).await?;
    progress(DeployProgress::Packaged {
        bytes: prepared.metadata().length,
    });
    let uploaded = match client.reconnect_workload(&route).await {
        Ok(session) => {
            async {
                let frames = prepared.frames(Arc::clone(&progress)).await?;
                send_and_activate(ctx, frames, &session.provider, &limits, progress).await
            }
            .await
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
        .save_workload_route(&route, request.name, result.id.clone())
        .await?;
    cleanup?;
    Ok(result)
}

#[cfg(feature = "deploy-cloudflare")]
fn deploy_cloudflare_preset(
    _ctx: &Ctx,
    _request: &DeployRequest,
    selected: &preset::CloudflarePresetSelection,
    _limits: &SandboxLimits,
    _progress: Arc<dyn Fn(DeployProgress) + Send + Sync>,
) -> Result<WorkloadResult, NamedHostError> {
    let deployment = CloudflarePresetDeployment::for_entry(&selected.entry)?;
    let _ = deployment.container_image(selected.target)?;
    Err(io_failure(format!(
        "a Cloudflare preset deploys through the registered project task: tasks deploy <name> --preset {} --preset-modules <archive>",
        selected.entry.base
    )))
}

#[cfg(not(feature = "deploy-cloudflare"))]
fn deploy_cloudflare_preset(
    _ctx: &Ctx,
    _request: &DeployRequest,
    _selected: &preset::CloudflarePresetSelection,
    _limits: &SandboxLimits,
    _progress: Arc<dyn Fn(DeployProgress) + Send + Sync>,
) -> Result<WorkloadResult, NamedHostError> {
    Err(io_failure(
        "this operator has no Cloudflare deployment path",
    ))
}

fn workload_capabilities_for_stage<'a>(
    initial: &crate::shared::rpc::messages::ProbeResponse,
    fresh: &'a crate::shared::rpc::messages::ProbeResponse,
) -> Result<Option<&'a crate::shared::workload_capabilities::WorkloadCapabilities>, NamedHostError>
{
    if initial.workload_capabilities.is_some() && fresh.workload_capabilities.is_none() {
        return Err(NamedHostError::Sandbox(
            SandboxError::UnsupportedCapability {
                capability: "the advertised named workload formats changed".into(),
            },
        ));
    }
    Ok(fresh.workload_capabilities.as_ref())
}

#[expect(
    clippy::too_many_lines,
    reason = "the unit keeps selection, preflight and activation in one audited flow"
)]
async fn deploy_program_or_guest<S, T>(
    ctx: &Ctx,
    client: &NamedHostClient,
    route: crate::host_client::WorkloadRoute,
    files: DeployFiles<S, T>,
    request: DeployRequest,
    limits: SandboxLimits,
    progress: Arc<dyn Fn(DeployProgress) + Send + Sync>,
) -> Result<WorkloadResult, NamedHostError>
where
    S: AsyncVfsFileSystem + 'static,
    T: AsyncVfsFileSystem + 'static,
{
    let target_arch = route
        .session
        .probe
        .guest_arch
        .ok_or_else(|| io_failure("the target did not report a guest architecture"))?;
    if !request.worker_options.is_empty() {
        return Err(io_failure(
            "Worker secret and Cloudflare Access options apply only to Cloudflare Worker workloads",
        ));
    }
    let preset = if let DeployInput::Preset { project, selector } = &request.input {
        match preset::resolve(ctx, &files.source, project, selector, &route.session.probe).await? {
            preset::PresetSelection::Native(preset) => Some(*preset),
            preset::PresetSelection::Cloudflare(selected) => {
                return deploy_cloudflare_preset(ctx, &request, &selected, &limits, progress);
            }
        }
    } else {
        None
    };
    let cloudflare = route
        .endpoint
        .as_ref()
        .and_then(HostEndpoint::personal_plane)
        .is_some()
        || route
            .session
            .probe
            .reports
            .iter()
            .any(|report| report.driver == DriverId::CloudflareContainer);
    let advertised_program = route
        .session
        .probe
        .workload_capabilities
        .as_ref()
        .filter(|_| cloudflare)
        .map(|capabilities| capabilities.program(target_arch))
        .transpose()?;
    let (input, build) = match request.input {
        DeployInput::ProjectOrArchive(path) => {
            let source = Arc::clone(&files.source);
            background(move || archive::project_guest(&SyncFs::from_arc(source), path, target_arch))
                .await?
        }
        input @ (DeployInput::Guest { .. }
        | DeployInput::Preset { .. }
        | DeployInput::Systemd { .. }) => (input, None),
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
    let runtime = program_runtime(&files.source, &input, &limits, cloudflare).await?;
    if let Some(advertised) = advertised_program {
        advertised.confirm(runtime.as_ref())?;
    }
    let mut requirements = WorkloadRequirements {
        name: request.name.clone(),
        kind,
        firecracker_launch: request.firecracker_launch,
        expected_id: route.saved.as_ref().map(|saved| saved.id.clone()),
        runtime,
        preset,
    };
    let preflight = route
        .session
        .provider
        .workload_preflight(requirements.clone())
        .await?;
    if preflight.guest_arch != Some(target_arch)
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
    if let Some(preset) = &requirements.preset {
        progress(DeployProgress::PresetSelected {
            base: preset.entry.base.clone(),
        });
    }
    progress(DeployProgress::Accepted);
    #[cfg(feature = "deploy-cloudflare-cli")]
    crate::native::task_history::record_step(
        ctx,
        crate::shared::task_history::TaskStep::Build,
        requirements
            .expected_id
            .clone()
            .map(|id| crate::shared::task_history::TaskEvidence::Previous { id }),
    )
    .await?;
    if let Some(project) = build {
        let builder = ctx.get::<GuestBuild>().ok_or_else(|| {
            io_failure(
                "this client has no compatible guest builder. Supply a prebuilt disk and kernel",
            )
        })?;
        (builder.run)(project, target_arch).await?;
    }
    let prepared = prepare_upload(ctx, files, input, requirements, limits.clone()).await?;
    #[cfg(feature = "deploy-cloudflare-cli")]
    crate::native::task_history::record_step(
        ctx,
        crate::shared::task_history::TaskStep::Stage,
        Some(crate::shared::task_history::TaskEvidence::Archive {
            length: prepared.metadata().length,
            sha256: prepared.metadata().sha256.clone(),
        }),
    )
    .await?;
    progress(DeployProgress::Packaged {
        bytes: prepared.metadata().length,
    });
    let uploaded = match client.reconnect_workload(&route).await {
        Ok(session) => {
            async {
                if cloudflare {
                    if session.probe.guest_arch != Some(target_arch) {
                        return Err(io_failure(
                            "the target guest architecture changed before upload",
                        ));
                    }
                    if let Some(capabilities) =
                        workload_capabilities_for_stage(&route.session.probe, &session.probe)?
                    {
                        capabilities
                            .program(target_arch)?
                            .confirm(prepared.metadata().requirements.runtime.as_ref())?;
                    }
                }
                let frames = prepared.frames(Arc::clone(&progress)).await?;
                send_and_activate(ctx, frames, &session.provider, &limits, progress).await
            }
            .await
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
        .save_workload_route(&route, request.name, result.id.clone())
        .await?;
    cleanup?;
    Ok(result)
}

async fn send_and_activate(
    ctx: &Ctx,
    frames: impl futures::Stream<Item = Result<WorkloadUpload, NamedHostError>> + Send + 'static,
    provider: &Arc<dyn crate::shared::control::SandboxProvider>,
    limits: &SandboxLimits,
    progress: Arc<dyn Fn(DeployProgress) + Send + Sync>,
) -> Result<WorkloadResult, NamedHostError> {
    let deadline = limits
        .create_timeout()
        .map(|timeout| ctx.clock().now() + timeout);
    let receipt = stage_upload(frames, provider, limits.create_timeout()).await?;
    #[cfg(feature = "deploy-cloudflare-cli")]
    crate::native::task_history::record_step(
        ctx,
        crate::shared::task_history::TaskStep::Select,
        Some(match receipt.id.parse() {
            Ok(id) => crate::shared::task_history::TaskEvidence::Receipt { receipt: id },
            Err(_) => crate::shared::task_history::TaskEvidence::NativeReceipt {
                receipt: receipt.id.clone(),
            },
        }),
    )
    .await?;
    let timeout = workload_time_remaining(ctx, deadline)?;
    let events = provider.workload_activate(receipt, timeout).await?;
    let result = finish_activation(ctx, events, deadline, limits, progress).await?;
    #[cfg(feature = "deploy-cloudflare-cli")]
    crate::native::task_history::record_outcome(
        ctx,
        crate::shared::task_history::TaskStep::Select,
        crate::shared::task_history::TaskState::Running,
        Some(crate::shared::task_history::TaskEvidence::Selected {
            id: result.id.clone(),
            address: None,
        }),
        None,
    )
    .await?;
    Ok(result)
}

async fn stage_upload(
    frames: impl futures::Stream<Item = Result<WorkloadUpload, NamedHostError>> + Send + 'static,
    provider: &Arc<dyn crate::shared::control::SandboxProvider>,
    timeout: Option<std::time::Duration>,
) -> Result<crate::shared::guest_deploy::WorkloadReceipt, NamedHostError> {
    let read_failure = Arc::new(Mutex::new(None));
    let capture = Arc::clone(&read_failure);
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
    let result = provider.workload_stage(Box::pin(stream), timeout).await;
    if let Some(error) = read_failure.lock().map_err(io_failure)?.take() {
        return Err(error);
    }
    result.map_err(Into::into)
}

fn workload_time_remaining(
    ctx: &Ctx,
    deadline: Option<foundation_compact::Instant>,
) -> Result<Option<std::time::Duration>, NamedHostError> {
    deadline
        .map(|due| {
            due.checked_duration_since(ctx.clock().now())
                .filter(|remaining| !remaining.is_zero())
                .ok_or_else(|| activation_timeout("total workload deadline"))
        })
        .transpose()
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
    use futures::future::{select, Either};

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
