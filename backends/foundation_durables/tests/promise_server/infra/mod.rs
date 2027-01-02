//! Shared test infrastructure and transport drivers for `foundation_durables` acceptance specs.

#![allow(dead_code)]

use core::future::Future;
use core::pin::Pin;
use core::time::Duration;
use foundation_compact::crypto::{
    ActorPublicKey, ActorSigner, Blake3Hasher, RequestSignature, SignatureVerifier, SigningError,
};
use foundation_connectrpc::testing::{MemNetwork, MemTransport};
#[cfg(feature = "h3")]
use foundation_connectrpc::H3Transport;
use foundation_connectrpc::{H1Transport, H2Transport, Transport};
use foundation_context::{Clock, Ctx};
use foundation_core::durable::promises::shared::{
    AncestrySnapshot, AuditEventPage, AuditEventQuery, CancelPromiseRequest,
    CanonicalSigningPayload, ClearQuarantineRequest, CreateOutcome, CreatePromiseRequest,
    CreateScheduleOutcome, CreateScheduleRequest, CreateTaskRequest, DeadLetterPage,
    DeadLetterQuery, DeleteScheduleRequest, LockTaskRequest, MemoryPromiseStore,
    OperationalMetrics, OperationalMetricsQuery, PauseScheduleRequest, Promise, PromiseConfig,
    PromiseId, PromiseTransport, QuarantineAlert, QuarantineAlertSink, QuarantineListQuery,
    QuarantinePage, QuarantineRecord, ReleaseLockRequest, RenewLeaseRequest, ResumeScheduleRequest,
    Schedule, ScheduleId, ScheduleListQuery, SchedulePage, SettlePromiseRequest, SettleTaskRequest,
    SignedRequest, TickSchedulesReport, TriggerOutcome, TriggerPromiseRequest,
    UpdateDocumentRequest,
};
use foundation_core::valtron::SimulatedClock;
use foundation_durables::promises::{
    promise_router, HttpJsonResponse, NativeProtocolMode, PromiseJsonRouter, PromiseNativeServer,
    PromiseNativeServerConfig, PromiseNativeServerHandle, PromiseServer, PromiseServerConfig,
    PromiseServerError, RegisterWorkerPayload, RemotePromiseTransport,
    RemotePromiseTransportConfig, WorkerNotifier, WorkerRegistration,
};
use foundation_netio::HttpClientBuilder;
#[cfg(feature = "h3")]
use foundation_netio::quic::client_config_trusting_pem;
use std::collections::BTreeMap;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::{Arc, Mutex, OnceLock};

#[cfg(feature = "h3")]
const TEST_QUIC_CERT_PEM: &[u8] =
    include_bytes!("../../../../foundation_netio/tests/fixtures/quic_cert.pem");
#[cfg(feature = "h3")]
const TEST_QUIC_KEY_PEM: &[u8] =
    include_bytes!("../../../../foundation_netio/tests/fixtures/quic_key.pem");
#[cfg(feature = "h3")]
const TEST_QUIC_CA_PEM: &[u8] =
    include_bytes!("../../../../foundation_netio/tests/fixtures/quic_ca.pem");

/// Boxed future returned by [`PromiseTransportDriver`] operations.
pub type DriverFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// Named actor identities used across acceptance scenarios.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActorRole {
    /// Workflow requester identity.
    Requester,
    /// Primary worker identity.
    WorkerA,
    /// Secondary worker identity for contention and fence checks.
    WorkerB,
    /// Unregistered identity whose signatures fail verification.
    Untrusted,
}

/// Transport mode exercised by a [`PromiseTransportDriver`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransportKind {
    /// In-process `ConnectRPC` handler transport.
    InProcessConnectRpc,
    /// Live HTTP/1.1 `ConnectRPC` server and `H1Transport`.
    Http1,
    /// Live HTTP/2 `ConnectRPC` server and `H2Transport`.
    Http2,
    /// Live HTTP/3 `ConnectRPC` server and `H3Transport`.
    #[cfg(feature = "h3")]
    Http3,
    /// Plain HTTP/JSON router (`/v1/*` and `/healthz`).
    PlainHttpJson,
}

/// Deterministic test signer backed by BLAKE3 keyed hashing.
#[derive(Clone, Debug)]
pub struct TestActorSigner {
    actor_name: String,
    public_key: ActorPublicKey,
    secret_key: [u8; 32],
}

impl TestActorSigner {
    /// Derives a deterministic signer from `actor_name`.
    #[must_use]
    pub fn from_name(actor_name: impl Into<String>) -> Self {
        let actor_name = actor_name.into();
        let secret_key =
            Blake3Hasher::hash_bytes(format!("promise-secret::{actor_name}").as_bytes());
        let public_bytes =
            Blake3Hasher::hash_bytes(format!("promise-public::{actor_name}").as_bytes());
        Self {
            actor_name,
            public_key: ActorPublicKey::new(public_bytes.to_vec()),
            secret_key,
        }
    }

    /// Returns the actor label.
    #[must_use]
    pub fn actor_name(&self) -> &str {
        &self.actor_name
    }

    #[must_use]
    const fn secret_key(&self) -> [u8; 32] {
        self.secret_key
    }

    #[must_use]
    fn mac(secret_key: [u8; 32], message: &[u8]) -> [u8; 32] {
        let mut combined = Vec::with_capacity(32 + message.len());
        combined.extend_from_slice(&secret_key);
        combined.extend_from_slice(message);
        Blake3Hasher::hash_bytes(&combined)
    }
}

impl ActorSigner for TestActorSigner {
    fn public_key(&self) -> &ActorPublicKey {
        &self.public_key
    }

    fn sign(&self, message: &[u8]) -> Result<RequestSignature, SigningError> {
        let mac = Self::mac(self.secret_key, message);
        Ok(RequestSignature::new(mac.to_vec()))
    }
}

/// Deterministic test verifier matching [`TestActorSigner`] keys.
#[derive(Clone, Debug, Default)]
pub struct TestSignatureVerifier {
    keys: Arc<Mutex<BTreeMap<Vec<u8>, [u8; 32]>>>,
}

impl TestSignatureVerifier {
    /// Creates an empty test verifier.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers `signer` so requests signed by it verify cleanly.
    ///
    /// # Panics
    ///
    /// Panics if the internal mutex is poisoned.
    pub fn register(&self, signer: &TestActorSigner) {
        let mut guard = self.keys.lock().expect("verifier mutex poisoned");
        guard.insert(signer.public_key().as_bytes().to_vec(), signer.secret_key());
    }
}

impl SignatureVerifier for TestSignatureVerifier {
    fn verify(
        &self,
        public_key: &ActorPublicKey,
        message: &[u8],
        signature: &RequestSignature,
    ) -> Result<(), SigningError> {
        let secret_key = {
            let guard = self.keys.lock().expect("verifier mutex poisoned");
            *guard
                .get(public_key.as_bytes())
                .ok_or(SigningError::InvalidKey)?
        };
        let expected = TestActorSigner::mac(secret_key, message);
        if signature.as_bytes() == expected {
            Ok(())
        } else {
            Err(SigningError::InvalidSignature)
        }
    }
}

/// Test [`WorkerNotifier`] recording every `(notify_endpoint, promise_id)` push.
#[derive(Clone, Default)]
pub struct RecordingWorkerNotifier {
    events: Arc<Mutex<Vec<(String, PromiseId)>>>,
}

impl RecordingWorkerNotifier {
    /// Returns a snapshot of all recorded `(notify_endpoint, promise_id)` pushes.
    ///
    /// # Panics
    ///
    /// Panics if the internal mutex is poisoned.
    #[must_use]
    pub fn snapshot(&self) -> Vec<(String, PromiseId)> {
        self.events.lock().expect("notifier mutex poisoned").clone()
    }
}

impl WorkerNotifier for RecordingWorkerNotifier {
    fn notify_task_ready<'a>(
        &'a self,
        notify_endpoint: &'a str,
        promise_id: PromiseId,
    ) -> futures::future::BoxFuture<'a, ()> {
        let events = Arc::clone(&self.events);
        let endpoint = notify_endpoint.to_owned();
        Box::pin(async move {
            let mut guard = events.lock().expect("notifier mutex poisoned");
            guard.push((endpoint, promise_id));
        })
    }
}

/// Test [`QuarantineAlertSink`] recording every emitted [`QuarantineAlert`].
#[derive(Clone, Default)]
pub struct RecordingQuarantineAlertSink {
    alerts: Arc<Mutex<Vec<QuarantineAlert>>>,
}

impl RecordingQuarantineAlertSink {
    /// Returns a snapshot of all recorded [`QuarantineAlert`] values.
    ///
    /// # Panics
    ///
    /// Panics if the internal mutex is poisoned.
    #[must_use]
    pub fn snapshot(&self) -> Vec<QuarantineAlert> {
        self.alerts
            .lock()
            .expect("alert sink mutex poisoned")
            .clone()
    }
}

impl QuarantineAlertSink for RecordingQuarantineAlertSink {
    fn on_alert(&self, alert: QuarantineAlert) {
        let mut guard = self.alerts.lock().expect("alert sink mutex poisoned");
        guard.push(alert);
    }
}

/// Shared simulated clock, signers, and authoritative [`PromiseServer`] fixture.
pub struct ServerTestHarness {
    /// Simulated clock injected into `Ctx`.
    pub clock: Arc<SimulatedClock>,
    /// Context bundle carrying `clock`.
    pub ctx: Ctx,
    /// Shared signature verifier.
    pub verifier: Arc<TestSignatureVerifier>,
    /// Requester signer.
    pub requester: TestActorSigner,
    /// Worker A signer.
    pub worker_a: TestActorSigner,
    /// Worker B signer.
    pub worker_b: TestActorSigner,
    /// Unregistered signer for invalid-signature tests.
    pub untrusted: TestActorSigner,
    /// Backing in-memory promise store.
    pub store: Arc<MemoryPromiseStore>,
    /// Recording worker notifier attached to `server`.
    pub notifier: Arc<RecordingWorkerNotifier>,
    /// Recording quarantine alert sink attached to `store`.
    pub alert_sink: Arc<RecordingQuarantineAlertSink>,
    /// Authoritative promise server core.
    pub server: Arc<PromiseServer<MemoryPromiseStore>>,
}

impl ServerTestHarness {
    /// Creates a new harness with default store and server configuration.
    #[must_use]
    pub fn new() -> Self {
        Self::with_configs(PromiseConfig::default(), PromiseServerConfig::default())
    }

    /// Creates a new harness with explicit store and server configuration.
    #[must_use]
    pub fn with_configs(store_config: PromiseConfig, server_config: PromiseServerConfig) -> Self {
        let clock = Arc::new(SimulatedClock::new(Duration::from_secs(1_700_000_000)));
        let clock_dyn: Arc<dyn Clock> = clock.clone();
        let ctx = Ctx::fixed(clock_dyn);
        let requester = TestActorSigner::from_name("requester");
        let worker_a = TestActorSigner::from_name("worker-a");
        let worker_b = TestActorSigner::from_name("worker-b");
        let untrusted = TestActorSigner::from_name("untrusted");
        let verifier = Arc::new(TestSignatureVerifier::new());
        verifier.register(&requester);
        verifier.register(&worker_a);
        verifier.register(&worker_b);

        let alert_sink = Arc::new(RecordingQuarantineAlertSink::default());
        let store = Arc::new(
            MemoryPromiseStore::new(&ctx, verifier.clone(), store_config)
                .with_quarantine_alert_sink(alert_sink.clone()),
        );
        let notifier = Arc::new(RecordingWorkerNotifier::default());
        let server = Arc::new(
            PromiseServer::new(store.clone(), ctx.fork(), verifier.clone(), server_config)
                .with_notifier(notifier.clone()),
        );
        Self {
            clock,
            ctx,
            verifier,
            requester,
            worker_a,
            worker_b,
            untrusted,
            store,
            notifier,
            alert_sink,
            server,
        }
    }

    /// Returns current simulated Coordinated Universal Time (UTC) unix milliseconds.
    #[must_use]
    pub fn now_ms(&self) -> u64 {
        u64::try_from(foundation_compact::time::unix_millis(self.clock.wall_now())).unwrap_or(0)
    }

    /// Advances the simulated clock by `delta_ms` milliseconds.
    pub fn advance_ms(&self, delta_ms: u64) {
        let delta = Duration::from_millis(delta_ms);
        self.clock.advance(delta);
        self.clock.advance_wall(delta);
    }

    /// Returns the signer for `role`.
    #[must_use]
    pub const fn signer(&self, role: ActorRole) -> &TestActorSigner {
        match role {
            ActorRole::Requester => &self.requester,
            ActorRole::WorkerA => &self.worker_a,
            ActorRole::WorkerB => &self.worker_b,
            ActorRole::Untrusted => &self.untrusted,
        }
    }

    /// Signs `payload` with the signer for `role`.
    ///
    /// # Panics
    ///
    /// Panics if signing fails.
    #[must_use]
    pub fn sign<T: CanonicalSigningPayload>(
        &self,
        role: ActorRole,
        payload: T,
    ) -> SignedRequest<T> {
        SignedRequest::sign(self.signer(role), payload).expect("sign request")
    }
}

impl Default for ServerTestHarness {
    fn default() -> Self {
        Self::new()
    }
}

/// Transport-agnostic driver contract for running one acceptance suite across
/// In-Process `ConnectRPC`, HTTP/1.1, HTTP/2, HTTP/3, and Plain HTTP/JSON.
pub trait PromiseTransportDriver: Send + Sync {
    /// Returns the transport kind implemented by this driver.
    fn kind(&self) -> TransportKind;

    /// Returns a reference to the underlying test harness.
    fn harness(&self) -> &ServerTestHarness;

    /// Rebuilds the driver with explicit store and server configuration.
    fn reconfigure(&mut self, store_config: PromiseConfig, server_config: PromiseServerConfig);

    /// Returns a [`RemotePromiseTransport`] connected through this driver.
    fn remote_transport(&self) -> Arc<RemotePromiseTransport>;

    /// Executes `create_promise` through this driver.
    fn create_promise(
        &self,
        req: SignedRequest<CreatePromiseRequest>,
    ) -> DriverFuture<
        '_,
        Result<CreateOutcome, foundation_core::durable::promises::shared::PromiseStoreError>,
    > {
        let transport = self.remote_transport();
        Box::pin(async move { transport.create_promise(req).await })
    }

    /// Executes `create_task` through this driver.
    fn create_task(
        &self,
        req: SignedRequest<CreateTaskRequest>,
    ) -> DriverFuture<
        '_,
        Result<CreateOutcome, foundation_core::durable::promises::shared::PromiseStoreError>,
    > {
        let transport = self.remote_transport();
        Box::pin(async move { transport.create_task(req).await })
    }

    /// Executes `get_by_id` through this driver.
    fn get_by_id(
        &self,
        id: PromiseId,
    ) -> DriverFuture<
        '_,
        Result<Option<Promise>, foundation_core::durable::promises::shared::PromiseStoreError>,
    > {
        let transport = self.remote_transport();
        Box::pin(async move { transport.get_by_id(id).await })
    }

    /// Executes `get_by_name` through this driver.
    fn get_by_name<'a>(
        &'a self,
        unique_name: &'a str,
    ) -> DriverFuture<
        'a,
        Result<Option<Promise>, foundation_core::durable::promises::shared::PromiseStoreError>,
    > {
        let transport = self.remote_transport();
        Box::pin(async move { transport.get_by_name(unique_name).await })
    }

    /// Executes `lock_task` through this driver.
    fn lock_task(
        &self,
        req: SignedRequest<LockTaskRequest>,
    ) -> DriverFuture<
        '_,
        Result<Promise, foundation_core::durable::promises::shared::PromiseStoreError>,
    > {
        let transport = self.remote_transport();
        Box::pin(async move { transport.lock_task(req).await })
    }

    /// Executes `renew_lease` through this driver.
    fn renew_lease(
        &self,
        req: SignedRequest<RenewLeaseRequest>,
    ) -> DriverFuture<
        '_,
        Result<Promise, foundation_core::durable::promises::shared::PromiseStoreError>,
    > {
        let transport = self.remote_transport();
        Box::pin(async move { transport.renew_lease(req).await })
    }

    /// Executes `release_lock` through this driver.
    fn release_lock(
        &self,
        req: SignedRequest<ReleaseLockRequest>,
    ) -> DriverFuture<
        '_,
        Result<Promise, foundation_core::durable::promises::shared::PromiseStoreError>,
    > {
        let transport = self.remote_transport();
        Box::pin(async move { transport.release_lock(req).await })
    }

    /// Executes `settle_promise` through this driver.
    fn settle_promise(
        &self,
        req: SignedRequest<SettlePromiseRequest>,
    ) -> DriverFuture<
        '_,
        Result<Promise, foundation_core::durable::promises::shared::PromiseStoreError>,
    > {
        let transport = self.remote_transport();
        Box::pin(async move { transport.settle_promise(req).await })
    }

    /// Executes `settle_task` through this driver.
    fn settle_task(
        &self,
        req: SignedRequest<SettleTaskRequest>,
    ) -> DriverFuture<
        '_,
        Result<Promise, foundation_core::durable::promises::shared::PromiseStoreError>,
    > {
        let transport = self.remote_transport();
        Box::pin(async move { transport.settle_task(req).await })
    }

    /// Executes `cancel` through this driver.
    fn cancel(
        &self,
        req: SignedRequest<CancelPromiseRequest>,
    ) -> DriverFuture<
        '_,
        Result<Promise, foundation_core::durable::promises::shared::PromiseStoreError>,
    > {
        let transport = self.remote_transport();
        Box::pin(async move { transport.cancel(req).await })
    }

    /// Executes `expire_deadline` through this driver.
    fn expire_deadline(
        &self,
        id: PromiseId,
    ) -> DriverFuture<
        '_,
        Result<Promise, foundation_core::durable::promises::shared::PromiseStoreError>,
    > {
        let transport = self.remote_transport();
        Box::pin(async move { transport.expire_deadline(id).await })
    }

    /// Executes `update_document` through this driver.
    fn update_document(
        &self,
        req: SignedRequest<UpdateDocumentRequest>,
    ) -> DriverFuture<
        '_,
        Result<Promise, foundation_core::durable::promises::shared::PromiseStoreError>,
    > {
        let transport = self.remote_transport();
        Box::pin(async move { transport.update_document(req).await })
    }

    /// Executes `wait_settled` (`WatchPromise`) through this driver.
    fn wait_settled(
        &self,
        id: PromiseId,
    ) -> DriverFuture<
        '_,
        Result<Promise, foundation_core::durable::promises::shared::PromiseStoreError>,
    > {
        let transport = self.remote_transport();
        Box::pin(async move { transport.wait_settled(id).await })
    }

    /// Executes `list_audit_events` through this driver.
    fn list_audit_events(
        &self,
        query: AuditEventQuery,
    ) -> DriverFuture<
        '_,
        Result<AuditEventPage, foundation_core::durable::promises::shared::PromiseStoreError>,
    > {
        let transport = self.remote_transport();
        Box::pin(async move { transport.list_audit_events(query).await })
    }

    /// Executes `poll_pending_task` through this driver.
    fn poll_pending_task(
        &self,
        capabilities: &[(String, String)],
    ) -> DriverFuture<
        '_,
        Result<Option<Promise>, foundation_core::durable::promises::shared::PromiseStoreError>,
    > {
        let transport = self.remote_transport();
        let caps = capabilities.to_vec();
        Box::pin(async move { transport.poll_pending_task(&caps).await })
    }

    /// Executes `register_worker` through this driver.
    fn register_worker(
        &self,
        req: SignedRequest<RegisterWorkerPayload>,
    ) -> DriverFuture<'_, Result<WorkerRegistration, PromiseServerError>> {
        let transport = self.remote_transport();
        Box::pin(async move { transport.register_worker(req).await })
    }

    /// Executes `register_worker_with_endpoint` through this driver.
    fn register_worker_with_endpoint(
        &self,
        req: SignedRequest<RegisterWorkerPayload>,
        notify_endpoint: Option<String>,
    ) -> DriverFuture<'_, Result<WorkerRegistration, PromiseServerError>> {
        let transport = self.remote_transport();
        Box::pin(async move {
            transport
                .register_worker_with_endpoint(req, notify_endpoint)
                .await
        })
    }

    /// Executes `list_worker_capabilities` through this driver.
    fn list_worker_capabilities(
        &self,
    ) -> DriverFuture<'_, Result<Vec<WorkerRegistration>, PromiseServerError>> {
        let transport = self.remote_transport();
        Box::pin(async move { transport.list_worker_capabilities().await })
    }

    /// Executes `create_schedule` through this driver.
    fn create_schedule(
        &self,
        req: SignedRequest<CreateScheduleRequest>,
    ) -> DriverFuture<
        '_,
        Result<
            CreateScheduleOutcome,
            foundation_core::durable::promises::shared::PromiseStoreError,
        >,
    > {
        let transport = self.remote_transport();
        Box::pin(async move { transport.create_schedule(req).await })
    }

    /// Executes `get_schedule_by_id` through this driver.
    fn get_schedule_by_id(
        &self,
        id: ScheduleId,
    ) -> DriverFuture<
        '_,
        Result<Option<Schedule>, foundation_core::durable::promises::shared::PromiseStoreError>,
    > {
        let transport = self.remote_transport();
        Box::pin(async move { transport.get_schedule_by_id(id).await })
    }

    /// Executes `get_schedule_by_name` through this driver.
    fn get_schedule_by_name<'a>(
        &'a self,
        unique_name: &'a str,
    ) -> DriverFuture<
        'a,
        Result<Option<Schedule>, foundation_core::durable::promises::shared::PromiseStoreError>,
    > {
        let transport = self.remote_transport();
        Box::pin(async move { transport.get_schedule_by_name(unique_name).await })
    }

    /// Executes `pause_schedule` through this driver.
    fn pause_schedule(
        &self,
        req: SignedRequest<PauseScheduleRequest>,
    ) -> DriverFuture<
        '_,
        Result<Schedule, foundation_core::durable::promises::shared::PromiseStoreError>,
    > {
        let transport = self.remote_transport();
        Box::pin(async move { transport.pause_schedule(req).await })
    }

    /// Executes `resume_schedule` through this driver.
    fn resume_schedule(
        &self,
        req: SignedRequest<ResumeScheduleRequest>,
    ) -> DriverFuture<
        '_,
        Result<Schedule, foundation_core::durable::promises::shared::PromiseStoreError>,
    > {
        let transport = self.remote_transport();
        Box::pin(async move { transport.resume_schedule(req).await })
    }

    /// Executes `delete_schedule` through this driver.
    fn delete_schedule(
        &self,
        req: SignedRequest<DeleteScheduleRequest>,
    ) -> DriverFuture<
        '_,
        Result<Schedule, foundation_core::durable::promises::shared::PromiseStoreError>,
    > {
        let transport = self.remote_transport();
        Box::pin(async move { transport.delete_schedule(req).await })
    }

    /// Executes `list_schedules` through this driver.
    fn list_schedules(
        &self,
        query: ScheduleListQuery,
    ) -> DriverFuture<
        '_,
        Result<SchedulePage, foundation_core::durable::promises::shared::PromiseStoreError>,
    > {
        let transport = self.remote_transport();
        Box::pin(async move { transport.list_schedules(query).await })
    }

    /// Executes `tick_schedules` through this driver.
    fn tick_schedules(
        &self,
    ) -> DriverFuture<
        '_,
        Result<TickSchedulesReport, foundation_core::durable::promises::shared::PromiseStoreError>,
    > {
        let transport = self.remote_transport();
        Box::pin(async move { transport.tick_schedules().await })
    }

    /// Executes `get_quarantine` through this driver.
    fn get_quarantine<'a>(
        &'a self,
        action_name: &'a str,
        version: &'a str,
        scope_key: &'a str,
    ) -> DriverFuture<
        'a,
        Result<
            Option<QuarantineRecord>,
            foundation_core::durable::promises::shared::PromiseStoreError,
        >,
    > {
        let transport = self.remote_transport();
        Box::pin(async move {
            transport
                .get_quarantine(action_name, version, scope_key)
                .await
        })
    }

    /// Executes `list_quarantines` through this driver.
    fn list_quarantines(
        &self,
        query: QuarantineListQuery,
    ) -> DriverFuture<
        '_,
        Result<QuarantinePage, foundation_core::durable::promises::shared::PromiseStoreError>,
    > {
        let transport = self.remote_transport();
        Box::pin(async move { transport.list_quarantines(query).await })
    }

    /// Executes `clear_quarantine` through this driver.
    fn clear_quarantine(
        &self,
        req: SignedRequest<ClearQuarantineRequest>,
    ) -> DriverFuture<
        '_,
        Result<
            Option<QuarantineRecord>,
            foundation_core::durable::promises::shared::PromiseStoreError,
        >,
    > {
        let transport = self.remote_transport();
        Box::pin(async move { transport.clear_quarantine(req).await })
    }

    /// Executes `get_ancestry_latest` through this driver.
    fn get_ancestry_latest<'a>(
        &'a self,
        ancestry_group_id: &'a str,
        exclude_promise_id: Option<PromiseId>,
    ) -> DriverFuture<
        'a,
        Result<AncestrySnapshot, foundation_core::durable::promises::shared::PromiseStoreError>,
    > {
        let transport = self.remote_transport();
        Box::pin(async move {
            transport
                .get_ancestry_latest(ancestry_group_id, exclude_promise_id)
                .await
        })
    }

    /// Executes `trigger_promise` through this driver.
    fn trigger_promise(
        &self,
        req: SignedRequest<TriggerPromiseRequest>,
    ) -> DriverFuture<
        '_,
        Result<TriggerOutcome, foundation_core::durable::promises::shared::PromiseStoreError>,
    > {
        let transport = self.remote_transport();
        Box::pin(async move { transport.trigger_promise(req).await })
    }

    /// Executes `get_operational_metrics` through this driver.
    fn get_operational_metrics(
        &self,
        query: OperationalMetricsQuery,
    ) -> DriverFuture<
        '_,
        Result<OperationalMetrics, foundation_core::durable::promises::shared::PromiseStoreError>,
    > {
        let transport = self.remote_transport();
        Box::pin(async move { transport.get_operational_metrics(query).await })
    }

    /// Executes `list_dead_letters` through this driver.
    fn list_dead_letters(
        &self,
        query: DeadLetterQuery,
    ) -> DriverFuture<
        '_,
        Result<DeadLetterPage, foundation_core::durable::promises::shared::PromiseStoreError>,
    > {
        let transport = self.remote_transport();
        Box::pin(async move { transport.list_dead_letters(query).await })
    }
}

/// In-process `ConnectRPC` driver wired directly to `promise_router`.
#[derive(Default)]
pub struct InProcessDriver {
    harness: ServerTestHarness,
}

impl PromiseTransportDriver for InProcessDriver {
    fn kind(&self) -> TransportKind {
        TransportKind::InProcessConnectRpc
    }

    fn harness(&self) -> &ServerTestHarness {
        &self.harness
    }

    fn reconfigure(&mut self, store_config: PromiseConfig, server_config: PromiseServerConfig) {
        self.harness = ServerTestHarness::with_configs(store_config, server_config);
    }

    fn remote_transport(&self) -> Arc<RemotePromiseTransport> {
        let router = promise_router(self.harness.server.clone());
        let network = Arc::new(MemNetwork::new(router, self.harness.ctx.fork()));
        let transport: Arc<dyn Transport> = Arc::new(MemTransport::new(network));
        Arc::new(RemotePromiseTransport::with_default_config(transport))
    }
}

/// Live native server driver supporting HTTP/1.1, HTTP/2, and HTTP/3.
pub struct NativeServerDriver {
    kind: TransportKind,
    harness: ServerTestHarness,
    handle: OnceLock<PromiseNativeServerHandle>,
}

impl NativeServerDriver {
    /// Builds an HTTP/1.1 native driver.
    #[must_use]
    pub fn http1() -> Self {
        Self {
            kind: TransportKind::Http1,
            harness: ServerTestHarness::new(),
            handle: OnceLock::new(),
        }
    }

    /// Builds an HTTP/2 native driver.
    #[must_use]
    pub fn http2() -> Self {
        Self {
            kind: TransportKind::Http2,
            harness: ServerTestHarness::new(),
            handle: OnceLock::new(),
        }
    }

    /// Builds an HTTP/3 native driver.
    #[cfg(feature = "h3")]
    #[must_use]
    pub fn http3() -> Self {
        Self {
            kind: TransportKind::Http3,
            harness: ServerTestHarness::new(),
            handle: OnceLock::new(),
        }
    }

    fn ensure_handle(&self) -> &PromiseNativeServerHandle {
        self.handle.get_or_init(|| {
            let mode = match self.kind {
                TransportKind::Http1 => NativeProtocolMode::Http1,
                TransportKind::Http2 => NativeProtocolMode::Http2,
                #[cfg(feature = "h3")]
                TransportKind::Http3 => NativeProtocolMode::Http3,
                TransportKind::InProcessConnectRpc | TransportKind::PlainHttpJson => {
                    NativeProtocolMode::Http1
                }
            };
            let addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 0);
            #[cfg(feature = "h3")]
            let config = if matches!(self.kind, TransportKind::Http3) {
                PromiseNativeServerConfig::new(addr, mode)
                    .with_tls_pem(TEST_QUIC_CERT_PEM.to_vec(), TEST_QUIC_KEY_PEM.to_vec())
            } else {
                PromiseNativeServerConfig::new(addr, mode)
            };
            #[cfg(not(feature = "h3"))]
            let config = PromiseNativeServerConfig::new(addr, mode);
            PromiseNativeServer::start(self.harness.server.clone(), config)
                .expect("start native promise server")
        })
    }
}

impl PromiseTransportDriver for NativeServerDriver {
    fn kind(&self) -> TransportKind {
        self.kind
    }

    fn harness(&self) -> &ServerTestHarness {
        &self.harness
    }

    fn reconfigure(&mut self, store_config: PromiseConfig, server_config: PromiseServerConfig) {
        if let Some(handle) = self.handle.take() {
            handle.shutdown();
        }
        self.harness = ServerTestHarness::with_configs(store_config, server_config);
    }

    fn remote_transport(&self) -> Arc<RemotePromiseTransport> {
        let handle = self.ensure_handle();
        match self.kind {
            TransportKind::Http1
            | TransportKind::InProcessConnectRpc
            | TransportKind::PlainHttpJson => {
                // Use a 30 s read timeout (matching nginx default client read timeout)
                // so loaded CI runners do not hit the 3 s blocking read floor.
                let client = HttpClientBuilder::new()
                    .read_timeout(Duration::from_secs(30))
                    .build();
                let transport: Arc<dyn Transport> = Arc::new(H1Transport::new(client));
                let config = RemotePromiseTransportConfig::default()
                    .with_base_url(format!("http://{}", handle.tcp_addr()));
                Arc::new(RemotePromiseTransport::new(transport, config))
            }
            TransportKind::Http2 => {
                let transport: Arc<dyn Transport> = Arc::new(H2Transport::new());
                let config = RemotePromiseTransportConfig::default()
                    .with_base_url(format!("http://{}", handle.tcp_addr()));
                Arc::new(RemotePromiseTransport::new(transport, config))
            }
            #[cfg(feature = "h3")]
            TransportKind::Http3 => {
                let udp_addr = handle.udp_addr().expect("h3 udp addr");
                let tls_cfg =
                    client_config_trusting_pem(TEST_QUIC_CA_PEM).expect("h3 client tls config");
                let transport: Arc<dyn Transport> = Arc::new(
                    H3Transport::new(
                        tls_cfg,
                        foundation_context::Ctx::fixed(Arc::new(
                            foundation_context::MonotonicClock::new(),
                        )),
                    )
                    .with_server_name("localhost"),
                );
                let config = RemotePromiseTransportConfig::default()
                    .with_base_url(format!("https://{udp_addr}"));
                Arc::new(RemotePromiseTransport::new(transport, config))
            }
        }
    }
}

/// Plain HTTP/JSON driver calling [`PromiseJsonRouter`] directly.
pub struct PlainHttpJsonDriver {
    harness: ServerTestHarness,
    router: PromiseJsonRouter<MemoryPromiseStore>,
}

impl Default for PlainHttpJsonDriver {
    fn default() -> Self {
        let harness = ServerTestHarness::new();
        let router = PromiseJsonRouter::new(harness.server.clone());
        Self { harness, router }
    }
}

impl PlainHttpJsonDriver {
    /// Returns the underlying harness.
    #[must_use]
    pub const fn harness(&self) -> &ServerTestHarness {
        &self.harness
    }

    /// Rebuilds the driver with explicit server configuration.
    pub fn reconfigure(&mut self, store_config: PromiseConfig, server_config: PromiseServerConfig) {
        self.harness = ServerTestHarness::with_configs(store_config, server_config);
        self.router = PromiseJsonRouter::new(self.harness.server.clone());
    }

    /// Sends one HTTP/JSON request to [`PromiseJsonRouter`].
    pub async fn request(
        &self,
        method: &str,
        path: &str,
        query: Option<&str>,
        body: &[u8],
    ) -> HttpJsonResponse {
        self.router.handle_request(method, path, query, body).await
    }
}
