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

pub(super) struct Receiver {
    ctx: Ctx,
    filesystem: Arc<MemoryFs>,
    limits: SandboxLimits,
    receipt: Mutex<Option<WorkloadResult>>,
    pub(super) digests: Mutex<Option<[String; 2]>>,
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
struct Registry(Mutex<Vec<SandboxRoute>>);

#[async_trait::async_trait]
impl HostRegistry for Registry {
    async fn insert_host(&self, _: RegisteredHost) -> Result<(), NamedHostError> {
        panic!("the fixture uses the implicit local host");
    }

    async fn host(&self, _: &HostName) -> Result<RegisteredHost, NamedHostError> {
        panic!("the fixture uses the implicit local host");
    }

    async fn hosts(&self) -> Result<Vec<RegisteredHost>, NamedHostError> {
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

    async fn remove_route(&self, _: &SandboxRoute) -> Result<(), NamedHostError> {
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
    fn probe(&self) -> BoxFuture<'_, SandboxResult<Vec<HostReport>>> {
        Box::pin(std::future::ready(Ok(vec![Self::report()])))
    }

    fn workload_preflight(
        &self,
        requirements: WorkloadRequirements,
    ) -> BoxFuture<'_, SandboxResult<WorkloadPreflight>> {
        Box::pin(std::future::ready(Ok(WorkloadPreflight {
            guest_arch: match requirements.kind {
                foundation_sandbox::shared::guest_deploy::WorkloadKind::Worker { .. } => None,
                _ => Some(GuestArch::X86_64),
            },
            existing_id: None,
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
            *self.receipt.lock().unwrap() = Some(result);
            Ok(WorkloadReceipt { id })
        })
    }

    fn workload_activate(
        &self,
        receipt: WorkloadReceipt,
        _: Option<std::time::Duration>,
    ) -> BoxFuture<'_, SandboxResult<WorkloadActivationStream>> {
        Box::pin(async move {
            let result = self.receipt.lock().unwrap().take().unwrap();
            assert_eq!(receipt.id, result.id.to_string());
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
            if let Some(worker) = begin.manifest.worker {
                assert_eq!(worker.project, HostIdentity::new([47; 32]));
                let mut bytes = Vec::new();
                while let Some(chunk) = input.next().await {
                    let WorkloadUpload::Chunk(chunk) = chunk else {
                        panic!("the module stream has one header");
                    };
                    bytes.extend(chunk);
                }
                assert_eq!(bytes.len() as u64, begin.length);
                assert_eq!(format!("{:x}", Sha256::digest(bytes)), begin.sha256);
                return Ok(WorkloadResult {
                    id: SandboxId::generate(&self.ctx),
                    service_address: Some("https://worker.example.invalid".into()),
                });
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

    fn get(&self, _: SandboxId) -> BoxFuture<'_, SandboxResult<SandboxHandle>> {
        panic!("deployment must not open a separate sandbox connection");
    }

    fn list(&self) -> BoxFuture<'_, SandboxResult<Vec<SandboxInfo>>> {
        panic!("deployment must use the workload preflight method");
    }

    fn stop(&self, _: SandboxId) -> BoxFuture<'_, SandboxResult<ExitReport>> {
        panic!("deployment must not stop a sandbox directly");
    }

    fn kill(&self, _: SandboxId) -> BoxFuture<'_, SandboxResult<ExitReport>> {
        panic!("deployment must not kill a sandbox directly");
    }
}
