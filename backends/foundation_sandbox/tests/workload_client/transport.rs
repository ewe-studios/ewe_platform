use std::sync::{Arc, Mutex};

use foundation_context::Ctx;
use foundation_nativeapis::shared::vfs::{AsyncVfsFileSystem, MemoryFs};
use foundation_sandbox::host_client::{
    FileHostCredentials, HostEndpoint, HostIdentity, HostName, HostRegistry, HostSession,
    HostTransport, NamedHostClient, NamedHostError, NamedHostServices, RegisteredHost,
    SandboxRoute,
};
use foundation_sandbox::native::workload_receive::stage_workload;
use foundation_sandbox::shared::control::{
    ExitReport, SandboxHandle, SandboxInfo, SandboxProvider,
};
use foundation_sandbox::shared::driver::{Capabilities, HostReport};
use foundation_sandbox::shared::error::{SandboxError, SandboxResult};
use foundation_sandbox::shared::guest_deploy::{
    WorkloadActivationEvent, WorkloadActivationStream, WorkloadPreflight, WorkloadReceipt,
    WorkloadRequirements, WorkloadResult, WorkloadStream, WorkloadUpload,
};
use foundation_sandbox::shared::handles::CreateStream;
use foundation_sandbox::shared::ids::{DriverId, SandboxId, SlaveName};
use foundation_sandbox::shared::limits::{ArtifactLimits, SandboxLimits};
use foundation_sandbox::shared::rpc::messages::ProbeResponse;
use foundation_sandbox::shared::spec::{GuestArch, SandboxSpec};
use foundation_sandbox::shared::{BoxFuture, Secret};
use futures::StreamExt as _;

#[cfg(feature = "deploy-cloudflare-cli")]
mod personal;
#[cfg(feature = "deploy-cloudflare-cli")]
pub(super) use personal::personal_client;
#[cfg(feature = "deploy-cloudflare-cli")]
pub(super) use personal::program_client;
#[cfg(feature = "deploy-cloudflare-cli")]
pub(super) use personal::{worker_client, WorkerState};

pub(super) struct Receiver {
    ctx: Ctx,
    filesystem: Arc<MemoryFs>,
    limits: SandboxLimits,
    receipt: Mutex<Option<WorkloadResult>>,
    pub(super) digests: Mutex<Option<[String; 2]>>,
    #[cfg(feature = "deploy-cloudflare-cli")]
    cleanup: Vec<foundation_sandbox::shared::worker_workload::WorkerCleanupCandidate>,
    #[cfg(feature = "deploy-cloudflare-cli")]
    worker: Option<Arc<WorkerState>>,
    #[cfg(feature = "deploy-cloudflare-cli")]
    program: Option<Arc<personal::ProgramStop>>,
}

pub(super) fn client(
    ctx: &Ctx,
    storage: MemoryFs,
    filesystem: Arc<MemoryFs>,
    limits: &SandboxLimits,
    arch: GuestArch,
) -> (NamedHostClient, Arc<Receiver>, Arc<dyn HostRegistry>) {
    client_with_arch(ctx, storage, filesystem, limits, Some(arch))
}

pub(super) fn client_with_arch(
    ctx: &Ctx,
    storage: MemoryFs,
    filesystem: Arc<MemoryFs>,
    limits: &SandboxLimits,
    arch: Option<GuestArch>,
) -> (NamedHostClient, Arc<Receiver>, Arc<dyn HostRegistry>) {
    let registry = Arc::new(Registry::default());
    let receiver = Arc::new(Receiver {
        ctx: ctx.clone(),
        filesystem,
        limits: limits.clone(),
        receipt: Mutex::new(None),
        digests: Mutex::new(None),
        #[cfg(feature = "deploy-cloudflare-cli")]
        cleanup: Vec::new(),
        #[cfg(feature = "deploy-cloudflare-cli")]
        worker: None,
        #[cfg(feature = "deploy-cloudflare-cli")]
        program: None,
    });
    let owned = ctx.fork();
    owned.store(NamedHostServices {
        registry: registry.clone(),
        credentials: Arc::new(FileHostCredentials::new(storage, limits)),
        transport: Arc::new(Transport {
            receiver: Arc::clone(&receiver),
            arch,
        }),
    });
    (
        NamedHostClient::from_ctx(&owned).unwrap(),
        receiver,
        registry,
    )
}

#[derive(Default)]
struct Registry(
    Mutex<Vec<SandboxRoute>>,
    #[cfg(feature = "deploy-cloudflare-cli")] Option<RegisteredHost>,
);

#[async_trait::async_trait]
impl HostRegistry for Registry {
    async fn insert_host(&self, _: RegisteredHost) -> Result<(), NamedHostError> {
        panic!("the fixture uses the implicit local host");
    }

    async fn host(&self, name: &HostName) -> Result<RegisteredHost, NamedHostError> {
        #[cfg(feature = "deploy-cloudflare-cli")]
        if let Some(registration) = &self.1 {
            assert_eq!(&registration.registration.name, name);
            return Ok(registration.clone());
        }
        #[cfg(not(feature = "deploy-cloudflare-cli"))]
        let _ = name;
        panic!("the fixture uses the implicit local host");
    }

    async fn hosts(&self) -> Result<Vec<RegisteredHost>, NamedHostError> {
        #[cfg(feature = "deploy-cloudflare-cli")]
        if let Some(registration) = &self.1 {
            return Ok(vec![registration.clone()]);
        }
        Ok(Vec::new())
    }

    async fn routes(&self, name: &SlaveName) -> Result<Vec<SandboxRoute>, NamedHostError> {
        Ok(self
            .0
            .lock()
            .unwrap()
            .iter()
            .filter(|route| &route.name == name)
            .cloned()
            .collect())
    }

    async fn insert_route(&self, route: SandboxRoute) -> Result<(), NamedHostError> {
        self.0.lock().unwrap().push(route);
        Ok(())
    }

    async fn replace_route(
        &self,
        previous: &SandboxRoute,
        replacement: SandboxRoute,
    ) -> Result<(), NamedHostError> {
        let mut routes = self.0.lock().unwrap();
        let saved = routes
            .iter_mut()
            .find(|saved| *saved == previous)
            .ok_or(NamedHostError::RegistryFailure)?;
        *saved = replacement;
        Ok(())
    }

    async fn remove_route(&self, route: &SandboxRoute) -> Result<(), NamedHostError> {
        #[cfg(feature = "deploy-cloudflare-cli")]
        if self.1.is_some() {
            let mut routes = self.0.lock().unwrap();
            let index = routes.iter().position(|saved| saved == route).unwrap();
            routes.remove(index);
            return Ok(());
        }
        #[cfg(not(feature = "deploy-cloudflare-cli"))]
        let _ = route;
        panic!("initial deployment must preserve existing route records");
    }
}

struct Transport {
    receiver: Arc<Receiver>,
    arch: Option<GuestArch>,
}

#[async_trait::async_trait]
impl HostTransport for Transport {
    async fn local(&self) -> Result<HostSession, NamedHostError> {
        let identity = HostIdentity::new([47; 32]);
        Ok(HostSession {
            identity: identity.clone(),
            probe: ProbeResponse {
                reports: vec![Receiver::report()],
                host_identity: Some(identity),
                personal_host: None,
                guest_arch: self.arch,
                workload_capabilities: None,
            },
            provider: self.receiver.clone(),
        })
    }

    async fn connect(&self, _: &HostEndpoint, _: Secret) -> Result<HostSession, NamedHostError> {
        panic!("the default route must select the local test host");
    }
}

impl Receiver {
    fn report() -> HostReport {
        HostReport {
            driver: DriverId::Firecracker,
            usable: true,
            checks: Vec::new(),
            capabilities: Capabilities {
                rootfs_ext4: true,
                ..Capabilities::default()
            },
        }
    }
}

impl SandboxProvider for Receiver {
    #[cfg(feature = "deploy-cloudflare-cli")]
    fn worker_cleanup_claim(
        &self,
        request: foundation_sandbox::shared::worker_workload::WorkerCleanupRequest,
    ) -> BoxFuture<'_, SandboxResult<foundation_sandbox::shared::worker_workload::WorkerCleanupBatch>>
    {
        assert!(
            self.program.is_none(),
            "a program stop must skip Worker cleanup"
        );
        if let Some(worker) = &self.worker {
            return Box::pin(std::future::ready(Ok(worker.claim(request))));
        }
        Box::pin(std::future::ready(Ok(
            foundation_sandbox::shared::worker_workload::WorkerCleanupBatch {
                candidates: self.cleanup.clone(),
                pending: Vec::new(),
            },
        )))
    }

    #[cfg(feature = "deploy-cloudflare-cli")]
    fn worker_cleanup_ack(
        &self,
        request: foundation_sandbox::shared::worker_workload::WorkerCleanupAck,
    ) -> BoxFuture<'_, SandboxResult<()>> {
        self.worker.as_ref().unwrap().ack(request);
        Box::pin(std::future::ready(Ok(())))
    }

    #[cfg(feature = "deploy-cloudflare-cli")]
    fn workload_status(
        &self,
        receipt: WorkloadReceipt,
    ) -> BoxFuture<'_, SandboxResult<foundation_sandbox::shared::guest_deploy::WorkloadStatus>>
    {
        Box::pin(std::future::ready(Ok(self
            .worker
            .as_ref()
            .unwrap()
            .status(&receipt))))
    }

    #[cfg(feature = "deploy-cloudflare-cli")]
    fn workload_fetch(
        &self,
        id: SandboxId,
        request: foundation_sandbox::shared::container::PortRequest,
    ) -> BoxFuture<'_, SandboxResult<foundation_sandbox::shared::container::PortResponse>> {
        let program = self
            .program
            .as_ref()
            .expect("pass the verified program selection");
        assert_eq!(id, program.id);
        assert_eq!(request.method, "GET");
        assert_eq!(request.path, "/");
        assert_eq!(request.headers, Vec::new());
        assert_eq!(request.body, Vec::<u8>::new());
        Box::pin(std::future::ready(Ok(
            foundation_sandbox::shared::container::PortResponse {
                status: 200,
                headers: Vec::new(),
                body: Box::pin(futures::stream::iter([
                    Ok(b"same ".to_vec()),
                    Ok(b"selection".to_vec()),
                ])),
            },
        )))
    }

    fn probe(&self) -> BoxFuture<'_, SandboxResult<Vec<HostReport>>> {
        Box::pin(std::future::ready(Ok(vec![Self::report()])))
    }

    fn workload_preflight(
        &self,
        requirements: WorkloadRequirements,
    ) -> BoxFuture<'_, SandboxResult<WorkloadPreflight>> {
        #[cfg(feature = "deploy-cloudflare-cli")]
        let existing_id = match self
            .worker
            .as_ref()
            .map(|worker| worker.preflight())
            .transpose()
        {
            Ok(existing) => existing.flatten(),
            Err(error) => return Box::pin(std::future::ready(Err(error))),
        };
        #[cfg(not(feature = "deploy-cloudflare-cli"))]
        let existing_id = None;
        Box::pin(std::future::ready(Ok(WorkloadPreflight {
            guest_arch: match requirements.kind {
                foundation_sandbox::shared::guest_deploy::WorkloadKind::Worker { .. } => None,
                _ => Some(GuestArch::X86_64),
            },
            existing_id,
            replaces_expected: false,
        })))
    }

    fn workload_stage(
        &self,
        input: WorkloadStream,
        _: Option<std::time::Duration>,
    ) -> BoxFuture<'_, SandboxResult<WorkloadReceipt>> {
        Box::pin(async move {
            let result = self.workload_upload(input).await?;
            let id = result.id.to_string();
            #[cfg(feature = "deploy-cloudflare-cli")]
            if let Some(worker) = &self.worker {
                return Ok(worker.stage(&result.id));
            }
            *self.receipt.lock().unwrap() = Some(result);
            Ok(WorkloadReceipt::new(id))
        })
    }

    fn workload_activate(
        &self,
        receipt: WorkloadReceipt,
        _: Option<std::time::Duration>,
    ) -> BoxFuture<'_, SandboxResult<WorkloadActivationStream>> {
        Box::pin(async move {
            let result = self.select(receipt);
            Ok(
                Box::pin(futures::stream::iter([Ok(WorkloadActivationEvent::Ready(
                    result,
                ))])) as WorkloadActivationStream,
            )
        })
    }

    fn workload_upload(
        &self,
        mut input: WorkloadStream,
    ) -> BoxFuture<'_, SandboxResult<WorkloadResult>> {
        Box::pin(async move {
            use sha2::{Digest as _, Sha256};
            let Some(WorkloadUpload::Begin(begin)) = input.next().await else {
                return Err(SandboxError::Io {
                    op: "receive a workload fixture".to_owned(),
                    message: "missing upload header".to_owned(),
                }
                .into());
            };
            if let Some(workload) = begin.manifest.worker {
                let mut bytes = Vec::new();
                while let Some(chunk) = input.next().await {
                    let WorkloadUpload::Chunk(chunk) = chunk else {
                        panic!("the module stream has one header");
                    };
                    bytes.extend(chunk);
                }
                assert_eq!(bytes.len() as u64, begin.length);
                assert_eq!(format!("{:x}", Sha256::digest(&bytes)), begin.sha256);
                #[cfg(feature = "deploy-cloudflare-cli")]
                return Ok(self.worker.as_ref().unwrap().receive(workload, &bytes));
                #[cfg(not(feature = "deploy-cloudflare-cli"))]
                panic!("unexpected Worker: {workload:?}");
            }
            let stage = stage_workload(
                &self.ctx,
                Arc::clone(&self.filesystem),
                &begin,
                Box::pin(input.map(Ok)),
                &self.limits,
                &ArtifactLimits::default(),
            )
            .await?;
            let (disk, kernel) = stage.guest_files();
            let disk = self.filesystem.read_file_async(disk).await.unwrap();
            let kernel = self.filesystem.read_file_async(kernel).await.unwrap();
            *self.digests.lock().unwrap() = Some([
                format!("{:x}", Sha256::digest(disk)),
                format!("{:x}", Sha256::digest(kernel)),
            ]);
            Ok(WorkloadResult {
                id: SandboxId::generate(&self.ctx),
                service_address: None,
            })
        })
    }

    fn create(&self, _: SandboxSpec) -> BoxFuture<'_, SandboxResult<SandboxHandle>> {
        panic!("deployment must use the workload upload method");
    }

    fn create_with_progress(&self, _: SandboxSpec) -> CreateStream {
        panic!("deployment must use the workload upload method");
    }

    fn get(&self, id: SandboxId) -> BoxFuture<'_, SandboxResult<SandboxHandle>> {
        #[cfg(feature = "deploy-cloudflare-cli")]
        if let Some(program) = &self.program {
            assert_eq!(id, program.id);
            return Box::pin(std::future::ready(Ok(SandboxHandle::new(
                id,
                program.clone(),
            ))));
        }
        #[cfg(not(feature = "deploy-cloudflare-cli"))]
        let _ = id;
        panic!("deployment must not open a separate sandbox connection");
    }

    fn list(&self) -> BoxFuture<'_, SandboxResult<Vec<SandboxInfo>>> {
        panic!("deployment must use the workload preflight method");
    }

    fn stop(&self, id: SandboxId) -> BoxFuture<'_, SandboxResult<ExitReport>> {
        #[cfg(feature = "deploy-cloudflare-cli")]
        if let Some(program) = &self.program {
            assert_eq!(id, program.id);
            return Box::pin(std::future::ready(Ok(ExitReport {
                substrate_exit_code: Some(0),
                killed: false,
            })));
        }
        #[cfg(not(feature = "deploy-cloudflare-cli"))]
        let _ = id;
        panic!("deployment must not stop a sandbox directly");
    }

    fn kill(&self, _: SandboxId) -> BoxFuture<'_, SandboxResult<ExitReport>> {
        panic!("deployment must not kill a sandbox directly");
    }
}

impl Receiver {
    fn select(&self, receipt: WorkloadReceipt) -> WorkloadResult {
        #[cfg(feature = "deploy-cloudflare-cli")]
        if let Some(worker) = &self.worker {
            return worker.select(receipt);
        }
        let result = self.receipt.lock().unwrap().take().unwrap();
        assert_eq!(receipt.id, result.id.to_string());
        result
    }
}
