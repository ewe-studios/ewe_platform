//! Activate a verified workload through the selected host provider.

use std::collections::BTreeMap;
use std::net::{SocketAddrV4, TcpListener};
use std::path::Path;
use std::sync::{Arc, Mutex};

use flate2::read::GzDecoder;
use foundation_context::Ctx;
use foundation_nativeapis::native::vfs::NativeFs;
use foundation_nativeapis::shared::vfs::{AsyncVfsFileSystem, OpenMode};

use crate::shared::command::Command;
use crate::shared::container::{PortRequest, PortResponse};
use crate::shared::control::{SandboxHandle, SandboxProvider, SandboxState};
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

use super::verify::VfsReader;
use super::{invalid, io, relay, stage_workload, DecodedUpload, StagedWorkload};

const WORKLOAD_SHA: &str = "ewe.workload.sha256";

/// The rooted filesystem and artifact limits supplied by the native server.
pub struct NativeWorkloads {
    services: Mutex<BTreeMap<SandboxId, ServiceRoute>>,
    reservations: Arc<relay::PortReservations>,
    programs: futures::lock::Mutex<BTreeMap<SandboxId, ActiveProgram>>,
    guest_programs: Mutex<BTreeMap<SandboxId, ExecHandle>>,
    fs: Arc<NativeFs>,
    limits: ArtifactLimits,
}

struct ServiceRoute {
    guest_port: u16,
    address: SocketAddrV4,
    listener: Arc<TcpListener>,
}

impl NativeWorkloads {
    /// Use an existing filesystem root for deployment storage.
    ///
    /// # Errors
    /// Returns an error if the native root cannot be opened.
    pub fn open(root: &Path, limits: ArtifactLimits) -> SandboxResult<Self> {
        let fs = NativeFs::new(root).map_err(|error| io("open workload storage", &error))?;
        Ok(Self {
            programs: futures::lock::Mutex::new(BTreeMap::new()),
            guest_programs: Mutex::new(BTreeMap::new()),
            services: Mutex::new(BTreeMap::new()),
            reservations: Arc::new(relay::PortReservations::default()),
            fs: Arc::new(fs),
            limits,
        })
    }

    pub(crate) fn attach_reservations(&self, ctx: &Ctx) {
        drop(ctx.insert(Arc::clone(&self.reservations)));
    }

    pub(crate) fn forget(&self, id: &SandboxId) {
        if let Ok(mut services) = self.services.lock() {
            services.remove(id);
        }
        if let Ok(mut programs) = self.guest_programs.lock() {
            programs.remove(id);
        }
    }

    /// Check target compatibility before receiving a workload.
    ///
    /// # Errors
    /// Returns an error if the host, driver, or active sandbox is incompatible.
    pub async fn preflight(
        &self,
        control: &dyn SandboxProvider,
        guest_arch: GuestArch,
        requirements: &WorkloadRequirements,
    ) -> SandboxResult<WorkloadPreflight> {
        let existing = match control.get_by_name(requirements.name.clone()).await {
            Ok(existing) => Some(existing),
            Err(error) if matches!(error.current_context(), SandboxError::NotFound { .. }) => None,
            Err(error) => return Err(error),
        };
        match requirements.kind {
            WorkloadKind::Guest { target } => {
                target.confirm(&ProbeResponse {
                    reports: control.probe().await?,
                    host_identity: None,
                    guest_arch: Some(guest_arch),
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
        }
        Ok(WorkloadPreflight {
            guest_arch,
            existing_id: existing.map(|sandbox| sandbox.id().clone()),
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
        self.preflight(control, guest_arch, &begin.requirements)
            .await?;
        let stage = stage_workload(
            ctx,
            Arc::clone(&self.fs),
            &begin,
            input,
            rpc_limits,
            &self.limits,
        )
        .await?;
        let target = self
            .preflight(control, guest_arch, &begin.requirements)
            .await?;
        match begin.requirements.kind {
            WorkloadKind::Guest { .. } => {
                activate_guest(self, ctx, control, stage, begin, target, rpc_limits).await
            }
            WorkloadKind::Program { .. } => {
                activate_program(self, ctx, control, stage, begin, target, rpc_limits).await
            }
        }
    }
    /// Fetch an HTTP response through the workload's previously verified service.
    ///
    /// # Errors
    /// Returns an error if no service is published for this sandbox.
    pub async fn fetch(
        &self,
        id: &SandboxId,
        request: PortRequest,
        message_limit: usize,
    ) -> SandboxResult<PortResponse> {
        let (address, listener) = self
            .services
            .lock()
            .map_err(|error| io("read workload routes", &error))?
            .get(id)
            .map(|route| (route.address, Arc::clone(&route.listener)))
            .ok_or_else(|| SandboxError::NotFound {
                what: "published workload service".to_string(),
            })?;
        let response = relay::fetch(address, request, message_limit).await;
        drop(listener);
        response
    }

    async fn wait_for_service(
        ctx: &Ctx,
        address: SocketAddrV4,
        limits: &SandboxLimits,
    ) -> SandboxResult<()> {
        use crate::shared::control::wait_until;
        use futures::future::{select, Either};

        let clock = ctx.clock();
        let deadline = clock.now() + limits.create_deadline();
        loop {
            let request = PortRequest {
                method: "HEAD".to_string(),
                path: "/".to_string(),
                headers: Vec::new(),
                body: Vec::new(),
            };
            let fetch = relay::fetch(address, request, limits.max_message_bytes);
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
                    listener: Arc::clone(&published.listener),
                },
            );
        } else if port.is_none() {
            services.remove(&id);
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

async fn activate_guest(
    workloads: &NativeWorkloads,
    ctx: &Ctx,
    control: &dyn SandboxProvider,
    mut stage: StagedWorkload<NativeFs>,
    begin: WorkloadBegin,
    target: WorkloadPreflight,
    limits: &SandboxLimits,
) -> SandboxResult<WorkloadResult> {
    let WorkloadKind::Guest { target: driver } = begin.requirements.kind else {
        return Err(invalid("the verified upload is not a guest bundle").into());
    };
    let port = begin.manifest.service_port;
    if let Some(existing) = target.existing_id {
        workloads.check_existing_service(&existing, port)?;
        let sandbox = control.get(existing).await?;
        if sandbox.info().labels.get(WORKLOAD_SHA) == Some(&begin.sha256) {
            return workloads.receipt(&sandbox, port, None);
        }
        return Err(SandboxError::NameConflict {
            name: begin.requirements.name.to_string(),
        }
        .into());
    }
    let (disk, kernel) = stage.guest_files();
    let mut spec = SandboxSpec::new(RootFs::Ext4Image(
        stage.fs.root().join(disk.trim_start_matches('/')),
    ));
    spec.driver = Some(driver.driver);
    spec.kernel = Some(KernelSource::Path(
        stage.fs.root().join(kernel.trim_start_matches('/')),
    ));
    let published = port
        .map(|port| relay::publish(&workloads.reservations, &mut spec, port))
        .transpose()?;
    spec.labels.insert(WORKLOAD_SHA.to_string(), begin.sha256);
    let sandbox = control
        .create(spec.with_name(begin.requirements.name))
        .await?;
    let release = begin.manifest.guest.and_then(|guest| guest.kernel_release);
    if let Some(expected) = release {
        if sandbox
            .info()
            .slave
            .is_none_or(|slave| slave.kernel != expected)
        {
            sandbox.stop().await?;
            return Err(invalid("the guest reports an unexpected Linux kernel release").into());
        }
    }
    let startup = if begin.manifest.startup.is_empty() {
        None
    } else {
        match sandbox.exec(Command::new(begin.manifest.startup)).await {
            Ok(handle) => Some(handle),
            Err(error) => {
                sandbox.stop().await?;
                return Err(error);
            }
        }
    };
    if let Some(listener) = &published {
        if let Err(error) = NativeWorkloads::wait_for_service(ctx, listener.address, limits).await {
            sandbox.stop().await?;
            return Err(error);
        }
    }
    if let Some(handle) = startup {
        workloads
            .guest_programs
            .lock()
            .map_err(|error| io("retain a guest workload program", &error))?
            .insert(sandbox.id().clone(), handle);
    }
    stage.retained = true;
    workloads.receipt(&sandbox, port, published)
}

struct ActiveProgram {
    command: Command,
    handle: ExecHandle,
}

async fn activate_program(
    workloads: &NativeWorkloads,
    ctx: &Ctx,
    control: &dyn SandboxProvider,
    stage: StagedWorkload<NativeFs>,
    begin: WorkloadBegin,
    target: WorkloadPreflight,
    limits: &SandboxLimits,
) -> SandboxResult<WorkloadResult> {
    let mut programs = workloads.programs.lock().await;
    let live = control.list().await?;
    programs.retain(|id, _| live.iter().any(|info| info.id == id.as_str()));
    let port = begin.manifest.service_port;
    let mut published = None;
    let service_address;
    let new = target.existing_id.is_none();
    let sandbox = if let Some(id) = target.existing_id {
        service_address = workloads.check_existing_service(&id, port)?;
        control.get(id).await?
    } else {
        let mut spec = match stage.base.as_ref() {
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
                .into())
            }
        };
        published = port
            .map(|port| relay::publish(&workloads.reservations, &mut spec, port))
            .transpose()?;
        service_address = published.as_ref().map(|listener| listener.address);
        spec.labels
            .insert(WORKLOAD_SHA.to_string(), begin.sha256.clone());
        control
            .create(spec.with_name(begin.requirements.name.clone()))
            .await?
    };
    let directory = format!("/tmp/ewe-{}", stage.directory.trim_start_matches('/'));
    let command = Command {
        cwd: Some(directory.clone()),
        ..Command::new(begin.manifest.startup)
    };
    let mut owns_directory = false;
    let activated = async {
        let output = sandbox
            .run(Command::new(["mkdir", "-m", "700", &directory]))
            .await?;
        if output.status.exit_code() != Some(0) {
            return Err(invalid("the slave could not make a private program directory").into());
        }
        owns_directory = true;
        let input = program_stream(&stage, limits.chunk_bytes).await?;
        sandbox
            .unpack(
                &directory,
                input,
                crate::shared::unpack::UnpackOptions::default(),
            )
            .await?;
        if let Some(previous) = programs.get(sandbox.id()) {
            stop_program(ctx, &previous.handle, limits).await?;
        }
        let started = start_program(ctx, &sandbox, &command, service_address, limits).await;
        match started {
            Ok(handle) => {
                programs.insert(sandbox.id().clone(), ActiveProgram { command, handle });
                Ok(())
            }
            Err(error) => {
                if let Some(previous) = programs.get_mut(sandbox.id()) {
                    match sandbox.exec(previous.command.clone()).await {
                        Ok(handle) => previous.handle = handle,
                        Err(_) => {
                            tracing::warn!("could not restart the previous verified workload");
                        }
                    }
                }
                Err(error)
            }
        }
    }
    .await;
    if let Err(error) = activated {
        if new {
            sandbox.stop().await?;
        } else if owns_directory {
            remove_failed_directory(&sandbox, &directory).await;
        }
        return Err(error);
    }
    workloads.receipt(&sandbox, port, published)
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
) -> SandboxResult<ExecHandle> {
    let handle = sandbox.exec(command.clone()).await?;
    if let Some(address) = service_address {
        if let Err(error) = NativeWorkloads::wait_for_service(ctx, address, limits).await {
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

async fn program_stream(
    stage: &StagedWorkload<NativeFs>,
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
    let stream = futures::stream::unfold(Some(reader), move |reader| async move {
        let mut reader = reader?;
        let (send, done) = futures::channel::oneshot::channel();
        let start = foundation_core::valtron::run_background_job(move || {
            let mut buffer = vec![0; chunk_bytes];
            let result = reader.read(&mut buffer).map(|size| {
                buffer.truncate(size);
                (buffer, reader)
            });
            let _ = send.send(result);
        })
        .map_err(|error| io("start a program archive read", &error));
        if let Err(error) = start {
            return Some((Err(error), None));
        }
        match done.await {
            Ok(Ok((bytes, _))) if bytes.is_empty() => None,
            Ok(Ok((bytes, reader))) => Some((Ok(bytes), Some(reader))),
            Ok(Err(error)) => Some((Err(io("read the program archive", &error)), None)),
            Err(error) => Some((Err(io("wait for the program archive reader", &error)), None)),
        }
    });
    Ok(Box::pin(stream))
}
