//! Activate a verified workload through the selected host provider.

use std::collections::BTreeMap;
use std::net::{SocketAddrV4, TcpListener};
use std::path::Path;
use std::sync::{Arc, Mutex};

use flate2::read::GzDecoder;
use foundation_context::Ctx;
use foundation_nativeapis::native::vfs::NativeFs;
use foundation_nativeapis::shared::vfs::{AsyncVfsFile as _, AsyncVfsFileSystem, OpenMode};

use crate::shared::command::Command;
use crate::shared::container::{PortRequest, PortResponse};
use crate::shared::control::{SandboxHandle, SandboxProvider, SandboxState};
use crate::shared::driver::CreateProgress;
use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::guest_deploy::{
    WorkloadBegin, WorkloadKind, WorkloadPreflight, WorkloadRequirements, WorkloadResult,
};
use crate::shared::handles::ExecHandle;
use crate::shared::ids::SandboxId;
use crate::shared::limits::{ArtifactLimits, SandboxLimits};
use crate::shared::rpc::messages::ProbeResponse;
use crate::shared::sandboxfile::BaseRef;
use crate::shared::spec::{GuestArch, KernelSource, RootFs, SandboxSpec};

use super::input::{
    self, GuestInput, ProgramInput, VerifiedInput, VerifiedWorkload, WorkloadStager,
};
use super::pending::ActivationBudget;
use super::selection::{Generation, Selections};
use super::verify::VfsReader;
use super::{invalid, io, relay, stage_workload, DecodedUpload, StagedWorkload};

const WORKLOAD_FIRECRACKER_LAUNCH: &str = "ewe.workload.firecracker-launch";
const WORKLOAD_SHA: &str = "ewe.workload.sha256";

type Progress = futures::channel::mpsc::Sender<CreateProgress>;

/// The rooted filesystem and artifact limits supplied by the native server.
#[derive(Clone)]
pub struct NativeWorkloads {
    services: Arc<Mutex<BTreeMap<SandboxId, ServiceRoute>>>,
    reservations: Arc<relay::PortReservations>,
    programs: Arc<futures::lock::Mutex<BTreeMap<SandboxId, ActiveProgram>>>,
    guest_programs: Arc<Mutex<BTreeMap<SandboxId, ExecHandle>>>,
    fs: Arc<NativeFs>,
    stager: Option<Arc<WorkloadStager>>,
    limits: ArtifactLimits,
}

struct ServiceRoute {
    guest_port: u16,
    address: SocketAddrV4,
    listener: Option<Arc<TcpListener>>,
    startup: Option<(
        crate::shared::ids::SlaveName,
        crate::shared::preset_startup::PresetStartup,
    )>,
}

impl NativeWorkloads {
    /// Use an existing filesystem root for deployment storage.
    ///
    /// # Errors
    /// Returns an error if the native root cannot be opened.
    pub fn open(root: &Path, limits: ArtifactLimits) -> SandboxResult<Self> {
        let fs = NativeFs::new(root).map_err(|error| io("open workload storage", &error))?;
        Ok(Self::new(fs, limits))
    }

    /// Use the host's scoped filesystem for workload staging.
    #[must_use]
    pub fn new(fs: NativeFs, limits: ArtifactLimits) -> Self {
        Self {
            programs: Arc::default(),
            guest_programs: Arc::new(Mutex::new(BTreeMap::new())),
            services: Arc::new(Mutex::new(BTreeMap::new())),
            reservations: Arc::new(relay::PortReservations::default()),
            fs: Arc::new(fs),
            stager: None,
            limits,
        }
    }

    /// Stage uploads in a caller-supplied filesystem.
    ///
    /// Programs stream from this filesystem. A guest needs native paths when the driver starts.
    #[must_use]
    pub fn with_staging<F: AsyncVfsFileSystem + 'static>(mut self, fs: Arc<F>) -> Self {
        self.stager = Some(input::with_injected_staging(fs));
        self
    }

    pub(crate) fn cache_root(&self) -> &Path {
        self.fs.root()
    }

    fn verify_cache(&self, ctx: &Ctx) -> SandboxResult<()> {
        let pair = crate::native::storage::NativeDeploymentStore::from_ctx(ctx)?;
        if self.cache_root() != pair.cache_files().root() {
            return Err(SandboxError::Unauthorized.into());
        }
        Ok(())
    }

    pub(crate) fn attach_reservations(&self, ctx: &Ctx) {
        drop(ctx.insert(Arc::clone(&self.reservations)));
    }

    /// Register a workload service route for a test.
    ///
    /// The route points at a caller-supplied loopback service, so a test can
    /// exercise the relay without a microVM. Not part of the stable API.
    #[cfg(feature = "testing")]
    #[doc(hidden)]
    pub fn insert_test_service(&self, id: SandboxId, address: SocketAddrV4) -> SandboxResult<()> {
        self.services
            .lock()
            .map_err(|error| io("insert a test workload route", &error))?
            .insert(
                id,
                ServiceRoute {
                    guest_port: address.port(),
                    address,
                    listener: None,
                    startup: None,
                },
            );
        Ok(())
    }

    pub(crate) fn forget(&self, id: &SandboxId) {
        if let Ok(mut services) = self.services.lock() {
            services.remove(id);
        }
        if let Ok(mut programs) = self.guest_programs.lock() {
            programs.remove(id);
        }
    }

    /// Restore the selected verified guest according to the host lifecycle policy.
    /// # Errors
    /// Returns an error if a selected generation cannot be read or restored.
    pub async fn restore(
        &self,
        ctx: &Ctx,
        manager: &crate::shared::control::SandboxManager,
        limits: &SandboxLimits,
    ) -> SandboxResult<()> {
        self.verify_cache(ctx)?;
        self.attach_reservations(ctx);
        if manager.workload_recovery_policy() != crate::shared::control::DropPolicy::Detach {
            return Ok(());
        }
        let registry = selections(ctx).await?;
        for generation in registry.list().await? {
            if !generation.running {
                continue;
            }
            self.restore_generation(ctx, manager, generation, limits)
                .await?;
        }
        Ok(())
    }

    async fn restore_generation(
        &self,
        ctx: &Ctx,
        control: &dyn SandboxProvider,
        generation: Generation,
        limits: &SandboxLimits,
    ) -> SandboxResult<()> {
        let name = generation.begin.requirements.name.clone();
        let stage = self.read_selected_stage(&generation).await?;
        if let Ok(sandbox) = control.get(generation.id.clone()).await {
            if generation.begin.manifest.service_port.is_none() {
                let mut candidate = ReadyCandidate {
                    sandbox,
                    startup: None,
                    published: None,
                    stage,
                    cleanup: true,
                };
                verify_candidate(ctx, &mut candidate, &generation.begin, limits).await?;
                let commit = control.commit_workload_name(
                    name,
                    None,
                    generation.id,
                    Box::pin(std::future::ready(Ok(()))),
                );
                finish_replacement(self, candidate, None, None, commit).await?;
                return Ok(());
            }
            sandbox.stop().await?;
        }
        let target = WorkloadPreflight {
            guest_arch: Some(GuestArch::host()),
            existing_id: Some(generation.id),
            replaces_expected: false,
        };
        activate_guest(
            self,
            ctx,
            control,
            GuestInput::Native(stage),
            generation.begin,
            target,
            limits,
            None,
            ActivationBudget::new(None),
        )
        .await?;
        Ok(())
    }

    async fn read_selected_stage(
        &self,
        generation: &Generation,
    ) -> SandboxResult<StagedWorkload<NativeFs>> {
        let directory = &generation.upload;
        let valid = directory
            .strip_prefix("/upload-")
            .is_some_and(|id| id.parse::<SandboxId>().is_ok());
        if !valid {
            return Err(invalid("the selected guest directory is invalid").into());
        }
        let members = generation
            .begin
            .manifest
            .guest
            .as_ref()
            .ok_or_else(|| invalid("the selected guest has no verified members"))?;
        let stage = StagedWorkload {
            fs: Arc::clone(&self.fs),
            directory: directory.clone(),
            retained: true,
            base: None,
        };
        let (disk, kernel) = stage.guest_files();
        for (path, expected) in [(disk, &members.disk), (kernel, &members.kernel)] {
            check_retained_member(&self.fs, path, expected, self.limits.chunk_bytes).await?;
        }
        Ok(stage)
    }

    /// Check target compatibility before receiving a workload.
    ///
    /// # Errors
    /// Returns an error if the host, driver, or active sandbox is incompatible.
    pub async fn preflight(
        &self,
        ctx: &Ctx,
        control: &dyn SandboxProvider,
        guest_arch: GuestArch,
        requirements: &WorkloadRequirements,
    ) -> SandboxResult<WorkloadPreflight> {
        self.verify_cache(ctx)?;
        workload_firecracker_launch(ctx, requirements)?;
        super::preset::check(ctx, requirements).await?;
        let selection = if matches!(requirements.kind, WorkloadKind::Guest { .. }) {
            selections(ctx).await?.read(&requirements.name).await?
        } else {
            None
        };
        let existing = match control.get_by_name(requirements.name.clone()).await {
            Ok(existing) => Some(existing),
            Err(error) if matches!(error.current_context(), SandboxError::NotFound { .. }) => None,
            Err(error) => return Err(error),
        };
        if let Some(sandbox) = &existing {
            super::preset::allow_existing(requirements, &sandbox.info())?;
        }
        match requirements.kind {
            WorkloadKind::Worker { .. } => return Err(super::worker_publication_unsupported()),
            WorkloadKind::Guest { target } => {
                target.confirm(&ProbeResponse {
                    reports: control.probe().await?,
                    host_identity: None,
                    personal_host: None,
                    guest_arch: Some(guest_arch),
                    workload_capabilities: None,
                })?;
                if existing
                    .as_ref()
                    .is_some_and(|sandbox| sandbox.info().driver != target.driver)
                {
                    return Err(invalid("the saved sandbox uses a different driver").into());
                }
            }
            WorkloadKind::Program { arch } => {
                if arch != guest_arch {
                    return Err(invalid("the program architecture does not match the host").into());
                }
                if let Some(sandbox) = &existing {
                    let info = sandbox.info();
                    if info.state != SandboxState::Ready
                        || !info
                            .slave
                            .as_ref()
                            .is_some_and(|slave| slave.prepared && slave.arch == arch.as_str())
                    {
                        return Err(
                            invalid("the saved sandbox has no compatible ready slave").into()
                        );
                    }
                } else if !control.probe().await?.iter().any(|report| report.usable) {
                    return Err(invalid("the host has no usable sandbox driver").into());
                }
            }
            WorkloadKind::Systemd(ref spec) => {
                spec.validate()?;
                #[cfg(feature = "systemd-deploy")]
                {
                    let _ = super::systemd::SystemdDeployRuntime::from_ctx(ctx)?;
                }
                #[cfg(not(feature = "systemd-deploy"))]
                {
                    return Err(SandboxError::UnsupportedCapability {
                        capability: "native systemd service deployment".to_string(),
                    }
                    .into());
                }
            }
        }
        let live = existing.as_ref().map(|sandbox| sandbox.id().clone());
        let selected =
            selection.filter(|selection| live.as_ref().is_none_or(|id| selection.id == *id));
        let replaces_expected = requirements.expected_id.as_ref().is_some_and(|id| {
            selected
                .as_ref()
                .is_some_and(|current| current.replaces(id))
        });
        let existing_id = live.or_else(|| selected.map(|current| current.id));
        if requirements
            .expected_id
            .as_ref()
            .is_some_and(|id| existing_id.as_ref() != Some(id))
            && !replaces_expected
        {
            return Err(SandboxError::NameConflict {
                name: requirements.name.to_string(),
            }
            .into());
        }
        Ok(WorkloadPreflight {
            guest_arch: Some(guest_arch),
            existing_id,
            replaces_expected,
        })
    }

    /// Receive, verify, and activate a native workload.
    ///
    /// # Errors
    /// Returns the preflight, upload, or activation error.
    pub async fn deploy(
        &self,
        ctx: &Ctx,
        control: &dyn SandboxProvider,
        guest_arch: GuestArch,
        begin: WorkloadBegin,
        input: DecodedUpload<'_>,
        rpc_limits: &SandboxLimits,
    ) -> SandboxResult<WorkloadResult> {
        let stage = self
            .verify_upload(ctx, control, guest_arch, &begin, input, rpc_limits)
            .await?;
        self.activate_verified(
            ctx,
            control,
            guest_arch,
            begin,
            stage,
            rpc_limits,
            None,
            ActivationBudget::new(None),
        )
        .await
    }

    pub(crate) async fn verify_upload(
        &self,
        ctx: &Ctx,
        control: &dyn SandboxProvider,
        guest_arch: GuestArch,
        begin: &WorkloadBegin,
        input: DecodedUpload<'_>,
        rpc_limits: &SandboxLimits,
    ) -> SandboxResult<VerifiedWorkload> {
        let expected = self
            .preflight(ctx, control, guest_arch, &begin.requirements)
            .await?;
        let input = if let Some(stager) = &self.stager {
            stager(ctx, begin, input, rpc_limits, &self.limits).await?
        } else {
            let files = stage_workload(
                ctx,
                Arc::clone(&self.fs),
                begin,
                input,
                rpc_limits,
                &self.limits,
            )
            .await?;
            VerifiedInput::native(files, &begin.requirements.kind)?
        };
        Ok(VerifiedWorkload {
            existing_id: expected.existing_id,
            input,
        })
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "activation keeps the verified input and its progress channel"
    )]
    pub(crate) async fn activate_verified(
        &self,
        ctx: &Ctx,
        control: &dyn SandboxProvider,
        guest_arch: GuestArch,
        begin: WorkloadBegin,
        stage: VerifiedWorkload,
        rpc_limits: &SandboxLimits,
        progress: Option<Progress>,
        budget: ActivationBudget,
    ) -> SandboxResult<WorkloadResult> {
        let target = self
            .preflight(ctx, control, guest_arch, &begin.requirements)
            .await?;
        if stage.existing_id != target.existing_id {
            return Err(SandboxError::NameConflict {
                name: begin.requirements.name.to_string(),
            }
            .into());
        }
        match stage.input {
            VerifiedInput::Guest(stage) => {
                activate_guest(
                    self, ctx, control, stage, begin, target, rpc_limits, progress, budget,
                )
                .await
            }
            VerifiedInput::Program(stage) => {
                activate_program(
                    self, ctx, control, stage, begin, target, rpc_limits, progress, budget,
                )
                .await
            }
            #[cfg(feature = "systemd-deploy")]
            VerifiedInput::Systemd(stage) => {
                activate_systemd(self, ctx, stage, begin).await
            }
        }
    }

    pub(super) async fn is_current_program_receipt(&self, id: &SandboxId, key: &str) -> bool {
        self.programs
            .lock()
            .await
            .get(id)
            .is_some_and(|program| program.receipt_key.as_deref() == Some(key))
    }

    /// Fetch an HTTP response through the workload's previously verified service.
    ///
    /// `cancel` stops the exchange when the caller closes its call. The
    /// exchange socket then closes at once (issue #1838).
    ///
    /// # Errors
    /// Returns an error if no service is published for this sandbox.
    pub async fn fetch(
        &self,
        ctx: &Ctx,
        cancel: &foundation_connectrpc::CancelSignal,
        id: &SandboxId,
        request: PortRequest,
        limits: &SandboxLimits,
    ) -> SandboxResult<PortResponse> {
        let (address, listener, startup) = self
            .services
            .lock()
            .map_err(|error| io("read workload routes", &error))?
            .get(id)
            .map(|route| (route.address, route.listener.clone(), route.startup.clone()))
            .ok_or_else(|| SandboxError::NotFound {
                what: "published workload service".to_string(),
            })?;
        let ingress = if let Some((name, startup)) = startup {
            super::preset::ingress_secret(ctx, &name, &startup).await?
        } else {
            None
        };
        let response = relay::fetch(
            address,
            cancel,
            request,
            limits.max_message_bytes,
            ingress.as_ref(),
            ingress.as_ref().map(|_| limits.rpc_timeout),
        )
        .await;
        drop(listener);
        response
    }

    async fn wait_for_service(
        ctx: &Ctx,
        address: SocketAddrV4,
        limits: &SandboxLimits,
        h2: bool,
    ) -> SandboxResult<()> {
        use crate::shared::control::wait_until;
        use futures::future::{select, Either};

        let clock = ctx.clock();
        let deadline = clock.now() + limits.create_deadline();
        // A readiness probe is not a caller call, so it has no cancel source.
        let cancel = foundation_connectrpc::CancelSignal::new();
        loop {
            let request = PortRequest {
                method: "HEAD".to_string(),
                path: "/".to_string(),
                headers: Vec::new(),
                body: Vec::new(),
            };
            let fetch = relay::fetch(
                address,
                &cancel,
                request,
                limits.max_message_bytes,
                None,
                h2.then_some(limits.rpc_timeout),
            );
            match select(Box::pin(fetch), Box::pin(wait_until(deadline, ctx))).await {
                Either::Left((Ok(_), _)) => return Ok(()),
                Either::Left((Err(_), _)) => {
                    let retry = (clock.now() + limits.start_retry_backoff).min(deadline);
                    wait_until(retry, ctx).await?;
                    if clock.now() >= deadline {
                        break;
                    }
                }
                Either::Right((elapsed, _)) => {
                    elapsed?;
                    break;
                }
            }
        }
        Err(invalid("the published workload service did not answer before its deadline").into())
    }

    fn receipt(
        &self,
        sandbox: &SandboxHandle,
        port: Option<u16>,
        published: Option<relay::PublishedListener>,
        startup: Option<(
            crate::shared::ids::SlaveName,
            crate::shared::preset_startup::PresetStartup,
        )>,
    ) -> SandboxResult<WorkloadResult> {
        let id = sandbox.id().clone();
        let mut services = self
            .services
            .lock()
            .map_err(|error| io("update workload routes", &error))?;
        if let Some((guest_port, published)) = port.zip(published) {
            services.insert(
                id.clone(),
                ServiceRoute {
                    guest_port,
                    address: published.address,
                    listener: published.listener.clone(),
                    startup,
                },
            );
        } else if port.is_none() {
            services.remove(&id);
        } else if let Some(route) = services.get_mut(&id) {
            route.startup = startup;
        }
        let service_address = services.contains_key(&id).then(|| {
            format!(
                "{}?sandbox_id={id}",
                crate::shared::rpc::sandbox::procedure::WORKLOAD_FETCH
            )
        });
        Ok(WorkloadResult {
            id,
            service_address,
        })
    }

    fn check_existing_service(
        &self,
        id: &SandboxId,
        port: Option<u16>,
    ) -> SandboxResult<Option<SocketAddrV4>> {
        let Some(port) = port else { return Ok(None) };
        let services = self
            .services
            .lock()
            .map_err(|error| io("read workload routes", &error))?;
        if let Some(route) = services.get(id).filter(|route| route.guest_port == port) {
            return Ok(Some(route.address));
        }
        Err(invalid("the existing sandbox has no matching workload service route").into())
    }
}

async fn create_workload(
    control: &dyn SandboxProvider,
    spec: SandboxSpec,
    progress: Option<Progress>,
) -> SandboxResult<SandboxHandle> {
    use futures::future::{select, Either};

    let Some(progress) = progress else {
        return control.create(spec).await;
    };
    let created = control
        .create_on_host_with_progress(spec, progress.clone())
        .await?;
    let output = Mutex::new(progress);
    let mut finish = Box::pin(created.stream.finish(move |event| {
        let mut output = output
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Err(error) = output.try_send(event) {
            tracing::debug!(%error, "workload progress receiver is busy or closed");
        }
    }));
    let Some(probe) = created.probe else {
        return finish.await;
    };
    loop {
        if let Some(request) = probe.take() {
            probe.complete(probe.run(request).await);
            continue;
        }
        if let Either::Left((result, _)) = select(finish.as_mut(), probe.requested()).await {
            return result;
        }
    }
}

#[allow(
    clippy::too_many_arguments,
    reason = "activation carries the verified guest and its target"
)]
async fn check_retained_member(
    files: &NativeFs,
    path: String,
    expected: &crate::shared::guest_deploy::WorkloadMember,
    chunk: usize,
) -> SandboxResult<()> {
    use sha2::{Digest as _, Sha256};

    let file = files
        .open_async(path, OpenMode::Read)
        .await
        .map_err(|error| io("open a verified guest member", &error))?;
    if file
        .size_async()
        .await
        .map_err(|error| io("read the verified guest member size", &error))?
        != expected.length
    {
        return Err(invalid("the selected guest member size changed").into());
    }
    let mut digest = Sha256::new();
    let mut offset = 0;
    while offset < expected.length {
        let take = usize::try_from(expected.length - offset)
            .unwrap_or(usize::MAX)
            .min(chunk);
        let bytes = file
            .read_at_async(take, offset)
            .await
            .map_err(|error| io("check a selected guest member", &error))?;
        if bytes.is_empty() {
            return Err(invalid("the selected guest member ended before its reported size").into());
        }
        digest.update(&bytes);
        offset += bytes.len() as u64;
    }
    super::verify::checksum(&expected.sha256, &format!("{:x}", digest.finalize()))
}

pub(crate) async fn remember_selected_stop(
    ctx: &Ctx,
    name: &crate::shared::ids::SlaveName,
    id: &SandboxId,
) -> SandboxResult<()> {
    selections(ctx).await?.stop(name, id).await
}

pub(super) async fn receipt_guest_publication(
    ctx: &Ctx,
    name: &crate::shared::ids::SlaveName,
    id: &SandboxId,
) -> SandboxResult<Option<bool>> {
    let store = crate::native::storage::NativeDeploymentStore::from_ctx(ctx)?;
    let Some(directory) = store
        .state_files()
        .open_owned_directory_async("workload-authority", false, 0o077)
        .await
        .map_err(|error| io("read guest generation storage", &error))?
    else {
        return Ok(None);
    };
    let selected = Selections::new(ctx, directory).read(name).await?;
    Ok(selected.and_then(|generation| {
        if &generation.id == id {
            Some(generation.running)
        } else {
            generation.replaces(id).then_some(false)
        }
    }))
}

async fn selections(ctx: &Ctx) -> SandboxResult<Selections> {
    let store = crate::native::storage::NativeDeploymentStore::from_ctx(ctx)?;
    let files = store.state_files();
    let directory = files
        .open_owned_directory_async("workload-authority", true, 0o077)
        .await
        .map_err(|error| io("open guest generation storage", &error))?
        .ok_or(SandboxError::HostNotConfigured)?;
    Ok(Selections::new(ctx, directory))
}

struct ReadyCandidate {
    sandbox: SandboxHandle,
    startup: Option<ExecHandle>,
    published: Option<relay::PublishedListener>,
    stage: StagedWorkload<NativeFs>,
    cleanup: bool,
}

impl Drop for ReadyCandidate {
    fn drop(&mut self) {
        use foundation_core::valtron::{from_future, send};

        if !self.cleanup {
            return;
        }
        let sandbox = self.sandbox.clone();
        if let Err(error) = send(from_future(async move {
            if let Err(error) = sandbox.stop().await {
                tracing::warn!(%error, "cannot stop an uncommitted workload candidate");
            }
        })) {
            tracing::warn!(%error, "cannot schedule workload candidate cleanup");
        }
    }
}

#[allow(
    clippy::too_many_arguments,
    reason = "activation carries the verified guest and its target"
)]
async fn activate_guest(
    workloads: &NativeWorkloads,
    ctx: &Ctx,
    control: &dyn SandboxProvider,
    stage: GuestInput,
    begin: WorkloadBegin,
    target: WorkloadPreflight,
    limits: &SandboxLimits,
    progress: Option<Progress>,
    budget: ActivationBudget,
) -> SandboxResult<WorkloadResult> {
    let name = begin.requirements.name.clone();
    let selections = selections(ctx).await?;
    let selection = selections.read(&name).await?;
    let old = match control.get_by_name(name.clone()).await {
        Ok(sandbox) => Some(sandbox),
        Err(error) if matches!(error.current_context(), SandboxError::NotFound { .. }) => None,
        Err(error) => return Err(error),
    };
    let old_id = old.as_ref().map(|sandbox| sandbox.id().clone());
    let selected_id = selection.as_ref().map(|current| current.id.clone());
    if old_id.clone().or_else(|| selected_id.clone()) != target.existing_id {
        return Err(SandboxError::NameConflict {
            name: name.to_string(),
        }
        .into());
    }
    if let Some(old) = &old {
        let info = old.info();
        let sha = info.labels.get(WORKLOAD_SHA);
        let owned = selected_id.as_ref().map_or_else(
            || control.uses_verified_guest_storage(old.id(), workloads.fs.root()),
            |id| id == old.id(),
        );
        if !owned || sha.is_none() {
            return Err(SandboxError::NameConflict {
                name: name.to_string(),
            }
            .into());
        }
        let mode = workload_firecracker_launch(ctx, &begin.requirements)?;
        let active_mode = info
            .labels
            .get(WORKLOAD_FIRECRACKER_LAUNCH)
            .map(String::as_str);
        if sha == Some(&begin.sha256) && mode == active_mode {
            workloads.check_existing_service(old.id(), begin.manifest.service_port)?;
            return workloads.receipt(old, begin.manifest.service_port, None, None);
        }
    }

    let stage = stage
        .materialize(ctx, &workloads.fs, &begin, limits.chunk_bytes)
        .await?;
    let candidate =
        boot_candidate(workloads, ctx, control, stage, &begin, limits, progress).await?;
    let generation = Generation::new(
        candidate.sandbox.id().clone(),
        candidate.stage.directory.clone(),
        begin.clone(),
    );
    let old_before = old_id.clone();
    let selection_ctx = ctx.clone();
    let publication_name = name.clone();
    let candidate_id = candidate.sandbox.id().clone();
    let service_address = candidate.published.as_ref().map(|_| {
        format!(
            "{}?sandbox_id={candidate_id}",
            crate::shared::rpc::sandbox::procedure::WORKLOAD_FETCH
        )
    });
    let publication = WorkloadResult {
        id: candidate_id,
        service_address,
    };
    let durable = Box::pin(async move {
        budget
            .save_guest_candidate(&selection_ctx, publication_name, publication)
            .await?;
        selections
            .select(
                selected_id.as_ref(),
                old_before.as_ref(),
                generation,
                || budget.begin_publication(&selection_ctx),
            )
            .await
    });
    let commit =
        control.commit_workload_name(name, old_id, candidate.sandbox.id().clone(), durable);
    finish_replacement(
        workloads,
        candidate,
        old,
        begin.manifest.service_port,
        commit,
    )
    .await
}

fn workload_firecracker_launch(
    ctx: &Ctx,
    requirements: &WorkloadRequirements,
) -> SandboxResult<Option<&'static str>> {
    let driver = match requirements.kind {
        WorkloadKind::Guest { target } => Some(target.driver),
        WorkloadKind::Program { .. }
        | WorkloadKind::Worker { .. }
        | WorkloadKind::Systemd(_) => None,
    };
    let launch = requirements.firecracker_launch;
    launch.validate(driver)?;
    #[cfg(all(target_os = "linux", feature = "cli", feature = "firecracker"))]
    if driver == Some(crate::shared::ids::DriverId::Firecracker) {
        let policy = crate::native::firecracker::jailer::policy(ctx, launch)?;
        if policy.is_some() {
            return Ok(Some("jailed"));
        }
        if !launch.is_default() {
            return Ok(Some("unjailed"));
        }
    }
    let _ = ctx;
    if !launch.is_default() {
        return Err(invalid("this host does not permit unjailed linked Firecracker").into());
    }
    Ok(None)
}

#[allow(
    clippy::too_many_arguments,
    reason = "starts the candidate from the verified files"
)]
async fn boot_candidate(
    workloads: &NativeWorkloads,
    ctx: &Ctx,
    control: &dyn SandboxProvider,
    stage: StagedWorkload<NativeFs>,
    begin: &WorkloadBegin,
    limits: &SandboxLimits,
    progress: Option<Progress>,
) -> SandboxResult<ReadyCandidate> {
    let WorkloadKind::Guest { target } = begin.requirements.kind else {
        return Err(invalid("the verified upload is not a guest bundle").into());
    };
    let (disk, kernel) = stage.guest_files();
    let mut spec = SandboxSpec::new(RootFs::Ext4Image(
        stage.fs.root().join(disk.trim_start_matches('/')),
    ));
    spec.driver = Some(target.driver);
    spec.firecracker_launch = begin.requirements.firecracker_launch;
    if let Some(mode) = workload_firecracker_launch(ctx, &begin.requirements)? {
        spec.labels
            .insert(WORKLOAD_FIRECRACKER_LAUNCH.to_string(), mode.to_string());
    }
    spec.kernel = Some(KernelSource::Path(
        stage.fs.root().join(kernel.trim_start_matches('/')),
    ));
    let published = begin
        .manifest
        .service_port
        .map(|port| relay::publish(&workloads.reservations, &mut spec, port))
        .transpose()?;
    spec.labels
        .insert(WORKLOAD_SHA.to_string(), begin.sha256.clone());
    let sandbox = create_workload(control, spec, progress).await?;
    let mut candidate = ReadyCandidate {
        sandbox,
        startup: None,
        published,
        stage,
        cleanup: true,
    };
    verify_candidate(ctx, &mut candidate, begin, limits).await?;
    Ok(candidate)
}

async fn verify_candidate(
    ctx: &Ctx,
    candidate: &mut ReadyCandidate,
    begin: &WorkloadBegin,
    limits: &SandboxLimits,
) -> SandboxResult<()> {
    let release = begin
        .manifest
        .guest
        .as_ref()
        .and_then(|guest| guest.kernel_release.as_ref());
    if let Some(expected) = release {
        if candidate
            .sandbox
            .info()
            .slave
            .is_none_or(|slave| &slave.kernel != expected)
        {
            return Err(invalid("the guest reports an unexpected Linux kernel release").into());
        }
    }
    if !begin.manifest.startup.is_empty() {
        candidate.startup = Some(
            candidate
                .sandbox
                .exec(Command::new(begin.manifest.startup.clone()))
                .await?,
        );
    }
    if let Some(listener) = &candidate.published {
        NativeWorkloads::wait_for_service(ctx, listener.address, limits, false).await?;
    }
    Ok(())
}

async fn finish_replacement(
    workloads: &NativeWorkloads,
    mut candidate: ReadyCandidate,
    old: Option<SandboxHandle>,
    port: Option<u16>,
    commit: crate::shared::BoxFuture<'static, SandboxResult<()>>,
) -> SandboxResult<WorkloadResult> {
    use foundation_core::valtron::{from_future, send};
    use futures::channel::oneshot;

    let receipt = workloads.receipt(&candidate.sandbox, port, candidate.published.take(), None)?;
    let services = Arc::clone(&workloads.services);
    let programs = Arc::clone(&workloads.guest_programs);
    let (reply, result) = oneshot::channel();
    send(from_future(async move {
        let outcome = match commit.await {
            Ok(()) => {
                candidate.stage.retained = true;
                candidate.cleanup = false;
                if let Some(startup) = candidate.startup.take() {
                    programs.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
                        .insert(candidate.sandbox.id().clone(), startup);
                }
                if let Some(old) = old {
                    if let Err(error) = old.stop().await {
                        tracing::warn!(%error, id = %old.id(), "cannot retire the previous workload");
                    } else {
                        services.lock().unwrap_or_else(std::sync::PoisonError::into_inner).remove(old.id());
                        programs.lock().unwrap_or_else(std::sync::PoisonError::into_inner).remove(old.id());
                    }
                }
                Ok(receipt)
            }
            Err(error) => {
                services.lock().unwrap_or_else(std::sync::PoisonError::into_inner).remove(candidate.sandbox.id());
                Err(error)
            }
        };
        if reply.send(outcome).is_err() {
            tracing::debug!("the workload client left before it received the activation result");
        }
    })).map_err(|error| io("schedule guest generation cutover", &error))?;
    result
        .await
        .map_err(|error| io("receive guest generation cutover", &error))?
}

struct ActiveProgram {
    receipt_key: Option<String>,
    command: Command,
    startup: Option<crate::shared::preset_startup::PresetStartup>,
    name: crate::shared::ids::SlaveName,
    handle: ExecHandle,
}

#[allow(
    clippy::too_many_arguments,
    reason = "activation carries the verified program and its target"
)]
async fn activate_program(
    workloads: &NativeWorkloads,
    ctx: &Ctx,
    control: &dyn SandboxProvider,
    stage: ProgramInput,
    begin: WorkloadBegin,
    target: WorkloadPreflight,
    limits: &SandboxLimits,
    progress: Option<Progress>,
    budget: ActivationBudget,
) -> SandboxResult<WorkloadResult> {
    super::preset::verify_base(&begin.requirements, stage.base.as_ref())?;
    let startup = begin
        .requirements
        .preset
        .as_ref()
        .map(|preset| preset.startup.clone());
    let name = begin.requirements.name.clone();
    let mut programs = Arc::clone(&workloads.programs).lock_owned().await;
    let live = control.list().await?;
    programs.retain(|id, _| live.iter().any(|info| info.id == id.as_str()));
    let port = begin.manifest.service_port;
    let (target, published, service_address) = if let Some(id) = target.existing_id {
        let address = workloads.check_existing_service(&id, port)?;
        let sandbox = control.get(id).await?;
        (
            ProgramTarget {
                sandbox,
                discard: false,
            },
            None,
            address,
        )
    } else {
        let mut spec = program_spec(stage.base.as_ref(), port)?;
        super::preset::label(&mut spec, &begin.requirements);
        if let Some(kernel) = super::preset::kernel_name(ctx, &begin.requirements).await? {
            spec.kernel = Some(KernelSource::Named(kernel));
        }
        let docker = spec.driver == Some(crate::shared::ids::DriverId::Docker);
        let mut published = None;
        if let Some(port) = port {
            if docker {
                spec.network = crate::shared::spec::NetworkMode::Host;
                spec.published_tcp
                    .push(crate::shared::spec::PublishedTcpPort {
                        host: SocketAddrV4::new(std::net::Ipv4Addr::LOCALHOST, 0),
                        guest_port: port,
                    });
            } else {
                published = Some(relay::publish(&workloads.reservations, &mut spec, port)?);
            }
        }
        spec.labels
            .insert(WORKLOAD_SHA.to_string(), begin.sha256.clone());
        let sandbox = create_workload(
            control,
            spec.with_name(begin.requirements.name.clone()),
            progress,
        )
        .await?;
        let target = ProgramTarget {
            sandbox,
            discard: true,
        };
        if let Some(port) = port.filter(|_| docker) {
            let container = target
                .sandbox
                .container()
                .ok_or_else(|| invalid("the Docker driver did not return its container handle"))?;
            let address = container.published_tcp(port).await?;
            published = Some(relay::PublishedListener::docker(address));
        }
        let address = published.as_ref().map(|listener| listener.address);
        (target, published, address)
    };
    let directory = format!("/tmp/ewe-{}", stage.directory.trim_start_matches('/'));
    let command = Command {
        cwd: Some(directory.clone()),
        ..Command::new(begin.manifest.startup)
    };
    ProgramActivation {
        workloads: workloads.clone(),
        ctx: ctx.clone(),
        target,
        stage,
        command,
        name,
        startup,
        directory,
        port,
        published,
        service_address,
        limits: limits.clone(),
        budget,
        programs,
    }
    .run()
    .await
}

fn program_spec(base: Option<&BaseRef>, port: Option<u16>) -> SandboxResult<SandboxSpec> {
    let spec = match base {
        Some(BaseRef::Image(image)) => {
            let mut spec = SandboxSpec::new(RootFs::Image(image.clone()));
            if port.is_some() {
                spec.driver = Some(crate::shared::ids::DriverId::Firecracker);
            }
            spec
        }
        Some(BaseRef::Docker(image) | BaseRef::Oci(image)) => {
            let mut spec = SandboxSpec::new(RootFs::ContainerImage(image.clone()));
            spec.driver = Some(crate::shared::ids::DriverId::Docker);
            spec
        }
        _ => {
            return Err(invalid(
                "a new program sandbox needs an installed or container base image",
            )
            .into());
        }
    };
    Ok(spec)
}

struct ProgramTarget {
    sandbox: SandboxHandle,
    discard: bool,
}

impl Drop for ProgramTarget {
    fn drop(&mut self) {
        if self.discard {
            let sandbox = self.sandbox.clone();
            crate::shared::control::spawn_detached(async move {
                if let Err(error) = sandbox.stop().await {
                    tracing::warn!(%error, "cannot stop an uncommitted program sandbox");
                }
            });
        }
    }
}

struct ProgramActivation {
    workloads: NativeWorkloads,
    ctx: Ctx,
    target: ProgramTarget,
    stage: ProgramInput,
    command: Command,
    name: crate::shared::ids::SlaveName,
    startup: Option<crate::shared::preset_startup::PresetStartup>,
    directory: String,
    port: Option<u16>,
    published: Option<relay::PublishedListener>,
    service_address: Option<SocketAddrV4>,
    limits: SandboxLimits,
    budget: ActivationBudget,
    programs: futures::lock::OwnedMutexGuard<BTreeMap<SandboxId, ActiveProgram>>,
}

impl ProgramActivation {
    async fn run(mut self) -> SandboxResult<WorkloadResult> {
        use foundation_core::valtron::{from_future, send};
        use futures::channel::oneshot;

        let (mut reply, result) = oneshot::channel();
        send(from_future(async move {
            let outcome = self.activate(&mut reply).await;
            let _ = reply.send(outcome);
        }))
        .map_err(|error| io("schedule verified program activation", &error))?;
        result
            .await
            .map_err(|error| io("receive program activation result", &error))?
    }

    async fn activate(
        &mut self,
        reply: &mut futures::channel::oneshot::Sender<SandboxResult<WorkloadResult>>,
    ) -> SandboxResult<WorkloadResult> {
        let mut owns_directory = false;
        let outcome = self.install_and_start(reply, &mut owns_directory).await;
        if outcome.is_err() {
            if self.target.discard {
                match self.target.sandbox.stop().await {
                    Ok(_) => self.target.discard = false,
                    Err(error) => {
                        tracing::warn!(%error, "cannot stop an uncommitted program sandbox");
                    }
                }
            } else if owns_directory {
                remove_failed_directory(&self.target.sandbox, &self.directory).await;
            }
        }
        outcome
    }

    async fn install_and_start(
        &mut self,
        reply: &mut futures::channel::oneshot::Sender<SandboxResult<WorkloadResult>>,
        owns_directory: &mut bool,
    ) -> SandboxResult<WorkloadResult> {
        let sandbox = self.target.sandbox.clone();
        if reply.is_canceled() {
            return Err(SandboxError::StreamLost.into());
        }
        let output = sandbox
            .run(Command::new(["mkdir", "-m", "700", &self.directory]))
            .await?;
        if output.status.exit_code() != Some(0) {
            return Err(invalid("the slave could not make a private program directory").into());
        }
        *owns_directory = true;
        let input = self.stage.open(self.limits.chunk_bytes).await?;
        sandbox
            .unpack(
                &self.directory,
                input,
                crate::shared::unpack::UnpackOptions::default(),
            )
            .await?;
        if reply.is_canceled() {
            return Err(SandboxError::StreamLost.into());
        }
        let env =
            super::preset::environment(&self.ctx, self.name.clone(), self.startup.as_ref()).await?;
        if let Some(previous) = self.programs.get(sandbox.id()) {
            stop_program(&self.ctx, &previous.handle, &self.limits).await?;
        }
        let start = Command {
            env,
            ..self.command.clone()
        };
        let outcome = self.switch_program(reply, &start).await;
        if outcome.is_err() {
            if let Some(previous) = self.programs.get_mut(sandbox.id()) {
                let restarted = async {
                    let env = super::preset::environment(
                        &self.ctx,
                        previous.name.clone(),
                        previous.startup.as_ref(),
                    )
                    .await?;
                    sandbox
                        .exec(Command {
                            env,
                            ..previous.command.clone()
                        })
                        .await
                }
                .await;
                match restarted {
                    Ok(handle) => previous.handle = handle,
                    Err(error) => {
                        tracing::warn!(%error, "cannot restore the previous verified program");
                    }
                }
            }
        }
        outcome
    }

    async fn switch_program(
        &mut self,
        reply: &mut futures::channel::oneshot::Sender<SandboxResult<WorkloadResult>>,
        command: &Command,
    ) -> SandboxResult<WorkloadResult> {
        use futures::future::{select, Either};

        let sandbox = &self.target.sandbox;
        let start = start_program(
            &self.ctx,
            sandbox,
            command,
            self.service_address,
            &self.limits,
            self.startup
                .as_ref()
                .is_some_and(|startup| startup.ingress_secret.is_some()),
        );
        let handle = match select(Box::pin(reply.cancellation()), Box::pin(start)).await {
            Either::Left(_) => return Err(SandboxError::StreamLost.into()),
            Either::Right((result, _)) => result?,
        };
        let publication = if reply.is_canceled() {
            Err(SandboxError::StreamLost.into())
        } else {
            self.budget.begin_publication(&self.ctx)
        };
        if let Err(error) = publication {
            if let Err(cleanup) = stop_program(&self.ctx, &handle, &self.limits).await {
                tracing::warn!(%cleanup, "cannot stop the unpublished workload program");
            }
            return Err(error);
        }
        let receipt_key = self.budget.receipt_key()?;
        if receipt_key.is_some() {
            let id = sandbox.id().clone();
            let service_address = self.service_address.map(|_| {
                format!(
                    "{}?sandbox_id={id}",
                    crate::shared::rpc::sandbox::procedure::WORKLOAD_FETCH
                )
            });
            let publication = WorkloadResult {
                id,
                service_address,
            };
            if let Err(error) = self
                .budget
                .save_program_publication(&self.ctx, publication)
                .await
            {
                if let Err(cleanup) = stop_program(&self.ctx, &handle, &self.limits).await {
                    tracing::warn!(%cleanup, "cannot stop the unpublished workload program");
                }
                return Err(error);
            }
        }
        let receipt = self.workloads.receipt(
            sandbox,
            self.port,
            self.published.take(),
            self.startup
                .clone()
                .map(|startup| (self.name.clone(), startup)),
        )?;
        self.programs.insert(
            sandbox.id().clone(),
            ActiveProgram {
                receipt_key,
                command: self.command.clone(),
                startup: self.startup.clone(),
                name: self.name.clone(),
                handle,
            },
        );
        self.target.discard = false;
        Ok(receipt)
    }
}

async fn remove_failed_directory(sandbox: &SandboxHandle, directory: &str) {
    let cleanup = sandbox
        .run(Command::new(["rm", "-rf", "--", directory]))
        .await;
    if !cleanup.is_ok_and(|output| output.status.exit_code() == Some(0)) {
        tracing::warn!("could not remove the failed program directory");
    }
}

async fn start_program(
    ctx: &Ctx,
    sandbox: &SandboxHandle,
    command: &Command,
    service_address: Option<SocketAddrV4>,
    limits: &SandboxLimits,
    h2: bool,
) -> SandboxResult<ExecHandle> {
    let handle = sandbox.exec(command.clone()).await?;
    if let Some(address) = service_address {
        if let Err(error) = NativeWorkloads::wait_for_service(ctx, address, limits, h2).await {
            if handle.signal(15).await.is_err() {
                tracing::warn!("could not stop an unready workload program");
            }
            return Err(error);
        }
    }
    Ok(handle)
}

async fn stop_program(ctx: &Ctx, handle: &ExecHandle, limits: &SandboxLimits) -> SandboxResult<()> {
    use futures::FutureExt as _;

    let mut wait = Box::pin(handle.clone().wait());
    if let Some(result) = wait.as_mut().now_or_never() {
        result?;
        return Ok(());
    }
    // The guest process receives the POSIX termination signal.
    handle.signal(15).await?;
    let deadline = ctx.clock().now() + limits.shutdown_grace;
    match futures::future::select(
        wait,
        Box::pin(crate::shared::control::wait_until(deadline, ctx)),
    )
    .await
    {
        futures::future::Either::Left((result, _)) => {
            result?;
            Ok(())
        }
        futures::future::Either::Right((timer, _)) => {
            timer?;
            Err(invalid("the previous workload did not stop within its shutdown limit").into())
        }
    }
}

pub(super) async fn program_stream<F: AsyncVfsFileSystem + 'static>(
    stage: StagedWorkload<F>,
    chunk_bytes: usize,
) -> SandboxResult<crate::shared::BoxByteStream> {
    use foundation_nativeapis::shared::vfs::SyncFile;
    use std::io::Read as _;
    let file = stage
        .fs
        .open_async(stage.archive(), OpenMode::Read)
        .await
        .map_err(|error| io("open the verified program archive", &error))?;
    let reader = GzDecoder::new(VfsReader {
        file: SyncFile::new(Arc::new(file)),
        offset: 0,
    });
    let stream = futures::stream::unfold(Some((reader, stage)), move |state| async move {
        let (mut reader, stage) = state?;
        let (send, done) = futures::channel::oneshot::channel();
        let start = foundation_core::valtron::run_background_job(move || {
            let mut buffer = vec![0; chunk_bytes];
            let result = reader.read(&mut buffer).map(|size| {
                buffer.truncate(size);
                (buffer, reader, stage)
            });
            let _ = send.send(result);
        })
        .map_err(|error| io("start a program archive read", &error));
        if let Err(error) = start {
            return Some((Err(error), None));
        }
        match done.await {
            Ok(Ok((bytes, _, _))) if bytes.is_empty() => None,
            Ok(Ok((bytes, reader, stage))) => Some((Ok(bytes), Some((reader, stage)))),
            Ok(Err(error)) => Some((Err(io("read the program archive", &error)), None)),
            Err(error) => Some((Err(io("wait for the program archive reader", &error)), None)),
        }
    });
    Ok(Box::pin(stream))
}

#[cfg(feature = "systemd-deploy")]
async fn activate_systemd(
    workloads: &NativeWorkloads,
    ctx: &Ctx,
    stage: StagedWorkload<NativeFs>,
    begin: WorkloadBegin,
) -> SandboxResult<WorkloadResult> {
    let WorkloadKind::Systemd(spec) = begin.requirements.kind else {
        return Err(invalid("the verified upload is not a systemd service").into());
    };
    let runtime = super::systemd::SystemdDeployRuntime::from_ctx(ctx)?;
    let archive_path = stage
        .fs
        .root()
        .join(stage.archive().trim_start_matches('/'));
    let deployed =
        super::systemd::unpack_and_apply(ctx, &archive_path, &spec, &workloads.limits, &runtime)
            .await?;
    let service_address = match deployed {
        foundation_installer::Deployed::Systemd { unit, .. } => Some(format!("systemd://{unit}")),
        _ => None,
    };
    Ok(WorkloadResult {
        id: SandboxId::generate(ctx),
        service_address,
    })
}
