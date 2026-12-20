use super::*;
use foundation_sandbox::host_client::HostCredentials;
use foundation_sandbox::shared::guest_deploy::WorkloadStatus;
use foundation_sandbox::shared::worker_workload::{
    WorkerCleanupAck, WorkerCleanupBatch, WorkerCleanupCandidate, WorkerCleanupRequest,
    WorkerPublicationDestination, WorkerWorkload,
};
use sha2::{Digest as _, Sha256};
use std::collections::{BTreeSet, VecDeque};
use std::sync::atomic::{AtomicUsize, Ordering};

pub(in super::super) fn personal_client(
    ctx: &Ctx,
    registered: RegisteredHost,
    cleanup: Vec<WorkerCleanupCandidate>,
) -> (NamedHostClient, Arc<AtomicUsize>) {
    let (client, _, reads) = setup(ctx, registered, cleanup, None);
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
        removed: Mutex::new(Vec::new()),
    });
    let (client, registry, _) = setup(ctx, registered, Vec::new(), Some(worker.clone()));
    (client, registry, worker)
}

fn setup(
    ctx: &Ctx,
    registered: RegisteredHost,
    cleanup: Vec<WorkerCleanupCandidate>,
    worker: Option<Arc<WorkerState>>,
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
    pub(in super::super) removed: Mutex<Vec<SandboxId>>,
}

impl WorkerState {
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
        *self.selected.lock().unwrap() = Some(result.clone());
        result
    }

    pub(super) fn claim(&self, request: WorkerCleanupRequest) -> WorkerCleanupBatch {
        assert_eq!(request.name.as_str(), "web");
        let mut pending = self.pending.lock().unwrap();
        let candidates = request
            .abandon
            .into_iter()
            .map(|receipt| {
                assert_ne!(Some(&receipt), self.selected_id().as_ref());
                assert!(pending.remove(&receipt));
                WorkerCleanupCandidate {
                    destination: self.destination(&receipt),
                    receipt,
                }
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

    pub(super) fn status(&self, receipt: WorkloadReceipt) -> WorkloadStatus {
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
        Ok(HostSession {
            identity: self.registered.identity.clone(),
            probe: ProbeResponse {
                reports: Vec::new(),
                host_identity: Some(self.registered.identity.clone()),
                personal_host: Some(host.clone()),
                guest_arch: None,
            },
            provider: self.receiver.clone(),
        })
    }
}
