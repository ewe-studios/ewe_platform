use super::*;
use foundation_sandbox::host_client::HostCredentials;
use foundation_sandbox::shared::command::{Command, ExecOutput};
use foundation_sandbox::shared::control::{SandboxOps, SandboxState};
use foundation_sandbox::shared::guest_deploy::WorkloadStatus;
use foundation_sandbox::shared::handles::{ExecFileCalls, ExecHandle, FileStream};
use foundation_sandbox::shared::unpack::{UnpackOptions, UnpackReport};
use foundation_sandbox::shared::worker_workload::{
    WorkerCleanupAck, WorkerCleanupBatch, WorkerCleanupCandidate, WorkerCleanupRequest,
    WorkerPublicationDestination, WorkerWorkload,
};
use foundation_sandbox::shared::workload_capabilities::{
    WorkerWorkloadFormat, WorkloadCapabilities,
};
use sha2::{Digest as _, Sha256};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

pub(in super::super) fn personal_client(
    ctx: &Ctx,
    registered: RegisteredHost,
    cleanup: Vec<WorkerCleanupCandidate>,
) -> (NamedHostClient, Arc<AtomicUsize>) {
    let (client, _, reads) = setup(ctx, registered, cleanup, None, None);
    (client, reads)
}

pub(in super::super) fn worker_client(
    ctx: &Ctx,
    registered: RegisteredHost,
    receipts: Vec<SandboxId>,
) -> (NamedHostClient, Arc<dyn HostRegistry>, Arc<WorkerState>) {
    let worker = Arc::new(WorkerState {
        registered: registered.clone(),
        receipts: Mutex::new(receipts.into()),
        selected: Mutex::new(None),
        pending: Mutex::new(BTreeSet::new()),
        retired: Mutex::new(BTreeSet::new()),
        removed: Mutex::new(Vec::new()),
        contradictory: Mutex::new(None),
        advertised: Mutex::new(VecDeque::new()),
        identities: Mutex::new(VecDeque::new()),
        preflights: AtomicUsize::new(0),
        reject_preflight: AtomicBool::new(false),
    });
    let (client, registry, _) = setup(ctx, registered, Vec::new(), Some(worker.clone()), None);
    (client, registry, worker)
}

pub(in super::super) async fn program_client(
    ctx: &Ctx,
    registered: RegisteredHost,
    id: SandboxId,
    name: SlaveName,
) -> (NamedHostClient, Arc<dyn HostRegistry>) {
    let route = SandboxRoute {
        host: registered.registration.name.clone(),
        identity: registered.identity.clone(),
        name,
        id: id.clone(),
    };
    let (client, registry, _) = setup(
        ctx,
        registered,
        Vec::new(),
        None,
        Some(Arc::new(ProgramStop { id })),
    );
    registry.insert_route(route).await.unwrap();
    (client, registry)
}

fn setup(
    ctx: &Ctx,
    registered: RegisteredHost,
    cleanup: Vec<WorkerCleanupCandidate>,
    worker: Option<Arc<WorkerState>>,
    program: Option<Arc<ProgramStop>>,
) -> (NamedHostClient, Arc<dyn HostRegistry>, Arc<AtomicUsize>) {
    let limits = SandboxLimits::default();
    let receiver = Arc::new(Receiver {
        ctx: ctx.clone(),
        filesystem: Arc::new(MemoryFs::new(ctx.clone())),
        limits,
        receipt: Mutex::new(None),
        digests: Mutex::new(None),
        cleanup,
        worker,
        program,
    });
    let owned = ctx.fork();
    let credential_reads = Arc::new(AtomicUsize::new(0));
    let registry: Arc<dyn HostRegistry> =
        Arc::new(Registry(Mutex::default(), Some(registered.clone())));
    owned.store(NamedHostServices {
        registry: registry.clone(),
        credentials: Arc::new(Credentials(Arc::clone(&credential_reads))),
        transport: Arc::new(PersonalTransport {
            receiver,
            registered,
        }),
    });
    (
        NamedHostClient::from_ctx(&owned).unwrap(),
        registry,
        credential_reads,
    )
}

pub(in super::super) struct WorkerState {
    registered: RegisteredHost,
    receipts: Mutex<VecDeque<SandboxId>>,
    selected: Mutex<Option<WorkloadResult>>,
    pending: Mutex<BTreeSet<SandboxId>>,
    retired: Mutex<BTreeSet<SandboxId>>,
    pub(in super::super) removed: Mutex<Vec<SandboxId>>,
    pub(in super::super) contradictory: Mutex<Option<SandboxId>>,
    pub(in super::super) advertised: Mutex<VecDeque<Option<WorkloadCapabilities>>>,
    pub(in super::super) identities: Mutex<VecDeque<HostIdentity>>,
    pub(in super::super) preflights: AtomicUsize,
    pub(in super::super) reject_preflight: AtomicBool,
}

impl WorkerState {
    pub(super) fn preflight(&self) -> SandboxResult<Option<SandboxId>> {
        self.preflights.fetch_add(1, Ordering::Relaxed);
        if self.reject_preflight.load(Ordering::Relaxed) {
            return Err(SandboxError::UnsupportedCapability {
                capability: "the exact requested Worker format".into(),
            }
            .into());
        }
        Ok(self.selected_id())
    }

    fn advertised(&self) -> Option<WorkloadCapabilities> {
        self.advertised
            .lock()
            .unwrap()
            .pop_front()
            .unwrap_or_else(|| Some(default_capabilities()))
    }

    pub(in super::super) fn selected_id(&self) -> Option<SandboxId> {
        self.selected
            .lock()
            .unwrap()
            .as_ref()
            .map(|selected| selected.id.clone())
    }

    pub(super) fn receive(&self, workload: WorkerWorkload, bytes: &[u8]) -> WorkloadResult {
        assert_eq!(workload.project, self.registered.identity);
        assert_eq!(workload.name.as_str(), "web");
        assert_eq!(workload.modules.len(), 2);
        let mut offset = 0;
        for module in workload.modules {
            let end = offset + usize::try_from(module.artifact.length).unwrap();
            let expected: &[u8] = match module.content_type.as_str() {
                "application/javascript+module" => b"export default {};",
                "application/wasm" => b"\0asm\x01\0\0\0",
                other => panic!("unexpected module type {other}"),
            };
            assert_eq!(&bytes[offset..end], expected);
            assert_eq!(
                module.artifact.sha256,
                format!("{:x}", Sha256::digest(expected))
            );
            offset = end;
        }
        assert_eq!(offset, bytes.len());
        WorkloadResult {
            id: self.receipts.lock().unwrap().pop_front().unwrap(),
            service_address: None,
        }
    }

    pub(super) fn stage(&self, id: &SandboxId) -> WorkloadReceipt {
        self.reserve(id.clone());
        let mut receipt = WorkloadReceipt::new(id.to_string());
        receipt.worker_destination = Some(self.destination(id));
        receipt
    }

    pub(super) fn select(&self, receipt: WorkloadReceipt) -> WorkloadResult {
        let id = receipt.id.parse().unwrap();
        let destination = self.destination(&id);
        assert_eq!(receipt.worker_destination, Some(destination.clone()));
        let publication = receipt.worker_publication.unwrap();
        assert_eq!(publication.address, destination.address);
        assert_eq!(publication.deployment, "first");
        assert!(self.pending.lock().unwrap().remove(&id));
        let result = WorkloadResult {
            id,
            service_address: Some(destination.address),
        };
        if let Some(previous) = self.selected.lock().unwrap().replace(result.clone()) {
            self.retired.lock().unwrap().insert(previous.id);
        }
        result
    }

    pub(super) fn claim(&self, request: WorkerCleanupRequest) -> WorkerCleanupBatch {
        assert_eq!(request.name.as_str(), "web");
        if let Some(receipt) = self.contradictory.lock().unwrap().take() {
            return WorkerCleanupBatch {
                candidates: vec![WorkerCleanupCandidate {
                    destination: self.destination(&receipt),
                    receipt,
                }],
                pending: Vec::new(),
            };
        }
        let mut pending = self.pending.lock().unwrap();
        let mut retired = self.retired.lock().unwrap();
        if let Some(receipt) = request.abandon {
            assert_ne!(Some(&receipt), self.selected_id().as_ref());
            assert!(pending.remove(&receipt));
            retired.insert(receipt);
        }
        let candidates = retired
            .iter()
            .map(|receipt| WorkerCleanupCandidate {
                destination: self.destination(receipt),
                receipt: receipt.clone(),
            })
            .collect();
        let pending = pending
            .iter()
            .map(|id| WorkerCleanupCandidate {
                receipt: id.clone(),
                destination: self.destination(id),
            })
            .collect();
        WorkerCleanupBatch {
            candidates,
            pending,
        }
    }

    pub(super) fn status(&self, receipt: &WorkloadReceipt) -> WorkloadStatus {
        if let Some(selected) = self.selected.lock().unwrap().as_ref() {
            if selected.id.as_str() == receipt.id {
                return WorkloadStatus::Ready(selected.clone());
            }
        }
        let id = receipt.id.parse().unwrap();
        if self.pending.lock().unwrap().contains(&id) {
            return WorkloadStatus::Pending;
        }
        WorkloadStatus::Failed
    }

    pub(in super::super) fn reserve(&self, id: SandboxId) {
        assert!(self.pending.lock().unwrap().insert(id));
    }

    pub(super) fn ack(&self, request: WorkerCleanupAck) {
        assert_eq!(request.name.as_str(), "web");
        assert!(self.retired.lock().unwrap().remove(&request.receipt));
        self.removed.lock().unwrap().push(request.receipt);
    }

    pub(in super::super) fn destination(&self, id: &SandboxId) -> WorkerPublicationDestination {
        let (host, url) = self
            .registered
            .registration
            .endpoint
            .personal_plane()
            .unwrap();
        WorkerPublicationDestination::for_receipt(host, &self.registered.identity, url, id).unwrap()
    }
}

pub(super) struct ProgramStop {
    pub(super) id: SandboxId,
}

impl SandboxOps for ProgramStop {
    fn info(&self) -> SandboxInfo {
        SandboxInfo {
            id: self.id.to_string(),
            driver: DriverId::CloudflareContainer,
            state: SandboxState::Ready,
            created_unix_ms: 0,
            expires_at_unix_ms: None,
            slave: None,
            labels: BTreeMap::new(),
            manifest: None,
        }
    }

    fn exec(&self, _: Command) -> BoxFuture<'_, SandboxResult<ExecHandle>> {
        panic!("the fixture only reports the Python container driver");
    }

    fn run(&self, _: Command) -> BoxFuture<'_, SandboxResult<ExecOutput>> {
        panic!("the fixture only reports the Python container driver");
    }

    fn write_file(
        &self,
        _: String,
        _: u32,
        _: foundation_sandbox::shared::BoxByteStream,
    ) -> BoxFuture<'_, SandboxResult<u64>> {
        panic!("the fixture only reports the Python container driver");
    }

    fn read_file(&self, _: String) -> BoxFuture<'_, SandboxResult<FileStream>> {
        panic!("the fixture only reports the Python container driver");
    }

    fn unpack(
        &self,
        _: String,
        _: UnpackOptions,
        _: foundation_sandbox::shared::BoxByteStream,
    ) -> BoxFuture<'_, SandboxResult<UnpackReport>> {
        panic!("the fixture only reports the Python container driver");
    }

    fn stop(&self) -> BoxFuture<'_, SandboxResult<ExitReport>> {
        panic!("the client stops through its verified provider");
    }

    fn kill(&self) -> BoxFuture<'_, SandboxResult<ExitReport>> {
        panic!("the client kills through its verified provider");
    }

    fn calls(&self) -> Arc<dyn ExecFileCalls> {
        panic!("the fixture only reports the Python container driver");
    }
}

struct Credentials(Arc<AtomicUsize>);

#[async_trait::async_trait]
impl HostCredentials for Credentials {
    async fn read(&self, _: &str) -> Result<Secret, NamedHostError> {
        panic!("the credential requires a verified endpoint");
    }

    async fn read_for(&self, _: &HostEndpoint, _: &str) -> Result<Secret, NamedHostError> {
        self.0.fetch_add(1, Ordering::Relaxed);
        Ok(Secret::new("personal-session".to_owned()))
    }
}

struct PersonalTransport {
    receiver: Arc<Receiver>,
    registered: RegisteredHost,
}

fn default_capabilities() -> WorkloadCapabilities {
    WorkloadCapabilities {
        workers: WorkerWorkloadFormat::ALL.to_vec(),
        ..Default::default()
    }
}

#[async_trait::async_trait]
impl HostTransport for PersonalTransport {
    async fn local(&self) -> Result<HostSession, NamedHostError> {
        panic!("the fixture requires a saved personal host");
    }

    async fn connect(
        &self,
        endpoint: &HostEndpoint,
        credential: Secret,
    ) -> Result<HostSession, NamedHostError> {
        assert_eq!(endpoint, &self.registered.registration.endpoint);
        assert_eq!(credential.expose(), "personal-session");
        let (host, _) = endpoint.personal_plane().unwrap();
        let identity = self
            .receiver
            .worker
            .as_ref()
            .and_then(|worker| worker.identities.lock().unwrap().pop_front())
            .unwrap_or_else(|| self.registered.identity.clone());
        Ok(HostSession {
            identity: identity.clone(),
            probe: ProbeResponse {
                reports: Vec::new(),
                host_identity: Some(identity),
                personal_host: Some(host.clone()),
                guest_arch: Some(GuestArch::X86_64),
                workload_capabilities: self.receiver.worker.as_ref().map_or_else(
                    || Some(default_capabilities()),
                    |worker| worker.advertised(),
                ),
            },
            provider: self.receiver.clone(),
        })
    }
}
