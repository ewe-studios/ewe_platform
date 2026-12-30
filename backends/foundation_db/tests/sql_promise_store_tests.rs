//! Shared driver-based integration specification for [`SqlitePromiseStore`]
//! and [`PostgresPromiseStore`].
//!
//! One specification runs against real Turso, Rusqlite, Libsql, and PostgreSQL
//! engines through the [`PromiseStoreDriver`] trait.

// A `#[valtron_test]` body that awaits `TursoStorage` futures nests past the
// default recursion limit (128). Raise the limit for this test target.
#![recursion_limit = "256"]
#![allow(clippy::disallowed_methods)]

use core::future::Future;
use core::pin::Pin;
use core::task::{Context, Poll, Waker};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::task::Wake;
use std::time::Duration;

use foundation_compact::crypto::{
    ActorPublicKey, ActorSigner, Blake3Hasher, RequestSignature, SignatureVerifier, SigningError,
};
use foundation_compact::time::unix_millis;
use foundation_compact::uuid::UuidV8;
use foundation_context::{Clock, Ctx};
use foundation_core::durable::promises::shared::{
    ActionFailureCount, ActionFuture, ActionRegistry, ApprovalDecision, ApprovalRequest,
    ApprovalStatus, AuditDeleteFilter, AuditEventQuery, AuditEventType, AuditStreamFilter,
    BackoffStrategy, CalendarDate, CancelPromiseRequest, CasDigest, CasDocumentRef,
    ClearQuarantineRequest, ClientConfig, ClientError, CompactId, ConsumeApprovalRequest,
    CreateOutcome, CreatePromiseRequest, CreateScheduleRequest, CreateTaskRequest, DateRange,
    DeadLetterQuery, DeleteScheduleRequest, DocumentMetadata, DurableAction, DurableTask,
    DurableTaskClient, DurableWorker, GuardAuditEntry, GuardAuditStatus, HolidayCalendar,
    HolidayPolicy, HolidayRule, IntentKey, LocalStoreTransport, LockTaskRequest, MetricsTimeFilter,
    MisfirePolicy, NameLimits, NameSegment, ObservedRule, OperationalMetrics,
    OperationalMetricsQuery, OverlapPolicy, PauseScheduleRequest, Promise, PromiseAuditEvent,
    PromiseConfig, PromiseDocument, PromiseId, PromiseName, PromisePayload, PromiseStatus,
    PromiseStore, PromiseStoreError, PromiseStreamFilter, PromiseTransport, QuarantineListQuery,
    QuarantinePolicy, QuarantineStatus, ReleaseLockRequest, RenewLeaseRequest,
    ResumeScheduleRequest, RetryPolicy, ScheduleListQuery, ScheduleStatus, SettlePromiseRequest,
    SettleTaskRequest, SignedRequest, TaskContext, TaskRunFuture, TaskStatus,
    TriggerPromiseRequest, TriggerTarget, UpdateDocumentRequest, Weekday, WorkerConfig,
    WorkerError,
};
use foundation_core::durable::promises::valtron::{DurablePromises, ValtronTaskExecutor};
use foundation_core::valtron::{self, valtron_test, SimulatedClock};
use foundation_db::{QueryStore, RunSummary, StorageResult};
use serde_json::json;

/// Initial simulated wall-clock time (2026-01-01T00:00:00Z in seconds).
const INITIAL_WALL_SECS: u64 = 1_767_225_600;

// =========================================================================
// Deterministic Test Signer, Verifier, Waker, and Intent Key
// =========================================================================

#[derive(Clone, Debug)]
struct TestActorSigner {
    public_key: ActorPublicKey,
    secret_key: [u8; 32],
}

impl TestActorSigner {
    fn from_name(actor_name: &str) -> Self {
        let secret_key = Blake3Hasher::hash_bytes(format!("test-secret::{actor_name}").as_bytes());
        let public_bytes =
            Blake3Hasher::hash_bytes(format!("test-public::{actor_name}").as_bytes());
        Self {
            public_key: ActorPublicKey::new(public_bytes.to_vec()),
            secret_key,
        }
    }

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

#[derive(Clone, Debug, Default)]
struct TestSignatureVerifier {
    keys: Arc<Mutex<BTreeMap<Vec<u8>, [u8; 32]>>>,
}

impl TestSignatureVerifier {
    fn new() -> Self {
        Self::default()
    }

    fn register(&self, signer: &TestActorSigner) {
        let mut guard = self.keys.lock().expect("verifier lock poisoned");
        guard.insert(signer.public_key().as_bytes().to_vec(), signer.secret_key);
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
            let guard = self.keys.lock().expect("verifier lock poisoned");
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

struct CountingWaker {
    wakes: AtomicUsize,
    signal: (Mutex<usize>, std::sync::Condvar),
}

impl CountingWaker {
    fn new() -> Arc<Self> {
        Arc::new(Self {
            wakes: AtomicUsize::new(0),
            signal: (Mutex::new(0), std::sync::Condvar::new()),
        })
    }

    fn count(&self) -> usize {
        self.wakes.load(Ordering::SeqCst)
    }

    fn wait_for_change(&self, seen: usize, timeout: Duration) -> bool {
        let (lock, cvar) = &self.signal;
        let guard = lock.lock().expect("waker mutex poisoned");
        if *guard != seen {
            return true;
        }
        let (guard, _) = cvar
            .wait_timeout(guard, timeout)
            .expect("waker condvar poisoned");
        *guard != seen
    }

    fn bump(&self) {
        let next = self.wakes.fetch_add(1, Ordering::SeqCst) + 1;
        let (lock, cvar) = &self.signal;
        if let Ok(mut guard) = lock.lock() {
            *guard = next;
            cvar.notify_all();
        }
    }
}

impl Wake for CountingWaker {
    fn wake(self: Arc<Self>) {
        self.bump();
    }

    fn wake_by_ref(self: &Arc<Self>) {
        self.bump();
    }
}

/// Polls a pending promise future until its initial database read finishes
/// and the future parks on the store waiter list.
fn park_until_waiting<F: Future + Unpin>(fut: &mut F, counter: &Arc<CountingWaker>) -> usize {
    let waker = Waker::from(Arc::clone(counter));
    loop {
        let seen = counter.count();
        assert!(
            matches!(poll_once(fut, &waker), Poll::Pending),
            "expected future to remain Poll::Pending before settlement"
        );
        // Channel-backed engines (Rusqlite, Libsql, PostgreSQL) wake once the
        // initial SELECT completes on the database thread. Re-poll until the
        // future parks inside WaitForSeq with no pending query wake.
        if !counter.wait_for_change(seen, Duration::from_millis(25)) {
            return counter.count();
        }
    }
}

#[derive(Clone, Debug)]
struct SampleIntent {
    namespace: String,
    key: u64,
}

impl IntentKey for SampleIntent {
    fn write_intent_bytes(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(self.namespace.as_bytes());
        out.push(0);
        out.extend_from_slice(&self.key.to_be_bytes());
    }
}

// =========================================================================
// Shared Driver Abstraction
// =========================================================================

type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;
type OpenFuture<S, G> = BoxFuture<'static, Option<(S, G)>>;

/// Holds one live engine instance and its test actors and clock.
struct DriverContext<D: PromiseStoreDriver> {
    store: Arc<D::Store>,
    ctx: Ctx,
    clock: Arc<SimulatedClock>,
    requester: TestActorSigner,
    worker_a: TestActorSigner,
    worker_b: TestActorSigner,
    unrelated: TestActorSigner,
    guard: D::Guard,
}

impl<D: PromiseStoreDriver> DriverContext<D> {
    fn now_ms(&self) -> u64 {
        u64::try_from(unix_millis(self.clock.wall_now())).unwrap_or(0)
    }

    fn advance_ms(&self, delta_ms: u64) {
        self.clock.advance_wall(Duration::from_millis(delta_ms));
    }

    async fn migrate(&self) -> StorageResult<RunSummary> {
        D::migrate(self.store.as_ref()).await
    }

    fn query_store(&self) -> &Arc<D::Query> {
        D::query_store(self.store.as_ref())
    }

    fn clone_with_name_limits(
        &self,
        name_limits: NameLimits,
    ) -> Result<D::Store, PromiseStoreError> {
        D::clone_with_name_limits(self.store.as_ref(), name_limits)
    }

    async fn cleanup(self) {
        D::cleanup(D::query_store(self.store.as_ref()), self.guard).await;
    }
}

/// Real database driver that runs the shared promise store specification.
trait PromiseStoreDriver: Sized + Send + Sync + 'static {
    type Query: QueryStore + 'static;
    type Store: PromiseStore + Send + Sync + 'static;
    type Guard: Send + 'static;

    /// Returns a short display name for this database engine.
    fn name() -> &'static str;

    /// Opens a fresh isolated database without running migrations.
    ///
    /// Returns `None` only when an optional external engine is not configured.
    fn open_unmigrated(
        ctx: Ctx,
        verifier: Arc<dyn SignatureVerifier>,
        config: PromiseConfig,
    ) -> OpenFuture<Self::Store, Self::Guard>;

    /// Applies durable promise schema migrations on `store`.
    fn migrate(store: &Self::Store) -> BoxFuture<'_, StorageResult<RunSummary>>;

    /// Returns the underlying [`QueryStore`] for schema-level assertions.
    fn query_store(store: &Self::Store) -> &Arc<Self::Query>;

    /// Clones `store` with custom [`NameLimits`] over the same database.
    fn clone_with_name_limits(
        store: &Self::Store,
        name_limits: NameLimits,
    ) -> Result<Self::Store, PromiseStoreError>;

    /// Releases any external resources such as a temporary PostgreSQL schema.
    fn cleanup(_query_store: &Arc<Self::Query>, _guard: Self::Guard) -> BoxFuture<'static, ()> {
        Box::pin(async {})
    }
}

async fn setup_driver<D: PromiseStoreDriver>(migrate: bool) -> Option<DriverContext<D>> {
    setup_driver_with_config::<D>(migrate, PromiseConfig::default()).await
}

async fn setup_driver_with_config<D: PromiseStoreDriver>(
    migrate: bool,
    config: PromiseConfig,
) -> Option<DriverContext<D>> {
    let clock = Arc::new(SimulatedClock::new(Duration::ZERO));
    clock.advance_wall(Duration::from_secs(INITIAL_WALL_SECS));
    let ctx = Ctx::fixed(clock.clone());

    let requester = TestActorSigner::from_name("requester");
    let worker_a = TestActorSigner::from_name("worker_a");
    let worker_b = TestActorSigner::from_name("worker_b");
    let unrelated = TestActorSigner::from_name("unrelated");

    let verifier = Arc::new(TestSignatureVerifier::new());
    verifier.register(&requester);
    verifier.register(&worker_a);
    verifier.register(&worker_b);
    verifier.register(&unrelated);

    let (store, guard) = D::open_unmigrated(ctx.fork(), verifier, config).await?;

    if migrate {
        D::migrate(&store)
            .await
            .unwrap_or_else(|err| panic!("{} initial migrate failed: {err}", D::name()));
    }

    Some(DriverContext {
        store: Arc::new(store),
        ctx,
        clock,
        requester,
        worker_a,
        worker_b,
        unrelated,
        guard,
    })
}

// =========================================================================
// Signed Request Builders
// =========================================================================

fn sign_root_promise(
    signer: &TestActorSigner,
    name: &str,
    data: &[u8],
    deadline: Option<u64>,
) -> SignedRequest<CreatePromiseRequest> {
    SignedRequest::sign(
        signer,
        CreatePromiseRequest {
            unique_name: name.to_owned(),
            root_scope: name.to_owned(),
            parent: None,
            parent_fence: None,
            detached: false,
            action_name: "run_action".to_owned(),
            version: Some("1.0.0".to_owned()),
            data: PromisePayload::binary(data),
            metadata: BTreeMap::new(),
            start_at: None,
            deadline,
            document: PromiseDocument::None,
            quarantine_policy: None,
            ancestry_group_id: None,
            awaiting_trigger: false,
            scope: None,
        },
    )
    .expect("sign root promise")
}

fn sign_root_task(
    signer: &TestActorSigner,
    name: &str,
    data: &[u8],
    deadline: Option<u64>,
) -> SignedRequest<CreateTaskRequest> {
    SignedRequest::sign(
        signer,
        CreateTaskRequest {
            unique_name: name.to_owned(),
            root_scope: name.to_owned(),
            parent: None,
            parent_fence: None,
            detached: false,
            action_name: "run_task".to_owned(),
            version: "1.0.0".to_owned(),
            data: PromisePayload::binary(data),
            metadata: BTreeMap::new(),
            start_at: None,
            deadline,
            document: PromiseDocument::None,
            retry_policy: None,
            quarantine_policy: None,
            ancestry_group_id: None,
            awaiting_trigger: false,
            scope: None,
        },
    )
    .expect("sign root task")
}

#[allow(clippy::too_many_arguments)]
fn sign_child_task(
    signer: &TestActorSigner,
    unique_name: &str,
    root_scope: &str,
    parent: PromiseId,
    parent_fence: u64,
    detached: bool,
    data: &[u8],
    deadline: u64,
) -> SignedRequest<CreateTaskRequest> {
    SignedRequest::sign(
        signer,
        CreateTaskRequest {
            unique_name: unique_name.to_owned(),
            root_scope: root_scope.to_owned(),
            parent: Some(parent),
            parent_fence: Some(parent_fence),
            detached,
            action_name: "child_task".to_owned(),
            version: "1.0.0".to_owned(),
            data: PromisePayload::binary(data),
            metadata: BTreeMap::new(),
            start_at: None,
            deadline: Some(deadline),
            document: PromiseDocument::None,
            retry_policy: None,
            quarantine_policy: None,
            ancestry_group_id: None,
            awaiting_trigger: false,
            scope: None,
        },
    )
    .expect("sign child task")
}

#[allow(clippy::too_many_arguments)]
fn sign_child_promise(
    signer: &TestActorSigner,
    unique_name: &str,
    root_scope: &str,
    parent: PromiseId,
    parent_fence: u64,
    detached: bool,
    data: &[u8],
    deadline: u64,
) -> SignedRequest<CreatePromiseRequest> {
    SignedRequest::sign(
        signer,
        CreatePromiseRequest {
            unique_name: unique_name.to_owned(),
            root_scope: root_scope.to_owned(),
            parent: Some(parent),
            parent_fence: Some(parent_fence),
            detached,
            action_name: "child_promise".to_owned(),
            version: Some("1.0.0".to_owned()),
            data: PromisePayload::binary(data),
            metadata: BTreeMap::new(),
            start_at: None,
            deadline: Some(deadline),
            document: PromiseDocument::None,
            quarantine_policy: None,
            ancestry_group_id: None,
            awaiting_trigger: false,
            scope: None,
        },
    )
    .expect("sign child promise")
}

fn sign_lock(
    worker: &TestActorSigner,
    promise_id: PromiseId,
    lease_duration_ms: i64,
) -> SignedRequest<LockTaskRequest> {
    SignedRequest::sign(
        worker,
        LockTaskRequest {
            promise_id,
            lease_duration_ms,
        },
    )
    .expect("sign lock")
}

// =========================================================================
// Conformance Invariant Oracle (WF1-WF6, CS1-CS4, MT1-MT5)
// =========================================================================

struct ConformanceOracle {
    known_names: Vec<String>,
    known_name_set: BTreeSet<String>,
    initial_records: BTreeMap<PromiseId, Promise>,
    terminal_records: BTreeMap<PromiseId, Promise>,
    prev_snapshot: BTreeMap<PromiseId, Promise>,
}

impl ConformanceOracle {
    fn new() -> Self {
        Self {
            known_names: Vec::new(),
            known_name_set: BTreeSet::new(),
            initial_records: BTreeMap::new(),
            terminal_records: BTreeMap::new(),
            prev_snapshot: BTreeMap::new(),
        }
    }

    fn record_known(&mut self, promise: &Promise) {
        if self.known_name_set.insert(promise.unique_name.clone()) {
            self.known_names.push(promise.unique_name.clone());
        }
        self.initial_records
            .entry(promise.id)
            .or_insert_with(|| promise.clone());
    }

    async fn read_snapshot<S: PromiseStore>(&self, store: &S) -> BTreeMap<PromiseId, Promise> {
        let mut snap = BTreeMap::new();
        for name in &self.known_names {
            let by_name = store
                .get_by_name(name)
                .await
                .expect("get_by_name")
                .expect("MT1: created promise must never disappear");
            let by_id = store
                .get_by_id(by_name.id)
                .await
                .expect("get_by_id")
                .expect("MT1: created promise must remain readable by id");
            assert_eq!(by_name, by_id, "MT1: get_by_name must match get_by_id");
            snap.insert(by_name.id, by_name);
        }
        snap
    }

    #[allow(clippy::too_many_lines)]
    async fn check_step<S: PromiseStore>(
        &mut self,
        store: &S,
        pure_error: bool,
        cancelled_target: Option<PromiseId>,
        strict_fence_bump_id: Option<PromiseId>,
    ) {
        let snap = self.read_snapshot(store).await;

        // MT5: pure rejection errors leave every stored record unchanged.
        if pure_error {
            assert_eq!(
                snap, self.prev_snapshot,
                "MT5: rejected request must not mutate store state"
            );
        }

        let mut children_by_parent: BTreeMap<PromiseId, Vec<PromiseId>> = BTreeMap::new();
        for promise in snap.values() {
            if let Some(pid) = promise.parent {
                children_by_parent.entry(pid).or_default().push(promise.id);
            }
        }

        // CS4: cancel turns pending descendants into RejectedCancelled and keeps terminal ones.
        if let Some(target_id) = cancelled_target {
            let mut stack = vec![target_id];
            while let Some(cur) = stack.pop() {
                if let Some(prev) = self.prev_snapshot.get(&cur) {
                    let now_p = snap.get(&cur).expect("descendant exists");
                    if prev.status == PromiseStatus::Pending {
                        assert_eq!(
                            now_p.status,
                            PromiseStatus::RejectedCancelled,
                            "CS4: pending descendant must become RejectedCancelled"
                        );
                        if let Some(ref task) = now_p.task {
                            assert_eq!(
                                task.status,
                                TaskStatus::Cancelled,
                                "CS4: cancelled descendant task must be Cancelled"
                            );
                            assert!(task.locked_by.is_none());
                            assert!(task.lock_expires_at.is_none());
                        }
                    } else {
                        assert_eq!(
                            now_p, prev,
                            "CS4: already-settled descendant must keep prior terminal state"
                        );
                    }
                }
                if let Some(kids) = children_by_parent.get(&cur) {
                    stack.extend(kids.iter().copied());
                }
            }
        }

        let read_limits = NameLimits::in_memory_default();

        for promise in snap.values() {
            // WF5: unique_name parses cleanly and matches deterministic identifiers.
            let parsed = PromiseName::parse(&promise.unique_name, read_limits)
                .expect("WF5: stored unique_name must parse");
            assert_eq!(parsed.promise_id(), promise.id, "WF5: deterministic id");
            if let Some(ref task) = promise.task {
                assert_eq!(parsed.task_id(), task.id, "WF5: deterministic task id");
                assert_eq!(parsed.task_name().as_str(), task.task_name);
            }

            // WF6 and CS3: root, parent, and root_scope lineage consistency.
            assert_eq!(
                parsed.root_name(),
                promise.root_scope,
                "CS3: parsed root_name must equal root_scope"
            );
            match promise.parent {
                None => {
                    assert_eq!(promise.root, None, "WF6: root has root == None");
                    assert_eq!(parsed.depth(), 0, "WF6: root has depth 0");
                }
                Some(parent_id) => {
                    assert!(parsed.depth() >= 1, "WF6: child has depth >= 1");
                    let parent = snap.get(&parent_id).expect("WF6: parent exists");
                    let expected_root = parent.root.unwrap_or(parent.id);
                    assert_eq!(
                        promise.root,
                        Some(expected_root),
                        "CS3: child root must match top ancestor"
                    );
                    assert_eq!(
                        parsed.parent_name(),
                        Some(parent.unique_name.as_str()),
                        "CS3: parsed parent_name must equal parent unique_name"
                    );
                }
            }

            // MT2: immutable fields never change after creation.
            if let Some(init) = self.initial_records.get(&promise.id) {
                assert_eq!(promise.id, init.id, "MT2: id immutable");
                assert_eq!(
                    promise.unique_name, init.unique_name,
                    "MT2: unique_name immutable"
                );
                assert_eq!(
                    promise.root_scope, init.root_scope,
                    "MT2: root_scope immutable"
                );
                assert_eq!(promise.root, init.root, "MT2: root immutable");
                assert_eq!(promise.parent, init.parent, "MT2: parent immutable");
                assert_eq!(
                    promise.action_name, init.action_name,
                    "MT2: action_name immutable"
                );
                assert_eq!(promise.version, init.version, "MT2: version immutable");
                assert_eq!(promise.data, init.data, "MT2: data immutable");
                assert_eq!(
                    promise.data_hash, init.data_hash,
                    "MT2: data_hash immutable"
                );
                assert_eq!(
                    promise.requester_identity, init.requester_identity,
                    "MT2: requester_identity immutable"
                );
                assert_eq!(promise.detached, init.detached, "MT2: detached immutable");
                assert!(
                    promise.deadline >= init.deadline,
                    "MT2: deadline is monotonic and never decreases"
                );
            }

            // MT3: terminal settlement is permanent.
            if let Some(prev_term) = self.terminal_records.get(&promise.id) {
                assert_eq!(
                    promise.status, prev_term.status,
                    "MT3: terminal status immutable"
                );
                assert_eq!(
                    promise.result, prev_term.result,
                    "MT3: terminal result immutable"
                );
                assert_eq!(
                    promise.task.as_ref().map(|t| t.status),
                    prev_term.task.as_ref().map(|t| t.status),
                    "MT3: terminal task status immutable"
                );
            } else if promise.status.is_terminal() {
                self.terminal_records.insert(promise.id, promise.clone());
            }

            if let Some(ref task) = promise.task {
                // WF1, WF2, WF3: lock pair and lease cap.
                match task.status {
                    TaskStatus::Locked => {
                        assert!(task.locked_by.is_some(), "WF1: Locked requires locked_by");
                        let exp = task
                            .lock_expires_at
                            .expect("WF1: Locked requires lock_expires_at");
                        assert!(exp <= promise.deadline, "WF3: lock_expires_at <= deadline");
                    }
                    TaskStatus::Blocked => {
                        assert_eq!(
                            task.locked_by.is_some(),
                            task.lock_expires_at.is_some(),
                            "WF2: Blocked lock pair must match"
                        );
                        if let Some(exp) = task.lock_expires_at {
                            assert!(exp <= promise.deadline, "WF3: Blocked lease <= deadline");
                        }
                    }
                    _ => {
                        assert!(task.locked_by.is_none(), "WF1: non-locked locked_by None");
                        assert!(
                            task.lock_expires_at.is_none(),
                            "WF1: non-locked lock_expires_at None"
                        );
                    }
                }

                // WF4: promise-task status coupling.
                match promise.status {
                    PromiseStatus::Pending => assert!(!task.status.is_terminal(), "WF4"),
                    PromiseStatus::Resolved => {
                        assert_eq!(task.status, TaskStatus::Fulfilled, "WF4");
                    }
                    PromiseStatus::RejectedFailed => {
                        assert_eq!(task.status, TaskStatus::Failed, "WF4");
                    }
                    PromiseStatus::RejectedTimeout => {
                        assert_eq!(task.status, TaskStatus::Expired, "WF4");
                    }
                    PromiseStatus::RejectedCancelled => {
                        assert_eq!(task.status, TaskStatus::Cancelled, "WF4");
                    }
                }

                // CS1 and CS2: Blocked iff at least one direct non-detached pending child exists.
                if promise.status == PromiseStatus::Pending {
                    let has_blocking_child =
                        children_by_parent.get(&promise.id).is_some_and(|kids| {
                            kids.iter().any(|kid_id| {
                                snap.get(kid_id).is_some_and(|kid| {
                                    !kid.detached && kid.status == PromiseStatus::Pending
                                })
                            })
                        });
                    assert_eq!(
                        task.status == TaskStatus::Blocked,
                        has_blocking_child,
                        "CS1/CS2: Blocked must match non-detached pending children"
                    );
                }

                // MT4: monotonic task fence.
                if let Some(prev_task) = self
                    .prev_snapshot
                    .get(&promise.id)
                    .and_then(|prev_p| prev_p.task.as_ref())
                {
                    assert!(
                        task.fence >= prev_task.fence,
                        "MT4: fence must never decrease"
                    );
                    if strict_fence_bump_id == Some(promise.id) {
                        assert!(
                            task.fence > prev_task.fence,
                            "MT4: fence must strictly increase on lock/release/expiry/cancel"
                        );
                    }
                }
            }
        }

        self.prev_snapshot = snap;
    }
}

// =========================================================================
// Shared Specification Tests (1 Spec, All Real Engines)
// =========================================================================

fn poll_once<F: Future + Unpin>(fut: &mut F, waker: &Waker) -> Poll<F::Output> {
    let mut cx = Context::from_waker(waker);
    Pin::new(fut).poll(&mut cx)
}

async fn spec_migrations_idempotency<D: PromiseStoreDriver>() {
    let Some(fx) = setup_driver::<D>(false).await else {
        return;
    };

    let first = fx.migrate().await.expect("first migrate");
    assert_eq!(first.applied.len(), 2, "first run must apply 2 migrations");
    assert!(
        first.unknown_groups.is_empty(),
        "first run must report 0 unknown groups"
    );

    let second = fx.migrate().await.expect("second migrate");
    assert!(
        second.applied.is_empty(),
        "second run must apply 0 new migrations"
    );
    assert!(
        second.unknown_groups.is_empty(),
        "second run must report 0 unknown groups"
    );

    fx.cleanup().await;
}

#[allow(clippy::too_many_lines)]
async fn spec_full_lifecycle_and_wakeups<D: PromiseStoreDriver>() {
    let Some(fx) = setup_driver::<D>(true).await else {
        return;
    };
    let durable = DurablePromises::new(Arc::clone(&fx.store), fx.ctx.fork());
    let deadline = fx.now_ms() + 10_000;

    // 1. Created vs Existing, PromiseHandle, and immediate Poll::Ready on already-settled promise.
    let req_imm = sign_root_promise(&fx.requester, "fut_immediate", b"imm", Some(deadline));
    let created = durable
        .create_promise(req_imm.clone())
        .await
        .expect("create");
    assert!(created.is_created());
    let handle = created.handle();
    assert_eq!(handle.id, created.id());
    assert_eq!(handle.unique_name, "fut_immediate");
    assert_eq!(handle.status, PromiseStatus::Pending);
    assert_eq!(handle.task_id, None);

    durable
        .settle_promise(
            SignedRequest::sign(
                &fx.requester,
                SettlePromiseRequest {
                    promise_id: created.id(),
                    version: "1.0.0".to_owned(),
                    status: PromiseStatus::Resolved,
                    result: Some(PromisePayload::binary(b"ready")),
                },
            )
            .expect("sign"),
        )
        .await
        .expect("settle");

    let existing_bound = durable
        .create_promise(req_imm.clone())
        .await
        .expect("replay");
    assert!(existing_bound.is_existing());
    assert_eq!(existing_bound.handle().status, PromiseStatus::Resolved);
    let settled_bound = existing_bound
        .into_future()
        .await
        .expect("already-settled bound future must resolve");
    assert_eq!(settled_bound.status, PromiseStatus::Resolved);

    let existing_raw = fx.store.create_promise(req_imm).await.expect("raw replay");
    let settled_raw = existing_raw
        .into_future(Arc::clone(&fx.store))
        .await
        .expect("already-settled raw future must resolve");
    assert_eq!(settled_raw.status, PromiseStatus::Resolved);

    // 2. Waker wakeup on settle_promise (Resolved).
    let out_resolve = durable
        .create_promise(sign_root_promise(
            &fx.requester,
            "fut_resolve",
            b"1",
            Some(deadline),
        ))
        .await
        .expect("create");
    let resolve_id = out_resolve.id();
    let mut fut = out_resolve.into_future();
    let wake_count = CountingWaker::new();
    let before_wakes = park_until_waiting(&mut fut, &wake_count);

    durable
        .settle_promise(
            SignedRequest::sign(
                &fx.requester,
                SettlePromiseRequest {
                    promise_id: resolve_id,
                    version: "1.0.0".to_owned(),
                    status: PromiseStatus::Resolved,
                    result: Some(PromisePayload::binary(b"ok")),
                },
            )
            .expect("sign"),
        )
        .await
        .expect("settle");
    assert!(
        wake_count.count() > before_wakes,
        "settle_promise must wake registered Waker"
    );
    let resolved = fut.await.expect("resolved after wake");
    assert_eq!(resolved.status, PromiseStatus::Resolved);

    // 3. Waker wakeup on settle_task (Failed).
    let out_fail = fx
        .store
        .create_task(sign_root_task(
            &fx.requester,
            "fut_fail_task",
            b"2",
            Some(deadline),
        ))
        .await
        .expect("create");
    assert!(out_fail.task_id().is_some());
    assert_eq!(out_fail.handle().task_id, out_fail.task_id());
    let fail_id = out_fail.id();
    let mut fut = out_fail.into_future(Arc::clone(&fx.store));
    let wake_count = CountingWaker::new();
    let before_wakes = park_until_waiting(&mut fut, &wake_count);

    let locked = fx
        .store
        .lock_task(sign_lock(&fx.worker_a, fail_id, 5_000))
        .await
        .expect("lock");
    fx.store
        .settle_task(
            SignedRequest::sign(
                &fx.worker_a,
                SettleTaskRequest {
                    promise_id: fail_id,
                    fence: locked.task.as_ref().expect("task").fence,
                    version: "1.0.0".to_owned(),
                    status: TaskStatus::Failed,
                    result: Some(PromisePayload::binary(b"err")),
                    retryable: false,
                },
            )
            .expect("sign"),
        )
        .await
        .expect("settle_task");
    assert!(
        wake_count.count() > before_wakes,
        "settle_task must wake registered Waker"
    );
    let failed = fut.await.expect("failed after wake");
    assert_eq!(failed.status, PromiseStatus::RejectedFailed);

    // 4. Waker wakeup on cancel.
    let out_cancel = durable
        .create_promise(sign_root_promise(
            &fx.requester,
            "fut_cancel",
            b"3",
            Some(deadline),
        ))
        .await
        .expect("create");
    let cancel_id = out_cancel.id();
    let mut fut = out_cancel.into_future();
    let wake_count = CountingWaker::new();
    let before_wakes = park_until_waiting(&mut fut, &wake_count);

    durable
        .cancel(
            SignedRequest::sign(
                &fx.requester,
                CancelPromiseRequest {
                    promise_id: cancel_id,
                    fence: None,
                    result: Some(PromisePayload::binary(b"cancelled")),
                },
            )
            .expect("sign"),
        )
        .await
        .expect("cancel");
    assert!(
        wake_count.count() > before_wakes,
        "cancel must wake registered Waker"
    );
    let cancelled = fut.await.expect("cancelled after wake");
    assert_eq!(cancelled.status, PromiseStatus::RejectedCancelled);

    // 5. Task lifecycle: lock, renew, release, re-lock, parent-child block/unblock, fulfill.
    let task_root = fx
        .store
        .create_task(sign_root_task(
            &fx.requester,
            "lifecycle_root",
            b"root",
            Some(deadline),
        ))
        .await
        .expect("create task_root")
        .into_promise();
    let locked_1 = fx
        .store
        .lock_task(sign_lock(&fx.worker_a, task_root.id, 2_000))
        .await
        .expect("lock 1");
    let f1 = locked_1.task.as_ref().expect("task").fence;
    assert_eq!(f1, 1);

    let renewed = fx
        .store
        .renew_lease(
            SignedRequest::sign(
                &fx.worker_a,
                RenewLeaseRequest {
                    promise_id: task_root.id,
                    fence: f1,
                    lease_duration_ms: 3_000,
                },
            )
            .expect("sign"),
        )
        .await
        .expect("renew");
    assert_eq!(renewed.task.as_ref().expect("task").fence, f1);

    let released = fx
        .store
        .release_lock(
            SignedRequest::sign(
                &fx.worker_a,
                ReleaseLockRequest {
                    promise_id: task_root.id,
                    fence: f1,
                },
            )
            .expect("sign"),
        )
        .await
        .expect("release");
    let f2 = released.task.as_ref().expect("task").fence;
    assert_eq!(
        released.task.as_ref().expect("task").status,
        TaskStatus::Unlocked
    );
    assert_eq!(f2, f1 + 1);

    let locked_2 = fx
        .store
        .lock_task(sign_lock(&fx.worker_b, task_root.id, 4_000))
        .await
        .expect("lock 2");
    let f3 = locked_2.task.as_ref().expect("task").fence;
    assert_eq!(f3, f2 + 1);

    let child = fx
        .store
        .create_promise(sign_child_promise(
            &fx.worker_b,
            "lifecycle_root.step1",
            "lifecycle_root",
            task_root.id,
            f3,
            false,
            b"step1",
            deadline,
        ))
        .await
        .expect("create child")
        .into_promise();
    let blocked = fx
        .store
        .get_by_id(task_root.id)
        .await
        .expect("get")
        .expect("root");
    assert_eq!(
        blocked.task.as_ref().expect("task").status,
        TaskStatus::Blocked
    );

    fx.store
        .settle_promise(
            SignedRequest::sign(
                &fx.worker_b,
                SettlePromiseRequest {
                    promise_id: child.id,
                    version: "1.0.0".to_owned(),
                    status: PromiseStatus::Resolved,
                    result: Some(PromisePayload::binary(b"done")),
                },
            )
            .expect("sign"),
        )
        .await
        .expect("settle child");

    let fulfilled = fx
        .store
        .settle_task(
            SignedRequest::sign(
                &fx.worker_b,
                SettleTaskRequest {
                    promise_id: task_root.id,
                    fence: f3,
                    version: "1.0.0".to_owned(),
                    status: TaskStatus::Fulfilled,
                    result: Some(PromisePayload::binary(b"root-done")),
                    retryable: false,
                },
            )
            .expect("sign"),
        )
        .await
        .expect("fulfill root");
    assert_eq!(fulfilled.status, PromiseStatus::Resolved);
    assert_eq!(
        fulfilled.task.as_ref().expect("task").status,
        TaskStatus::Fulfilled
    );

    // 6. Waker wakeup on expire_deadline.
    let out_timeout = durable
        .create_promise(sign_root_promise(
            &fx.requester,
            "fut_timeout",
            b"4",
            Some(deadline),
        ))
        .await
        .expect("create");
    let timeout_id = out_timeout.id();
    let mut fut = out_timeout.into_future();
    let wake_count = CountingWaker::new();
    let before_wakes = park_until_waiting(&mut fut, &wake_count);

    fx.advance_ms(10_000);
    durable
        .expire_deadline(timeout_id)
        .await
        .expect("expire_deadline");
    assert!(
        wake_count.count() > before_wakes,
        "expire_deadline must wake registered Waker"
    );
    let timed_out = fut.await.expect("timed out after wake");
    assert_eq!(timed_out.status, PromiseStatus::RejectedTimeout);

    fx.cleanup().await;
}

#[allow(clippy::too_many_lines)]
async fn spec_naming_lineage_and_limits<D: PromiseStoreDriver>() {
    let Some(fx) = setup_driver::<D>(true).await else {
        return;
    };
    let deadline = fx.now_ms() + 20_000;

    // 1. NameLimits bounds validation.
    assert_eq!(
        NameLimits::new(128, 0, 4).expect_err("zero segment"),
        PromiseStoreError::InvalidNameLimits
    );
    assert_eq!(
        NameLimits::new(16, 32, 4).expect_err("name < segment"),
        PromiseStoreError::InvalidNameLimits
    );

    // 2. 26-char lowercase Base32 CompactId and IntentKey bounds.
    assert_eq!(
        CompactId::from_bytes_with_len("1.0.0", b"abc", 0).expect_err("len 0"),
        PromiseStoreError::InvalidCompactIdLength
    );
    assert_eq!(
        CompactId::from_bytes_with_len("1.0.0", b"abc", 129).expect_err("len 129"),
        PromiseStoreError::InvalidCompactIdLength
    );
    let uuid = UuidV8::from_blake3_seed(b"sql-driver-uuid-seed");
    let cid = CompactId::from_uuid(uuid);
    assert_eq!(cid.as_str().len(), 26);
    assert!(cid
        .as_str()
        .bytes()
        .all(|b| matches!(b, b'a'..=b'z' | b'2'..=b'7')));
    let limits = fx.store.name_limits();
    let intent = SampleIntent {
        namespace: "billing".to_owned(),
        key: 42,
    };
    let seg_1 = intent
        .to_segment("Charge", "1.0.0", limits)
        .expect("intent seg");
    let seg_2 =
        NameSegment::from_label_and_intent("charge", "1.0.0", &intent, limits).expect("intent 2");
    assert_eq!(seg_1, seg_2);
    assert!(seg_1.as_str().starts_with("charge-"));

    // 3. 5-step validation order: Step 1 (InvalidSignature) precedes Step 2 (ReservedTaskPrefix).
    let mut bad_sig = sign_root_promise(&fx.requester, "task::bad..name", b"x", Some(deadline));
    bad_sig.signature = RequestSignature::new(vec![0u8; 32]);
    assert_eq!(
        fx.store
            .create_promise(bad_sig)
            .await
            .expect_err("invalid signature must fail first"),
        PromiseStoreError::InvalidSignature
    );

    // Step 2 (ReservedTaskPrefix) precedes Step 3 (InvalidLineage).
    let bad_prefix_and_lineage = SignedRequest::sign(
        &fx.requester,
        CreatePromiseRequest {
            unique_name: "TASK::Order-1".to_owned(),
            root_scope: "wrong_root".to_owned(),
            parent: None,
            parent_fence: None,
            detached: false,
            action_name: "run_action".to_owned(),
            version: Some("1.0.0".to_owned()),
            data: PromisePayload::binary(b"x"),
            metadata: BTreeMap::new(),
            start_at: None,
            deadline: Some(deadline),
            document: PromiseDocument::None,
            quarantine_policy: None,
            ancestry_group_id: None,
            awaiting_trigger: false,
            scope: None,
        },
    )
    .expect("sign");
    assert_eq!(
        fx.store
            .create_promise(bad_prefix_and_lineage)
            .await
            .expect_err("reserved prefix must fail before lineage"),
        PromiseStoreError::ReservedTaskPrefix
    );

    // Step 3 (InvalidLineage): mismatched root_scope or child syntax without parent.
    let bad_root_scope = SignedRequest::sign(
        &fx.requester,
        CreatePromiseRequest {
            unique_name: "order-1".to_owned(),
            root_scope: "other-root".to_owned(),
            parent: None,
            parent_fence: None,
            detached: false,
            action_name: "run_action".to_owned(),
            version: Some("1.0.0".to_owned()),
            data: PromisePayload::binary(b"x"),
            metadata: BTreeMap::new(),
            start_at: None,
            deadline: Some(deadline),
            document: PromiseDocument::None,
            quarantine_policy: None,
            ancestry_group_id: None,
            awaiting_trigger: false,
            scope: None,
        },
    )
    .expect("sign");
    assert_eq!(
        fx.store
            .create_promise(bad_root_scope)
            .await
            .expect_err("mismatched root_scope must fail"),
        PromiseStoreError::InvalidLineage
    );

    let child_without_parent = SignedRequest::sign(
        &fx.requester,
        CreatePromiseRequest {
            unique_name: "order-1.step-a".to_owned(),
            root_scope: "order-1".to_owned(),
            parent: None,
            parent_fence: None,
            detached: false,
            action_name: "run_action".to_owned(),
            version: Some("1.0.0".to_owned()),
            data: PromisePayload::binary(b"x"),
            metadata: BTreeMap::new(),
            start_at: None,
            deadline: Some(deadline),
            document: PromiseDocument::None,
            quarantine_policy: None,
            ancestry_group_id: None,
            awaiting_trigger: false,
            scope: None,
        },
    )
    .expect("sign");
    assert_eq!(
        fx.store
            .create_promise(child_without_parent)
            .await
            .expect_err("child name without parent must fail"),
        PromiseStoreError::InvalidLineage
    );

    // 4. Lowercase normalization: Order-1 == order-1 across create, replay, and get_by_name.
    let created_mixed = fx
        .store
        .create_task(sign_root_task(
            &fx.requester,
            "Order-1",
            b"payload",
            Some(deadline),
        ))
        .await
        .expect("create Order-1");
    assert!(created_mixed.is_created());
    assert_eq!(created_mixed.unique_name(), "order-1");
    assert_eq!(created_mixed.promise().root_scope, "order-1");
    assert_eq!(
        created_mixed.task().expect("task").task_name,
        "task::order-1"
    );

    let replay_lower = fx
        .store
        .create_task(sign_root_task(
            &fx.requester,
            "order-1",
            b"payload",
            Some(deadline),
        ))
        .await
        .expect("replay order-1");
    assert!(replay_lower.is_existing());
    assert_eq!(replay_lower.id(), created_mixed.id());

    for query_name in ["Order-1", "ORDER-1", "order-1"] {
        let fetched = fx
            .store
            .get_by_name(query_name)
            .await
            .expect("get_by_name")
            .expect("must find normalized promise");
        assert_eq!(fetched.id, created_mixed.id());
        assert_eq!(fetched.unique_name, "order-1");
    }

    // Mixed-case child under mixed-case root normalizes cleanly.
    let locked_root = fx
        .store
        .lock_task(sign_lock(&fx.worker_a, created_mixed.id(), 5_000))
        .await
        .expect("lock Order-1");
    let root_fence = locked_root.task.as_ref().expect("task").fence;
    let child_mixed = fx
        .store
        .create_promise(sign_child_promise(
            &fx.worker_a,
            "Order-1.Step_A",
            "ORDER-1",
            created_mixed.id(),
            root_fence,
            false,
            b"step-a",
            deadline,
        ))
        .await
        .expect("create mixed-case child");
    assert_eq!(child_mixed.unique_name(), "order-1.step_a");
    assert_eq!(child_mixed.promise().root_scope, "order-1");
    assert!(fx
        .store
        .get_by_name("ORDER-1.STEP_A")
        .await
        .expect("get child")
        .is_some());

    // 5. Read compatibility after tightened NameLimits.
    let long_root = "very_long_root_name_stored_under_default_limits";
    let stored = fx
        .store
        .create_promise(sign_root_promise(
            &fx.requester,
            long_root,
            b"compat",
            Some(deadline),
        ))
        .await
        .expect("store long root")
        .into_promise();

    let tightened = fx
        .clone_with_name_limits(NameLimits::new(16, 8, 2).expect("tight"))
        .expect("clone_with_name_limits");
    assert_eq!(tightened.name_limits().max_name_bytes, 16);

    let by_name = tightened
        .get_by_name(long_root)
        .await
        .expect("get_by_name")
        .expect("existing");
    let by_id = tightened
        .get_by_id(stored.id)
        .await
        .expect("get_by_id")
        .expect("existing");
    assert_eq!(by_name, stored);
    assert_eq!(by_id, stored);

    let err = tightened
        .create_promise(sign_root_promise(
            &fx.requester,
            "another_too_long_name_for_tight_store",
            b"new",
            Some(deadline),
        ))
        .await
        .expect_err("over-limit write must fail");
    assert_eq!(err, PromiseStoreError::NameTooLong);

    fx.cleanup().await;
}

#[allow(clippy::too_many_lines)]
async fn spec_edge_case_1_exact_boundary_ticks<D: PromiseStoreDriver>() {
    let Some(fx) = setup_driver::<D>(true).await else {
        return;
    };
    let start = fx.now_ms();
    let deadline = start + 1_000;

    let p_ok = fx
        .store
        .create_promise(sign_root_promise(
            &fx.requester,
            "tick_deadline_ok",
            b"ok",
            Some(deadline),
        ))
        .await
        .expect("create p_ok")
        .into_promise();

    let p_exp = fx
        .store
        .create_promise(sign_root_promise(
            &fx.requester,
            "tick_deadline_exp",
            b"exp",
            Some(deadline),
        ))
        .await
        .expect("create p_exp")
        .into_promise();

    // Advance to deadline - 1: mutation succeeds.
    fx.advance_ms(999);
    assert_eq!(fx.now_ms(), deadline - 1);
    let settled = fx
        .store
        .settle_promise(
            SignedRequest::sign(
                &fx.requester,
                SettlePromiseRequest {
                    promise_id: p_ok.id,
                    version: "1.0.0".to_owned(),
                    status: PromiseStatus::Resolved,
                    result: Some(PromisePayload::binary(b"in-time")),
                },
            )
            .expect("sign"),
        )
        .await
        .expect("settle at deadline - 1 must succeed");
    assert_eq!(settled.status, PromiseStatus::Resolved);

    // Advance 1 ms to exact deadline: mutation fails with DeadlineExpired.
    fx.advance_ms(1);
    assert_eq!(fx.now_ms(), deadline);
    let err = fx
        .store
        .settle_promise(
            SignedRequest::sign(
                &fx.requester,
                SettlePromiseRequest {
                    promise_id: p_exp.id,
                    version: "1.0.0".to_owned(),
                    status: PromiseStatus::Resolved,
                    result: Some(PromisePayload::binary(b"too-late")),
                },
            )
            .expect("sign"),
        )
        .await
        .expect_err("settle at exact deadline must fail");
    assert_eq!(err, PromiseStoreError::DeadlineExpired);
    let expired_record = fx
        .store
        .get_by_id(p_exp.id)
        .await
        .expect("get")
        .expect("record");
    assert_eq!(expired_record.status, PromiseStatus::RejectedTimeout);

    // Task lease boundary: lock_expires_at - 1 succeeds, lock_expires_at expires.
    let task_now = fx.now_ms();
    let task_deadline = task_now + 10_000;
    let task_p = fx
        .store
        .create_task(sign_root_task(
            &fx.requester,
            "tick_lease",
            b"lease",
            Some(task_deadline),
        ))
        .await
        .expect("create task")
        .into_promise();

    let locked = fx
        .store
        .lock_task(sign_lock(&fx.worker_a, task_p.id, 500))
        .await
        .expect("lock");
    let fence1 = locked.task.as_ref().expect("task").fence;
    let first_expiry = locked
        .task
        .as_ref()
        .expect("task")
        .lock_expires_at
        .expect("expiry");
    assert_eq!(first_expiry, task_now + 500);

    // At lock_expires_at - 1: renew_lease succeeds with unchanged fence.
    fx.advance_ms(499);
    assert_eq!(fx.now_ms(), first_expiry - 1);
    let renewed = fx
        .store
        .renew_lease(
            SignedRequest::sign(
                &fx.worker_a,
                RenewLeaseRequest {
                    promise_id: task_p.id,
                    fence: fence1,
                    lease_duration_ms: 500,
                },
            )
            .expect("sign"),
        )
        .await
        .expect("renew at lock_expires_at - 1 must succeed");
    let renewed_task = renewed.task.as_ref().expect("task");
    assert_eq!(renewed_task.fence, fence1);
    let second_expiry = renewed_task.lock_expires_at.expect("second expiry");
    assert_eq!(second_expiry, fx.now_ms() + 500);

    // At exact lock_expires_at: settle_task fails with LeaseExpired and increments fence.
    fx.advance_ms(500);
    assert_eq!(fx.now_ms(), second_expiry);
    let err = fx
        .store
        .settle_task(
            SignedRequest::sign(
                &fx.worker_a,
                SettleTaskRequest {
                    promise_id: task_p.id,
                    fence: fence1,
                    version: "1.0.0".to_owned(),
                    status: TaskStatus::Fulfilled,
                    result: Some(PromisePayload::binary(b"late")),
                    retryable: false,
                },
            )
            .expect("sign"),
        )
        .await
        .expect_err("settle at exact lock_expires_at must fail");
    assert_eq!(err, PromiseStoreError::LeaseExpired);

    let after_exp = fx
        .store
        .get_by_id(task_p.id)
        .await
        .expect("get")
        .expect("record");
    let after_task = after_exp.task.as_ref().expect("task");
    assert_eq!(after_task.status, TaskStatus::Unlocked);
    assert_eq!(after_task.locked_by, None);
    assert_eq!(after_task.lock_expires_at, None);
    assert_eq!(after_task.fence, fence1 + 1);

    fx.cleanup().await;
}

#[allow(clippy::too_many_lines)]
async fn spec_edge_case_2_blocked_dual_unblock_paths<D: PromiseStoreDriver>() {
    let Some(fx) = setup_driver::<D>(true).await else {
        return;
    };
    let deadline = fx.now_ms() + 20_000;

    // Path A: child settles before lock_expires_at -> parent returns to Locked with same fence.
    let parent_a = fx
        .store
        .create_task(sign_root_task(
            &fx.requester,
            "path_a",
            b"a",
            Some(deadline),
        ))
        .await
        .expect("create parent_a")
        .into_promise();
    let locked_a = fx
        .store
        .lock_task(sign_lock(&fx.worker_a, parent_a.id, 1_000))
        .await
        .expect("lock parent_a");
    let fence_a = locked_a.task.as_ref().expect("task").fence;

    let child_a = fx
        .store
        .create_promise(sign_child_promise(
            &fx.worker_a,
            "path_a.c1",
            "path_a",
            parent_a.id,
            fence_a,
            false,
            b"c1",
            deadline,
        ))
        .await
        .expect("create child_a")
        .into_promise();

    let blocked_a = fx
        .store
        .get_by_id(parent_a.id)
        .await
        .expect("get")
        .expect("parent_a");
    assert_eq!(
        blocked_a.task.as_ref().expect("task").status,
        TaskStatus::Blocked
    );

    fx.advance_ms(999);
    fx.store
        .settle_promise(
            SignedRequest::sign(
                &fx.worker_a,
                SettlePromiseRequest {
                    promise_id: child_a.id,
                    version: "1.0.0".to_owned(),
                    status: PromiseStatus::Resolved,
                    result: Some(PromisePayload::binary(b"done")),
                },
            )
            .expect("sign"),
        )
        .await
        .expect("settle child_a");

    let unblocked_a = fx
        .store
        .get_by_id(parent_a.id)
        .await
        .expect("get")
        .expect("parent_a");
    let task_a = unblocked_a.task.as_ref().expect("task");
    assert_eq!(task_a.status, TaskStatus::Locked);
    assert_eq!(task_a.locked_by.as_ref(), Some(fx.worker_a.public_key()));
    assert_eq!(task_a.fence, fence_a);

    // Path B: lease expires while Blocked -> fence + 1; child settles -> Pending with fence + 2.
    let parent_b = fx
        .store
        .create_task(sign_root_task(
            &fx.requester,
            "path_b",
            b"b",
            Some(deadline),
        ))
        .await
        .expect("create parent_b")
        .into_promise();
    let locked_b = fx
        .store
        .lock_task(sign_lock(&fx.worker_a, parent_b.id, 500))
        .await
        .expect("lock parent_b");
    let fence_b = locked_b.task.as_ref().expect("task").fence;

    let child_b = fx
        .store
        .create_promise(sign_child_promise(
            &fx.worker_a,
            "path_b.c1",
            "path_b",
            parent_b.id,
            fence_b,
            false,
            b"c1",
            deadline,
        ))
        .await
        .expect("create child_b")
        .into_promise();

    fx.advance_ms(500);
    let after_exp_b = fx
        .store
        .expire_lease(parent_b.id)
        .await
        .expect("expire_lease while blocked");
    let task_b_exp = after_exp_b.task.as_ref().expect("task");
    assert_eq!(task_b_exp.status, TaskStatus::Blocked);
    assert_eq!(task_b_exp.locked_by, None);
    assert_eq!(task_b_exp.lock_expires_at, None);
    assert_eq!(task_b_exp.fence, fence_b + 1);

    fx.store
        .settle_promise(
            SignedRequest::sign(
                &fx.worker_a,
                SettlePromiseRequest {
                    promise_id: child_b.id,
                    version: "1.0.0".to_owned(),
                    status: PromiseStatus::Resolved,
                    result: Some(PromisePayload::binary(b"done")),
                },
            )
            .expect("sign"),
        )
        .await
        .expect("settle child_b");

    let unblocked_b = fx
        .store
        .get_by_id(parent_b.id)
        .await
        .expect("get")
        .expect("parent_b");
    let task_b_final = unblocked_b.task.as_ref().expect("task");
    assert_eq!(task_b_final.status, TaskStatus::Pending);
    assert_eq!(task_b_final.locked_by, None);
    assert_eq!(task_b_final.lock_expires_at, None);
    assert_eq!(task_b_final.fence, fence_b + 2);

    fx.cleanup().await;
}

#[allow(clippy::too_many_lines)]
async fn spec_edge_case_3_stale_worker_fencing_all_mutators<D: PromiseStoreDriver>() {
    let Some(fx) = setup_driver::<D>(true).await else {
        return;
    };
    let deadline = fx.now_ms() + 30_000;

    let root = fx
        .store
        .create_task(sign_root_task(
            &fx.requester,
            "race_root",
            b"race",
            Some(deadline),
        ))
        .await
        .expect("create root")
        .into_promise();

    let locked_a = fx
        .store
        .lock_task(sign_lock(&fx.worker_a, root.id, 500))
        .await
        .expect("worker_a lock");
    let stale_fence = locked_a.task.as_ref().expect("task").fence;

    fx.advance_ms(500);
    let locked_b = fx
        .store
        .lock_task(sign_lock(&fx.worker_b, root.id, 5_000))
        .await
        .expect("worker_b lock");
    let b_fence = locked_b.task.as_ref().expect("task").fence;
    assert!(b_fence > stale_fence);

    // 1. Stale create_promise fails.
    let err = fx
        .store
        .create_promise(sign_child_promise(
            &fx.worker_a,
            "race_root.stale_p",
            "race_root",
            root.id,
            stale_fence,
            false,
            b"p",
            deadline,
        ))
        .await
        .expect_err("stale create_promise must fail");
    assert!(matches!(
        err,
        PromiseStoreError::NotOwner | PromiseStoreError::FenceMismatch
    ));
    assert!(fx
        .store
        .get_by_name("race_root.stale_p")
        .await
        .expect("get")
        .is_none());

    // 2. Stale create_task fails.
    let err = fx
        .store
        .create_task(sign_child_task(
            &fx.worker_a,
            "race_root.stale_t",
            "race_root",
            root.id,
            stale_fence,
            false,
            b"t",
            deadline,
        ))
        .await
        .expect_err("stale create_task must fail");
    assert!(matches!(
        err,
        PromiseStoreError::NotOwner | PromiseStoreError::FenceMismatch
    ));
    assert!(fx
        .store
        .get_by_name("race_root.stale_t")
        .await
        .expect("get")
        .is_none());

    // 3. Stale renew_lease fails.
    let err = fx
        .store
        .renew_lease(
            SignedRequest::sign(
                &fx.worker_a,
                RenewLeaseRequest {
                    promise_id: root.id,
                    fence: stale_fence,
                    lease_duration_ms: 5_000,
                },
            )
            .expect("sign"),
        )
        .await
        .expect_err("stale renew_lease must fail");
    assert!(matches!(
        err,
        PromiseStoreError::NotOwner | PromiseStoreError::FenceMismatch
    ));

    // 4. Stale release_lock fails.
    let err = fx
        .store
        .release_lock(
            SignedRequest::sign(
                &fx.worker_a,
                ReleaseLockRequest {
                    promise_id: root.id,
                    fence: stale_fence,
                },
            )
            .expect("sign"),
        )
        .await
        .expect_err("stale release_lock must fail");
    assert!(matches!(
        err,
        PromiseStoreError::NotOwner | PromiseStoreError::FenceMismatch
    ));

    // 5. Stale settle_task fails.
    let err = fx
        .store
        .settle_task(
            SignedRequest::sign(
                &fx.worker_a,
                SettleTaskRequest {
                    promise_id: root.id,
                    fence: stale_fence,
                    version: "1.0.0".to_owned(),
                    status: TaskStatus::Fulfilled,
                    result: Some(PromisePayload::binary(b"stale")),
                    retryable: false,
                },
            )
            .expect("sign"),
        )
        .await
        .expect_err("stale settle_task must fail");
    assert!(matches!(
        err,
        PromiseStoreError::NotOwner | PromiseStoreError::FenceMismatch
    ));

    // 6. Stale cancel fails.
    let err = fx
        .store
        .cancel(
            SignedRequest::sign(
                &fx.worker_a,
                CancelPromiseRequest {
                    promise_id: root.id,
                    fence: Some(stale_fence),
                    result: Some(PromisePayload::binary(b"stale-cancel")),
                },
            )
            .expect("sign"),
        )
        .await
        .expect_err("stale cancel must fail");
    assert!(matches!(
        err,
        PromiseStoreError::UnauthorizedCancel
            | PromiseStoreError::NotOwner
            | PromiseStoreError::FenceMismatch
    ));

    let current = fx
        .store
        .get_by_id(root.id)
        .await
        .expect("get")
        .expect("root");
    assert_eq!(current, locked_b);

    fx.cleanup().await;
}

#[allow(clippy::too_many_lines)]
async fn spec_edge_case_4_idempotent_replay_after_settlement<D: PromiseStoreDriver>() {
    let Some(fx) = setup_driver::<D>(true).await else {
        return;
    };
    let deadline = fx.now_ms() + 10_000;

    let req_p = sign_root_promise(&fx.requester, "idem_p", b"payload-1", Some(deadline));
    let created_p = fx
        .store
        .create_promise(req_p.clone())
        .await
        .expect("create_promise");
    assert!(created_p.is_created());
    let settled_p = fx
        .store
        .settle_promise(
            SignedRequest::sign(
                &fx.requester,
                SettlePromiseRequest {
                    promise_id: created_p.id(),
                    version: "1.0.0".to_owned(),
                    status: PromiseStatus::Resolved,
                    result: Some(PromisePayload::binary(b"settled-val")),
                },
            )
            .expect("sign"),
        )
        .await
        .expect("settle_promise");

    let replay_p = fx
        .store
        .create_promise(req_p)
        .await
        .expect("replay after settle");
    assert!(replay_p.is_existing());
    assert_eq!(replay_p.promise(), &settled_p);

    // Mismatched data_hash fails with ParameterConflict.
    let diff_data = sign_root_promise(&fx.requester, "idem_p", b"payload-2", Some(deadline));
    assert_eq!(
        fx.store
            .create_promise(diff_data)
            .await
            .expect_err("data mismatch must conflict"),
        PromiseStoreError::ParameterConflict
    );

    // Mismatched action_name fails with ParameterConflict.
    let diff_action = SignedRequest::sign(
        &fx.requester,
        CreatePromiseRequest {
            unique_name: "idem_p".to_owned(),
            root_scope: "idem_p".to_owned(),
            parent: None,
            parent_fence: None,
            detached: false,
            action_name: "other_action".to_owned(),
            version: Some("1.0.0".to_owned()),
            data: PromisePayload::binary(b"payload-1"),
            metadata: BTreeMap::new(),
            start_at: None,
            deadline: Some(deadline),
            document: PromiseDocument::None,
            quarantine_policy: None,
            ancestry_group_id: None,
            awaiting_trigger: false,
            scope: None,
        },
    )
    .expect("sign");
    assert_eq!(
        fx.store
            .create_promise(diff_action)
            .await
            .expect_err("action mismatch must conflict"),
        PromiseStoreError::ParameterConflict
    );

    // Mismatched version fails with ParameterConflict.
    let diff_version = SignedRequest::sign(
        &fx.requester,
        CreatePromiseRequest {
            unique_name: "idem_p".to_owned(),
            root_scope: "idem_p".to_owned(),
            parent: None,
            parent_fence: None,
            detached: false,
            action_name: "run_action".to_owned(),
            version: Some("2.0.0".to_owned()),
            data: PromisePayload::binary(b"payload-1"),
            metadata: BTreeMap::new(),
            start_at: None,
            deadline: Some(deadline),
            document: PromiseDocument::None,
            quarantine_policy: None,
            ancestry_group_id: None,
            awaiting_trigger: false,
            scope: None,
        },
    )
    .expect("sign");
    assert_eq!(
        fx.store
            .create_promise(diff_version)
            .await
            .expect_err("version mismatch must conflict"),
        PromiseStoreError::ParameterConflict
    );

    // Mismatched task shape fails with ParameterConflict.
    let wrong_shape = SignedRequest::sign(
        &fx.requester,
        CreateTaskRequest {
            unique_name: "idem_p".to_owned(),
            root_scope: "idem_p".to_owned(),
            parent: None,
            parent_fence: None,
            detached: false,
            action_name: "run_action".to_owned(),
            version: "1.0.0".to_owned(),
            data: PromisePayload::binary(b"payload-1"),
            metadata: BTreeMap::new(),
            start_at: None,
            deadline: Some(deadline),
            document: PromiseDocument::None,
            retry_policy: None,
            quarantine_policy: None,
            ancestry_group_id: None,
            awaiting_trigger: false,
            scope: None,
        },
    )
    .expect("sign");
    assert_eq!(
        fx.store
            .create_task(wrong_shape)
            .await
            .expect_err("task shape mismatch must conflict"),
        PromiseStoreError::ParameterConflict
    );

    // Task-backed promise replay after settlement.
    let req_t = sign_root_task(&fx.requester, "idem_t", b"task-data", Some(deadline));
    let created_t = fx
        .store
        .create_task(req_t.clone())
        .await
        .expect("create_task");
    assert!(created_t.is_created());
    let locked_t = fx
        .store
        .lock_task(sign_lock(&fx.worker_a, created_t.id(), 5_000))
        .await
        .expect("lock_task");
    let settled_t = fx
        .store
        .settle_task(
            SignedRequest::sign(
                &fx.worker_a,
                SettleTaskRequest {
                    promise_id: created_t.id(),
                    fence: locked_t.task.as_ref().expect("task").fence,
                    version: "1.0.0".to_owned(),
                    status: TaskStatus::Failed,
                    result: Some(PromisePayload::binary(b"boom")),
                    retryable: false,
                },
            )
            .expect("sign"),
        )
        .await
        .expect("settle_task");

    let replay_t = fx
        .store
        .create_task(req_t)
        .await
        .expect("replay task after settle");
    assert!(replay_t.is_existing());
    assert_eq!(replay_t.promise(), &settled_t);

    fx.cleanup().await;
}

#[allow(clippy::too_many_lines)]
async fn spec_edge_case_5_deep_mixed_cancel_cascade<D: PromiseStoreDriver>() {
    let Some(fx) = setup_driver::<D>(true).await else {
        return;
    };
    let deadline = fx.now_ms() + 60_000;

    let root = fx
        .store
        .create_task(sign_root_task(&fx.requester, "R", b"r", Some(deadline)))
        .await
        .expect("create R")
        .into_promise();
    let root_locked = fx
        .store
        .lock_task(sign_lock(&fx.worker_a, root.id, 30_000))
        .await
        .expect("lock R");
    let root_fence = root_locked.task.as_ref().expect("task").fence;

    let c1 = fx
        .store
        .create_task(sign_child_task(
            &fx.worker_a,
            "R.c1",
            "R",
            root.id,
            root_fence,
            false,
            b"c1",
            deadline,
        ))
        .await
        .expect("create c1")
        .into_promise();
    let c1_locked = fx
        .store
        .lock_task(sign_lock(&fx.worker_b, c1.id, 30_000))
        .await
        .expect("lock c1");
    let c1_fence = c1_locked.task.as_ref().expect("task").fence;

    let c1_done = fx
        .store
        .create_promise(sign_child_promise(
            &fx.worker_b,
            "R.c1::done",
            "R",
            c1.id,
            c1_fence,
            false,
            b"done",
            deadline,
        ))
        .await
        .expect("create c1::done")
        .into_promise();
    fx.store
        .settle_promise(
            SignedRequest::sign(
                &fx.worker_b,
                SettlePromiseRequest {
                    promise_id: c1_done.id,
                    version: "1.0.0".to_owned(),
                    status: PromiseStatus::Resolved,
                    result: Some(PromisePayload::binary(b"kept-result")),
                },
            )
            .expect("sign"),
        )
        .await
        .expect("resolve c1::done");

    let c1_detached = fx
        .store
        .create_task(sign_child_task(
            &fx.worker_b,
            "R.c1::detached",
            "R",
            c1.id,
            c1_fence,
            true,
            b"det",
            deadline,
        ))
        .await
        .expect("create c1::detached")
        .into_promise();

    let c2 = fx
        .store
        .create_task(sign_child_task(
            &fx.worker_b,
            "R.c1::c2",
            "R",
            c1.id,
            c1_fence,
            false,
            b"c2",
            deadline,
        ))
        .await
        .expect("create c2")
        .into_promise();
    let c2_locked = fx
        .store
        .lock_task(sign_lock(&fx.worker_a, c2.id, 30_000))
        .await
        .expect("lock c2");
    let c2_fence = c2_locked.task.as_ref().expect("task").fence;

    let c3 = fx
        .store
        .create_task(sign_child_task(
            &fx.worker_a,
            "R.c1::c2::c3",
            "R",
            c2.id,
            c2_fence,
            false,
            b"c3",
            deadline,
        ))
        .await
        .expect("create c3")
        .into_promise();

    let cancelled_c1 = fx
        .store
        .cancel(
            SignedRequest::sign(
                &fx.worker_a,
                CancelPromiseRequest {
                    promise_id: c1.id,
                    fence: None,
                    result: Some(PromisePayload::binary(b"cancel-c1")),
                },
            )
            .expect("sign cancel"),
        )
        .await
        .expect("cancel c1");
    assert_eq!(cancelled_c1.status, PromiseStatus::RejectedCancelled);

    for id in [c1.id, c2.id, c3.id, c1_detached.id] {
        let rec = fx.store.get_by_id(id).await.expect("get").expect("record");
        assert_eq!(rec.status, PromiseStatus::RejectedCancelled);
        let task = rec.task.expect("task");
        assert_eq!(task.status, TaskStatus::Cancelled);
        assert_eq!(task.locked_by, None);
        assert_eq!(task.lock_expires_at, None);
    }

    let done_after = fx
        .store
        .get_by_id(c1_done.id)
        .await
        .expect("get")
        .expect("done");
    assert_eq!(done_after.status, PromiseStatus::Resolved);
    assert_eq!(
        done_after.result.as_ref(),
        Some(&PromisePayload::binary(b"kept-result"))
    );

    let root_after = fx
        .store
        .get_by_id(root.id)
        .await
        .expect("get")
        .expect("root");
    assert_eq!(root_after.status, PromiseStatus::Pending);
    let root_task = root_after.task.expect("root task");
    assert_eq!(root_task.status, TaskStatus::Locked);
    assert_eq!(root_task.locked_by.as_ref(), Some(fx.worker_a.public_key()));

    fx.cleanup().await;
}

async fn spec_edge_case_7_unicode_and_naming_boundaries<D: PromiseStoreDriver>() {
    let Some(fx) = setup_driver::<D>(true).await else {
        return;
    };
    let limits = fx.store.name_limits();
    let deadline = fx.now_ms() + 10_000;

    // Leading task:: fails first with ReservedTaskPrefix even if mixed case or malformed.
    for raw in [
        "task::order",
        "TASK::order",
        "Task::Order",
        "task::",
        "task::bad..name",
        "task::a:b",
    ] {
        assert_eq!(
            fx.store
                .create_promise(sign_root_promise(&fx.requester, raw, b"x", Some(deadline)))
                .await
                .expect_err("task:: prefix must fail"),
            PromiseStoreError::ReservedTaskPrefix,
            "raw={raw}"
        );
    }

    // U+0130 expands from 2 bytes uppercase to 3 bytes lowercase.
    let two_byte_store = fx
        .clone_with_name_limits(NameLimits::new(2, 2, 1).expect("2-byte limits"))
        .expect("clone_with_name_limits");
    assert_eq!(
        two_byte_store
            .create_promise(sign_root_promise(
                &fx.requester,
                "\u{0130}",
                b"x",
                Some(deadline)
            ))
            .await
            .expect_err("expanded UTF-8 bytes must exceed limit"),
        PromiseStoreError::NameTooLong
    );

    // Bare "task" is valid as root and child.
    let bare = fx
        .store
        .create_task(sign_root_task(&fx.requester, "task", b"b", Some(deadline)))
        .await
        .expect("bare task root")
        .into_promise();
    assert_eq!(bare.unique_name, "task");
    assert_eq!(bare.task.as_ref().expect("task").task_name, "task::task");

    // Malformed punctuation and forbidden Unicode control/format/whitespace characters fail.
    for (bad, expected) in [
        ("order.a:b", PromiseStoreError::InvalidSegment),
        ("order.a:::b", PromiseStoreError::InvalidSegment),
        ("order.a.b", PromiseStoreError::InvalidPromiseName),
        ("order.a::", PromiseStoreError::InvalidPromiseName),
        ("order.::a", PromiseStoreError::InvalidPromiseName),
    ] {
        assert_eq!(
            PromiseName::parse(bad, limits).expect_err("malformed name"),
            expected,
            "bad={bad}"
        );
    }

    for ch in [
        '\u{200D}', '\u{202E}', '\u{00AD}', '\u{FEFF}', '\u{0007}', ' ', '\t', '\n', '\u{00A0}',
    ] {
        let bad = format!("seg{ch}x");
        assert_eq!(
            fx.store
                .create_promise(sign_root_promise(&fx.requester, &bad, b"x", Some(deadline)))
                .await
                .expect_err("forbidden char must fail"),
            PromiseStoreError::InvalidSegment,
            "char={ch:?}"
        );
    }

    // Exact tight bounds vs +1.
    let tight = NameLimits::new(32, 8, 3).expect("tight");
    let exact = PromiseName::parse("aaaaaaaa.bbbbbbbb::cccccc::ddddd", tight).expect("exact 32");
    assert_eq!(exact.as_str().len(), 32);
    assert_eq!(exact.task_name().len(), 38);
    assert_eq!(exact.depth(), 3);
    assert_eq!(
        PromiseName::parse("aaaaaaaa.bbbbbbbb::ccccccc::ddddd", tight).expect_err("33 bytes"),
        PromiseStoreError::NameTooLong
    );
    assert_eq!(
        PromiseName::parse("a.b::c::d::e", tight).expect_err("depth 4"),
        PromiseStoreError::NestingDepthExceeded
    );

    fx.cleanup().await;
}

#[allow(clippy::too_many_lines)]
async fn spec_conformance_invariants_trace<D: PromiseStoreDriver>() {
    let Some(fx) = setup_driver::<D>(true).await else {
        return;
    };
    let mut oracle = ConformanceOracle::new();
    let deadline = fx.now_ms() + 10_000;

    // Step 1: create root task and check WF1-WF6, CS1-CS4, MT1-MT5.
    let root = fx
        .store
        .create_task(sign_root_task(
            &fx.requester,
            "Oracle-Root",
            b"root",
            Some(deadline),
        ))
        .await
        .expect("create root")
        .into_promise();
    oracle.record_known(&root);
    oracle
        .check_step(fx.store.as_ref(), false, None, None)
        .await;

    // Step 2: lock root task (strict fence bump MT4).
    let locked = fx
        .store
        .lock_task(sign_lock(&fx.worker_a, root.id, 1_000))
        .await
        .expect("lock root");
    let fence1 = locked.task.as_ref().expect("task").fence;
    oracle
        .check_step(fx.store.as_ref(), false, None, Some(root.id))
        .await;

    // Step 3: pure rejection (unauthorized cancel by unrelated actor) must not mutate (MT5).
    let err = fx
        .store
        .cancel(
            SignedRequest::sign(
                &fx.unrelated,
                CancelPromiseRequest {
                    promise_id: root.id,
                    fence: None,
                    result: None,
                },
            )
            .expect("sign"),
        )
        .await
        .expect_err("unrelated cancel must fail");
    assert_eq!(err, PromiseStoreError::UnauthorizedCancel);
    oracle.check_step(fx.store.as_ref(), true, None, None).await;

    // Step 4: create non-detached child task (blocks root: CS1) and detached child promise.
    let child_t = fx
        .store
        .create_task(sign_child_task(
            &fx.worker_a,
            "Oracle-Root.Child_1",
            "oracle-root",
            root.id,
            fence1,
            false,
            b"c1",
            deadline,
        ))
        .await
        .expect("create child_t")
        .into_promise();
    oracle.record_known(&child_t);
    oracle
        .check_step(fx.store.as_ref(), false, None, None)
        .await;

    let child_det = fx
        .store
        .create_promise(sign_child_promise(
            &fx.worker_a,
            "Oracle-Root.Detached_1",
            "oracle-root",
            root.id,
            fence1,
            true,
            b"det",
            deadline,
        ))
        .await
        .expect("create child_det")
        .into_promise();
    oracle.record_known(&child_det);
    oracle
        .check_step(fx.store.as_ref(), false, None, None)
        .await;

    // Step 5: lock child_t and create grandchild, then cancel child_t (CS4 + CS2 unblock root).
    let locked_child = fx
        .store
        .lock_task(sign_lock(&fx.worker_b, child_t.id, 2_000))
        .await
        .expect("lock child_t");
    let child_fence = locked_child.task.as_ref().expect("task").fence;
    oracle
        .check_step(fx.store.as_ref(), false, None, Some(child_t.id))
        .await;

    let grandchild = fx
        .store
        .create_promise(sign_child_promise(
            &fx.worker_b,
            "oracle-root.child_1::grand",
            "oracle-root",
            child_t.id,
            child_fence,
            false,
            b"g",
            deadline,
        ))
        .await
        .expect("create grandchild")
        .into_promise();
    oracle.record_known(&grandchild);
    oracle
        .check_step(fx.store.as_ref(), false, None, None)
        .await;

    fx.store
        .cancel(
            SignedRequest::sign(
                &fx.requester,
                CancelPromiseRequest {
                    promise_id: child_t.id,
                    fence: None,
                    result: Some(PromisePayload::binary(b"abort")),
                },
            )
            .expect("sign"),
        )
        .await
        .expect("cancel child_t");
    oracle
        .check_step(fx.store.as_ref(), false, Some(child_t.id), Some(child_t.id))
        .await;

    // Step 6: settle root task (MT3 terminal permanence) and verify duplicate settle fails (MT5).
    fx.store
        .settle_task(
            SignedRequest::sign(
                &fx.worker_a,
                SettleTaskRequest {
                    promise_id: root.id,
                    fence: fence1,
                    version: "1.0.0".to_owned(),
                    status: TaskStatus::Fulfilled,
                    result: Some(PromisePayload::binary(b"complete")),
                    retryable: false,
                },
            )
            .expect("sign"),
        )
        .await
        .expect("settle root");
    oracle
        .check_step(fx.store.as_ref(), false, None, None)
        .await;

    let dup_err = fx
        .store
        .cancel(
            SignedRequest::sign(
                &fx.requester,
                CancelPromiseRequest {
                    promise_id: root.id,
                    fence: None,
                    result: None,
                },
            )
            .expect("sign"),
        )
        .await
        .expect_err("cancel settled root must fail");
    assert!(matches!(dup_err, PromiseStoreError::AlreadySettled(_)));
    oracle.check_step(fx.store.as_ref(), true, None, None).await;

    // Step 7: advance past deadline and expire detached child.
    fx.advance_ms(10_000);
    fx.store
        .expire_deadline(child_det.id)
        .await
        .expect("expire detached child");
    oracle
        .check_step(fx.store.as_ref(), false, None, None)
        .await;

    fx.cleanup().await;
}

#[allow(clippy::too_many_lines)]
async fn spec_attached_documents<D: PromiseStoreDriver>() {
    let Some(fx) = setup_driver::<D>(true).await else {
        return;
    };
    let deadline = fx.now_ms() + 60_000;

    // 1. Inline create auto-computes BLAKE3 content_hash and persists at document_version 0.
    let inline_bytes = br#"{"invoice":99}"#;
    let inline_hash = Blake3Hasher::hash_bytes(inline_bytes);
    let mut inline_attrs = BTreeMap::new();
    inline_attrs.insert("kind".to_owned(), "invoice".to_owned());
    let inline_req = SignedRequest::sign(
        &fx.requester,
        CreatePromiseRequest {
            unique_name: "doc_inline_1".to_owned(),
            root_scope: "doc_inline_1".to_owned(),
            parent: None,
            parent_fence: None,
            detached: false,
            action_name: "run_action".to_owned(),
            version: Some("1.0.0".to_owned()),
            data: PromisePayload::binary(b"in"),
            metadata: BTreeMap::new(),
            start_at: None,
            deadline: Some(deadline),
            document: PromiseDocument::Inline {
                blob: inline_bytes.to_vec(),
                metadata: DocumentMetadata {
                    content_type: "application/json".to_owned(),
                    byte_length: u64::try_from(inline_bytes.len()).unwrap_or(u64::MAX),
                    content_hash: None,
                    storage_uri: None,
                    attributes: inline_attrs.clone(),
                },
            },
            quarantine_policy: None,
            ancestry_group_id: None,
            awaiting_trigger: false,
            scope: None,
        },
    )
    .expect("sign inline create");
    let created_inline = fx
        .store
        .create_promise(inline_req)
        .await
        .expect("create inline promise")
        .into_promise();
    assert_eq!(created_inline.document_version, 0);
    assert_eq!(
        created_inline.document,
        PromiseDocument::Inline {
            blob: inline_bytes.to_vec(),
            metadata: DocumentMetadata {
                content_type: "application/json".to_owned(),
                byte_length: u64::try_from(inline_bytes.len()).unwrap_or(u64::MAX),
                content_hash: Some(inline_hash),
                storage_uri: None,
                attributes: inline_attrs,
            },
        }
    );
    let loaded_inline = fx
        .store
        .get_by_id(created_inline.id)
        .await
        .expect("get_by_id")
        .expect("exists");
    assert_eq!(loaded_inline, created_inline);

    // Duplicate create with different document returns Existing unchanged.
    let dup_req = SignedRequest::sign(
        &fx.unrelated,
        CreatePromiseRequest {
            unique_name: "doc_inline_1".to_owned(),
            root_scope: "doc_inline_1".to_owned(),
            parent: None,
            parent_fence: None,
            detached: false,
            action_name: "run_action".to_owned(),
            version: Some("1.0.0".to_owned()),
            data: PromisePayload::binary(b"in"),
            metadata: BTreeMap::new(),
            start_at: None,
            deadline: Some(deadline),
            document: PromiseDocument::None,
            quarantine_policy: None,
            ancestry_group_id: None,
            awaiting_trigger: false,
            scope: None,
        },
    )
    .expect("sign dup create");
    let dup_out = fx
        .store
        .create_promise(dup_req)
        .await
        .expect("duplicate create must return Existing");
    assert!(dup_out.is_existing());
    assert_eq!(dup_out.promise(), &created_inline);

    // 2. External create stores metadata with no inline blob.
    let ext_meta = DocumentMetadata {
        content_type: "application/pdf".to_owned(),
        byte_length: 8192,
        content_hash: Some(Blake3Hasher::hash_bytes(b"pdf-bytes")),
        storage_uri: Some("cas://blake3/001122".to_owned()),
        attributes: BTreeMap::new(),
    };
    let ext_req = SignedRequest::sign(
        &fx.requester,
        CreatePromiseRequest {
            unique_name: "doc_external_1".to_owned(),
            root_scope: "doc_external_1".to_owned(),
            parent: None,
            parent_fence: None,
            detached: false,
            action_name: "run_action".to_owned(),
            version: Some("1.0.0".to_owned()),
            data: PromisePayload::binary(b"ext"),
            metadata: BTreeMap::new(),
            start_at: None,
            deadline: Some(deadline),
            document: PromiseDocument::External(ext_meta.clone()),
            quarantine_policy: None,
            ancestry_group_id: None,
            awaiting_trigger: false,
            scope: None,
        },
    )
    .expect("sign external create");
    let created_ext = fx
        .store
        .create_promise(ext_req)
        .await
        .expect("create external promise")
        .into_promise();
    assert_eq!(created_ext.document_version, 0);
    assert_eq!(created_ext.document, PromiseDocument::External(ext_meta));

    // 2b. Content-Addressable Storage (CAS) document create, reload, update, and audit hash.
    let mut cas_attrs = BTreeMap::new();
    cas_attrs.insert("chunker".to_owned(), "fastcdc".to_owned());
    let cas_ref = CasDocumentRef {
        manifest_digest: CasDigest::from_bytes(Blake3Hasher::hash_bytes(b"sql-cas-manifest")),
        content_digest: CasDigest::from_bytes(Blake3Hasher::hash_bytes(b"sql-cas-content")),
        total_bytes: 131_072,
        chunk_count: 2,
        content_type: "application/octet-stream".to_owned(),
        namespace: Some("uploads".to_owned()),
        attributes: cas_attrs,
    };
    let create_cas_request = SignedRequest::sign(
        &fx.requester,
        CreatePromiseRequest {
            unique_name: "doc_cas_1".to_owned(),
            root_scope: "doc_cas_1".to_owned(),
            parent: None,
            parent_fence: None,
            detached: false,
            action_name: "run_action".to_owned(),
            version: Some("1.0.0".to_owned()),
            data: PromisePayload::binary(b"cas"),
            metadata: BTreeMap::new(),
            start_at: None,
            deadline: Some(deadline),
            document: PromiseDocument::Cas(cas_ref.clone()),
            quarantine_policy: None,
            ancestry_group_id: None,
            awaiting_trigger: false,
            scope: None,
        },
    )
    .expect("sign cas create");
    let created_cas = fx
        .store
        .create_promise(create_cas_request)
        .await
        .expect("create cas promise")
        .into_promise();
    assert_eq!(created_cas.document_version, 0);
    assert_eq!(created_cas.document, PromiseDocument::Cas(cas_ref.clone()));
    let loaded_cas = fx
        .store
        .get_by_id(created_cas.id)
        .await
        .expect("get_by_id cas")
        .expect("cas promise exists");
    assert_eq!(loaded_cas.document, PromiseDocument::Cas(cas_ref));

    let cas_ref_v1 = CasDocumentRef {
        manifest_digest: CasDigest::from_bytes(Blake3Hasher::hash_bytes(b"sql-cas-manifest-v1")),
        content_digest: CasDigest::from_bytes(Blake3Hasher::hash_bytes(b"sql-cas-content-v1")),
        total_bytes: 0,
        chunk_count: 0,
        content_type: "application/octet-stream".to_owned(),
        namespace: None,
        attributes: BTreeMap::new(),
    };
    let updated_cas = fx
        .store
        .update_document(
            SignedRequest::sign(
                &fx.requester,
                UpdateDocumentRequest {
                    promise_id: created_cas.id,
                    expected_fence: None,
                    expected_document_version: 0,
                    document: PromiseDocument::Cas(cas_ref_v1.clone()),
                },
            )
            .expect("sign cas update"),
        )
        .await
        .expect("update cas document");
    assert_eq!(updated_cas.document_version, 1);
    assert_eq!(
        updated_cas.document,
        PromiseDocument::Cas(cas_ref_v1.clone())
    );
    let cas_audit = fx
        .store
        .list_audit_events(AuditEventQuery {
            promise_id: Some(created_cas.id),
            root_scope: None,
            after_seq: None,
            limit: Some(20),
        })
        .await
        .expect("list cas audit events");
    let cas_doc_event = cas_audit
        .events
        .iter()
        .find(|ev| ev.event_type == AuditEventType::DocumentUpdated)
        .expect("DocumentUpdated audit event must exist for CAS update");
    assert_eq!(
        cas_doc_event.details["content_hash"].as_str(),
        Some(cas_ref_v1.content_digest.to_hex().as_str())
    );

    // 3. Taskless update_document + replay protection + authority check.
    let upd_v0 = SignedRequest::sign(
        &fx.requester,
        UpdateDocumentRequest {
            promise_id: created_inline.id,
            expected_fence: None,
            expected_document_version: 0,
            document: PromiseDocument::External(DocumentMetadata {
                content_type: "text/plain".to_owned(),
                byte_length: 12,
                content_hash: None,
                storage_uri: Some("cas://v1".to_owned()),
                attributes: BTreeMap::new(),
            }),
        },
    )
    .expect("sign update v0");
    let updated_v1 = fx
        .store
        .update_document(upd_v0.clone())
        .await
        .expect("update v0 -> v1");
    assert_eq!(updated_v1.document_version, 1);

    let replay_err = fx
        .store
        .update_document(upd_v0)
        .await
        .expect_err("replayed update must fail on document_version");
    assert_eq!(
        replay_err,
        PromiseStoreError::DocumentVersionConflict {
            expected: 0,
            actual: 1,
        }
    );

    let unauth_err = fx
        .store
        .update_document(
            SignedRequest::sign(
                &fx.unrelated,
                UpdateDocumentRequest {
                    promise_id: created_inline.id,
                    expected_fence: None,
                    expected_document_version: 1,
                    document: PromiseDocument::None,
                },
            )
            .expect("sign unauth"),
        )
        .await
        .expect_err("non-requester must fail");
    assert_eq!(unauth_err, PromiseStoreError::NotOwner);

    // 4. Task-backed update_document enforces worker ownership and fencing without changing fence.
    let task_p = fx
        .store
        .create_task(sign_root_task(
            &fx.requester,
            "doc_task_1",
            b"t",
            Some(deadline),
        ))
        .await
        .expect("create task")
        .into_promise();
    let locked = fx
        .store
        .lock_task(sign_lock(&fx.worker_a, task_p.id, 10_000))
        .await
        .expect("lock task");
    let task_before = locked.task.as_ref().expect("task").clone();

    let wrong_worker_err = fx
        .store
        .update_document(
            SignedRequest::sign(
                &fx.worker_b,
                UpdateDocumentRequest {
                    promise_id: task_p.id,
                    expected_fence: Some(task_before.fence),
                    expected_document_version: 0,
                    document: PromiseDocument::None,
                },
            )
            .expect("sign wrong worker"),
        )
        .await
        .expect_err("wrong worker must fail");
    assert_eq!(wrong_worker_err, PromiseStoreError::NotOwner);

    let task_updated = fx
        .store
        .update_document(
            SignedRequest::sign(
                &fx.worker_a,
                UpdateDocumentRequest {
                    promise_id: task_p.id,
                    expected_fence: Some(task_before.fence),
                    expected_document_version: 0,
                    document: PromiseDocument::Inline {
                        blob: b"worker-doc".to_vec(),
                        metadata: DocumentMetadata {
                            content_type: "text/plain".to_owned(),
                            byte_length: 10,
                            content_hash: None,
                            storage_uri: None,
                            attributes: BTreeMap::new(),
                        },
                    },
                },
            )
            .expect("sign worker update"),
        )
        .await
        .expect("owning worker update must succeed");
    assert_eq!(task_updated.document_version, 1);
    assert_eq!(task_updated.task.as_ref().expect("task"), &task_before);

    // 5. AlreadySettled checked BEFORE deadline.
    let settled = fx
        .store
        .settle_promise(
            SignedRequest::sign(
                &fx.requester,
                SettlePromiseRequest {
                    promise_id: created_inline.id,
                    version: "1.0.0".to_owned(),
                    status: PromiseStatus::Resolved,
                    result: Some(PromisePayload::binary(b"done")),
                },
            )
            .expect("sign settle"),
        )
        .await
        .expect("settle promise");
    fx.advance_ms(120_000);
    let settled_err = fx
        .store
        .update_document(
            SignedRequest::sign(
                &fx.requester,
                UpdateDocumentRequest {
                    promise_id: created_inline.id,
                    expected_fence: None,
                    expected_document_version: 1,
                    document: PromiseDocument::None,
                },
            )
            .expect("sign settled update"),
        )
        .await
        .expect_err("settled promise past deadline must return AlreadySettled");
    assert_eq!(
        settled_err,
        PromiseStoreError::AlreadySettled(Box::new(settled))
    );

    // 6. SQL CHECK (document_blob IS NULL OR document_metadata IS NOT NULL) rejects orphan blob.
    let bad_sql = fx.query_store().dialect().rewrite_placeholders(
        "UPDATE durable_promises SET document_blob = ?, document_metadata = NULL WHERE id = ?",
    );
    let check_res = fx
        .query_store()
        .execute(
            &bad_sql,
            &[
                foundation_db::DataValue::Blob(b"orphan".to_vec()),
                foundation_db::DataValue::Text(created_ext.id.as_uuid().to_string()),
            ],
        )
        .await;
    assert!(
        check_res.is_err(),
        "{}: SQL CHECK constraint must reject document_blob without document_metadata",
        D::name()
    );

    fx.cleanup().await;
}

/// Verifies all six [`PromisePayload`] variants round-trip with `NULL` blobs for
/// `Json`/`Text` and raw binary blobs for `Binary`/`Protobuf`/`Flatbuffers`/`Arrow`.
#[allow(clippy::too_many_lines)]
async fn spec_payload_variants_round_trip<D: PromiseStoreDriver>() {
    let Some(fx) = setup_driver::<D>(true).await else {
        return;
    };

    let deadline = fx.now_ms() + 60_000;
    let mut meta = BTreeMap::new();
    meta.insert("env".to_owned(), "test".to_owned());

    let cases = vec![
        (
            "payload-json",
            false,
            PromisePayload::Json {
                value: serde_json::json!({"amount": 100, "currency": "USD"}),
                metadata: meta.clone(),
            },
            PromisePayload::text("settled-text"),
            false,
        ),
        (
            "payload-text",
            false,
            PromisePayload::Text {
                value: "plain text body".to_owned(),
                content_type: Some("text/plain".to_owned()),
                metadata: meta.clone(),
            },
            PromisePayload::json(serde_json::json!({"ok": true})),
            false,
        ),
        (
            "payload-binary",
            true,
            PromisePayload::Binary {
                data: vec![0x00, 0xFF, 0x10, 0x20],
                content_type: Some("application/octet-stream".to_owned()),
                metadata: meta.clone(),
            },
            PromisePayload::binary(vec![0xDE, 0xAD, 0xBE, 0xEF]),
            true,
        ),
        (
            "payload-protobuf",
            true,
            PromisePayload::Protobuf {
                schema: "ewe.test.v1.Request".to_owned(),
                data: vec![0x08, 0x96, 0x01],
                metadata: meta.clone(),
            },
            PromisePayload::protobuf("ewe.test.v1.Response", vec![0x10, 0x01]),
            true,
        ),
        (
            "payload-flatbuffers",
            true,
            PromisePayload::Flatbuffers {
                schema: "ewe.test.v1.FbRoot".to_owned(),
                data: vec![0x14, 0x00, 0x00, 0x00, 0x01, 0x02],
                metadata: meta.clone(),
            },
            PromisePayload::flatbuffers("ewe.test.v1.FbReply", vec![0x0C, 0x00, 0x00, 0x00]),
            true,
        ),
        (
            "payload-arrow",
            true,
            PromisePayload::Arrow {
                schema: Some("ewe.test.v1.ArrowBatch".to_owned()),
                data: vec![b'A', b'R', b'R', b'O', b'W', b'1'],
                metadata: meta,
            },
            PromisePayload::arrow(None, vec![0xFF, 0xFF, 0xFF, 0xFF]),
            true,
        ),
    ];

    let query_store = fx.query_store();
    let sql = query_store.dialect().rewrite_placeholders(
        "SELECT data, data_blob, result, result_blob FROM durable_promises WHERE id = ?",
    );

    for (name, expects_data_blob, input_payload, result_payload, expects_result_blob) in cases {
        let expected_hash = input_payload
            .compute_blake3_hash()
            .expect("compute input payload hash");
        let (expected_data_text, expected_data_blob) = input_payload
            .encode_for_storage()
            .expect("encode input payload");
        let (expected_result_text, expected_result_blob) = result_payload
            .encode_for_storage()
            .expect("encode result payload");

        let created = fx
            .store
            .create_promise(
                SignedRequest::sign(
                    &fx.requester,
                    CreatePromiseRequest {
                        unique_name: name.to_owned(),
                        root_scope: name.to_owned(),
                        parent: None,
                        parent_fence: None,
                        detached: false,
                        action_name: "payload_check".to_owned(),
                        version: None,
                        data: input_payload.clone(),
                        metadata: BTreeMap::new(),
                        start_at: None,
                        deadline: Some(deadline),
                        document: PromiseDocument::None,
                        quarantine_policy: None,
                        ancestry_group_id: None,
                        awaiting_trigger: false,
                        scope: None,
                    },
                )
                .expect("sign create_promise"),
            )
            .await
            .expect("create_promise")
            .into_promise();
        assert_eq!(created.data, input_payload);
        assert_eq!(created.data_hash, expected_hash);

        let settled = fx
            .store
            .settle_promise(
                SignedRequest::sign(
                    &fx.requester,
                    SettlePromiseRequest {
                        promise_id: created.id,
                        version: created.version.clone(),
                        status: PromiseStatus::Resolved,
                        result: Some(result_payload.clone()),
                    },
                )
                .expect("sign settle_promise"),
            )
            .await
            .expect("settle_promise");
        assert_eq!(settled.result.as_ref(), Some(&result_payload));

        let loaded = fx
            .store
            .get_by_id(created.id)
            .await
            .expect("get_by_id")
            .expect("stored promise");
        assert_eq!(loaded.data, input_payload);
        assert_eq!(loaded.data_hash, expected_hash);
        assert_eq!(loaded.result.as_ref(), Some(&result_payload));

        let rows = query_store
            .query(
                &sql,
                &[foundation_db::DataValue::Text(
                    created.id.as_uuid().to_string(),
                )],
            )
            .await
            .expect("query raw columns")
            .collect_all()
            .await
            .expect("collect raw columns");
        assert_eq!(rows.len(), 1);
        let row = &rows[0];
        let raw_data = row.get::<String>(0).expect("raw data TEXT");
        let raw_data_blob = row.get::<Option<Vec<u8>>>(1).expect("raw data_blob");
        let raw_result = row.get::<Option<String>>(2).expect("raw result TEXT");
        let raw_result_blob = row.get::<Option<Vec<u8>>>(3).expect("raw result_blob");

        let raw_data_json: serde_json::Value =
            serde_json::from_str(&raw_data).expect("parse raw data JSON");
        let expected_data_json: serde_json::Value =
            serde_json::from_str(&expected_data_text).expect("parse expected data JSON");
        assert_eq!(raw_data_json, expected_data_json);
        assert_eq!(raw_data_blob.is_some(), expects_data_blob);
        assert_eq!(raw_data_blob, expected_data_blob);

        let raw_result_json: serde_json::Value = serde_json::from_str(
            raw_result
                .as_deref()
                .expect("raw result JSON must be present"),
        )
        .expect("parse raw result JSON");
        let expected_result_json: serde_json::Value =
            serde_json::from_str(&expected_result_text).expect("parse expected result JSON");
        assert_eq!(raw_result_json, expected_result_json);
        assert_eq!(raw_result_blob.is_some(), expects_result_blob);
        assert_eq!(raw_result_blob, expected_result_blob);
    }

    fx.cleanup().await;
}

/// Counts local action invocations and returns a fixed payload outcome.
struct CountingClientAction {
    name: String,
    version: String,
    runs: Arc<AtomicUsize>,
    outcome: Result<PromisePayload, PromisePayload>,
}

impl CountingClientAction {
    fn succeeding(
        name: impl Into<String>,
        version: impl Into<String>,
        result: PromisePayload,
    ) -> (Self, Arc<AtomicUsize>) {
        let runs = Arc::new(AtomicUsize::new(0));
        (
            Self {
                name: name.into(),
                version: version.into(),
                runs: Arc::clone(&runs),
                outcome: Ok(result),
            },
            runs,
        )
    }

    fn failing(
        name: impl Into<String>,
        version: impl Into<String>,
        err_payload: PromisePayload,
    ) -> (Self, Arc<AtomicUsize>) {
        let runs = Arc::new(AtomicUsize::new(0));
        (
            Self {
                name: name.into(),
                version: version.into(),
                runs: Arc::clone(&runs),
                outcome: Err(err_payload),
            },
            runs,
        )
    }
}

impl DurableAction for CountingClientAction {
    fn action_name(&self) -> &str {
        &self.name
    }

    fn version(&self) -> &str {
        &self.version
    }

    fn run(&self, _payload: PromisePayload) -> ActionFuture<'_> {
        self.runs.fetch_add(1, Ordering::SeqCst);
        let outcome = self.outcome.clone();
        Box::pin(async move { outcome })
    }
}

/// Verifies [`DurableTaskClient`] through [`LocalStoreTransport`] on every SQL engine.
#[allow(clippy::too_many_lines)]
async fn spec_durable_task_client<D: PromiseStoreDriver>() {
    let Some(fx) = setup_driver::<D>(true).await else {
        return;
    };

    let transport = Arc::new(LocalStoreTransport::new(Arc::clone(&fx.store)));
    let signer: Arc<dyn ActorSigner> = Arc::new(fx.requester.clone());
    let client = DurableTaskClient::new(transport, signer, fx.ctx.fork(), ClientConfig::default());

    // 1. Local execution succeeds, deduplicates on replay, and maps action errors.
    let ok_payload = PromisePayload::text("local-input");
    let expected_ok = PromisePayload::text("local-result");
    let (action_ok, runs_ok) =
        CountingClientAction::succeeding("compute_total", "1.0.0", expected_ok.clone());
    let executed = client
        .create(action_ok, ok_payload.clone())
        .execute()
        .await
        .expect("local execute must resolve");
    assert_eq!(runs_ok.load(Ordering::SeqCst), 1);
    assert_eq!(executed.status, PromiseStatus::Resolved);
    assert_eq!(executed.result.as_ref(), Some(&expected_ok));
    assert!(executed.task.is_none());

    let (action_replay, runs_replay) = CountingClientAction::succeeding(
        "compute_total",
        "1.0.0",
        PromisePayload::text("second-result"),
    );
    let replayed = client
        .create(action_replay, ok_payload)
        .execute()
        .await
        .expect("replay execute must return stored promise");
    assert_eq!(runs_replay.load(Ordering::SeqCst), 0);
    assert_eq!(replayed.id, executed.id);
    assert_eq!(replayed.status, PromiseStatus::Resolved);
    assert_eq!(replayed.result.as_ref(), Some(&expected_ok));

    let err_payload = PromisePayload::text("validation-error");
    let (action_fail, runs_fail) =
        CountingClientAction::failing("validate_total", "1.0.0", err_payload.clone());
    let fail_err = client
        .create(action_fail, PromisePayload::text("bad-input"))
        .execute()
        .await
        .expect_err("failing local action must return Err");
    assert_eq!(runs_fail.load(Ordering::SeqCst), 1);
    match fail_err.current_context() {
        ClientError::Failed(settled) => {
            assert_eq!(settled.status, PromiseStatus::RejectedFailed);
            assert_eq!(settled.result.as_ref(), Some(&err_payload));
        }
        other => panic!("expected ClientError::Failed, got {other:?}"),
    }

    // 2. Auto-derived versioned CompactId separates v1 and v2; explicit root rejects v2.
    let shared_payload = PromisePayload::text("versioned-payload");
    let payload_hash = shared_payload
        .compute_blake3_hash()
        .expect("compute payload hash");
    let (action_v1, runs_v1) =
        CountingClientAction::succeeding("price_order", "1.0.0", PromisePayload::text("v1-out"));
    let (action_v2, runs_v2) =
        CountingClientAction::succeeding("price_order", "2.0.0", PromisePayload::text("v2-out"));

    let p_v1 = client
        .create(action_v1, shared_payload.clone())
        .execute()
        .await
        .expect("v1 auto-derived execute must succeed");
    let p_v2 = client
        .create(action_v2, shared_payload.clone())
        .execute()
        .await
        .expect("v2 auto-derived execute must succeed");
    assert_eq!(runs_v1.load(Ordering::SeqCst), 1);
    assert_eq!(runs_v2.load(Ordering::SeqCst), 1);
    assert_eq!(
        p_v1.unique_name,
        format!(
            "price_order-{}",
            CompactId::from_bytes("1.0.0", &payload_hash)
        )
    );
    assert_eq!(
        p_v2.unique_name,
        format!(
            "price_order-{}",
            CompactId::from_bytes("2.0.0", &payload_hash)
        )
    );
    assert_ne!(p_v1.id, p_v2.id);

    let (explicit_v1, _) =
        CountingClientAction::succeeding("process_order", "1.0.0", PromisePayload::text("ok"));
    let (explicit_v2, explicit_v2_runs) =
        CountingClientAction::succeeding("process_order", "2.0.0", PromisePayload::text("ok"));
    let order_v1 = client
        .create(explicit_v1, shared_payload.clone())
        .with_root_id("order-42")
        .execute()
        .await
        .expect("explicit root v1 must succeed");
    assert_eq!(order_v1.unique_name, "order-42");

    let conflict_err = client
        .create(explicit_v2, shared_payload)
        .with_root_id("order-42")
        .execute()
        .await
        .expect_err("explicit root v2 must reject version mismatch");
    assert!(
        matches!(
            conflict_err.current_context(),
            ClientError::Store(PromiseStoreError::ParameterConflict)
        ),
        "expected ParameterConflict, got {:?}",
        conflict_err.current_context()
    );
    assert_eq!(explicit_v2_runs.load(Ordering::SeqCst), 0);

    // 3. Remote scheduling exercises TaskHandle::{is_created, wait, refresh, cancel}.
    let ok_handle = client
        .create_remote("charge_card", "1.0.0", PromisePayload::text("card-ok"))
        .with_root_id("charge-ok")
        .schedule()
        .await
        .expect("schedule charge-ok");
    assert!(ok_handle.is_created());
    assert!(!ok_handle.is_existing());
    assert!(ok_handle.task_id().is_some());

    let mut wait_ok = ok_handle.wait();
    let ok_waker = CountingWaker::new();
    let ok_wakes_before = park_until_waiting(&mut wait_ok, &ok_waker);

    let locked = fx
        .store
        .lock_task(sign_lock(&fx.worker_a, ok_handle.id(), 5_000))
        .await
        .expect("worker_a locks charge-ok");
    let fence = locked.task.as_ref().expect("locked task").fence;
    let settled_payload = PromisePayload::text("charged-100");
    fx.store
        .settle_task(
            SignedRequest::sign(
                &fx.worker_a,
                SettleTaskRequest {
                    promise_id: ok_handle.id(),
                    fence,
                    version: "1.0.0".to_owned(),
                    status: TaskStatus::Fulfilled,
                    result: Some(settled_payload.clone()),
                    retryable: false,
                },
            )
            .expect("sign settle_task"),
        )
        .await
        .expect("worker_a fulfills charge-ok");
    assert!(
        ok_waker.count() > ok_wakes_before,
        "settle_task must wake TaskHandle::wait"
    );

    let resolved = wait_ok
        .await
        .expect("TaskHandle::wait must return Ok(Resolved)");
    assert_eq!(resolved.status, PromiseStatus::Resolved);
    assert_eq!(resolved.result.as_ref(), Some(&settled_payload));

    let refreshed_ok = ok_handle
        .refresh()
        .await
        .expect("TaskHandle::refresh must succeed");
    assert_eq!(refreshed_ok, resolved);

    let cancel_handle = client
        .create_remote("charge_card", "1.0.0", PromisePayload::text("card-cancel"))
        .with_root_id("charge-cancel")
        .schedule()
        .await
        .expect("schedule charge-cancel");
    assert!(cancel_handle.is_created());

    let mut wait_cancel = cancel_handle.wait();
    let cancel_waker = CountingWaker::new();
    let cancel_wakes_before = park_until_waiting(&mut wait_cancel, &cancel_waker);

    let cancel_payload = PromisePayload::text("buyer-cancelled");
    let cancelled = cancel_handle
        .cancel(Some(cancel_payload.clone()))
        .await
        .expect("TaskHandle::cancel must succeed");
    assert_eq!(cancelled.status, PromiseStatus::RejectedCancelled);
    assert_eq!(cancelled.result.as_ref(), Some(&cancel_payload));
    assert!(
        cancel_waker.count() > cancel_wakes_before,
        "TaskHandle::cancel must wake TaskHandle::wait"
    );

    let cancel_err = wait_cancel
        .await
        .expect_err("TaskHandle::wait must return Err on cancel");
    match cancel_err.current_context() {
        ClientError::Cancelled(settled) => {
            assert_eq!(settled.status, PromiseStatus::RejectedCancelled);
            assert_eq!(settled.result.as_ref(), Some(&cancel_payload));
        }
        other => panic!("expected ClientError::Cancelled, got {other:?}"),
    }

    let refreshed_cancel = cancel_handle
        .refresh()
        .await
        .expect("TaskHandle::refresh after cancel must succeed");
    assert_eq!(refreshed_cancel.status, PromiseStatus::RejectedCancelled);
    assert_eq!(refreshed_cancel.result.as_ref(), Some(&cancel_payload));

    // 4. Client lookup methods read stored records by name and by id.
    let by_name = client
        .get_by_name("charge-ok")
        .await
        .expect("client get_by_name")
        .expect("charge-ok must exist by name");
    let by_id = client
        .get_by_id(ok_handle.id())
        .await
        .expect("client get_by_id")
        .expect("charge-ok must exist by id");
    assert_eq!(by_name, resolved);
    assert_eq!(by_id, resolved);

    let missing = client
        .get_by_name("does-not-exist")
        .await
        .expect("missing lookup must succeed");
    assert!(missing.is_none());

    fx.cleanup().await;
}

#[valtron::durable_task(name = "sql_order", version = "1.0.0")]
async fn sql_order(
    ctx: TaskContext,
    payload: PromisePayload,
) -> Result<PromisePayload, PromisePayload> {
    let renewed = ctx
        .renew_lease(60_000)
        .await
        .map_err(|err| PromisePayload::text(format!("renew_lease failed: {err}")))?;
    assert_eq!(
        renewed.task.as_ref().expect("task present").fence,
        ctx.fence()
    );

    let blob = b"{\"order\":\"sql-order-1\",\"state\":\"processed\"}".to_vec();
    let inline_doc = PromiseDocument::Inline {
        metadata: DocumentMetadata {
            content_type: "application/json".to_owned(),
            byte_length: u64::try_from(blob.len()).unwrap_or(u64::MAX),
            content_hash: None,
            storage_uri: None,
            attributes: BTreeMap::new(),
        },
        blob,
    };
    let updated = ctx
        .update_document(inline_doc)
        .await
        .map_err(|err| PromisePayload::text(format!("update_document failed: {err}")))?;
    assert_eq!(updated.document_version, 1);
    assert_eq!(ctx.document_version(), 1);

    let input = match payload {
        PromisePayload::Text { value, .. } => value,
        _ => String::from("empty"),
    };
    Ok(PromisePayload::text(format!("sql-done:{input}")))
}

async fn spec_durable_worker_and_macro<D: PromiseStoreDriver>() {
    let Some(fx) = setup_driver::<D>(true).await else {
        return;
    };

    let transport = Arc::new(LocalStoreTransport::new(Arc::clone(&fx.store)));
    let requester_signer: Arc<dyn ActorSigner> = Arc::new(fx.requester.clone());
    let client = DurableTaskClient::new(
        Arc::clone(&transport),
        requester_signer,
        fx.ctx.fork(),
        ClientConfig::default(),
    );

    let mut registry = ActionRegistry::new();
    registry
        .register::<sql_order>()
        .expect("register sql_order");

    let worker_transport: Arc<dyn PromiseTransport> = transport;
    let worker_signer: Arc<dyn ActorSigner> = Arc::new(fx.worker_a.clone());
    let worker = DurableWorker::builder(worker_transport, worker_signer, fx.ctx.fork(), registry)
        .with_config(WorkerConfig::default())
        .with_executor(Arc::new(ValtronTaskExecutor::new()))
        .build();

    // 1. Version-mismatch rejects before locking, leaving fence at 0.
    let mismatch_handle = client
        .create_remote("sql_order", "2.0.0", PromisePayload::text("wrong-ver"))
        .with_root_id("sql-order-mismatch")
        .schedule()
        .await
        .expect("schedule mismatched sql_order");

    let mismatch_err = worker
        .execute(mismatch_handle.id())
        .await
        .expect_err("version mismatch must fail before locking");
    match mismatch_err.current_context() {
        WorkerError::VersionMismatch {
            action_name,
            requested_version,
            registered_versions,
        } => {
            assert_eq!(action_name, "sql_order");
            assert_eq!(requested_version, "2.0.0");
            assert_eq!(registered_versions, &vec![String::from("1.0.0")]);
        }
        other => panic!("expected WorkerError::VersionMismatch, got {other:?}"),
    }

    let untouched = fx
        .store
        .get_by_id(mismatch_handle.id())
        .await
        .expect("read untouched promise")
        .expect("mismatched promise must exist");
    assert_eq!(untouched.status, PromiseStatus::Pending);
    let untouched_task = untouched.task.as_ref().expect("task present");
    assert_eq!(untouched_task.status, TaskStatus::Pending);
    assert!(untouched_task.locked_by.is_none());
    assert_eq!(untouched_task.fence, 0);

    // 2. Schedule typed task via macro and execute via DurableWorker + ValtronTaskExecutor.
    let order_handle = client
        .task::<sql_order>(PromisePayload::text("item-42"))
        .with_root_id("sql-order-1")
        .schedule()
        .await
        .expect("schedule sql-order-1");

    let settled = worker
        .execute(order_handle.id())
        .await
        .expect("sql-order-1 dispatch must resolve");
    assert_eq!(settled.id, order_handle.id());
    assert_eq!(settled.status, PromiseStatus::Resolved);
    assert_eq!(
        settled.result,
        Some(PromisePayload::text("sql-done:item-42"))
    );
    assert_eq!(settled.document_version, 1);

    let persisted = fx
        .store
        .get_by_id(order_handle.id())
        .await
        .expect("read persisted sql-order-1")
        .expect("sql-order-1 must persist");
    assert_eq!(persisted.status, PromiseStatus::Resolved);
    assert_eq!(persisted.document_version, 1);
    match &persisted.document {
        PromiseDocument::Inline { blob, metadata } => {
            assert_eq!(blob, b"{\"order\":\"sql-order-1\",\"state\":\"processed\"}");
            assert_eq!(metadata.content_type, "application/json");
        }
        other => panic!("expected persisted Inline document, got {other:?}"),
    }

    fx.cleanup().await;
}

struct SqlLocalStepAction {
    name: &'static str,
    runs: Arc<AtomicUsize>,
}

impl DurableAction for SqlLocalStepAction {
    fn action_name(&self) -> &str {
        self.name
    }

    fn version(&self) -> &'static str {
        "1.0.0"
    }

    fn run(&self, payload: PromisePayload) -> ActionFuture<'_> {
        let name = self.name;
        let runs = Arc::clone(&self.runs);
        Box::pin(async move {
            runs.fetch_add(1, Ordering::SeqCst);
            let input = match payload {
                PromisePayload::Text { value, .. } => value,
                _ => String::from("empty"),
            };
            Ok(PromisePayload::text(format!("{name}:{input}")))
        })
    }
}

#[valtron::durable_task(name = "sql_child_with_sub", version = "1.0.0")]
async fn sql_child_with_sub(
    ctx: TaskContext,
    payload: PromisePayload,
) -> Result<PromisePayload, PromisePayload> {
    let sub_runs = Arc::new(AtomicUsize::new(0));
    let sub = ctx
        .create(
            SqlLocalStepAction {
                name: "sub_step",
                runs: sub_runs,
            },
            payload,
        )
        .with_child_id("sub")
        .execute()
        .await
        .map_err(|err| PromisePayload::text(format!("sub failed: {err}")))?;
    let sub_out = match sub.result {
        Some(PromisePayload::Text { value, .. }) => value,
        _ => String::from("none"),
    };
    Ok(PromisePayload::text(format!("remote+{sub_out}")))
}

struct SqlChildWorkflowParent {
    local_runs: Arc<AtomicUsize>,
    remote_child_id: Arc<Mutex<Option<PromiseId>>>,
    observed_initial_deadline: Arc<Mutex<Option<u64>>>,
    observed_after_detached_deadline: Arc<Mutex<Option<u64>>>,
    observed_after_120s_deadline: Arc<Mutex<Option<u64>>>,
    observed_parent_status_after_detached: Arc<Mutex<Option<TaskStatus>>>,
}

impl DurableTask for SqlChildWorkflowParent {
    fn action_name(&self) -> &'static str {
        "sql_child_workflow"
    }

    fn version(&self) -> &'static str {
        "1.0.0"
    }

    fn run(&self, ctx: TaskContext, payload: PromisePayload) -> TaskRunFuture<'_> {
        let local_runs = Arc::clone(&self.local_runs);
        let remote_child_id = Arc::clone(&self.remote_child_id);
        let observed_initial = Arc::clone(&self.observed_initial_deadline);
        let observed_after_detached = Arc::clone(&self.observed_after_detached_deadline);
        let observed_after_120s = Arc::clone(&self.observed_after_120s_deadline);
        let observed_status = Arc::clone(&self.observed_parent_status_after_detached);

        Box::pin(async move {
            *observed_initial.lock().expect("lock initial deadline") = Some(ctx.deadline());

            // 1. Local child via ctx.create(action, payload).execute().
            let local = ctx
                .create(
                    SqlLocalStepAction {
                        name: "validate",
                        runs: local_runs,
                    },
                    payload.clone(),
                )
                .with_child_id("local")
                .execute()
                .await
                .map_err(|err| PromisePayload::text(format!("local failed: {err}")))?;
            let local_out = match local.result {
                Some(PromisePayload::Text { value, .. }) => value,
                _ => String::from("none"),
            };

            // 2. Detached child does not block parent or expand parent deadline.
            let _detached = ctx
                .create_remote("audit_event", "1.0.0", PromisePayload::text("audit"))
                .with_child_id("audit")
                .with_deadline_ms(180_000)
                .detached()
                .schedule()
                .await
                .map_err(|err| PromisePayload::text(format!("detached failed: {err}")))?;
            let after_detached = ctx
                .get_promise()
                .await
                .map_err(|err| PromisePayload::text(format!("get_promise failed: {err}")))?;
            *observed_after_detached.lock().expect("lock after detached") =
                Some(after_detached.deadline);
            *observed_status.lock().expect("lock status") =
                after_detached.task.as_ref().map(|task| task.status);

            // 3. Non-detached child expands parent deadline up to max_deadline_duration_ms.
            let remote_handle = ctx
                .task::<sql_child_with_sub>(payload)
                .with_child_id("parent")
                .with_deadline_ms(120_000)
                .schedule()
                .await
                .map_err(|err| PromisePayload::text(format!("remote schedule failed: {err}")))?;
            *remote_child_id.lock().expect("lock remote child id") = Some(remote_handle.id());

            let after_120s = ctx
                .get_promise()
                .await
                .map_err(|err| PromisePayload::text(format!("get_promise 120s failed: {err}")))?;
            *observed_after_120s.lock().expect("lock after 120s") = Some(after_120s.deadline);

            // 4. Child beyond max_deadline_duration_ms (300s) fails with InvalidDeadline.
            let err_600s = ctx
                .create_remote("too_long", "1.0.0", PromisePayload::text("600s"))
                .with_child_id("too_long")
                .with_deadline_ms(600_000)
                .schedule()
                .await
                .expect_err("child exceeding max_deadline_duration_ms must fail");
            assert!(
                matches!(
                    err_600s.current_context(),
                    WorkerError::Store(PromiseStoreError::InvalidDeadline)
                ),
                "expected InvalidDeadline, got {:?}",
                err_600s.current_context()
            );

            // 5. Await remote child settlement via ChildHandle::wait().
            let remote_settled = remote_handle
                .wait()
                .await
                .map_err(|err| PromisePayload::text(format!("remote wait failed: {err}")))?;
            let remote_out = match remote_settled.result {
                Some(PromisePayload::Text { value, .. }) => value,
                _ => String::from("none"),
            };

            Ok(PromisePayload::text(format!("{local_out}|{remote_out}")))
        })
    }
}

struct SqlResurrectParent {
    runs: Arc<AtomicUsize>,
}

impl DurableTask for SqlResurrectParent {
    fn action_name(&self) -> &'static str {
        "sql_resurrect_parent"
    }

    fn version(&self) -> &'static str {
        "1.0.0"
    }

    fn run(&self, ctx: TaskContext, payload: PromisePayload) -> TaskRunFuture<'_> {
        let runs = Arc::clone(&self.runs);
        Box::pin(async move {
            let child = ctx
                .create(
                    SqlLocalStepAction {
                        name: "step1",
                        runs,
                    },
                    payload,
                )
                .with_child_id("step1")
                .execute()
                .await
                .map_err(|err| PromisePayload::text(format!("resurrect failed: {err}")))?;
            let out = match child.result {
                Some(PromisePayload::Text { value, .. }) => value,
                _ => String::from("none"),
            };
            Ok(PromisePayload::text(format!("resurrected:{out}")))
        })
    }
}

#[allow(clippy::too_many_lines)]
async fn spec_child_steps_and_replay<D: PromiseStoreDriver>() {
    let config = PromiseConfig::default().with_max_deadline_duration_ms(300_000);
    let Some(fx) = setup_driver_with_config::<D>(true, config).await else {
        return;
    };

    let transport = Arc::new(LocalStoreTransport::new(Arc::clone(&fx.store)));
    let requester_signer: Arc<dyn ActorSigner> = Arc::new(fx.requester.clone());
    let client = DurableTaskClient::new(
        Arc::clone(&transport),
        requester_signer,
        fx.ctx.fork(),
        ClientConfig::default(),
    );

    let local_runs = Arc::new(AtomicUsize::new(0));
    let remote_child_id = Arc::new(Mutex::new(None));
    let observed_initial_deadline = Arc::new(Mutex::new(None));
    let observed_after_detached_deadline = Arc::new(Mutex::new(None));
    let observed_after_120s_deadline = Arc::new(Mutex::new(None));
    let observed_parent_status_after_detached = Arc::new(Mutex::new(None));

    let mut registry = ActionRegistry::new();
    registry
        .register::<sql_child_with_sub>()
        .expect("register sql_child_with_sub");
    registry
        .register_instance(SqlChildWorkflowParent {
            local_runs: Arc::clone(&local_runs),
            remote_child_id: Arc::clone(&remote_child_id),
            observed_initial_deadline: Arc::clone(&observed_initial_deadline),
            observed_after_detached_deadline: Arc::clone(&observed_after_detached_deadline),
            observed_after_120s_deadline: Arc::clone(&observed_after_120s_deadline),
            observed_parent_status_after_detached: Arc::clone(
                &observed_parent_status_after_detached,
            ),
        })
        .expect("register SqlChildWorkflowParent");

    let worker_transport: Arc<dyn PromiseTransport> = transport;
    let worker_a = DurableWorker::new(
        Arc::clone(&worker_transport),
        Arc::new(fx.worker_a.clone()),
        fx.ctx.fork(),
        registry.clone(),
        WorkerConfig::default(),
    );
    let worker_b = DurableWorker::new(
        Arc::clone(&worker_transport),
        Arc::new(fx.worker_b.clone()),
        fx.ctx.fork(),
        registry.clone(),
        WorkerConfig::default(),
    );

    // 1. Schedule root parent with 60s deadline and drive until it blocks on remote child.
    let root_handle = client
        .create_remote("sql_child_workflow", "1.0.0", PromisePayload::text("item"))
        .with_root_id("root")
        .with_deadline_ms(60_000)
        .schedule()
        .await
        .expect("schedule root workflow");

    let mut parent_fut = worker_a.dispatch_promise(root_handle.id());
    let waker = CountingWaker::new();
    let _ = park_until_waiting(&mut parent_fut, &waker);

    let child_id = remote_child_id
        .lock()
        .expect("lock remote child id")
        .expect("remote child must be scheduled");

    // 2. Worker B executes remote child `root.parent`, which creates nested `root.parent::sub`.
    let settled_remote = worker_b
        .dispatch_promise(child_id)
        .await
        .expect("remote child must settle");
    assert_eq!(settled_remote.status, PromiseStatus::Resolved);
    assert_eq!(
        settled_remote.settled_by.as_ref(),
        Some(fx.worker_b.public_key())
    );
    assert_eq!(
        settled_remote
            .task
            .as_ref()
            .expect("remote child task")
            .settled_by
            .as_ref(),
        Some(fx.worker_b.public_key())
    );

    // 3. Parent unblocks and settles with combined local + remote + nested sub-child output.
    let settled_root = parent_fut.await.expect("root workflow must settle");
    assert_eq!(settled_root.status, PromiseStatus::Resolved);
    assert_eq!(
        settled_root.result,
        Some(PromisePayload::text("validate:item|remote+sub_step:item"))
    );
    assert_eq!(
        settled_root.settled_by.as_ref(),
        Some(fx.worker_a.public_key())
    );
    assert_eq!(local_runs.load(Ordering::SeqCst), 1);

    // Verify nested `::` sub-child lineage and audit fields in SQL.
    let nested_sub = fx
        .store
        .get_by_name("root.parent::sub")
        .await
        .expect("query root.parent::sub")
        .expect("nested sub-child must persist");
    assert_eq!(nested_sub.root_scope, "root");
    assert_eq!(nested_sub.root, Some(root_handle.id()));
    assert_eq!(nested_sub.parent, Some(child_id));
    assert_eq!(nested_sub.status, PromiseStatus::Resolved);
    assert_eq!(
        nested_sub.settled_by.as_ref(),
        Some(fx.worker_b.public_key())
    );

    // Verify detached child did not block parent or expand parent deadline.
    let detached_audit = fx
        .store
        .get_by_name("root.audit")
        .await
        .expect("query root.audit")
        .expect("detached audit child must persist");
    assert!(detached_audit.detached);
    assert_eq!(detached_audit.status, PromiseStatus::Pending);
    assert_eq!(detached_audit.settled_by, None);
    assert_eq!(
        *observed_parent_status_after_detached
            .lock()
            .expect("lock status"),
        Some(TaskStatus::Locked)
    );
    let initial_dl = observed_initial_deadline
        .lock()
        .expect("lock initial")
        .expect("initial deadline");
    let after_detached_dl = observed_after_detached_deadline
        .lock()
        .expect("lock after detached")
        .expect("after detached deadline");
    let after_120s_dl = observed_after_120s_deadline
        .lock()
        .expect("lock after 120s")
        .expect("after 120s deadline");
    assert_eq!(
        after_detached_dl, initial_dl,
        "detached child must not expand parent deadline"
    );
    assert!(
        after_120s_dl > initial_dl,
        "non-detached 120s child must expand 60s parent deadline"
    );
    assert_eq!(settled_root.deadline, after_120s_dl);

    // 4. Replay resurrection: Worker 1 leaves Existing(Pending) taskless child, Worker 2 resurrects.
    let resurrect_runs = Arc::new(AtomicUsize::new(0));
    let mut resurrect_registry = ActionRegistry::new();
    resurrect_registry
        .register_instance(SqlResurrectParent {
            runs: Arc::clone(&resurrect_runs),
        })
        .expect("register SqlResurrectParent");

    let resurrect_root = client
        .create_remote("sql_resurrect_parent", "1.0.0", PromisePayload::text("pay"))
        .with_root_id("resurrect_root")
        .with_deadline_ms(60_000)
        .schedule()
        .await
        .expect("schedule resurrect_root");

    let locked = fx
        .store
        .lock_task(sign_lock(&fx.worker_a, resurrect_root.id(), 30_000))
        .await
        .expect("worker_a locks resurrect_root");
    let fence = locked.task.as_ref().expect("task present").fence;

    let created_child = fx
        .store
        .create_promise(
            SignedRequest::sign(
                &fx.worker_a,
                CreatePromiseRequest {
                    unique_name: "resurrect_root.step1".to_owned(),
                    root_scope: "resurrect_root".to_owned(),
                    parent: Some(resurrect_root.id()),
                    parent_fence: Some(fence),
                    detached: false,
                    action_name: "step1".to_owned(),
                    version: Some("1.0.0".to_owned()),
                    data: PromisePayload::text("pay"),
                    metadata: BTreeMap::new(),
                    start_at: None,
                    deadline: Some(locked.deadline),
                    document: PromiseDocument::None,
                    quarantine_policy: None,
                    ancestry_group_id: None,
                    awaiting_trigger: false,
                    scope: None,
                },
            )
            .expect("sign worker_a pending child"),
        )
        .await
        .expect("worker_a creates pending taskless child");
    assert!(created_child.is_created());
    assert_eq!(created_child.status(), PromiseStatus::Pending);
    assert_eq!(created_child.promise().settled_by, None);

    // Expire Worker 1's lease and let Worker 2 resurrect and settle the child and parent.
    fx.advance_ms(35_000);
    let _ = fx
        .store
        .expire_lease(resurrect_root.id())
        .await
        .expect("expire worker_a lease");

    let resurrect_worker_b = DurableWorker::new(
        Arc::clone(&worker_transport),
        Arc::new(fx.worker_b.clone()),
        fx.ctx.fork(),
        resurrect_registry,
        WorkerConfig::default(),
    );
    let settled_resurrect = resurrect_worker_b
        .dispatch_promise(resurrect_root.id())
        .await
        .expect("worker_b resurrects and settles parent");
    assert_eq!(settled_resurrect.status, PromiseStatus::Resolved);
    assert_eq!(
        settled_resurrect.result,
        Some(PromisePayload::text("resurrected:step1:pay"))
    );
    assert_eq!(resurrect_runs.load(Ordering::SeqCst), 1);

    let resurrected_child = fx
        .store
        .get_by_name("resurrect_root.step1")
        .await
        .expect("query resurrected child")
        .expect("resurrected child must persist");
    assert_eq!(resurrected_child.status, PromiseStatus::Resolved);
    assert_eq!(
        resurrected_child.requester_identity,
        *fx.worker_a.public_key()
    );
    assert_eq!(
        resurrected_child.settled_by.as_ref(),
        Some(fx.worker_b.public_key())
    );

    fx.cleanup().await;
}

#[allow(clippy::too_many_lines)]
async fn spec_audit_log_and_history<D: PromiseStoreDriver>() {
    // 1. Default config (audit_heartbeats == false): lifecycle, document, deadline expansion, expiry, cancel, filtering.
    let Some(fx) = setup_driver::<D>(true).await else {
        return;
    };
    let start = fx.now_ms();
    let deadline = start + 60_000;

    // 1a. Full task lifecycle: Created -> Locked -> (renew skipped) -> Unlocked -> Locked -> Settled.
    let task_p = fx
        .store
        .create_task(sign_root_task(
            &fx.requester,
            "Audit-Order-1",
            b"order",
            Some(deadline),
        ))
        .await
        .expect("create task")
        .into_promise();
    let task_id = task_p.task.as_ref().expect("task").id;

    fx.advance_ms(1_000);
    let locked1 = fx
        .store
        .lock_task(sign_lock(&fx.worker_a, task_p.id, 10_000))
        .await
        .expect("lock1");
    let f1 = locked1.task.as_ref().expect("task").fence;

    // Renew lease with audit_heartbeats == false writes zero Heartbeated rows.
    fx.advance_ms(1_000);
    let _renewed = fx
        .store
        .renew_lease(
            SignedRequest::sign(
                &fx.worker_a,
                RenewLeaseRequest {
                    promise_id: task_p.id,
                    fence: f1,
                    lease_duration_ms: 10_000,
                },
            )
            .expect("sign"),
        )
        .await
        .expect("renew");

    fx.advance_ms(1_000);
    let _released = fx
        .store
        .release_lock(
            SignedRequest::sign(
                &fx.worker_a,
                ReleaseLockRequest {
                    promise_id: task_p.id,
                    fence: f1,
                },
            )
            .expect("sign"),
        )
        .await
        .expect("release");

    fx.advance_ms(1_000);
    let locked2 = fx
        .store
        .lock_task(sign_lock(&fx.worker_b, task_p.id, 10_000))
        .await
        .expect("lock2");
    let f3 = locked2.task.as_ref().expect("task").fence;

    fx.advance_ms(1_000);
    let _settled = fx
        .store
        .settle_task(
            SignedRequest::sign(
                &fx.worker_b,
                SettleTaskRequest {
                    promise_id: task_p.id,
                    fence: f3,
                    version: "1.0.0".to_owned(),
                    status: TaskStatus::Fulfilled,
                    result: Some(PromisePayload::text("done")),
                    retryable: false,
                },
            )
            .expect("sign"),
        )
        .await
        .expect("settle");

    let lifecycle_page = fx
        .store
        .list_audit_events(AuditEventQuery::default().for_promise(task_p.id))
        .await
        .expect("list lifecycle events");
    let types: Vec<AuditEventType> = lifecycle_page.events.iter().map(|e| e.event_type).collect();
    assert_eq!(
        types,
        vec![
            AuditEventType::Created,
            AuditEventType::Locked,
            AuditEventType::Unlocked,
            AuditEventType::Locked,
            AuditEventType::Settled,
        ]
    );
    assert_eq!(lifecycle_page.next_after_seq, None);
    for ev in &lifecycle_page.events {
        assert_eq!(
            ev.event_id,
            PromiseAuditEvent::derive_event_id(ev.promise_id, ev.seq, ev.event_type)
        );
        assert_eq!(ev.task_id, Some(task_id));
    }
    assert_eq!(
        lifecycle_page.events[0].actor_identity.as_ref(),
        Some(fx.requester.public_key())
    );
    assert_eq!(lifecycle_page.events[0].fence, Some(0));
    assert_eq!(lifecycle_page.events[0].from_status, None);
    assert_eq!(lifecycle_page.events[0].to_status, "pending");
    assert_eq!(
        lifecycle_page.events[0].details,
        serde_json::json!({"detached": false, "has_task": true})
    );
    assert_eq!(lifecycle_page.events[1].fence, Some(1));
    assert_eq!(lifecycle_page.events[2].fence, Some(2));
    assert_eq!(lifecycle_page.events[3].fence, Some(3));
    assert_eq!(lifecycle_page.events[4].fence, Some(3));
    assert_eq!(lifecycle_page.events[4].to_status, "resolved");

    // 1b. DocumentUpdated records document_version and lowercase hex content_hash.
    let doc_p = fx
        .store
        .create_promise(sign_root_promise(
            &fx.requester,
            "audit_doc_1",
            b"doc",
            Some(fx.now_ms() + 60_000),
        ))
        .await
        .expect("create doc promise")
        .into_promise();
    let doc_bytes = b"sql-audit-doc";
    let doc_hash = Blake3Hasher::hash_bytes(doc_bytes);
    let _updated_doc = fx
        .store
        .update_document(
            SignedRequest::sign(
                &fx.requester,
                UpdateDocumentRequest {
                    promise_id: doc_p.id,
                    expected_fence: None,
                    expected_document_version: 0,
                    document: PromiseDocument::Inline {
                        blob: doc_bytes.to_vec(),
                        metadata: DocumentMetadata {
                            content_type: "text/plain".to_owned(),
                            byte_length: u64::try_from(doc_bytes.len()).expect("len"),
                            content_hash: Some(doc_hash),
                            storage_uri: None,
                            attributes: BTreeMap::new(),
                        },
                    },
                },
            )
            .expect("sign"),
        )
        .await
        .expect("update_document");
    let doc_page = fx
        .store
        .list_audit_events(AuditEventQuery::default().for_promise(doc_p.id))
        .await
        .expect("list doc events");
    assert_eq!(doc_page.events.len(), 2);
    assert_eq!(
        doc_page.events[1].event_type,
        AuditEventType::DocumentUpdated
    );
    assert_eq!(
        doc_page.events[1].details["document_version"],
        serde_json::json!(1)
    );
    assert_eq!(
        doc_page.events[1].details["content_hash"],
        serde_json::json!(hex::encode(doc_hash))
    );

    // 1c. DeadlineExpanded (bottom-up) + child Created, plus case-insensitive root_scope vs promise_id filtering.
    let tree_now = fx.now_ms();
    let tree_dl = tree_now + 60_000;
    let wf_root = fx
        .store
        .create_task(sign_root_task(
            &fx.requester,
            "Audit-Tree",
            b"root",
            Some(tree_dl),
        ))
        .await
        .expect("create wf_root")
        .into_promise();
    let wf_root_locked = fx
        .store
        .lock_task(sign_lock(&fx.worker_a, wf_root.id, 10_000))
        .await
        .expect("lock wf_root");
    let wf_root_fence = wf_root_locked.task.as_ref().expect("task").fence;
    let wf_child = fx
        .store
        .create_task(sign_child_task(
            &fx.worker_a,
            "Audit-Tree.step1",
            "Audit-Tree",
            wf_root.id,
            wf_root_fence,
            false,
            b"step1",
            tree_dl,
        ))
        .await
        .expect("create wf_child")
        .into_promise();
    let wf_child_locked = fx
        .store
        .lock_task(sign_lock(&fx.worker_b, wf_child.id, 10_000))
        .await
        .expect("lock wf_child");
    let wf_child_fence = wf_child_locked.task.as_ref().expect("task").fence;
    let expanded_dl = tree_now + 120_000;
    let wf_sub = fx
        .store
        .create_task(sign_child_task(
            &fx.worker_b,
            "Audit-Tree.step1::sub",
            "Audit-Tree",
            wf_child.id,
            wf_child_fence,
            false,
            b"sub",
            expanded_dl,
        ))
        .await
        .expect("create wf_sub")
        .into_promise();

    let scope_page = fx
        .store
        .list_audit_events(AuditEventQuery::default().for_root_scope("AUDIT-TREE"))
        .await
        .expect("list by root_scope");
    let tail = &scope_page.events[scope_page.events.len() - 3..];
    assert_eq!(tail[0].event_type, AuditEventType::DeadlineExpanded);
    assert_eq!(tail[0].promise_id, wf_child.id);
    assert_eq!(tail[0].details["old_deadline"], serde_json::json!(tree_dl));
    assert_eq!(
        tail[0].details["new_deadline"],
        serde_json::json!(expanded_dl)
    );
    assert_eq!(
        tail[0].details["trigger_child_id"],
        serde_json::json!(wf_sub.id.to_string())
    );
    assert_eq!(tail[1].event_type, AuditEventType::DeadlineExpanded);
    assert_eq!(tail[1].promise_id, wf_root.id);
    assert_eq!(tail[2].event_type, AuditEventType::Created);
    assert_eq!(tail[2].promise_id, wf_sub.id);

    // 1d. Cascade Cancelled records Cancelled for root, child, and sub-child.
    let _cancelled = fx
        .store
        .cancel(
            SignedRequest::sign(
                &fx.requester,
                CancelPromiseRequest {
                    promise_id: wf_root.id,
                    fence: None,
                    result: None,
                },
            )
            .expect("sign"),
        )
        .await
        .expect("cancel wf_root");
    let after_cancel = fx
        .store
        .list_audit_events(AuditEventQuery::default().for_root_scope("audit-tree"))
        .await
        .expect("list after cancel");
    let cancel_tail = &after_cancel.events[after_cancel.events.len() - 3..];
    assert!(cancel_tail.iter().all(|e| {
        e.event_type == AuditEventType::Cancelled
            && e.to_status == "rejected_cancelled"
            && e.actor_identity.as_ref() == Some(fx.requester.public_key())
    }));
    assert_eq!(cancel_tail[0].promise_id, wf_root.id);
    assert_eq!(cancel_tail[1].promise_id, wf_child.id);
    assert_eq!(cancel_tail[2].promise_id, wf_sub.id);

    // 1e. LeaseExpired and Expired record actor_identity == None.
    let exp_now = fx.now_ms();
    let exp_p = fx
        .store
        .create_task(sign_root_task(
            &fx.requester,
            "audit_exp_1",
            b"exp",
            Some(exp_now + 30_000),
        ))
        .await
        .expect("create exp task")
        .into_promise();
    let _ = fx
        .store
        .lock_task(sign_lock(&fx.worker_a, exp_p.id, 10_000))
        .await
        .expect("lock exp task");
    fx.advance_ms(10_000);
    let _ = fx.store.expire_lease(exp_p.id).await.expect("expire_lease");
    fx.advance_ms(20_000);
    let _ = fx
        .store
        .expire_deadline(exp_p.id)
        .await
        .expect("expire_deadline");
    assert!(matches!(
        fx.store.expire_deadline(exp_p.id).await,
        Err(PromiseStoreError::AlreadySettled(_))
    ));
    let exp_page = fx
        .store
        .list_audit_events(AuditEventQuery::default().for_promise(exp_p.id))
        .await
        .expect("list exp events");
    let exp_types: Vec<AuditEventType> = exp_page.events.iter().map(|e| e.event_type).collect();
    assert_eq!(
        exp_types,
        vec![
            AuditEventType::Created,
            AuditEventType::Locked,
            AuditEventType::LeaseExpired,
            AuditEventType::Expired,
        ]
    );
    assert_eq!(exp_page.events[2].actor_identity, None);
    assert_eq!(exp_page.events[3].actor_identity, None);
    assert_eq!(exp_page.events[3].to_status, "rejected_timeout");

    fx.cleanup().await;

    // 2. Configured store: audit_heartbeats == true and max_audit_page_size == 2 pagination.
    let cfg = PromiseConfig::default()
        .with_audit_heartbeats(true)
        .with_max_audit_page_size(2);
    let Some(fx2) = setup_driver_with_config::<D>(true, cfg).await else {
        return;
    };
    let p2 = fx2
        .store
        .create_task(sign_root_task(
            &fx2.requester,
            "audit_paged_1",
            b"paged",
            Some(fx2.now_ms() + 60_000),
        ))
        .await
        .expect("create p2")
        .into_promise();
    let l1 = fx2
        .store
        .lock_task(sign_lock(&fx2.worker_a, p2.id, 10_000))
        .await
        .expect("lock p2");
    let f1 = l1.task.as_ref().expect("task").fence;
    fx2.advance_ms(1_000);
    let renewed = fx2
        .store
        .renew_lease(
            SignedRequest::sign(
                &fx2.worker_a,
                RenewLeaseRequest {
                    promise_id: p2.id,
                    fence: f1,
                    lease_duration_ms: 10_000,
                },
            )
            .expect("sign"),
        )
        .await
        .expect("renew p2");
    let renewed_exp = renewed
        .task
        .as_ref()
        .expect("task")
        .lock_expires_at
        .expect("lock_expires_at");
    let _released = fx2
        .store
        .release_lock(
            SignedRequest::sign(
                &fx2.worker_a,
                ReleaseLockRequest {
                    promise_id: p2.id,
                    fence: f1,
                },
            )
            .expect("sign"),
        )
        .await
        .expect("release p2");

    // 4 events so far: Created, Locked, Heartbeated, Unlocked -> exact boundary at page size 2.
    let zero_page = fx2
        .store
        .list_audit_events(AuditEventQuery::default().for_promise(p2.id).with_limit(0))
        .await
        .expect("limit 0");
    assert_eq!(zero_page.events, Vec::new());
    assert_eq!(zero_page.next_after_seq, None);

    let exact1 = fx2
        .store
        .list_audit_events(AuditEventQuery::default().for_promise(p2.id).with_limit(2))
        .await
        .expect("exact page 1");
    assert_eq!(exact1.events.len(), 2);
    let cursor1 = exact1.next_after_seq.expect("cursor1");
    let exact2 = fx2
        .store
        .list_audit_events(
            AuditEventQuery::default()
                .for_promise(p2.id)
                .after_seq(cursor1)
                .with_limit(2),
        )
        .await
        .expect("exact page 2");
    assert_eq!(exact2.events.len(), 2);
    assert_eq!(exact2.next_after_seq, None);
    assert_eq!(exact2.events[0].event_type, AuditEventType::Heartbeated);
    assert_eq!(
        exact2.events[0].details["lock_expires_at"],
        serde_json::json!(renewed_exp)
    );

    // Add 5th event and paginate with limit 10 (clamped to max_audit_page_size == 2).
    let _l2 = fx2
        .store
        .lock_task(sign_lock(&fx2.worker_b, p2.id, 10_000))
        .await
        .expect("lock2 p2");
    let mut cursor: Option<u64> = None;
    let mut pages = Vec::new();
    loop {
        let mut q = AuditEventQuery::default().for_promise(p2.id).with_limit(10);
        if let Some(after) = cursor {
            q = q.after_seq(after);
        }
        let page = fx2.store.list_audit_events(q).await.expect("clamped page");
        cursor = page.next_after_seq;
        pages.push(page);
        if cursor.is_none() {
            break;
        }
    }
    assert_eq!(pages.len(), 3);
    assert_eq!(pages[0].events.len(), 2);
    assert_eq!(pages[1].events.len(), 2);
    assert_eq!(pages[2].events.len(), 1);
    assert_eq!(pages[2].next_after_seq, None);

    fx2.cleanup().await;
}

/// Verifies delayed promises (`start_at`), `NotReadyYet`, recurring cron schedules,
/// overlap policies, misfire policies, CRUD authorization, pagination, and `next_wake_at`.
#[allow(clippy::too_many_lines)]
async fn spec_schedules_and_delayed_promises<D: PromiseStoreDriver>() {
    const ONE_MINUTE_MS: u64 = 60_000;
    const ONE_DAY_MS: u64 = 86_400_000;

    let Some(fx) = setup_driver_with_config::<D>(
        true,
        PromiseConfig::default()
            .with_max_schedule_catch_up_runs(3)
            .with_max_schedule_page_size(2),
    )
    .await
    else {
        return;
    };

    // 1. Delayed promise effective-start ceiling and idempotency.
    let t0 = fx.now_ms();
    let start_at = t0 + 2 * ONE_DAY_MS;
    let delayed_ok = fx
        .store
        .create_task(
            SignedRequest::sign(
                &fx.requester,
                CreateTaskRequest {
                    unique_name: String::from("delayed-ok"),
                    root_scope: String::from("delayed-ok"),
                    parent: None,
                    parent_fence: None,
                    detached: false,
                    action_name: String::from("run_delayed"),
                    version: String::from("1.0.0"),
                    data: PromisePayload::json(serde_json::json!({"k": 1})),
                    metadata: BTreeMap::new(),
                    start_at: Some(start_at),
                    deadline: Some(start_at + ONE_DAY_MS),
                    document: PromiseDocument::None,
                    retry_policy: None,
                    quarantine_policy: None,
                    ancestry_group_id: None,
                    awaiting_trigger: false,
                    scope: None,
                },
            )
            .expect("sign delayed_ok"),
        )
        .await
        .expect("start_at + 24h succeeds");
    assert!(delayed_ok.is_created());
    assert_eq!(delayed_ok.promise().start_at, Some(start_at));

    let too_long = fx
        .store
        .create_task(
            SignedRequest::sign(
                &fx.requester,
                CreateTaskRequest {
                    unique_name: String::from("delayed-too-long"),
                    root_scope: String::from("delayed-too-long"),
                    parent: None,
                    parent_fence: None,
                    detached: false,
                    action_name: String::from("run_delayed"),
                    version: String::from("1.0.0"),
                    data: PromisePayload::empty(),
                    metadata: BTreeMap::new(),
                    start_at: Some(start_at),
                    deadline: Some(start_at + ONE_DAY_MS + 1),
                    document: PromiseDocument::None,
                    retry_policy: None,
                    quarantine_policy: None,
                    ancestry_group_id: None,
                    awaiting_trigger: false,
                    scope: None,
                },
            )
            .expect("sign too_long"),
        )
        .await;
    assert_eq!(too_long, Err(PromiseStoreError::InvalidDeadline));

    let bad_window = fx
        .store
        .create_task(
            SignedRequest::sign(
                &fx.requester,
                CreateTaskRequest {
                    unique_name: String::from("delayed-bad-window"),
                    root_scope: String::from("delayed-bad-window"),
                    parent: None,
                    parent_fence: None,
                    detached: false,
                    action_name: String::from("run_delayed"),
                    version: String::from("1.0.0"),
                    data: PromisePayload::empty(),
                    metadata: BTreeMap::new(),
                    start_at: Some(start_at),
                    deadline: Some(start_at),
                    document: PromiseDocument::None,
                    retry_policy: None,
                    quarantine_policy: None,
                    ancestry_group_id: None,
                    awaiting_trigger: false,
                    scope: None,
                },
            )
            .expect("sign bad_window"),
        )
        .await;
    assert_eq!(bad_window, Err(PromiseStoreError::InvalidDeadline));

    let conflict = fx
        .store
        .create_task(
            SignedRequest::sign(
                &fx.requester,
                CreateTaskRequest {
                    unique_name: String::from("delayed-ok"),
                    root_scope: String::from("delayed-ok"),
                    parent: None,
                    parent_fence: None,
                    detached: false,
                    action_name: String::from("run_delayed"),
                    version: String::from("1.0.0"),
                    data: PromisePayload::json(serde_json::json!({"k": 1})),
                    metadata: BTreeMap::new(),
                    start_at: Some(start_at + 1_000),
                    deadline: Some(start_at + ONE_DAY_MS),
                    document: PromiseDocument::None,
                    retry_policy: None,
                    quarantine_policy: None,
                    ancestry_group_id: None,
                    awaiting_trigger: false,
                    scope: None,
                },
            )
            .expect("sign conflict"),
        )
        .await;
    assert_eq!(conflict, Err(PromiseStoreError::ParameterConflict));

    // 2. Claim gating with poll_pending_task and NotReadyYet + next_wake_at.
    let gate_start = t0 + 30_000;
    let gate_task = fx
        .store
        .create_task(
            SignedRequest::sign(
                &fx.requester,
                CreateTaskRequest {
                    unique_name: String::from("delayed-gate"),
                    root_scope: String::from("delayed-gate"),
                    parent: None,
                    parent_fence: None,
                    detached: false,
                    action_name: String::from("run_gate"),
                    version: String::from("1.0.0"),
                    data: PromisePayload::empty(),
                    metadata: BTreeMap::new(),
                    start_at: Some(gate_start),
                    deadline: Some(gate_start + ONE_MINUTE_MS),
                    document: PromiseDocument::None,
                    retry_policy: None,
                    quarantine_policy: None,
                    ancestry_group_id: None,
                    awaiting_trigger: false,
                    scope: None,
                },
            )
            .expect("sign delayed_gate"),
        )
        .await
        .expect("create delayed_gate")
        .into_promise();

    let gate_caps = vec![(String::from("run_gate"), String::from("1.0.0"))];
    assert!(fx
        .store
        .poll_pending_task(&gate_caps)
        .await
        .expect("poll before start_at")
        .is_none());

    let audit_before = fx
        .store
        .list_audit_events(AuditEventQuery::default().for_promise(gate_task.id))
        .await
        .expect("audit before")
        .events
        .len();
    let early_lock = fx
        .store
        .lock_task(
            SignedRequest::sign(
                &fx.worker_a,
                LockTaskRequest {
                    promise_id: gate_task.id,
                    lease_duration_ms: 10_000,
                },
            )
            .expect("sign early lock"),
        )
        .await;
    assert_eq!(
        early_lock,
        Err(PromiseStoreError::NotReadyYet {
            start_at: gate_start
        })
    );
    let audit_after = fx
        .store
        .list_audit_events(AuditEventQuery::default().for_promise(gate_task.id))
        .await
        .expect("audit after")
        .events
        .len();
    assert_eq!(audit_before, audit_after);

    // 3. Create schedules and verify next_wake_at selects earlier delayed task.
    let make_sched = |name: &str, overlap: OverlapPolicy, misfire: MisfirePolicy| {
        SignedRequest::sign(
            &fx.requester,
            CreateScheduleRequest {
                unique_name: name.to_owned(),
                cron: String::from("* * * * *"),
                timezone: String::from("UTC"),
                action_name: String::from("sched_action"),
                version: String::from("1.0.0"),
                data: PromisePayload::json(serde_json::json!({"sched": name})),
                metadata: BTreeMap::new(),
                promise_timeout_ms: 5 * ONE_MINUTE_MS,
                overlap_policy: overlap,
                misfire_policy: misfire,
                retry_policy: None,
                quarantine_policy: None,
                ancestry_group_id: None,
                calendar: None,
                holiday_policy: foundation_core::durable::promises::shared::HolidayPolicy::Skip,
            },
        )
        .expect("sign create schedule")
    };

    let ov_skip = fx
        .store
        .create_schedule(make_sched(
            "ov-skip",
            OverlapPolicy::Skip,
            MisfirePolicy::FireOnce,
        ))
        .await
        .expect("create ov-skip")
        .into_schedule();
    let ov_allow = fx
        .store
        .create_schedule(make_sched(
            "ov-allow",
            OverlapPolicy::Allow,
            MisfirePolicy::FireOnce,
        ))
        .await
        .expect("create ov-allow")
        .into_schedule();
    let ov_cancel = fx
        .store
        .create_schedule(make_sched(
            "ov-cancel",
            OverlapPolicy::CancelPrevious,
            MisfirePolicy::FireOnce,
        ))
        .await
        .expect("create ov-cancel")
        .into_schedule();

    // Idempotent replay returns Existing.
    let replay = fx
        .store
        .create_schedule(make_sched(
            "ov-skip",
            OverlapPolicy::Skip,
            MisfirePolicy::FireOnce,
        ))
        .await
        .expect("idempotent create_schedule");
    assert!(replay.is_existing());

    // Case-insensitive lookup by name and lookup by ID.
    let by_name = fx
        .store
        .get_schedule_by_name("OV-ALLOW")
        .await
        .expect("get_schedule_by_name")
        .expect("found ov-allow");
    assert_eq!(by_name.id, ov_allow.id);
    assert_eq!(
        fx.store
            .get_schedule_by_id(ov_skip.id)
            .await
            .expect("get_schedule_by_id")
            .expect("found ov-skip")
            .unique_name,
        "ov-skip"
    );

    // At T0, next_wake_at equals gate_start (T0 + 30s < T0 + 60s).
    let tick_t0 = fx.store.tick_schedules().await.expect("tick at T0");
    assert_eq!(tick_t0.fired_promise_ids.len(), 0);
    assert_eq!(tick_t0.ready_delayed_promises.len(), 0);
    assert_eq!(tick_t0.next_wake_at, Some(gate_start));

    // Advance to gate_start: delayed task becomes ready and claimable; next_wake_at moves to +60s.
    fx.advance_ms(30_000);
    let tick_ready = fx.store.tick_schedules().await.expect("tick at gate_start");
    assert_eq!(tick_ready.ready_delayed_promises, vec![gate_task.id]);
    assert_eq!(tick_ready.next_wake_at, Some(t0 + ONE_MINUTE_MS));
    assert_eq!(
        fx.store
            .poll_pending_task(&gate_caps)
            .await
            .expect("poll at start_at")
            .map(|p| p.id),
        Some(gate_task.id)
    );
    fx.store
        .lock_task(
            SignedRequest::sign(
                &fx.worker_a,
                LockTaskRequest {
                    promise_id: gate_task.id,
                    lease_duration_ms: 10_000,
                },
            )
            .expect("sign lock at start_at"),
        )
        .await
        .expect("lock at start_at succeeds");

    // 4. Advance to +60s: first fire slot spawns 3 tasks; repeat tick spawns 0 duplicates.
    fx.advance_ms(30_000);
    let tick1 = fx.store.tick_schedules().await.expect("tick 1");
    assert_eq!(tick1.fired_promise_ids.len(), 3);
    let tick1_repeat = fx.store.tick_schedules().await.expect("tick 1 repeat");
    assert_eq!(tick1_repeat.fired_promise_ids.len(), 0);

    // 5. Advance to +120s: test OverlapPolicy::{Skip, Allow, CancelPrevious}.
    fx.advance_ms(ONE_MINUTE_MS);
    let tick2 = fx.store.tick_schedules().await.expect("tick 2");
    assert_eq!(tick2.skipped_schedule_ids, vec![ov_skip.id]);
    assert_eq!(tick2.fired_promise_ids.len(), 2);
    assert_eq!(tick2.cancelled_promise_ids.len(), 1);
    let cancelled_id = tick2.cancelled_promise_ids[0];
    let cancelled_promise = fx
        .store
        .get_by_id(cancelled_id)
        .await
        .expect("fetch cancelled")
        .expect("cancelled exists");
    assert_eq!(cancelled_promise.status, PromiseStatus::RejectedCancelled);
    let cancel_audit = fx
        .store
        .list_audit_events(AuditEventQuery::default().for_promise(cancelled_id))
        .await
        .expect("cancel audit");
    let cancel_ev = cancel_audit
        .events
        .iter()
        .find(|ev| ev.event_type == AuditEventType::Cancelled)
        .expect("cancelled event");
    assert_eq!(
        cancel_ev.details.get("reason"),
        Some(&serde_json::json!("overlap_cancel_previous"))
    );

    // 6. Pause, resume, delete + owner authorization + list_schedules pagination.
    let unauth_pause = fx
        .store
        .pause_schedule(
            SignedRequest::sign(
                &fx.unrelated,
                PauseScheduleRequest {
                    schedule_id: ov_skip.id,
                },
            )
            .expect("sign unauth pause"),
        )
        .await;
    assert_eq!(
        unauth_pause,
        Err(PromiseStoreError::UnauthorizedScheduleAction)
    );

    let paused = fx
        .store
        .pause_schedule(
            SignedRequest::sign(
                &fx.requester,
                PauseScheduleRequest {
                    schedule_id: ov_skip.id,
                },
            )
            .expect("sign pause"),
        )
        .await
        .expect("pause succeeds");
    assert_eq!(paused.status, ScheduleStatus::Paused);
    assert_eq!(paused.next_run_at, None);

    let zero_page = fx
        .store
        .list_schedules(ScheduleListQuery::default().with_limit(0))
        .await
        .expect("limit 0");
    assert_eq!(zero_page.schedules.len(), 0);
    assert_eq!(zero_page.next_after_name, None);

    let page1 = fx
        .store
        .list_schedules(ScheduleListQuery::default().with_limit(10))
        .await
        .expect("page 1");
    assert_eq!(page1.schedules.len(), 2);
    let cursor = page1.next_after_name.clone().expect("cursor");
    let page2 = fx
        .store
        .list_schedules(ScheduleListQuery::default().after_name(cursor))
        .await
        .expect("page 2");
    assert_eq!(page2.schedules.len(), 1);
    assert_eq!(page2.next_after_name, None);

    let active_only = fx
        .store
        .list_schedules(ScheduleListQuery::default().with_status(ScheduleStatus::Active))
        .await
        .expect("active filter");
    assert_eq!(active_only.schedules.len(), 2);

    let resumed = fx
        .store
        .resume_schedule(
            SignedRequest::sign(
                &fx.requester,
                ResumeScheduleRequest {
                    schedule_id: ov_skip.id,
                },
            )
            .expect("sign resume"),
        )
        .await
        .expect("resume succeeds");
    assert_eq!(resumed.status, ScheduleStatus::Active);
    assert!(resumed.next_run_at.is_some());

    for id in [ov_skip.id, ov_allow.id, ov_cancel.id] {
        let deleted = fx
            .store
            .delete_schedule(
                SignedRequest::sign(&fx.requester, DeleteScheduleRequest { schedule_id: id })
                    .expect("sign delete"),
            )
            .await
            .expect("delete succeeds");
        assert_eq!(deleted.status, ScheduleStatus::Deleted);
        assert_eq!(deleted.next_run_at, None);
    }

    let resume_deleted = fx
        .store
        .resume_schedule(
            SignedRequest::sign(
                &fx.requester,
                ResumeScheduleRequest {
                    schedule_id: ov_skip.id,
                },
            )
            .expect("sign resume deleted"),
        )
        .await;
    assert!(matches!(
        resume_deleted,
        Err(PromiseStoreError::InvalidSchedule { .. })
    ));

    // 7. MisfirePolicy::{FireOnce, SkipMissed, CatchUp} with config clamp = 3.
    let _mf_once = fx
        .store
        .create_schedule(make_sched(
            "mf-once",
            OverlapPolicy::Allow,
            MisfirePolicy::FireOnce,
        ))
        .await
        .expect("create mf-once");
    let _mf_skip = fx
        .store
        .create_schedule(make_sched(
            "mf-skip",
            OverlapPolicy::Allow,
            MisfirePolicy::SkipMissed,
        ))
        .await
        .expect("create mf-skip");
    let _mf_catchup = fx
        .store
        .create_schedule(make_sched(
            "mf-catchup",
            OverlapPolicy::Allow,
            MisfirePolicy::CatchUp { max_runs: 10 },
        ))
        .await
        .expect("create mf-catchup");

    fx.advance_ms(5 * ONE_MINUTE_MS);
    let mf_tick = fx.store.tick_schedules().await.expect("misfire tick");
    // FireOnce (1) + SkipMissed (0) + CatchUp(10 clamped to 3) = 4.
    assert_eq!(mf_tick.fired_promise_ids.len(), 4);

    fx.cleanup().await;
}

// =========================================================================
// Suite Instantiation Macro
// =========================================================================

macro_rules! define_driver_suite {
    ($mod_name:ident, $driver:ty) => {
        mod $mod_name {
            use super::*;

            #[valtron_test]
            async fn migrations_idempotency() {
                spec_migrations_idempotency::<$driver>().await;
            }

            #[valtron_test]
            async fn full_lifecycle_and_wakeups() {
                spec_full_lifecycle_and_wakeups::<$driver>().await;
            }

            #[valtron_test]
            async fn naming_lineage_and_limits() {
                spec_naming_lineage_and_limits::<$driver>().await;
            }

            #[valtron_test]
            async fn edge_case_1_exact_boundary_ticks() {
                spec_edge_case_1_exact_boundary_ticks::<$driver>().await;
            }

            #[valtron_test]
            async fn edge_case_2_blocked_dual_unblock_paths() {
                spec_edge_case_2_blocked_dual_unblock_paths::<$driver>().await;
            }

            #[valtron_test]
            async fn edge_case_3_stale_worker_fencing_all_mutators() {
                spec_edge_case_3_stale_worker_fencing_all_mutators::<$driver>().await;
            }

            #[valtron_test]
            async fn edge_case_4_idempotent_replay_after_settlement() {
                spec_edge_case_4_idempotent_replay_after_settlement::<$driver>().await;
            }

            #[valtron_test]
            async fn edge_case_5_deep_mixed_cancel_cascade() {
                spec_edge_case_5_deep_mixed_cancel_cascade::<$driver>().await;
            }

            #[valtron_test]
            async fn edge_case_7_unicode_and_naming_boundaries() {
                spec_edge_case_7_unicode_and_naming_boundaries::<$driver>().await;
            }

            #[valtron_test]
            async fn conformance_invariants_trace() {
                spec_conformance_invariants_trace::<$driver>().await;
            }

            #[valtron_test]
            async fn attached_documents() {
                spec_attached_documents::<$driver>().await;
            }

            #[valtron_test]
            async fn payload_variants_round_trip() {
                spec_payload_variants_round_trip::<$driver>().await;
            }

            #[valtron_test]
            async fn durable_task_client() {
                spec_durable_task_client::<$driver>().await;
            }

            #[valtron_test]
            async fn durable_worker_and_macro() {
                spec_durable_worker_and_macro::<$driver>().await;
            }

            #[valtron_test]
            async fn child_steps_and_replay() {
                spec_child_steps_and_replay::<$driver>().await;
            }

            #[valtron_test]
            async fn audit_log_and_history() {
                spec_audit_log_and_history::<$driver>().await;
            }

            #[valtron_test]
            async fn schedules_and_delayed_promises() {
                spec_schedules_and_delayed_promises::<$driver>().await;
            }

            #[valtron_test]
            async fn retries_and_quarantine() {
                spec_retries_and_quarantine::<$driver>().await;
            }

            #[valtron_test]
            async fn ancestry() {
                spec_ancestry::<$driver>().await;
            }

            #[valtron_test]
            async fn cron_calendars() {
                spec_cron_calendars::<$driver>().await;
            }

            #[valtron_test]
            async fn external_triggers_and_metrics() {
                spec_external_triggers_and_metrics::<$driver>().await;
            }

            #[valtron_test]
            async fn quarantine_cursor_pagination() {
                spec_quarantine_cursor_pagination::<$driver>().await;
            }

            #[valtron_test]
            async fn audit_streaming_and_pruning() {
                spec_audit_streaming_and_pruning::<$driver>().await;
            }

            #[valtron_test]
            async fn action_routing_scope_and_auth() {
                spec_action_routing_scope_and_auth::<$driver>().await;
            }
        }
    };
}

#[allow(clippy::too_many_lines)]
async fn spec_action_routing_scope_and_auth<D: PromiseStoreDriver>() {
    let Some(fx) =
        setup_driver_with_config::<D>(true, PromiseConfig::default().with_max_scope_bytes(32))
            .await
    else {
        return;
    };
    let deadline = fx.now_ms() + 60_000;

    // 1. Promise scope defaults to None, preserves valid dotted/underscore scope,
    // rejects invalid/oversized scopes, and detects idempotency scope conflict.
    let unscoped = fx
        .store
        .create_promise(sign_root_promise(
            &fx.requester,
            "s16_unscoped",
            b"u",
            Some(deadline),
        ))
        .await
        .expect("create unscoped promise")
        .into_promise();
    assert_eq!(unscoped.scope, None);

    let scoped_req = SignedRequest::sign(
        &fx.requester,
        CreatePromiseRequest {
            unique_name: String::from("s16_scoped"),
            root_scope: String::from("s16_scoped"),
            parent: None,
            parent_fence: None,
            detached: false,
            action_name: String::from("jobs.run"),
            version: Some(String::from("1.0.0")),
            data: PromisePayload::binary(b"s"),
            metadata: BTreeMap::new(),
            start_at: None,
            deadline: Some(deadline),
            document: PromiseDocument::None,
            quarantine_policy: None,
            ancestry_group_id: None,
            awaiting_trigger: false,
            scope: Some(String::from("sandbox_linux_1.build_job")),
        },
    )
    .expect("sign scoped promise");
    let scoped = fx
        .store
        .create_promise(scoped_req)
        .await
        .expect("create scoped promise")
        .into_promise();
    assert_eq!(scoped.scope.as_deref(), Some("sandbox_linux_1.build_job"));

    // Idempotency conflict when scope differs on same unique_name.
    let conflict_req = SignedRequest::sign(
        &fx.requester,
        CreatePromiseRequest {
            unique_name: String::from("s16_scoped"),
            root_scope: String::from("s16_scoped"),
            parent: None,
            parent_fence: None,
            detached: false,
            action_name: String::from("jobs.run"),
            version: Some(String::from("1.0.0")),
            data: PromisePayload::binary(b"s"),
            metadata: BTreeMap::new(),
            start_at: None,
            deadline: Some(deadline),
            document: PromiseDocument::None,
            quarantine_policy: None,
            ancestry_group_id: None,
            awaiting_trigger: false,
            scope: Some(String::from("sandbox_linux_1.other")),
        },
    )
    .expect("sign conflicting scope promise");
    assert_eq!(
        fx.store.create_promise(conflict_req).await.unwrap_err(),
        PromiseStoreError::ParameterConflict
    );

    // Invalid and oversized scopes fail before persistence.
    for bad in [
        "",
        "Upper",
        ".leading",
        "trailing.",
        "bad..dots",
        "this_scope_is_definitely_longer_than_32_bytes",
    ] {
        let bad_req = SignedRequest::sign(
            &fx.requester,
            CreatePromiseRequest {
                unique_name: String::from("s16_bad_scope"),
                root_scope: String::from("s16_bad_scope"),
                parent: None,
                parent_fence: None,
                detached: false,
                action_name: String::from("jobs.run"),
                version: Some(String::from("1.0.0")),
                data: PromisePayload::empty(),
                metadata: BTreeMap::new(),
                start_at: None,
                deadline: Some(deadline),
                document: PromiseDocument::None,
                quarantine_policy: None,
                ancestry_group_id: None,
                awaiting_trigger: false,
                scope: Some(bad.to_owned()),
            },
        )
        .expect("sign bad scope");
        assert!(matches!(
            fx.store.create_promise(bad_req).await,
            Err(PromiseStoreError::InvalidScope { .. })
        ));
    }

    // 2. Underscore-safe worker scope isolation across poll, get_by_id, get_by_name, lock_task.
    let create_scoped_task = |name: &str, scope: Option<&str>| {
        SignedRequest::sign(
            &fx.requester,
            CreateTaskRequest {
                unique_name: name.to_owned(),
                root_scope: name.to_owned(),
                parent: None,
                parent_fence: None,
                detached: false,
                action_name: String::from("jobs.run"),
                version: String::from("1.0.0"),
                data: PromisePayload::empty(),
                metadata: BTreeMap::new(),
                start_at: None,
                deadline: Some(deadline),
                document: PromiseDocument::None,
                retry_policy: None,
                quarantine_policy: None,
                ancestry_group_id: None,
                awaiting_trigger: false,
                scope: scope.map(ToOwned::to_owned),
            },
        )
        .expect("sign task")
    };

    // Advance 1ms between creates so created_at ordering is deterministic.
    let t_wildcard_trap = fx
        .store
        .create_task(create_scoped_task(
            "s16_t_trap",
            Some("sandboxxlinuxx1.run"),
        ))
        .await
        .expect("create trap task")
        .into_promise();
    fx.advance_ms(1);
    let t_collision = fx
        .store
        .create_task(create_scoped_task(
            "s16_t_collision",
            Some("sandbox_linux_10"),
        ))
        .await
        .expect("create collision task")
        .into_promise();
    fx.advance_ms(1);
    let t_child = fx
        .store
        .create_task(create_scoped_task(
            "s16_t_child",
            Some("sandbox_linux_1.build"),
        ))
        .await
        .expect("create child task")
        .into_promise();
    fx.advance_ms(1);
    let t_unscoped = fx
        .store
        .create_task(create_scoped_task("s16_t_unscoped", None))
        .await
        .expect("create unscoped task")
        .into_promise();

    let caps = vec![(String::from("jobs.run"), String::from("1.0.0"))];
    // Underscore must match literally: sandbox_linux_1 must skip sandboxxlinuxx1.run and sandbox_linux_10!
    let polled_scoped = fx
        .store
        .poll_pending_task_scoped(&caps, Some("sandbox_linux_1"))
        .await
        .expect("poll scoped")
        .expect("must find child task");
    assert_eq!(polled_scoped.id, t_child.id);

    // Unscoped worker sees ONLY unscoped tasks.
    let polled_unscoped = fx
        .store
        .poll_pending_task_scoped(&caps, None)
        .await
        .expect("poll unscoped")
        .expect("must find unscoped task");
    assert_eq!(polled_unscoped.id, t_unscoped.id);

    // Direct lookups and lock enforce strict scope isolation without mutating state.
    assert_eq!(
        fx.store
            .get_by_id_scoped(t_wildcard_trap.id, Some("sandbox_linux_1"))
            .await
            .unwrap_err(),
        PromiseStoreError::ScopeMismatch
    );
    assert_eq!(
        fx.store
            .get_by_name_scoped(&t_collision.unique_name, Some("sandbox_linux_1"))
            .await
            .unwrap_err(),
        PromiseStoreError::ScopeMismatch
    );
    assert_eq!(
        fx.store
            .get_by_id_scoped(t_unscoped.id, Some("sandbox_linux_1"))
            .await
            .unwrap_err(),
        PromiseStoreError::ScopeMismatch
    );
    assert_eq!(
        fx.store
            .lock_task_scoped(sign_lock(&fx.worker_a, t_child.id, 5_000), None)
            .await
            .unwrap_err(),
        PromiseStoreError::ScopeMismatch
    );
    let locked_child = fx
        .store
        .lock_task_scoped(
            sign_lock(&fx.worker_a, t_child.id, 5_000),
            Some("sandbox_linux_1"),
        )
        .await
        .expect("scoped worker locks in-scope child");
    assert_eq!(
        locked_child.task.as_ref().expect("task").status,
        TaskStatus::Locked
    );

    // 3. Approval request lifecycle: create, rollback delete, decide, consume, expiry, replay.
    let now = fx.now_ms();
    let req_rollback = ApprovalRequest {
        approval_id: String::from("s16-appr-rollback"),
        requester_kind: String::from("agent"),
        requester_subject: String::from("agent-1"),
        action_name: String::from("pay.charge"),
        target_scope: String::from("pay_us"),
        reason: String::from("requires approval"),
        expires_at_ms: now + 10_000,
        status: ApprovalStatus::Pending,
        granted_scope: None,
        granted_expires_at_ms: None,
        decided_by_subject: None,
        decision_reason: None,
        created_at_ms: now,
        updated_at_ms: now,
    };
    fx.store
        .create_approval_request(req_rollback)
        .await
        .expect("create rollback approval");
    assert!(fx
        .store
        .delete_pending_approval_request("s16-appr-rollback")
        .await
        .expect("delete pending approval"));
    assert!(fx
        .store
        .get_approval_request("s16-appr-rollback")
        .await
        .expect("get deleted approval")
        .is_none());

    let req_main = ApprovalRequest {
        approval_id: String::from("s16-appr-1"),
        requester_kind: String::from("agent"),
        requester_subject: String::from("agent-1"),
        action_name: String::from("pay.charge"),
        target_scope: String::from("pay_us"),
        reason: String::from("requires human approval"),
        expires_at_ms: now + 10_000,
        status: ApprovalStatus::Pending,
        granted_scope: None,
        granted_expires_at_ms: None,
        decided_by_subject: None,
        decision_reason: None,
        created_at_ms: now,
        updated_at_ms: now,
    };
    fx.store
        .create_approval_request(req_main)
        .await
        .expect("create main approval");

    // Self-approval rejected.
    assert_eq!(
        fx.store
            .decide_approval(
                "s16-appr-1",
                "agent-1",
                ApprovalDecision::Approved {
                    granted_scope: String::from("pay_us"),
                    granted_expires_at_ms: now + 5_000,
                    reason: None,
                },
                now,
            )
            .await
            .unwrap_err(),
        PromiseStoreError::SelfApprovalForbidden
    );

    // Empty denial reason rejected.
    assert!(matches!(
        fx.store
            .decide_approval(
                "s16-appr-1",
                "alice",
                ApprovalDecision::Denied {
                    reason: String::from("   "),
                },
                now,
            )
            .await,
        Err(PromiseStoreError::ApprovalInvalid { .. })
    ));

    // Wider scope and later expiry rejected.
    assert!(matches!(
        fx.store
            .decide_approval(
                "s16-appr-1",
                "alice",
                ApprovalDecision::Approved {
                    granted_scope: String::from("pay_us_other"),
                    granted_expires_at_ms: now + 5_000,
                    reason: None,
                },
                now,
            )
            .await,
        Err(PromiseStoreError::ApprovalInvalid { .. })
    ));
    assert!(matches!(
        fx.store
            .decide_approval(
                "s16-appr-1",
                "alice",
                ApprovalDecision::Approved {
                    granted_scope: String::from("pay_us.charge"),
                    granted_expires_at_ms: now + 20_000,
                    reason: None,
                },
                now,
            )
            .await,
        Err(PromiseStoreError::ApprovalInvalid { .. })
    ));

    // Valid approval with narrower scope succeeds.
    let approved = fx
        .store
        .decide_approval(
            "s16-appr-1",
            "alice",
            ApprovalDecision::Approved {
                granted_scope: String::from("pay_us.charge"),
                granted_expires_at_ms: now + 5_000,
                reason: Some(String::from("approved")),
            },
            now,
        )
        .await
        .expect("approve request");
    assert_eq!(approved.status, ApprovalStatus::Approved);

    // Second decision fails with ApprovalAlreadyDecided.
    assert_eq!(
        fx.store
            .decide_approval(
                "s16-appr-1",
                "bob",
                ApprovalDecision::Denied {
                    reason: String::from("too late"),
                },
                now,
            )
            .await
            .unwrap_err(),
        PromiseStoreError::ApprovalAlreadyDecided(String::from("s16-appr-1"))
    );

    // Mismatched requester or wider scope leaves Approved intact.
    assert!(matches!(
        fx.store
            .consume_approval(ConsumeApprovalRequest {
                approval_id: String::from("s16-appr-1"),
                requester_kind: String::from("agent"),
                requester_subject: String::from("agent-2"),
                action_name: String::from("pay.charge"),
                requested_scope: String::from("pay_us.charge"),
                now_ms: now + 100,
            })
            .await,
        Err(PromiseStoreError::ApprovalInvalid { .. })
    ));
    assert!(matches!(
        fx.store
            .consume_approval(ConsumeApprovalRequest {
                approval_id: String::from("s16-appr-1"),
                requester_kind: String::from("agent"),
                requester_subject: String::from("agent-1"),
                action_name: String::from("pay.charge"),
                requested_scope: String::from("payxus.charge"),
                now_ms: now + 100,
            })
            .await,
        Err(PromiseStoreError::ApprovalInvalid { .. })
    ));

    // Valid consume transitions Approved -> Consumed; replay fails with ApprovalConsumed.
    let consumed = fx
        .store
        .consume_approval(ConsumeApprovalRequest {
            approval_id: String::from("s16-appr-1"),
            requester_kind: String::from("agent"),
            requester_subject: String::from("agent-1"),
            action_name: String::from("pay.charge"),
            requested_scope: String::from("pay_us.charge.fast"),
            now_ms: now + 100,
        })
        .await
        .expect("consume approval");
    assert_eq!(consumed.status, ApprovalStatus::Consumed);
    assert_eq!(
        fx.store
            .consume_approval(ConsumeApprovalRequest {
                approval_id: String::from("s16-appr-1"),
                requester_kind: String::from("agent"),
                requester_subject: String::from("agent-1"),
                action_name: String::from("pay.charge"),
                requested_scope: String::from("pay_us.charge.fast"),
                now_ms: now + 200,
            })
            .await
            .unwrap_err(),
        PromiseStoreError::ApprovalConsumed(String::from("s16-appr-1"))
    );

    // Lazy expiry on decide_approval marks Expired.
    let req_exp = ApprovalRequest {
        approval_id: String::from("s16-appr-exp"),
        requester_kind: String::from("agent"),
        requester_subject: String::from("agent-1"),
        action_name: String::from("pay.charge"),
        target_scope: String::from("pay_us"),
        reason: String::from("requires approval"),
        expires_at_ms: now + 1_000,
        status: ApprovalStatus::Pending,
        granted_scope: None,
        granted_expires_at_ms: None,
        decided_by_subject: None,
        decision_reason: None,
        created_at_ms: now,
        updated_at_ms: now,
    };
    fx.store
        .create_approval_request(req_exp)
        .await
        .expect("create expiring approval");
    assert_eq!(
        fx.store
            .decide_approval(
                "s16-appr-exp",
                "alice",
                ApprovalDecision::Denied {
                    reason: String::from("nope"),
                },
                now + 1_000,
            )
            .await
            .unwrap_err(),
        PromiseStoreError::ApprovalExpired(String::from("s16-appr-exp"))
    );
    let stored_exp = fx
        .store
        .get_approval_request("s16-appr-exp")
        .await
        .expect("get expired approval")
        .expect("expired approval exists");
    assert_eq!(stored_exp.status, ApprovalStatus::Expired);

    // 4. Guard audit persistence: Pending -> Succeeded, Pending -> Failed, and ordering.
    let audit_1 = GuardAuditEntry {
        audit_id: String::from("s16-audit-1"),
        event_type: String::from("mutation_audit"),
        status: GuardAuditStatus::Pending,
        principal_kind: String::from("human"),
        principal_subject: String::from("alice"),
        action_name: String::from("pay.charge"),
        action_kind: String::from("write"),
        resource_scope: Some(String::from("pay_us")),
        approval_id: Some(String::from("s16-appr-1")),
        reason: None,
        occurred_at_ms: now,
        updated_at_ms: now,
        details: json!({"step": "pending"}),
    };
    fx.store
        .record_guard_audit(audit_1)
        .await
        .expect("record pending guard audit");
    let finalized = fx
        .store
        .update_guard_audit_outcome(
            "s16-audit-1",
            GuardAuditStatus::Succeeded,
            None,
            now + 50,
            json!({"step": "done"}),
        )
        .await
        .expect("finalize guard audit");
    assert_eq!(finalized.status, GuardAuditStatus::Succeeded);
    assert_eq!(finalized.details, json!({"step": "done"}));

    // Updating a non-pending audit entry fails.
    assert!(matches!(
        fx.store
            .update_guard_audit_outcome(
                "s16-audit-1",
                GuardAuditStatus::Failed,
                Some(String::from("late")),
                now + 60,
                json!({}),
            )
            .await,
        Err(PromiseStoreError::AuditFailure(_))
    ));

    let entries = fx
        .store
        .list_guard_audit_entries()
        .await
        .expect("list guard audits");
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].audit_id, "s16-audit-1");
    assert_eq!(entries[0].status, GuardAuditStatus::Succeeded);

    fx.cleanup().await;
}

#[allow(clippy::too_many_lines)]
async fn spec_retries_and_quarantine<D: PromiseStoreDriver>() {
    let Some(fx) = setup_driver::<D>(true).await else {
        return;
    };
    let deadline = fx.now_ms() + 120_000;

    // 1. Permanent failure settles immediately on attempt 1 with zero retries.
    let perm_req = SignedRequest::sign(
        &fx.requester,
        CreateTaskRequest {
            unique_name: "rq_perm_fail".to_owned(),
            root_scope: "rq_perm_fail".to_owned(),
            parent: None,
            parent_fence: None,
            detached: false,
            action_name: "charge".to_owned(),
            version: "1.0.0".to_owned(),
            data: PromisePayload::text("perm"),
            metadata: BTreeMap::new(),
            start_at: None,
            deadline: Some(deadline),
            document: PromiseDocument::None,
            retry_policy: Some(RetryPolicy {
                max_attempts: 3,
                backoff: BackoffStrategy::Fixed { delay_ms: 1_000 },
                jitter_bps: 0,
            }),
            quarantine_policy: None,
            ancestry_group_id: None,
            awaiting_trigger: false,
            scope: None,
        },
    )
    .expect("sign perm task");
    let perm_created = fx
        .store
        .create_task(perm_req)
        .await
        .expect("create perm task")
        .into_promise();
    let perm_locked = fx
        .store
        .lock_task(sign_lock(&fx.worker_a, perm_created.id, 10_000))
        .await
        .expect("lock perm task");
    let perm_settled = fx
        .store
        .settle_task(
            SignedRequest::sign(
                &fx.worker_a,
                SettleTaskRequest {
                    promise_id: perm_created.id,
                    fence: perm_locked.task.as_ref().expect("task").fence,
                    version: "1.0.0".to_owned(),
                    status: TaskStatus::Failed,
                    result: Some(PromisePayload::text("fatal")),
                    retryable: false,
                },
            )
            .expect("sign perm settle"),
        )
        .await
        .expect("settle perm task");
    assert_eq!(perm_settled.status, PromiseStatus::RejectedFailed);
    assert_eq!(perm_settled.task.as_ref().expect("task").attempt, 1);
    let perm_audit = fx
        .store
        .list_audit_events(AuditEventQuery::default().for_promise(perm_created.id))
        .await
        .expect("list perm audit");
    assert!(!perm_audit
        .events
        .iter()
        .any(|e| e.event_type == AuditEventType::RetryScheduled));

    // 2. Exponential backoff + NotReadyYet + retry exhaustion + last_error persistence.
    let exp_req = SignedRequest::sign(
        &fx.requester,
        CreateTaskRequest {
            unique_name: "rq_exp_retry".to_owned(),
            root_scope: "rq_exp_retry".to_owned(),
            parent: None,
            parent_fence: None,
            detached: false,
            action_name: "charge".to_owned(),
            version: "1.0.0".to_owned(),
            data: PromisePayload::text("exp"),
            metadata: BTreeMap::new(),
            start_at: None,
            deadline: Some(deadline),
            document: PromiseDocument::None,
            retry_policy: Some(RetryPolicy {
                max_attempts: 3,
                backoff: BackoffStrategy::Exponential {
                    initial_delay_ms: 1_000,
                    multiplier_bps: 20_000,
                    max_delay_ms: 5_000,
                },
                jitter_bps: 0,
            }),
            quarantine_policy: None,
            ancestry_group_id: None,
            awaiting_trigger: false,
            scope: None,
        },
    )
    .expect("sign exp task");
    let exp_created = fx
        .store
        .create_task(exp_req)
        .await
        .expect("create exp task")
        .into_promise();

    // Attempt 1 -> RetryScheduled with 1_000 ms delay.
    let exp_locked_1 = fx
        .store
        .lock_task(sign_lock(&fx.worker_a, exp_created.id, 10_000))
        .await
        .expect("lock exp 1");
    let before_1 = fx.now_ms();
    let exp_retry_1 = fx
        .store
        .settle_task(
            SignedRequest::sign(
                &fx.worker_a,
                SettleTaskRequest {
                    promise_id: exp_created.id,
                    fence: exp_locked_1.task.as_ref().expect("task").fence,
                    version: "1.0.0".to_owned(),
                    status: TaskStatus::Failed,
                    result: Some(PromisePayload::text("transient 1")),
                    retryable: true,
                },
            )
            .expect("sign retry 1"),
        )
        .await
        .expect("settle retry 1");
    assert_eq!(exp_retry_1.status, PromiseStatus::Pending);
    assert_eq!(exp_retry_1.start_at, Some(before_1 + 1_000));
    let t1 = exp_retry_1.task.as_ref().expect("task");
    assert_eq!(t1.status, TaskStatus::Unlocked);
    assert_eq!(t1.attempt, 2);
    assert_eq!(t1.last_error, Some(PromisePayload::text("transient 1")));

    // Lock before start_at fails with NotReadyYet.
    assert_eq!(
        fx.store
            .lock_task(sign_lock(&fx.worker_a, exp_created.id, 10_000))
            .await
            .expect_err("early lock must fail"),
        PromiseStoreError::NotReadyYet {
            start_at: before_1 + 1_000
        }
    );

    // Advance 1_000 ms -> Attempt 2 -> RetryScheduled with 2_000 ms delay.
    fx.advance_ms(1_000);
    let exp_locked_2 = fx
        .store
        .lock_task(sign_lock(&fx.worker_a, exp_created.id, 10_000))
        .await
        .expect("lock exp 2");
    let before_2 = fx.now_ms();
    let exp_retry_2 = fx
        .store
        .settle_task(
            SignedRequest::sign(
                &fx.worker_a,
                SettleTaskRequest {
                    promise_id: exp_created.id,
                    fence: exp_locked_2.task.as_ref().expect("task").fence,
                    version: "1.0.0".to_owned(),
                    status: TaskStatus::Failed,
                    result: Some(PromisePayload::text("transient 2")),
                    retryable: true,
                },
            )
            .expect("sign retry 2"),
        )
        .await
        .expect("settle retry 2");
    assert_eq!(exp_retry_2.status, PromiseStatus::Pending);
    assert_eq!(exp_retry_2.start_at, Some(before_2 + 2_000));
    assert_eq!(exp_retry_2.task.as_ref().expect("task").attempt, 3);

    // Advance 2_000 ms -> Attempt 3 exhausts retries -> RejectedFailed.
    fx.advance_ms(2_000);
    let exp_locked_3 = fx
        .store
        .lock_task(sign_lock(&fx.worker_a, exp_created.id, 10_000))
        .await
        .expect("lock exp 3");
    let exp_final = fx
        .store
        .settle_task(
            SignedRequest::sign(
                &fx.worker_a,
                SettleTaskRequest {
                    promise_id: exp_created.id,
                    fence: exp_locked_3.task.as_ref().expect("task").fence,
                    version: "1.0.0".to_owned(),
                    status: TaskStatus::Failed,
                    result: Some(PromisePayload::text("exhausted")),
                    retryable: true,
                },
            )
            .expect("sign retry 3"),
        )
        .await
        .expect("settle retry 3");
    assert_eq!(exp_final.status, PromiseStatus::RejectedFailed);
    assert_eq!(exp_final.task.as_ref().expect("task").attempt, 3);

    // 3. expire_lease preserves attempt at 1.
    let lease_req = SignedRequest::sign(
        &fx.requester,
        CreateTaskRequest {
            unique_name: "rq_lease_keep".to_owned(),
            root_scope: "rq_lease_keep".to_owned(),
            parent: None,
            parent_fence: None,
            detached: false,
            action_name: "charge".to_owned(),
            version: "1.0.0".to_owned(),
            data: PromisePayload::text("lease"),
            metadata: BTreeMap::new(),
            start_at: None,
            deadline: Some(fx.now_ms() + 60_000),
            document: PromiseDocument::None,
            retry_policy: Some(RetryPolicy {
                max_attempts: 2,
                backoff: BackoffStrategy::Fixed { delay_ms: 500 },
                jitter_bps: 0,
            }),
            quarantine_policy: None,
            ancestry_group_id: None,
            awaiting_trigger: false,
            scope: None,
        },
    )
    .expect("sign lease task");
    let lease_created = fx
        .store
        .create_task(lease_req)
        .await
        .expect("create lease task")
        .into_promise();
    let _ = fx
        .store
        .lock_task(sign_lock(&fx.worker_a, lease_created.id, 2_000))
        .await
        .expect("lock lease task");
    fx.advance_ms(2_000);
    let lease_expired = fx
        .store
        .expire_lease(lease_created.id)
        .await
        .expect("expire lease");
    assert_eq!(
        lease_expired.task.as_ref().expect("task").status,
        TaskStatus::Unlocked
    );
    assert_eq!(lease_expired.task.as_ref().expect("task").attempt, 1);

    // 4. Quarantine: scope isolation, idempotent Existing, 1-in-N probe, relapse, recovery, clear.
    let q_policy = QuarantinePolicy {
        failure_threshold: 2,
        probe_every_n: 5,
        recovery_successes: 3,
        window_ms: None,
    };

    // Create locked root parents for scope_a and scope_b so child tasks share each root_scope.
    let alpha_root = fx
        .store
        .create_task(sign_root_task(
            &fx.requester,
            "rq_scope_a",
            b"root-a",
            Some(fx.now_ms() + 300_000),
        ))
        .await
        .expect("create root_a")
        .into_promise();
    let alpha_locked = fx
        .store
        .lock_task(sign_lock(&fx.worker_a, alpha_root.id, 120_000))
        .await
        .expect("lock root_a");
    let alpha_fence = alpha_locked.task.as_ref().expect("task").fence;

    let beta_root = fx
        .store
        .create_task(sign_root_task(
            &fx.requester,
            "rq_scope_b",
            b"root-b",
            Some(fx.now_ms() + 300_000),
        ))
        .await
        .expect("create root_b")
        .into_promise();
    let beta_locked = fx
        .store
        .lock_task(sign_lock(&fx.worker_a, beta_root.id, 120_000))
        .await
        .expect("lock root_b");
    let beta_fence = beta_locked.task.as_ref().expect("task").fence;

    // Trigger 2 terminal failures in rq_scope_a to enter quarantine.
    let mut first_fail_name = String::new();
    for idx in 1..=2u32 {
        let name = format!("rq_scope_a.fail_{idx}");
        if idx == 1 {
            first_fail_name.clone_from(&name);
        }
        let child = fx
            .store
            .create_task(
                SignedRequest::sign(
                    &fx.worker_a,
                    CreateTaskRequest {
                        unique_name: name,
                        root_scope: "rq_scope_a".to_owned(),
                        parent: Some(alpha_root.id),
                        parent_fence: Some(alpha_fence),
                        detached: true,
                        action_name: "charge".to_owned(),
                        version: "1.0.0".to_owned(),
                        data: PromisePayload::text("pay"),
                        metadata: BTreeMap::new(),
                        start_at: None,
                        deadline: Some(fx.now_ms() + 60_000),
                        document: PromiseDocument::None,
                        retry_policy: None,
                        quarantine_policy: Some(q_policy),
                        ancestry_group_id: None,
                        awaiting_trigger: false,
                        scope: None,
                    },
                )
                .expect("sign fail child"),
            )
            .await
            .expect("create fail child")
            .into_promise();
        let locked = fx
            .store
            .lock_task(sign_lock(&fx.worker_b, child.id, 10_000))
            .await
            .expect("lock fail child");
        fx.store
            .settle_task(
                SignedRequest::sign(
                    &fx.worker_b,
                    SettleTaskRequest {
                        promise_id: child.id,
                        fence: locked.task.as_ref().expect("task").fence,
                        version: "1.0.0".to_owned(),
                        status: TaskStatus::Failed,
                        result: Some(PromisePayload::text("boom")),
                        retryable: false,
                    },
                )
                .expect("sign fail settle"),
            )
            .await
            .expect("settle fail child");
    }

    let q_rec = fx
        .store
        .get_quarantine("charge", "1.0.0", "rq_scope_a")
        .await
        .expect("get_quarantine")
        .expect("quarantine record exists");
    assert_eq!(q_rec.status, QuarantineStatus::Quarantined);
    assert_eq!(q_rec.quarantine_level, 3);

    // Scope B is completely unaffected.
    let scope_b_child = fx
        .store
        .create_task(
            SignedRequest::sign(
                &fx.worker_a,
                CreateTaskRequest {
                    unique_name: "rq_scope_b.ok_1".to_owned(),
                    root_scope: "rq_scope_b".to_owned(),
                    parent: Some(beta_root.id),
                    parent_fence: Some(beta_fence),
                    detached: true,
                    action_name: "charge".to_owned(),
                    version: "1.0.0".to_owned(),
                    data: PromisePayload::text("pay"),
                    metadata: BTreeMap::new(),
                    start_at: None,
                    deadline: Some(fx.now_ms() + 60_000),
                    document: PromiseDocument::None,
                    retry_policy: None,
                    quarantine_policy: Some(q_policy),
                    ancestry_group_id: None,
                    awaiting_trigger: false,
                    scope: None,
                },
            )
            .expect("sign scope_b child"),
        )
        .await
        .expect("scope_b must not be quarantined");
    assert!(matches!(scope_b_child, CreateOutcome::Created { .. }));

    // Idempotent replay of existing name in quarantined scope still returns Existing.
    let replay = fx
        .store
        .create_task(
            SignedRequest::sign(
                &fx.worker_a,
                CreateTaskRequest {
                    unique_name: first_fail_name,
                    root_scope: "rq_scope_a".to_owned(),
                    parent: Some(alpha_root.id),
                    parent_fence: Some(alpha_fence),
                    detached: true,
                    action_name: "charge".to_owned(),
                    version: "1.0.0".to_owned(),
                    data: PromisePayload::text("pay"),
                    metadata: BTreeMap::new(),
                    start_at: None,
                    deadline: Some(fx.now_ms() + 60_000),
                    document: PromiseDocument::None,
                    retry_policy: None,
                    quarantine_policy: Some(q_policy),
                    ancestry_group_id: None,
                    awaiting_trigger: false,
                    scope: None,
                },
            )
            .expect("sign replay"),
        )
        .await
        .expect("idempotent replay must return Existing even while quarantined");
    assert!(matches!(replay, CreateOutcome::Existing { .. }));

    // 4 requests rejected, 5th admitted as probe, probe fails -> relapses to level 3.
    for idx in 1..=4u32 {
        let err = fx
            .store
            .create_task(
                SignedRequest::sign(
                    &fx.worker_a,
                    CreateTaskRequest {
                        unique_name: format!("rq_scope_a.rej_{idx}"),
                        root_scope: "rq_scope_a".to_owned(),
                        parent: Some(alpha_root.id),
                        parent_fence: Some(alpha_fence),
                        detached: true,
                        action_name: "charge".to_owned(),
                        version: "1.0.0".to_owned(),
                        data: PromisePayload::text("pay"),
                        metadata: BTreeMap::new(),
                        start_at: None,
                        deadline: Some(fx.now_ms() + 60_000),
                        document: PromiseDocument::None,
                        retry_policy: None,
                        quarantine_policy: Some(q_policy),
                        ancestry_group_id: None,
                        awaiting_trigger: false,
                        scope: None,
                    },
                )
                .expect("sign rej"),
            )
            .await
            .expect_err("non-probe must be quarantined");
        assert!(matches!(err, PromiseStoreError::Quarantined { .. }));
    }

    let probe_fail = fx
        .store
        .create_task(
            SignedRequest::sign(
                &fx.worker_a,
                CreateTaskRequest {
                    unique_name: "rq_scope_a.probe_fail".to_owned(),
                    root_scope: "rq_scope_a".to_owned(),
                    parent: Some(alpha_root.id),
                    parent_fence: Some(alpha_fence),
                    detached: true,
                    action_name: "charge".to_owned(),
                    version: "1.0.0".to_owned(),
                    data: PromisePayload::text("pay"),
                    metadata: BTreeMap::new(),
                    start_at: None,
                    deadline: Some(fx.now_ms() + 60_000),
                    document: PromiseDocument::None,
                    retry_policy: None,
                    quarantine_policy: Some(q_policy),
                    ancestry_group_id: None,
                    awaiting_trigger: false,
                    scope: None,
                },
            )
            .expect("sign probe_fail"),
        )
        .await
        .expect("5th request admitted as probe")
        .into_promise();
    let probe_fail_locked = fx
        .store
        .lock_task(sign_lock(&fx.worker_b, probe_fail.id, 10_000))
        .await
        .expect("lock probe_fail");
    fx.store
        .settle_task(
            SignedRequest::sign(
                &fx.worker_b,
                SettleTaskRequest {
                    promise_id: probe_fail.id,
                    fence: probe_fail_locked.task.as_ref().expect("task").fence,
                    version: "1.0.0".to_owned(),
                    status: TaskStatus::Failed,
                    result: Some(PromisePayload::text("relapse")),
                    retryable: false,
                },
            )
            .expect("sign probe_fail settle"),
        )
        .await
        .expect("settle probe_fail");

    let after_relapse = fx
        .store
        .get_quarantine("charge", "1.0.0", "rq_scope_a")
        .await
        .expect("get after relapse")
        .expect("record exists");
    assert_eq!(after_relapse.quarantine_level, 3);
    assert!(!after_relapse.probe_in_flight);

    // Gradual recovery across 3 probe successes: effective steps [5, 4, 2].
    let mut steps = Vec::new();
    let mut seq = 0u32;
    for step in 0..3u32 {
        let mut count = 0u32;
        let probe = loop {
            count += 1;
            seq += 1;
            let req = SignedRequest::sign(
                &fx.worker_a,
                CreateTaskRequest {
                    unique_name: format!("rq_scope_a.rec_{step}_{seq}"),
                    root_scope: "rq_scope_a".to_owned(),
                    parent: Some(alpha_root.id),
                    parent_fence: Some(alpha_fence),
                    detached: true,
                    action_name: "charge".to_owned(),
                    version: "1.0.0".to_owned(),
                    data: PromisePayload::text("pay"),
                    metadata: BTreeMap::new(),
                    start_at: None,
                    deadline: Some(fx.now_ms() + 60_000),
                    document: PromiseDocument::None,
                    retry_policy: None,
                    quarantine_policy: Some(q_policy),
                    ancestry_group_id: None,
                    awaiting_trigger: false,
                    scope: None,
                },
            )
            .expect("sign rec");
            if let Ok(outcome) = fx.store.create_task(req).await {
                break outcome.into_promise();
            }
        };
        steps.push(count);
        let locked = fx
            .store
            .lock_task(sign_lock(&fx.worker_b, probe.id, 10_000))
            .await
            .expect("lock probe");
        fx.store
            .settle_task(
                SignedRequest::sign(
                    &fx.worker_b,
                    SettleTaskRequest {
                        promise_id: probe.id,
                        fence: locked.task.as_ref().expect("task").fence,
                        version: "1.0.0".to_owned(),
                        status: TaskStatus::Fulfilled,
                        result: Some(PromisePayload::text("ok")),
                        retryable: false,
                    },
                )
                .expect("sign probe ok"),
            )
            .await
            .expect("settle probe ok");
    }
    assert_eq!(steps, vec![5, 4, 2]);

    let recovered = fx
        .store
        .get_quarantine("charge", "1.0.0", "rq_scope_a")
        .await
        .expect("get recovered")
        .expect("record exists");
    assert_eq!(recovered.status, QuarantineStatus::Active);
    assert_eq!(recovered.quarantine_level, 0);

    // Re-enter quarantine on scope_a, verify list_quarantines and signed clear_quarantine.
    for idx in 1..=2u32 {
        let child = fx
            .store
            .create_task(
                SignedRequest::sign(
                    &fx.worker_a,
                    CreateTaskRequest {
                        unique_name: format!("rq_scope_a.reenter_{idx}"),
                        root_scope: "rq_scope_a".to_owned(),
                        parent: Some(alpha_root.id),
                        parent_fence: Some(alpha_fence),
                        detached: true,
                        action_name: "charge".to_owned(),
                        version: "1.0.0".to_owned(),
                        data: PromisePayload::text("pay"),
                        metadata: BTreeMap::new(),
                        start_at: None,
                        deadline: Some(fx.now_ms() + 60_000),
                        document: PromiseDocument::None,
                        retry_policy: None,
                        quarantine_policy: Some(q_policy),
                        ancestry_group_id: None,
                        awaiting_trigger: false,
                        scope: None,
                    },
                )
                .expect("sign reenter"),
            )
            .await
            .expect("create reenter")
            .into_promise();
        let locked = fx
            .store
            .lock_task(sign_lock(&fx.worker_b, child.id, 10_000))
            .await
            .expect("lock reenter");
        fx.store
            .settle_task(
                SignedRequest::sign(
                    &fx.worker_b,
                    SettleTaskRequest {
                        promise_id: child.id,
                        fence: locked.task.as_ref().expect("task").fence,
                        version: "1.0.0".to_owned(),
                        status: TaskStatus::Failed,
                        result: Some(PromisePayload::text("boom2")),
                        retryable: false,
                    },
                )
                .expect("sign reenter settle"),
            )
            .await
            .expect("settle reenter");
    }

    let page = fx
        .store
        .list_quarantines(
            QuarantineListQuery::default()
                .with_status(QuarantineStatus::Quarantined)
                .with_action_name("charge")
                .with_scope_key("rq_scope_a"),
        )
        .await
        .expect("list_quarantines");
    assert_eq!(page.records.len(), 1);
    assert_eq!(page.records[0].status, QuarantineStatus::Quarantined);

    let cleared = fx
        .store
        .clear_quarantine(
            SignedRequest::sign(
                &fx.requester,
                ClearQuarantineRequest {
                    action_name: "charge".to_owned(),
                    version: "1.0.0".to_owned(),
                    scope_key: "rq_scope_a".to_owned(),
                },
            )
            .expect("sign clear_quarantine"),
        )
        .await
        .expect("clear_quarantine")
        .expect("record cleared");
    assert_eq!(cleared.status, QuarantineStatus::Active);
    assert_eq!(cleared.quarantine_level, 0);
    assert!(!cleared.probe_in_flight);

    fx.cleanup().await;
}

#[allow(clippy::too_many_lines)]
async fn spec_ancestry<D: PromiseStoreDriver>() {
    let Some(fx) = setup_driver::<D>(true).await else {
        return;
    };
    let deadline = fx.now_ms() + 120_000;

    // 1. Normalization on create and case-insensitive lookup via get_ancestry_latest.
    let norm_outcome = fx
        .store
        .create_promise(
            SignedRequest::sign(
                &fx.requester,
                CreatePromiseRequest {
                    unique_name: "anc_norm_1".to_owned(),
                    root_scope: "anc_norm_1".to_owned(),
                    parent: None,
                    parent_fence: None,
                    detached: false,
                    action_name: "sync".to_owned(),
                    version: Some("1.0.0".to_owned()),
                    data: PromisePayload::text("norm"),
                    metadata: BTreeMap::new(),
                    start_at: None,
                    deadline: Some(deadline),
                    document: PromiseDocument::None,
                    quarantine_policy: None,
                    ancestry_group_id: Some("  Stream-Orders_01  ".to_owned()),
                    awaiting_trigger: false,
                    scope: None,
                },
            )
            .expect("sign anc_norm_1"),
        )
        .await
        .expect("create anc_norm_1");
    assert!(norm_outcome.is_created());
    assert_eq!(
        norm_outcome.promise().ancestry_group_id.as_deref(),
        Some("stream-orders_01")
    );
    let first_snap = norm_outcome
        .ancestry()
        .expect("first grouped promise receives empty AncestrySnapshot");
    assert!(first_snap.is_empty());

    let norm_snap = fx
        .store
        .get_ancestry_latest("STREAM-ORDERS_01", None)
        .await
        .expect("get_ancestry_latest normalized");
    assert_eq!(
        norm_snap.latest.as_ref().map(|p| p.id),
        Some(norm_outcome.id())
    );
    assert!(norm_snap.latest_resolved.is_none());

    // Ungrouped promise returns ancestry == None.
    let ungrouped = fx
        .store
        .create_promise(
            SignedRequest::sign(
                &fx.requester,
                CreatePromiseRequest {
                    unique_name: "anc_ungrouped".to_owned(),
                    root_scope: "anc_ungrouped".to_owned(),
                    parent: None,
                    parent_fence: None,
                    detached: false,
                    action_name: "sync".to_owned(),
                    version: Some("1.0.0".to_owned()),
                    data: PromisePayload::text("ungrouped"),
                    metadata: BTreeMap::new(),
                    start_at: None,
                    deadline: Some(deadline),
                    document: PromiseDocument::None,
                    quarantine_policy: None,
                    ancestry_group_id: None,
                    awaiting_trigger: false,
                    scope: None,
                },
            )
            .expect("sign anc_ungrouped"),
        )
        .await
        .expect("create anc_ungrouped");
    assert!(ungrouped.ancestry().is_none());

    // 2. InvalidAncestryGroupId rejected on create and query.
    let too_long = "a".repeat(257);
    for (idx, bad) in ["", "   ", "a/b", "a.b", "a:b", too_long.as_str()]
        .into_iter()
        .enumerate()
    {
        let create_err = fx
            .store
            .create_promise(
                SignedRequest::sign(
                    &fx.requester,
                    CreatePromiseRequest {
                        unique_name: format!("anc_bad_{idx}"),
                        root_scope: format!("anc_bad_{idx}"),
                        parent: None,
                        parent_fence: None,
                        detached: false,
                        action_name: "sync".to_owned(),
                        version: Some("1.0.0".to_owned()),
                        data: PromisePayload::empty(),
                        metadata: BTreeMap::new(),
                        start_at: None,
                        deadline: Some(deadline),
                        document: PromiseDocument::None,
                        quarantine_policy: None,
                        ancestry_group_id: Some(bad.to_owned()),
                        awaiting_trigger: false,
                        scope: None,
                    },
                )
                .expect("sign bad ancestry"),
            )
            .await
            .expect_err("invalid ancestry_group_id must fail");
        assert!(
            matches!(create_err, PromiseStoreError::InvalidAncestryGroupId { .. }),
            "expected InvalidAncestryGroupId for {bad:?}, got {create_err:?}"
        );

        let query_err = fx
            .store
            .get_ancestry_latest(bad, None)
            .await
            .expect_err("invalid query ancestry_group_id must fail");
        assert!(
            matches!(query_err, PromiseStoreError::InvalidAncestryGroupId { .. }),
            "expected InvalidAncestryGroupId on query for {bad:?}, got {query_err:?}"
        );
    }

    // 3. Idempotent ParameterConflict on mismatched ancestry_group_id.
    for wrong_group in [Some("other-group".to_owned()), None] {
        let conflict = fx
            .store
            .create_promise(
                SignedRequest::sign(
                    &fx.requester,
                    CreatePromiseRequest {
                        unique_name: "anc_norm_1".to_owned(),
                        root_scope: "anc_norm_1".to_owned(),
                        parent: None,
                        parent_fence: None,
                        detached: false,
                        action_name: "sync".to_owned(),
                        version: Some("1.0.0".to_owned()),
                        data: PromisePayload::text("norm"),
                        metadata: BTreeMap::new(),
                        start_at: None,
                        deadline: Some(deadline),
                        document: PromiseDocument::None,
                        quarantine_policy: None,
                        ancestry_group_id: wrong_group,
                        awaiting_trigger: false,
                        scope: None,
                    },
                )
                .expect("sign conflict replay"),
            )
            .await
            .expect_err("mismatched ancestry_group_id must return ParameterConflict");
        assert!(matches!(conflict, PromiseStoreError::ParameterConflict));
    }

    // 4. Checkpoint progression: latest vs latest_resolved, plus idempotent replay excluding self.
    let group = "orders-p0";
    fx.advance_ms(10);
    let p1 = fx
        .store
        .create_promise(
            SignedRequest::sign(
                &fx.requester,
                CreatePromiseRequest {
                    unique_name: "anc_off_1".to_owned(),
                    root_scope: "anc_off_1".to_owned(),
                    parent: None,
                    parent_fence: None,
                    detached: false,
                    action_name: "sync".to_owned(),
                    version: Some("1.0.0".to_owned()),
                    data: PromisePayload::text("p1"),
                    metadata: BTreeMap::new(),
                    start_at: None,
                    deadline: Some(fx.now_ms() + 60_000),
                    document: PromiseDocument::None,
                    quarantine_policy: None,
                    ancestry_group_id: Some(group.to_owned()),
                    awaiting_trigger: false,
                    scope: None,
                },
            )
            .expect("sign anc_off_1"),
        )
        .await
        .expect("create anc_off_1");
    fx.advance_ms(10);
    let p1_result = PromisePayload::json(serde_json::json!({ "offset": 100 }));
    fx.store
        .settle_promise(
            SignedRequest::sign(
                &fx.requester,
                SettlePromiseRequest {
                    promise_id: p1.id(),
                    version: "1.0.0".to_owned(),
                    status: PromiseStatus::Resolved,
                    result: Some(p1_result.clone()),
                },
            )
            .expect("sign settle p1"),
        )
        .await
        .expect("settle p1");

    fx.advance_ms(10);
    let p2_req = CreatePromiseRequest {
        unique_name: "anc_off_2".to_owned(),
        root_scope: "anc_off_2".to_owned(),
        parent: None,
        parent_fence: None,
        detached: false,
        action_name: "sync".to_owned(),
        version: Some("1.0.0".to_owned()),
        data: PromisePayload::text("p2"),
        metadata: BTreeMap::new(),
        start_at: None,
        deadline: Some(fx.now_ms() + 60_000),
        document: PromiseDocument::None,
        quarantine_policy: None,
        ancestry_group_id: Some(group.to_owned()),
        awaiting_trigger: false,
        scope: None,
    };
    let p2 = fx
        .store
        .create_promise(SignedRequest::sign(&fx.requester, p2_req.clone()).expect("sign anc_off_2"))
        .await
        .expect("create anc_off_2");
    fx.advance_ms(10);
    fx.store
        .settle_promise(
            SignedRequest::sign(
                &fx.requester,
                SettlePromiseRequest {
                    promise_id: p2.id(),
                    version: "1.0.0".to_owned(),
                    status: PromiseStatus::RejectedFailed,
                    result: Some(PromisePayload::text("boom")),
                },
            )
            .expect("sign fail p2"),
        )
        .await
        .expect("fail p2");

    fx.advance_ms(10);
    let p3 = fx
        .store
        .create_promise(
            SignedRequest::sign(
                &fx.requester,
                CreatePromiseRequest {
                    unique_name: "anc_off_3".to_owned(),
                    root_scope: "anc_off_3".to_owned(),
                    parent: None,
                    parent_fence: None,
                    detached: false,
                    action_name: "sync".to_owned(),
                    version: Some("1.0.0".to_owned()),
                    data: PromisePayload::text("p3"),
                    metadata: BTreeMap::new(),
                    start_at: None,
                    deadline: Some(fx.now_ms() + 60_000),
                    document: PromiseDocument::None,
                    quarantine_policy: None,
                    ancestry_group_id: Some(group.to_owned()),
                    awaiting_trigger: false,
                    scope: None,
                },
            )
            .expect("sign anc_off_3"),
        )
        .await
        .expect("create anc_off_3");
    let p3_snap = p3.ancestry().expect("p3 ancestry");
    assert_eq!(p3_snap.latest.as_ref().map(|p| p.id), Some(p2.id()));
    assert_eq!(
        p3_snap.latest_resolved.as_ref().map(|p| p.id),
        Some(p1.id())
    );
    assert_eq!(p3_snap.latest_resolved_result(), Some(&p1_result));

    // Replay p2 -> Existing returns current group head (p3) excluding p2.
    let p2_replay = fx
        .store
        .create_promise(SignedRequest::sign(&fx.requester, p2_req).expect("sign replay p2"))
        .await
        .expect("replay p2");
    assert!(p2_replay.is_existing());
    let p2_replay_snap = p2_replay.ancestry().expect("p2 replay ancestry");
    assert_eq!(p2_replay_snap.latest.as_ref().map(|p| p.id), Some(p3.id()));
    assert_eq!(
        p2_replay_snap.latest_resolved.as_ref().map(|p| p.id),
        Some(p1.id())
    );

    // 5. get_ancestry_latest with and without exclude_promise_id.
    let all_snap = fx
        .store
        .get_ancestry_latest(group, None)
        .await
        .expect("get_ancestry_latest all");
    assert_eq!(all_snap.latest.as_ref().map(|p| p.id), Some(p3.id()));
    assert_eq!(
        all_snap.latest_resolved.as_ref().map(|p| p.id),
        Some(p1.id())
    );

    let excl_p3 = fx
        .store
        .get_ancestry_latest(group, Some(p3.id()))
        .await
        .expect("get_ancestry_latest excluding p3");
    assert_eq!(excl_p3.latest.as_ref().map(|p| p.id), Some(p2.id()));
    assert_eq!(
        excl_p3.latest_resolved.as_ref().map(|p| p.id),
        Some(p1.id())
    );

    let excl_p1 = fx
        .store
        .get_ancestry_latest(group, Some(p1.id()))
        .await
        .expect("get_ancestry_latest excluding p1");
    assert_eq!(excl_p1.latest.as_ref().map(|p| p.id), Some(p3.id()));
    assert!(excl_p1.latest_resolved.is_none());

    // 6. Schedule ancestry_group_id persistence, conflict check, and propagation on tick_schedules.
    let sched_req = CreateScheduleRequest {
        unique_name: "anc_nightly".to_owned(),
        cron: "* * * * *".to_owned(),
        timezone: "UTC".to_owned(),
        action_name: "rollup".to_owned(),
        version: "1.0.0".to_owned(),
        data: PromisePayload::text("rollup"),
        metadata: BTreeMap::new(),
        promise_timeout_ms: 60_000,
        overlap_policy: OverlapPolicy::Allow,
        misfire_policy: MisfirePolicy::FireOnce,
        retry_policy: None,
        quarantine_policy: None,
        ancestry_group_id: Some("  Nightly-Rollup  ".to_owned()),
        calendar: None,
        holiday_policy: foundation_core::durable::promises::shared::HolidayPolicy::Skip,
    };
    let sched = fx
        .store
        .create_schedule(
            SignedRequest::sign(&fx.requester, sched_req.clone()).expect("sign schedule"),
        )
        .await
        .expect("create schedule")
        .into_schedule();
    assert_eq!(sched.ancestry_group_id.as_deref(), Some("nightly-rollup"));

    // Mismatched ancestry_group_id on schedule replay fails with ParameterConflict.
    let mut bad_sched_req = sched_req;
    bad_sched_req.ancestry_group_id = Some("other-rollup".to_owned());
    let sched_conflict = fx
        .store
        .create_schedule(
            SignedRequest::sign(&fx.requester, bad_sched_req).expect("sign conflict schedule"),
        )
        .await
        .expect_err("schedule ancestry mismatch must fail");
    assert!(matches!(
        sched_conflict,
        PromiseStoreError::ParameterConflict
    ));

    let first_fire = sched.next_run_at.expect("first next_run_at");
    let now = fx.now_ms();
    if first_fire > now {
        fx.advance_ms(first_fire - now);
    }
    let tick1 = fx
        .store
        .tick_schedules()
        .await
        .expect("first tick_schedules");
    assert_eq!(tick1.fired_promise_ids.len(), 1);
    let run1_id = tick1.fired_promise_ids[0];
    let run1_locked = fx
        .store
        .lock_task(
            SignedRequest::sign(
                &fx.worker_a,
                LockTaskRequest {
                    promise_id: run1_id,
                    lease_duration_ms: 10_000,
                },
            )
            .expect("sign lock run1"),
        )
        .await
        .expect("lock run1");
    assert_eq!(
        run1_locked.ancestry_group_id.as_deref(),
        Some("nightly-rollup")
    );
    let run1_fence = run1_locked.task.as_ref().expect("run1 task").fence;
    fx.store
        .settle_task(
            SignedRequest::sign(
                &fx.worker_a,
                SettleTaskRequest {
                    promise_id: run1_id,
                    fence: run1_fence,
                    version: "1.0.0".to_owned(),
                    status: TaskStatus::Fulfilled,
                    result: Some(PromisePayload::json(serde_json::json!({ "run": 1 }))),
                    retryable: false,
                },
            )
            .expect("sign settle run1"),
        )
        .await
        .expect("settle run1");

    fx.advance_ms(60_000);
    let tick2 = fx
        .store
        .tick_schedules()
        .await
        .expect("second tick_schedules");
    assert_eq!(tick2.fired_promise_ids.len(), 1);
    let run2_id = tick2.fired_promise_ids[0];
    let run2 = fx
        .store
        .get_by_id(run2_id)
        .await
        .expect("get run2")
        .expect("run2 exists");
    assert_eq!(run2.ancestry_group_id.as_deref(), Some("nightly-rollup"));

    let run2_prior = fx
        .store
        .get_ancestry_latest("nightly-rollup", Some(run2_id))
        .await
        .expect("run2 prior snapshot");
    assert_eq!(run2_prior.latest.as_ref().map(|p| p.id), Some(run1_id));
    assert_eq!(
        run2_prior.latest_resolved.as_ref().map(|p| p.id),
        Some(run1_id)
    );

    fx.cleanup().await;
}

fn utc_ms_for_calendar_spec(year: i64, month: i64, day: i64, hour: i64, min: i64, sec: i64) -> u64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let doy = (153 * (month + if month > 2 { -3 } else { 9 }) + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    let total_secs = days * 86_400 + hour * 3_600 + min * 60 + sec;
    u64::try_from(total_secs * 1_000).expect("positive unix timestamp")
}

#[allow(clippy::too_many_lines)]
async fn spec_cron_calendars<D: PromiseStoreDriver>() {
    let Some(fx) = setup_driver::<D>(true).await else {
        return;
    };

    // Initial clock is 2026-01-01T00:00:00Z.
    // 1. Custom calendar round-trip across get_schedule_by_id, get_schedule_by_name, and list_schedules.
    let custom_cal = HolidayCalendar::new("acme_ops")
        .with_rule(HolidayRule::FixedDate {
            month: 1,
            day: 1,
            observed: ObservedRule::NearestWeekday,
        })
        .with_rule(HolidayRule::NthWeekdayOfMonth {
            month: 1,
            weekday: Weekday::Monday,
            nth: 3,
        })
        .with_rule(HolidayRule::ExactDate(
            CalendarDate::parse("2026-01-02").expect("exact"),
        ))
        .with_rule(HolidayRule::DateRange(
            DateRange::new(
                CalendarDate::parse("2026-12-24").expect("bstart"),
                CalendarDate::parse("2026-12-26").expect("bend"),
            )
            .expect("blackout"),
        ))
        .with_active_window(
            DateRange::new(
                CalendarDate::parse("2026-01-01").expect("astart"),
                CalendarDate::parse("2026-12-31").expect("aend"),
            )
            .expect("active"),
        )
        .with_exclude_weekends(true);

    let custom_req = CreateScheduleRequest {
        unique_name: "cal_roundtrip".to_owned(),
        cron: "0 9 1 * *".to_owned(),
        timezone: "UTC".to_owned(),
        action_name: "payroll".to_owned(),
        version: "1.0.0".to_owned(),
        data: PromisePayload::text("run"),
        metadata: BTreeMap::new(),
        promise_timeout_ms: 60_000,
        overlap_policy: OverlapPolicy::Allow,
        misfire_policy: MisfirePolicy::FireOnce,
        retry_policy: None,
        quarantine_policy: None,
        ancestry_group_id: None,
        calendar: Some(custom_cal.clone()),
        holiday_policy: HolidayPolicy::ShiftNextBusinessDay,
    };
    let created = fx
        .store
        .create_schedule(
            SignedRequest::sign(&fx.requester, custom_req.clone()).expect("sign custom"),
        )
        .await
        .expect("create custom calendar schedule")
        .into_schedule();
    assert_eq!(created.calendar.as_ref(), Some(&custom_cal));
    assert_eq!(created.holiday_policy, HolidayPolicy::ShiftNextBusinessDay);
    // 2026-01-01 is holiday, 2026-01-02 is ExactDate, 2026-01-03/04 weekend -> Monday 2026-01-05 09:00 UTC.
    assert_eq!(
        created.next_run_at,
        Some(utc_ms_for_calendar_spec(2026, 1, 5, 9, 0, 0))
    );

    let by_id = fx
        .store
        .get_schedule_by_id(created.id)
        .await
        .expect("get_schedule_by_id")
        .expect("schedule exists");
    assert_eq!(by_id.calendar, Some(custom_cal.clone()));
    assert_eq!(by_id.holiday_policy, HolidayPolicy::ShiftNextBusinessDay);

    let by_name = fx
        .store
        .get_schedule_by_name("cal_roundtrip")
        .await
        .expect("get_schedule_by_name")
        .expect("schedule exists");
    assert_eq!(by_name.calendar, Some(custom_cal.clone()));
    assert_eq!(by_name.holiday_policy, HolidayPolicy::ShiftNextBusinessDay);

    let page = fx
        .store
        .list_schedules(ScheduleListQuery::default())
        .await
        .expect("list_schedules");
    assert_eq!(page.schedules.len(), 1);
    assert_eq!(page.schedules[0].calendar, Some(custom_cal.clone()));
    assert_eq!(
        page.schedules[0].holiday_policy,
        HolidayPolicy::ShiftNextBusinessDay
    );

    // 2. Idempotent replay succeeds; mismatched calendar or holiday_policy returns ParameterConflict.
    let replay = fx
        .store
        .create_schedule(
            SignedRequest::sign(&fx.requester, custom_req.clone()).expect("sign replay"),
        )
        .await
        .expect("idempotent replay");
    assert!(replay.is_existing());

    let mut wrong_policy = custom_req.clone();
    wrong_policy.holiday_policy = HolidayPolicy::Skip;
    let err_policy = fx
        .store
        .create_schedule(
            SignedRequest::sign(&fx.requester, wrong_policy).expect("sign wrong policy"),
        )
        .await
        .expect_err("wrong holiday_policy must conflict");
    assert!(matches!(err_policy, PromiseStoreError::ParameterConflict));

    let mut wrong_cal = custom_req;
    wrong_cal.calendar = Some(HolidayCalendar::uk_bank());
    let err_cal = fx
        .store
        .create_schedule(SignedRequest::sign(&fx.requester, wrong_cal).expect("sign wrong cal"))
        .await
        .expect_err("wrong calendar must conflict");
    assert!(matches!(err_cal, PromiseStoreError::ParameterConflict));

    // 3. Active window completion clears next_run_at cleanly during tick_schedules,
    //    and MisfirePolicy::FireOnce handles an ended active window without error.
    let two_day_cal = HolidayCalendar::new("two_day").with_active_window(
        DateRange::new(
            CalendarDate::parse("2026-01-01").expect("w1"),
            CalendarDate::parse("2026-01-02").expect("w2"),
        )
        .expect("win"),
    );
    let win_sched = fx
        .store
        .create_schedule(
            SignedRequest::sign(
                &fx.requester,
                CreateScheduleRequest {
                    unique_name: "cal_window".to_owned(),
                    cron: "0 9 * * *".to_owned(),
                    timezone: "UTC".to_owned(),
                    action_name: "window_act".to_owned(),
                    version: "1.0.0".to_owned(),
                    data: PromisePayload::text("win"),
                    metadata: BTreeMap::new(),
                    promise_timeout_ms: 60_000,
                    overlap_policy: OverlapPolicy::Allow,
                    misfire_policy: MisfirePolicy::FireOnce,
                    retry_policy: None,
                    quarantine_policy: None,
                    ancestry_group_id: None,
                    calendar: Some(two_day_cal.clone()),
                    holiday_policy: HolidayPolicy::Skip,
                },
            )
            .expect("sign window schedule"),
        )
        .await
        .expect("create window schedule")
        .into_schedule();
    assert_eq!(
        win_sched.next_run_at,
        Some(utc_ms_for_calendar_spec(2026, 1, 1, 9, 0, 0))
    );

    let misfire_win_sched = fx
        .store
        .create_schedule(
            SignedRequest::sign(
                &fx.requester,
                CreateScheduleRequest {
                    unique_name: "cal_misfire_window".to_owned(),
                    cron: "0 9 * * *".to_owned(),
                    timezone: "UTC".to_owned(),
                    action_name: "window_misfire_act".to_owned(),
                    version: "1.0.0".to_owned(),
                    data: PromisePayload::text("misfire"),
                    metadata: BTreeMap::new(),
                    promise_timeout_ms: 60_000,
                    overlap_policy: OverlapPolicy::Allow,
                    misfire_policy: MisfirePolicy::FireOnce,
                    retry_policy: None,
                    quarantine_policy: None,
                    ancestry_group_id: None,
                    calendar: Some(two_day_cal),
                    holiday_policy: HolidayPolicy::Skip,
                },
            )
            .expect("sign misfire window schedule"),
        )
        .await
        .expect("create misfire window schedule")
        .into_schedule();

    // Advance past 2026-01-01 09:00 UTC -> fires both schedules, advances next_run_at to 2026-01-02 09:00 UTC.
    let target_day1 = utc_ms_for_calendar_spec(2026, 1, 1, 9, 0, 0);
    fx.advance_ms(target_day1 - fx.now_ms());
    let tick1 = fx.store.tick_schedules().await.expect("tick day 1");
    assert_eq!(tick1.fired_promise_ids.len(), 2);

    let win_after_1 = fx
        .store
        .get_schedule_by_id(win_sched.id)
        .await
        .expect("get win_sched")
        .expect("exists");
    assert_eq!(
        win_after_1.next_run_at,
        Some(utc_ms_for_calendar_spec(2026, 1, 2, 9, 0, 0))
    );

    // Pause cal_window, advance past the active window end (2026-01-04 12:00 UTC),
    // verify cal_misfire_window fires once and clears next_run_at to None,
    // and verify resuming cal_window fails with InvalidSchedule.
    fx.store
        .pause_schedule(
            SignedRequest::sign(
                &fx.requester,
                PauseScheduleRequest {
                    schedule_id: win_sched.id,
                },
            )
            .expect("sign pause"),
        )
        .await
        .expect("pause win_sched");

    let target_after_window = utc_ms_for_calendar_spec(2026, 1, 4, 12, 0, 0);
    fx.advance_ms(target_after_window - fx.now_ms());
    let tick2 = fx
        .store
        .tick_schedules()
        .await
        .expect("tick after window end");
    assert_eq!(tick2.fired_promise_ids.len(), 1);

    let misfire_after_2 = fx
        .store
        .get_schedule_by_id(misfire_win_sched.id)
        .await
        .expect("get misfire_win_sched")
        .expect("exists");
    assert_eq!(misfire_after_2.next_run_at, None);

    let resume_err = fx
        .store
        .resume_schedule(
            SignedRequest::sign(
                &fx.requester,
                ResumeScheduleRequest {
                    schedule_id: win_sched.id,
                },
            )
            .expect("sign resume"),
        )
        .await
        .expect_err("resuming expired active window must fail");
    assert!(matches!(
        resume_err,
        PromiseStoreError::InvalidSchedule { .. }
    ));

    // 4. Calendar validation and PromiseConfig limit enforcement.
    fx.cleanup().await;
    let tight_config = PromiseConfig::default()
        .with_max_calendar_rules(1)
        .with_max_calendar_active_windows(1)
        .with_max_calendar_json_bytes(128);
    let Some(fx_lim) = setup_driver_with_config::<D>(true, tight_config).await else {
        return;
    };

    let too_many_rules = HolidayCalendar::new("two_rules")
        .with_rule(HolidayRule::ExactDate(
            CalendarDate::parse("2026-01-01").expect("r1"),
        ))
        .with_rule(HolidayRule::ExactDate(
            CalendarDate::parse("2026-01-02").expect("r2"),
        ));
    let lim_err = fx_lim
        .store
        .create_schedule(
            SignedRequest::sign(
                &fx_lim.requester,
                CreateScheduleRequest {
                    unique_name: "cal_too_many_rules".to_owned(),
                    cron: "0 9 * * *".to_owned(),
                    timezone: "UTC".to_owned(),
                    action_name: "act".to_owned(),
                    version: "1.0.0".to_owned(),
                    data: PromisePayload::text("x"),
                    metadata: BTreeMap::new(),
                    promise_timeout_ms: 60_000,
                    overlap_policy: OverlapPolicy::Allow,
                    misfire_policy: MisfirePolicy::FireOnce,
                    retry_policy: None,
                    quarantine_policy: None,
                    ancestry_group_id: None,
                    calendar: Some(too_many_rules),
                    holiday_policy: HolidayPolicy::Skip,
                },
            )
            .expect("sign too_many_rules"),
        )
        .await
        .expect_err("exceeding max_calendar_rules must fail");
    assert!(matches!(lim_err, PromiseStoreError::LimitExceeded));

    fx_lim.cleanup().await;
}

#[allow(clippy::too_many_lines)]
async fn spec_external_triggers_and_metrics<D: PromiseStoreDriver>() {
    let config = PromiseConfig::default().with_max_list_limit(2);
    let Some(fx) = setup_driver_with_config::<D>(true, config).await else {
        return;
    };

    // Baseline wall clock is 2026-01-01T00:00:00Z (INITIAL_WALL_SECS).
    let day1 = CalendarDate::parse("2026-01-01").expect("day1");
    let day2 = CalendarDate::parse("2026-01-02").expect("day2");
    let deadline = fx.now_ms() + 120_000;

    // 1. Gated task without start_at: parked until triggered, idempotent replay, conflict rejection.
    let gated_req = SignedRequest::sign(
        &fx.requester,
        CreateTaskRequest {
            unique_name: "trig_gated".to_owned(),
            root_scope: "trig_gated".to_owned(),
            parent: None,
            parent_fence: None,
            detached: false,
            action_name: "approve".to_owned(),
            version: "1.0.0".to_owned(),
            data: PromisePayload::text("init"),
            metadata: BTreeMap::new(),
            start_at: None,
            deadline: Some(deadline),
            document: PromiseDocument::None,
            retry_policy: None,
            quarantine_policy: None,
            ancestry_group_id: None,
            awaiting_trigger: true,
            scope: None,
        },
    )
    .expect("sign gated task");
    let gated = fx
        .store
        .create_task(gated_req)
        .await
        .expect("create gated task")
        .into_promise();
    assert!(gated.awaiting_trigger);
    assert_eq!(gated.trigger_payload, None);
    assert_eq!(gated.triggered_at, None);

    // Mismatched awaiting_trigger on idempotent replay returns ParameterConflict.
    let conflict_req = SignedRequest::sign(
        &fx.requester,
        CreateTaskRequest {
            unique_name: "trig_gated".to_owned(),
            root_scope: "trig_gated".to_owned(),
            parent: None,
            parent_fence: None,
            detached: false,
            action_name: "approve".to_owned(),
            version: "1.0.0".to_owned(),
            data: PromisePayload::text("init"),
            metadata: BTreeMap::new(),
            start_at: None,
            deadline: Some(deadline),
            document: PromiseDocument::None,
            retry_policy: None,
            quarantine_policy: None,
            ancestry_group_id: None,
            awaiting_trigger: false,
            scope: None,
        },
    )
    .expect("sign conflict task");
    assert_eq!(
        fx.store.create_task(conflict_req).await,
        Err(PromiseStoreError::ParameterConflict)
    );

    assert_eq!(
        fx.store
            .poll_pending_task(&[("approve".to_owned(), "1.0.0".to_owned())])
            .await
            .expect("poll"),
        None
    );
    assert_eq!(
        fx.store
            .lock_task(sign_lock(&fx.worker_a, gated.id, 10_000))
            .await,
        Err(PromiseStoreError::AwaitingTrigger { start_at: None })
    );

    let payload_a = Some(PromisePayload::binary(b"approved-bytes"));
    let trigger_ts = fx.now_ms();
    let triggered = fx
        .store
        .trigger_promise(
            SignedRequest::sign(
                &fx.unrelated,
                TriggerPromiseRequest {
                    target: TriggerTarget::ByName("TRIG_GATED".to_owned()),
                    trigger_payload: payload_a.clone(),
                    idempotency_key: Some("evt-1".to_owned()),
                },
            )
            .expect("sign trigger"),
        )
        .await
        .expect("trigger_promise");
    assert!(triggered.is_triggered());
    assert!(!triggered.promise().awaiting_trigger);
    assert_eq!(triggered.promise().trigger_payload, payload_a);
    assert_eq!(triggered.promise().triggered_at, Some(trigger_ts));

    // Idempotent replay with identical payload returns AlreadyTriggered and writes no extra audit row.
    let replayed = fx
        .store
        .trigger_promise(
            SignedRequest::sign(
                &fx.unrelated,
                TriggerPromiseRequest {
                    target: TriggerTarget::ById(gated.id),
                    trigger_payload: payload_a.clone(),
                    idempotency_key: None,
                },
            )
            .expect("sign replay trigger"),
        )
        .await
        .expect("replay trigger");
    assert!(replayed.is_already_triggered());
    let audit = fx
        .store
        .list_audit_events(AuditEventQuery::default().for_promise(gated.id))
        .await
        .expect("list audit");
    assert_eq!(
        audit
            .events
            .iter()
            .filter(|e| e.event_type == AuditEventType::PromiseTriggered)
            .count(),
        1
    );

    // Differing payload returns ParameterConflict.
    let conflict_trigger = fx
        .store
        .trigger_promise(
            SignedRequest::sign(
                &fx.unrelated,
                TriggerPromiseRequest {
                    target: TriggerTarget::ById(gated.id),
                    trigger_payload: Some(PromisePayload::text("different")),
                    idempotency_key: None,
                },
            )
            .expect("sign conflict trigger"),
        )
        .await;
    assert_eq!(conflict_trigger, Err(PromiseStoreError::ParameterConflict));

    // Task is now claimable and preserves trigger_payload and triggered_at across SQL reload.
    let polled = fx
        .store
        .poll_pending_task(&[("approve".to_owned(), "1.0.0".to_owned())])
        .await
        .expect("poll after trigger")
        .expect("gated task claimable");
    assert_eq!(polled.id, gated.id);
    assert_eq!(polled.trigger_payload, payload_a);
    assert_eq!(polled.triggered_at, Some(trigger_ts));
    let locked = fx
        .store
        .lock_task(sign_lock(&fx.worker_a, gated.id, 10_000))
        .await
        .expect("lock triggered task");
    assert_eq!(locked.trigger_payload, payload_a);
    assert_eq!(locked.triggered_at, Some(trigger_ts));

    // 2. Gated task with fallback start_at: claimable once now >= start_at, clearing awaiting_trigger.
    let fallback_start = fx.now_ms() + 5_000;
    let fallback = fx
        .store
        .create_task(
            SignedRequest::sign(
                &fx.requester,
                CreateTaskRequest {
                    unique_name: "trig_fallback".to_owned(),
                    root_scope: "trig_fallback".to_owned(),
                    parent: None,
                    parent_fence: None,
                    detached: false,
                    action_name: "fallback_act".to_owned(),
                    version: "1.0.0".to_owned(),
                    data: PromisePayload::text("fb"),
                    metadata: BTreeMap::new(),
                    start_at: Some(fallback_start),
                    deadline: Some(fallback_start + 60_000),
                    document: PromiseDocument::None,
                    retry_policy: None,
                    quarantine_policy: None,
                    ancestry_group_id: None,
                    awaiting_trigger: true,
                    scope: None,
                },
            )
            .expect("sign fallback task"),
        )
        .await
        .expect("create fallback task")
        .into_promise();

    assert_eq!(
        fx.store
            .lock_task(sign_lock(&fx.worker_a, fallback.id, 10_000))
            .await,
        Err(PromiseStoreError::AwaitingTrigger {
            start_at: Some(fallback_start)
        })
    );
    fx.advance_ms(5_500);
    let fb_polled = fx
        .store
        .poll_pending_task(&[("fallback_act".to_owned(), "1.0.0".to_owned())])
        .await
        .expect("poll fallback")
        .expect("fallback claimable");
    assert_eq!(fb_polled.id, fallback.id);
    let fb_locked = fx
        .store
        .lock_task(sign_lock(&fx.worker_a, fallback.id, 10_000))
        .await
        .expect("lock fallback task");
    assert!(!fb_locked.awaiting_trigger);
    assert_eq!(fb_locked.triggered_at, None);
    assert_eq!(fb_locked.trigger_payload, None);

    // Late trigger on fallback-claimed task returns NotAwaitingTrigger.
    assert_eq!(
        fx.store
            .trigger_promise(
                SignedRequest::sign(
                    &fx.unrelated,
                    TriggerPromiseRequest {
                        target: TriggerTarget::ById(fallback.id),
                        trigger_payload: Some(PromisePayload::text("late")),
                        idempotency_key: None,
                    },
                )
                .expect("sign late trigger"),
            )
            .await,
        Err(PromiseStoreError::NotAwaitingTrigger)
    );

    // 3. Operational metrics and dead-letter listing across UTC dates, filters, and cursors.
    let q_policy = QuarantinePolicy {
        failure_threshold: 1,
        recovery_successes: 1,
        probe_every_n: 2,
        window_ms: None,
    };
    let create_and_settle =
        |name: &str, action: &str, group: Option<&str>, q_pol: Option<QuarantinePolicy>| {
            SignedRequest::sign(
                &fx.requester,
                CreatePromiseRequest {
                    unique_name: name.to_owned(),
                    root_scope: name.to_owned(),
                    parent: None,
                    parent_fence: None,
                    detached: false,
                    action_name: action.to_owned(),
                    version: Some("1.0.0".to_owned()),
                    data: PromisePayload::text(name),
                    metadata: BTreeMap::new(),
                    start_at: None,
                    deadline: Some(fx.now_ms() + 60_000),
                    document: PromiseDocument::None,
                    quarantine_policy: q_pol,
                    ancestry_group_id: group.map(str::to_owned),
                    awaiting_trigger: false,
                    scope: None,
                },
            )
            .expect("sign metric promise")
        };

    let p_res = fx
        .store
        .create_promise(create_and_settle("m_res", "email", Some("grp-1"), None))
        .await
        .expect("create m_res")
        .into_promise();
    fx.store
        .settle_promise(
            SignedRequest::sign(
                &fx.requester,
                SettlePromiseRequest {
                    promise_id: p_res.id,
                    version: "1.0.0".to_owned(),
                    status: PromiseStatus::Resolved,
                    result: None,
                },
            )
            .expect("sign settle"),
        )
        .await
        .expect("resolve m_res");

    fx.advance_ms(1_000);
    let p_fail1 = fx
        .store
        .create_promise(create_and_settle(
            "m_fail1",
            "charge",
            Some("grp-1"),
            Some(q_policy),
        ))
        .await
        .expect("create m_fail1")
        .into_promise();
    fx.store
        .settle_promise(
            SignedRequest::sign(
                &fx.requester,
                SettlePromiseRequest {
                    promise_id: p_fail1.id,
                    version: "1.0.0".to_owned(),
                    status: PromiseStatus::RejectedFailed,
                    result: Some(PromisePayload::text("boom1")),
                },
            )
            .expect("sign settle fail1"),
        )
        .await
        .expect("fail m_fail1");

    fx.advance_ms(1_000);
    let p_cancel = fx
        .store
        .create_promise(create_and_settle("m_cancel", "notify", Some("grp-1"), None))
        .await
        .expect("create m_cancel")
        .into_promise();
    fx.store
        .cancel(
            SignedRequest::sign(
                &fx.requester,
                CancelPromiseRequest {
                    promise_id: p_cancel.id,
                    fence: None,
                    result: None,
                },
            )
            .expect("sign cancel"),
        )
        .await
        .expect("cancel m_cancel");

    fx.advance_ms(1_000);
    let p_fail2 = fx
        .store
        .create_promise(create_and_settle("m_fail2", "email", Some("grp-2"), None))
        .await
        .expect("create m_fail2")
        .into_promise();
    fx.store
        .settle_promise(
            SignedRequest::sign(
                &fx.requester,
                SettlePromiseRequest {
                    promise_id: p_fail2.id,
                    version: "1.0.0".to_owned(),
                    status: PromiseStatus::RejectedFailed,
                    result: Some(PromisePayload::text("boom2")),
                },
            )
            .expect("sign settle fail2"),
        )
        .await
        .expect("fail m_fail2");

    // Advance to Day 2 (2026-01-02 01:00:00Z) and settle a Day 2 failure.
    let day2_ts = utc_ms_for_calendar_spec(2026, 1, 2, 1, 0, 0);
    fx.advance_ms(day2_ts - fx.now_ms());
    let p_day2 = fx
        .store
        .create_promise(create_and_settle("m_day2", "notify", Some("grp-2"), None))
        .await
        .expect("create m_day2")
        .into_promise();
    fx.store
        .settle_promise(
            SignedRequest::sign(
                &fx.requester,
                SettlePromiseRequest {
                    promise_id: p_day2.id,
                    version: "1.0.0".to_owned(),
                    status: PromiseStatus::RejectedFailed,
                    result: Some(PromisePayload::text("day2")),
                },
            )
            .expect("sign settle day2"),
        )
        .await
        .expect("fail m_day2");

    let day1_metrics = fx
        .store
        .get_operational_metrics(OperationalMetricsQuery {
            time_filter: MetricsTimeFilter::Date(day1),
            action_name: None,
            root_scope: None,
            ancestry_group_id: None,
        })
        .await
        .expect("day1 metrics");
    assert_eq!(
        day1_metrics,
        OperationalMetrics {
            pending: 2,
            awaiting_trigger: 0,
            locked: 2,
            resolved: 1,
            rejected_failed: 2,
            rejected_timeout: 0,
            rejected_cancelled: 1,
            active_quarantines: 1,
            total_dead_letters: 2,
            by_action: vec![
                ActionFailureCount {
                    action_name: "charge".to_owned(),
                    failed: 1,
                    timeout: 0,
                    cancelled: 0,
                },
                ActionFailureCount {
                    action_name: "email".to_owned(),
                    failed: 1,
                    timeout: 0,
                    cancelled: 0,
                },
                ActionFailureCount {
                    action_name: "notify".to_owned(),
                    failed: 0,
                    timeout: 0,
                    cancelled: 1,
                },
            ],
        }
    );

    let day2_metrics = fx
        .store
        .get_operational_metrics(OperationalMetricsQuery {
            time_filter: MetricsTimeFilter::Date(day2),
            action_name: None,
            root_scope: None,
            ancestry_group_id: None,
        })
        .await
        .expect("day2 metrics");
    assert_eq!(day2_metrics.rejected_failed, 1);
    assert_eq!(day2_metrics.active_quarantines, 1);

    // Invalid DateRange returns InvalidQuery.
    assert!(matches!(
        fx.store
            .get_operational_metrics(OperationalMetricsQuery {
                time_filter: MetricsTimeFilter::DateRange {
                    start_ms: 2_000,
                    end_ms: 1_000,
                },
                ..OperationalMetricsQuery::default()
            })
            .await,
        Err(PromiseStoreError::InvalidQuery { .. })
    ));

    // Dead-letter pagination with max_list_limit = 2 over all 3 failed promises (DESC).
    let page1 = fx
        .store
        .list_dead_letters(DeadLetterQuery {
            limit: 10,
            ..DeadLetterQuery::default()
        })
        .await
        .expect("dead letters page1");
    assert_eq!(page1.items.len(), 2);
    assert_eq!(page1.items[0].id, p_day2.id);
    assert_eq!(page1.items[1].id, p_fail2.id);
    let cursor1 = page1.next_cursor.expect("page1 next_cursor");
    assert!(!cursor1.contains(':'));

    let page2 = fx
        .store
        .list_dead_letters(DeadLetterQuery {
            limit: 10,
            cursor: Some(cursor1),
            ..DeadLetterQuery::default()
        })
        .await
        .expect("dead letters page2");
    assert_eq!(page2.items.len(), 1);
    assert_eq!(page2.items[0].id, p_fail1.id);
    assert_eq!(page2.next_cursor, None);

    // Malformed cursor returns InvalidQuery.
    assert!(matches!(
        fx.store
            .list_dead_letters(DeadLetterQuery {
                cursor: Some("bad-cursor".to_owned()),
                ..DeadLetterQuery::default()
            })
            .await,
        Err(PromiseStoreError::InvalidQuery { .. })
    ));

    fx.cleanup().await;
}

#[allow(clippy::too_many_lines)]
async fn spec_audit_streaming_and_pruning<D: PromiseStoreDriver>() {
    let config = PromiseConfig::default()
        .with_max_list_limit(2)
        .with_max_audit_page_size(2)
        .with_audit_delete_batch_size(2);
    let Some(fx) = setup_driver_with_config::<D>(true, config).await else {
        return;
    };

    let day1 = CalendarDate::parse("2026-06-15").expect("day1");
    let (day1_start, day1_end) = day1.utc_day_bounds_ms().expect("day1 bounds");
    let now = fx.now_ms();
    if day1_start + 1_000 > now {
        fx.advance_ms((day1_start + 1_000) - now);
    }

    // Create and lock root task "orders" so children share root_scope = "orders".
    let orders_root_id = fx
        .store
        .create_task(sign_root_task(
            &fx.requester,
            "orders",
            b"root",
            Some(fx.now_ms() + 86_400_000),
        ))
        .await
        .expect("create orders root task")
        .id();
    let orders_root_locked = fx
        .store
        .lock_task(sign_lock(&fx.requester, orders_root_id, 3_600_000))
        .await
        .expect("lock orders root task");
    let orders_root_fence = orders_root_locked.task.as_ref().expect("root task").fence;

    let create_and_maybe_settle =
        |unique_name: &str,
         action_name: &str,
         ancestry_group_id: Option<&str>,
         settle_as: Option<PromiseStatus>| {
            let (root_scope, parent, parent_fence, detached) =
                if let Some((scope, _)) = unique_name.split_once('.') {
                    (
                        scope.to_owned(),
                        Some(orders_root_id),
                        Some(orders_root_fence),
                        true,
                    )
                } else {
                    (unique_name.to_owned(), None, None, false)
                };
            let req = SignedRequest::sign(
                &fx.requester,
                CreatePromiseRequest {
                    unique_name: unique_name.to_owned(),
                    root_scope,
                    parent,
                    parent_fence,
                    detached,
                    action_name: action_name.to_owned(),
                    version: Some(String::from("1.0.0")),
                    data: PromisePayload::text(unique_name),
                    metadata: BTreeMap::new(),
                    start_at: None,
                    deadline: Some(fx.now_ms() + 60_000),
                    document: PromiseDocument::None,
                    quarantine_policy: None,
                    ancestry_group_id: ancestry_group_id.map(str::to_owned),
                    awaiting_trigger: false,
                    scope: None,
                },
            )
            .expect("sign create");
            let settle_signer = fx.requester.clone();
            let store = Arc::clone(&fx.store);
            async move {
                let id = store
                    .create_promise(req)
                    .await
                    .expect("create promise")
                    .id();
                if let Some(status) = settle_as {
                    let settle_req = SignedRequest::sign(
                        &settle_signer,
                        SettlePromiseRequest {
                            promise_id: id,
                            version: String::from("1.0.0"),
                            status,
                            result: Some(PromisePayload::text("done")),
                        },
                    )
                    .expect("sign settle");
                    store
                        .settle_promise(settle_req)
                        .await
                        .expect("settle promise");
                }
                id
            }
        };

    // 1. Paginated promise listing with date, status, action_name, root_scope, ancestry_group_id.
    create_and_maybe_settle(
        "orders.1",
        "charge",
        Some("grp-alpha"),
        Some(PromiseStatus::Resolved),
    )
    .await;
    fx.advance_ms(1_000);
    create_and_maybe_settle(
        "orders.2",
        "charge",
        Some("grp-alpha"),
        Some(PromiseStatus::Resolved),
    )
    .await;
    fx.advance_ms(1_000);
    create_and_maybe_settle("orders.3", "charge", Some("grp-alpha"), None).await;
    fx.advance_ms(1_000);
    create_and_maybe_settle(
        "billing",
        "invoice",
        Some("grp-beta"),
        Some(PromiseStatus::Resolved),
    )
    .await;
    fx.advance_ms(1_000);
    create_and_maybe_settle(
        "orders.4",
        "charge",
        Some("grp-alpha"),
        Some(PromiseStatus::Resolved),
    )
    .await;

    // Move to day 2 and create another matching promise outside day1.
    let now2 = fx.now_ms();
    fx.advance_ms((day1_end + 5_000).saturating_sub(now2));
    create_and_maybe_settle(
        "orders-day2",
        "charge",
        Some("grp-alpha"),
        Some(PromiseStatus::Resolved),
    )
    .await;

    let filter = PromiseStreamFilter::default()
        .with_time_filter(MetricsTimeFilter::Date(day1))
        .with_status(PromiseStatus::Resolved)
        .with_action_name("charge")
        .with_root_scope("ORDERS")
        .with_ancestry_group_id("grp-alpha")
        .with_page_size(10);
    let mut streamed_names = Vec::new();
    let mut cursor = None;
    loop {
        let page = fx
            .store
            .list_promises_page(filter.clone(), cursor)
            .await
            .expect("list promises page");
        assert!(
            page.items.len() <= 2,
            "page size must be clamped to max_list_limit (2)"
        );
        streamed_names.extend(page.items.into_iter().map(|p| p.unique_name));
        cursor = page.next_cursor;
        if cursor.is_none() {
            break;
        }
    }
    assert_eq!(streamed_names, vec!["orders.1", "orders.2", "orders.4"]);

    // Malformed cursor returns InvalidQuery.
    assert!(matches!(
        fx.store
            .list_promises_page(
                PromiseStreamFilter::default(),
                Some(String::from("malformed-cursor")),
            )
            .await,
        Err(PromiseStoreError::InvalidQuery { .. })
    ));

    // 2. Filtered audit streaming by ancestry_group_id + event_type.
    let mut grp_beta_settled = Vec::new();
    let mut after_seq = None;
    loop {
        let page = fx
            .store
            .list_audit_page(
                AuditStreamFilter::default()
                    .with_ancestry_group_id("grp-beta")
                    .with_event_type(AuditEventType::Settled)
                    .with_page_size(1),
                after_seq,
            )
            .await
            .expect("list audit page");
        assert!(page.events.len() <= 1);
        grp_beta_settled.extend(page.events);
        after_seq = page.next_after_seq;
        if after_seq.is_none() {
            break;
        }
    }
    assert_eq!(grp_beta_settled.len(), 1);
    assert_eq!(grp_beta_settled[0].root_scope, "billing");

    // 3. Audit pruning: empty ByIds, chunked ByIds (> batch_size=2), Matching(ancestry_group_id), and All.
    assert_eq!(
        fx.store
            .delete_audit_logs(AuditDeleteFilter::ByIds(Vec::new()))
            .await
            .expect("empty ByIds"),
        0
    );

    let mut all_events = Vec::new();
    let mut after = None;
    loop {
        let page = fx
            .store
            .list_audit_page(AuditStreamFilter::default(), after)
            .await
            .expect("list all audit events");
        all_events.extend(page.events);
        after = page.next_after_seq;
        if after.is_none() {
            break;
        }
    }
    // 2 events for orders root (Created, Locked) + 11 events for the 6 promises = 13 events.
    let total_initial = all_events.len();
    assert_eq!(total_initial, 13);
    let max_seq_before_delete = all_events.iter().map(|e| e.seq).max().unwrap_or(0);
    assert_eq!(max_seq_before_delete, 13);

    // Chunked ByIds deletes 3 rows across two batches (batch_size = 2) inside one transaction.
    let first_three_ids: Vec<_> = all_events.iter().take(3).map(|e| e.event_id).collect();
    assert_eq!(
        fx.store
            .delete_audit_logs(AuditDeleteFilter::ByIds(first_three_ids))
            .await
            .expect("chunked ByIds delete"),
        3
    );

    // Matching(ancestry_group_id = "grp-beta") uses portable subquery and deletes 2 billing events.
    assert_eq!(
        fx.store
            .delete_audit_logs(AuditDeleteFilter::Matching(
                AuditStreamFilter::default().with_ancestry_group_id("grp-beta"),
            ))
            .await
            .expect("matching ancestry delete"),
        2
    );

    // Delete all remaining audit rows.
    assert_eq!(
        fx.store
            .delete_audit_logs(AuditDeleteFilter::All)
            .await
            .expect("delete all audit logs"),
        8
    );
    let after_clear = fx
        .store
        .list_audit_page(AuditStreamFilter::default(), None)
        .await
        .expect("list audit after clear");
    assert_eq!(after_clear.events.len(), 0);

    // 4. Creating a new promise after AuditDeleteFilter::All allocates strictly higher seq.
    create_and_maybe_settle("orders-99", "charge", None, None).await;
    let newest = fx
        .store
        .list_audit_page(AuditStreamFilter::default(), None)
        .await
        .expect("list audit after recreate");
    assert_eq!(newest.events.len(), 1);
    assert!(
        newest.events[0].seq > max_seq_before_delete,
        "expected new seq {} > previous max {}",
        newest.events[0].seq,
        max_seq_before_delete
    );

    fx.cleanup().await;
}

#[allow(clippy::too_many_lines)]
async fn spec_quarantine_cursor_pagination<D: PromiseStoreDriver>() {
    let config = PromiseConfig::default().with_max_quarantine_page_size(2);
    let Some(fx) = setup_driver_with_config::<D>(true, config).await else {
        return;
    };

    let q_policy = QuarantinePolicy {
        failure_threshold: 1,
        probe_every_n: 5,
        recovery_successes: 1,
        window_ms: None,
    };

    let mut scope_roots = BTreeMap::new();
    for scope in ["qc_scope_a", "qc_scope_b"] {
        let root = fx
            .store
            .create_task(
                SignedRequest::sign(
                    &fx.requester,
                    CreateTaskRequest {
                        unique_name: scope.to_owned(),
                        root_scope: scope.to_owned(),
                        parent: None,
                        parent_fence: None,
                        detached: false,
                        action_name: "root".to_owned(),
                        version: "1.0.0".to_owned(),
                        data: PromisePayload::text("root"),
                        metadata: BTreeMap::new(),
                        start_at: None,
                        deadline: Some(fx.now_ms() + 60_000),
                        document: PromiseDocument::None,
                        retry_policy: None,
                        quarantine_policy: None,
                        ancestry_group_id: None,
                        awaiting_trigger: false,
                        scope: None,
                    },
                )
                .expect("sign root"),
            )
            .await
            .expect("create root")
            .into_promise();
        let locked = fx
            .store
            .lock_task(sign_lock(&fx.worker_a, root.id, 60_000))
            .await
            .expect("lock root");
        scope_roots.insert(
            scope.to_owned(),
            (locked.id, locked.task.as_ref().expect("task").fence),
        );
    }

    let entries = [
        ("alpha", "1.0.0", "qc_scope_a"),
        ("alpha", "1.0.0", "qc_scope_b"),
        ("alpha", "2.0.0", "qc_scope_a"),
        ("beta", "1.0.0", "qc_scope_a"),
        ("delta", "1.0.0", "qc_scope_a"),
        ("gamma", "1.0.0", "qc_scope_a"),
    ];
    for (idx, (action_name, version, scope)) in entries.into_iter().enumerate() {
        let (root_id, root_fence) = scope_roots[scope];
        let child = fx
            .store
            .create_task(
                SignedRequest::sign(
                    &fx.worker_a,
                    CreateTaskRequest {
                        unique_name: format!("{scope}.qc_{idx}"),
                        root_scope: scope.to_owned(),
                        parent: Some(root_id),
                        parent_fence: Some(root_fence),
                        detached: true,
                        action_name: action_name.to_owned(),
                        version: version.to_owned(),
                        data: PromisePayload::text("fail"),
                        metadata: BTreeMap::new(),
                        start_at: None,
                        deadline: Some(fx.now_ms() + 60_000),
                        document: PromiseDocument::None,
                        retry_policy: None,
                        quarantine_policy: Some(q_policy),
                        ancestry_group_id: None,
                        awaiting_trigger: false,
                        scope: None,
                    },
                )
                .expect("sign child"),
            )
            .await
            .expect("create child")
            .into_promise();
        let locked = fx
            .store
            .lock_task(sign_lock(&fx.worker_b, child.id, 10_000))
            .await
            .expect("lock child");
        fx.store
            .settle_task(
                SignedRequest::sign(
                    &fx.worker_b,
                    SettleTaskRequest {
                        promise_id: child.id,
                        fence: locked.task.as_ref().expect("task").fence,
                        version: version.to_owned(),
                        status: TaskStatus::Failed,
                        result: Some(PromisePayload::text("boom")),
                        retryable: false,
                    },
                )
                .expect("sign settle"),
            )
            .await
            .expect("settle child");
    }

    // Clear "delta" so only 5 entries remain Quarantined.
    let _ = fx
        .store
        .clear_quarantine(
            SignedRequest::sign(
                &fx.requester,
                ClearQuarantineRequest {
                    action_name: "delta".to_owned(),
                    version: "1.0.0".to_owned(),
                    scope_key: "qc_scope_a".to_owned(),
                },
            )
            .expect("sign clear"),
        )
        .await
        .expect("clear delta");

    let mut collected = Vec::new();
    let mut cursor = None;
    let mut page_count = 0usize;
    loop {
        let mut query = QuarantineListQuery::default()
            .with_status(QuarantineStatus::Quarantined)
            .with_limit(10);
        if let Some(c) = cursor {
            query = query.with_cursor(c);
        }
        let page = fx
            .store
            .list_quarantines(query)
            .await
            .expect("list_quarantines page");
        assert!(
            page.records.len() <= 2,
            "must clamp to max_quarantine_page_size"
        );
        page_count += 1;
        collected.extend(
            page.records
                .into_iter()
                .map(|r| (r.action_name, r.version, r.scope_key)),
        );
        cursor = page.next_cursor;
        if cursor.is_none() {
            break;
        }
    }
    assert_eq!(page_count, 3);
    assert_eq!(
        collected,
        vec![
            (
                "alpha".to_owned(),
                "1.0.0".to_owned(),
                "qc_scope_a".to_owned()
            ),
            (
                "alpha".to_owned(),
                "1.0.0".to_owned(),
                "qc_scope_b".to_owned()
            ),
            (
                "alpha".to_owned(),
                "2.0.0".to_owned(),
                "qc_scope_a".to_owned()
            ),
            (
                "beta".to_owned(),
                "1.0.0".to_owned(),
                "qc_scope_a".to_owned()
            ),
            (
                "gamma".to_owned(),
                "1.0.0".to_owned(),
                "qc_scope_a".to_owned()
            ),
        ]
    );

    // Invalid cursor must return InvalidQuery even when limit is 0.
    assert!(matches!(
        fx.store
            .list_quarantines(
                QuarantineListQuery::default()
                    .with_limit(0)
                    .with_cursor("invalid-cursor"),
            )
            .await,
        Err(PromiseStoreError::InvalidQuery { .. })
    ));

    fx.cleanup().await;
}

// =========================================================================
// Driver 1: Turso (in-memory SQLite)
// =========================================================================

#[cfg(all(not(target_arch = "wasm32"), feature = "turso"))]
struct TursoPromiseDriver;

#[cfg(all(not(target_arch = "wasm32"), feature = "turso"))]
impl PromiseStoreDriver for TursoPromiseDriver {
    type Query = foundation_db::TursoStorage;
    type Store = foundation_db::SqlitePromiseStore<foundation_db::TursoStorage>;
    type Guard = ();

    fn name() -> &'static str {
        "turso"
    }

    fn open_unmigrated(
        ctx: Ctx,
        verifier: Arc<dyn SignatureVerifier>,
        config: PromiseConfig,
    ) -> OpenFuture<Self::Store, Self::Guard> {
        Box::pin(async move {
            let query_store = Arc::new(
                foundation_db::TursoStorage::new(":memory:", ctx.fork())
                    .await
                    .expect("open in-memory TursoStorage"),
            );
            let store = foundation_db::stores::durable_promises::new_turso_promise_store(
                query_store,
                ctx,
                verifier,
                config,
            )
            .expect("build TursoPromiseStore");
            Some((store, ()))
        })
    }

    fn migrate(store: &Self::Store) -> BoxFuture<'_, StorageResult<RunSummary>> {
        Box::pin(store.migrate())
    }

    fn query_store(store: &Self::Store) -> &Arc<Self::Query> {
        store.query_store()
    }

    fn clone_with_name_limits(
        store: &Self::Store,
        name_limits: NameLimits,
    ) -> Result<Self::Store, PromiseStoreError> {
        store.clone_with_name_limits(name_limits)
    }
}

#[cfg(all(not(target_arch = "wasm32"), feature = "turso"))]
define_driver_suite!(turso_driver_tests, TursoPromiseDriver);

// =========================================================================
// Driver 2: Rusqlite (in-memory SQLite)
// =========================================================================

#[cfg(all(not(target_arch = "wasm32"), feature = "rusqlite"))]
struct RusqlitePromiseDriver;

#[cfg(all(not(target_arch = "wasm32"), feature = "rusqlite"))]
impl PromiseStoreDriver for RusqlitePromiseDriver {
    type Query = foundation_db::RusqliteStore;
    type Store = foundation_db::SqlitePromiseStore<foundation_db::RusqliteStore>;
    type Guard = ();

    fn name() -> &'static str {
        "rusqlite"
    }

    fn open_unmigrated(
        ctx: Ctx,
        verifier: Arc<dyn SignatureVerifier>,
        config: PromiseConfig,
    ) -> OpenFuture<Self::Store, Self::Guard> {
        Box::pin(async move {
            let query_store = Arc::new(
                foundation_db::RusqliteStore::open(
                    foundation_db::RusqliteConfig::memory(),
                    ctx.fork(),
                )
                .await
                .expect("open in-memory RusqliteStore"),
            );
            let store = foundation_db::stores::durable_promises::new_rusqlite_promise_store(
                query_store,
                ctx,
                verifier,
                config,
            )
            .expect("build RusqlitePromiseStore");
            Some((store, ()))
        })
    }

    fn migrate(store: &Self::Store) -> BoxFuture<'_, StorageResult<RunSummary>> {
        Box::pin(store.migrate())
    }

    fn query_store(store: &Self::Store) -> &Arc<Self::Query> {
        store.query_store()
    }

    fn clone_with_name_limits(
        store: &Self::Store,
        name_limits: NameLimits,
    ) -> Result<Self::Store, PromiseStoreError> {
        store.clone_with_name_limits(name_limits)
    }
}

#[cfg(all(not(target_arch = "wasm32"), feature = "rusqlite"))]
define_driver_suite!(rusqlite_driver_tests, RusqlitePromiseDriver);

// =========================================================================
// Driver 3: Libsql (local SQLite temp file)
// =========================================================================

#[cfg(all(not(target_arch = "wasm32"), feature = "libsql-local"))]
struct LibsqlPromiseDriver;

#[cfg(all(not(target_arch = "wasm32"), feature = "libsql-local"))]
impl PromiseStoreDriver for LibsqlPromiseDriver {
    type Query = foundation_db::LibsqlStore;
    type Store = foundation_db::SqlitePromiseStore<foundation_db::LibsqlStore>;
    type Guard = tempfile::TempDir;

    fn name() -> &'static str {
        "libsql"
    }

    fn open_unmigrated(
        ctx: Ctx,
        verifier: Arc<dyn SignatureVerifier>,
        config: PromiseConfig,
    ) -> OpenFuture<Self::Store, Self::Guard> {
        Box::pin(async move {
            let temp_dir = tempfile::TempDir::new().expect("create temp dir for LibsqlStore");
            let db_path = temp_dir.path().join("promises.db");
            let url = db_path.to_str().expect("UTF-8 temp path");
            let query_store = Arc::new(
                foundation_db::LibsqlStore::new_kv(url, None, ctx.fork())
                    .await
                    .expect("open local LibsqlStore"),
            );
            let store = foundation_db::stores::durable_promises::new_libsql_promise_store(
                query_store,
                ctx,
                verifier,
                config,
            )
            .expect("build LibsqlPromiseStore");
            Some((store, temp_dir))
        })
    }

    fn migrate(store: &Self::Store) -> BoxFuture<'_, StorageResult<RunSummary>> {
        Box::pin(store.migrate())
    }

    fn query_store(store: &Self::Store) -> &Arc<Self::Query> {
        store.query_store()
    }

    fn clone_with_name_limits(
        store: &Self::Store,
        name_limits: NameLimits,
    ) -> Result<Self::Store, PromiseStoreError> {
        store.clone_with_name_limits(name_limits)
    }
}

#[cfg(all(not(target_arch = "wasm32"), feature = "libsql-local"))]
define_driver_suite!(libsql_driver_tests, LibsqlPromiseDriver);

// =========================================================================
// Driver 4: PostgreSQL (live database via POSTGRES_TEST_URL)
// =========================================================================

#[cfg(all(not(target_arch = "wasm32"), feature = "postgres"))]
static PG_SCHEMA_SEQ: AtomicUsize = AtomicUsize::new(0);

#[cfg(all(not(target_arch = "wasm32"), feature = "postgres"))]
struct PostgresPromiseDriver;

#[cfg(all(not(target_arch = "wasm32"), feature = "postgres"))]
impl PromiseStoreDriver for PostgresPromiseDriver {
    type Query = foundation_db::PostgresStore;
    type Store = foundation_db::PostgresPromiseStore<foundation_db::PostgresStore>;
    type Guard = String;

    fn name() -> &'static str {
        "postgres"
    }

    fn open_unmigrated(
        ctx: Ctx,
        verifier: Arc<dyn SignatureVerifier>,
        config: PromiseConfig,
    ) -> OpenFuture<Self::Store, Self::Guard> {
        Box::pin(async move {
            let Ok(url) = std::env::var("POSTGRES_TEST_URL") else {
                return None;
            };
            let seq = PG_SCHEMA_SEQ.fetch_add(1, Ordering::SeqCst);
            let schema = format!("promise_spec_{}_{}", std::process::id(), seq);
            let query_store = Arc::new(
                foundation_db::PostgresStore::connect(&url)
                    .expect("connect to live PostgreSQL via POSTGRES_TEST_URL"),
            );
            query_store
                .execute_batch(&format!(
                    "CREATE SCHEMA {schema}; SET search_path TO {schema};"
                ))
                .await
                .expect("create isolated PostgreSQL test schema");
            let store = foundation_db::stores::durable_promises::new_postgres_promise_store(
                query_store,
                ctx,
                verifier,
                config,
            )
            .expect("build PostgresPromiseStore");
            Some((store, schema))
        })
    }

    fn migrate(store: &Self::Store) -> BoxFuture<'_, StorageResult<RunSummary>> {
        Box::pin(store.migrate())
    }

    fn query_store(store: &Self::Store) -> &Arc<Self::Query> {
        store.query_store()
    }

    fn clone_with_name_limits(
        store: &Self::Store,
        name_limits: NameLimits,
    ) -> Result<Self::Store, PromiseStoreError> {
        store.clone_with_name_limits(name_limits)
    }

    fn cleanup(query_store: &Arc<Self::Query>, schema: Self::Guard) -> BoxFuture<'static, ()> {
        let query_store = Arc::clone(query_store);
        Box::pin(async move {
            let _ = query_store
                .execute_batch(&format!("DROP SCHEMA IF EXISTS {schema} CASCADE;"))
                .await;
        })
    }
}

#[cfg(all(not(target_arch = "wasm32"), feature = "postgres"))]
define_driver_suite!(postgres_driver_tests, PostgresPromiseDriver);
