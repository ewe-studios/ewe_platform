//! Executable specification for Story 6 Feature 01: Append-only audit log and chronological history queries.
//!
//! Structure:
//! - [`PromiseAuditProtocol`] defines the typed domain boundary with no business assertions.
//! - [`MemoryAuditDriver`] adapts [`MemoryPromiseStore`] and [`DurableTaskClient`] via [`PromiseFixture`].
//! - [`PromiseAuditDsl`] owns aliases, role defaults, step ordering, and all assertions.
//! - [`PromiseAuditSpec`] runs all 10 feature scenarios matching `01-audit-log-and-history.md`.

use super::valtron;
use crate::infra::fixtures::promise_fixture::PromiseFixture;
use crate::infra::helpers::promise_signer::TestActorSigner;
use core::future::Future;
use core::ops::{Deref, DerefMut};
use core::pin::Pin;
use ewe_specs::{scenario, specification, AliasGenerator, AsyncFixture, CachedAlias};
use foundation_compact::crypto::{ActorPublicKey, ActorSigner, Blake3Hasher};
use foundation_compact::rng::SysRng;
use foundation_core::durable::promises::shared::{
    AuditEventPage, AuditEventQuery, AuditEventType, CancelPromiseRequest, CanonicalSigningPayload,
    ClientConfig, CreateOutcome, CreatePromiseRequest, CreateTaskRequest, DocumentMetadata,
    DurableTaskClient, LocalStoreTransport, LockTaskRequest, MemoryPromiseStore, Promise,
    PromiseAuditEvent, PromiseConfig, PromiseDocument, PromiseId, PromisePayload, PromiseStatus,
    PromiseStore, PromiseStoreError, ReleaseLockRequest, RenewLeaseRequest, SettlePromiseRequest,
    SettleTaskRequest, SignedRequest, TaskStatus, UpdateDocumentRequest,
};
use serde_json::json;
use std::collections::BTreeMap;
use std::sync::Arc;

static ALIAS_GENERATOR: AliasGenerator<SysRng> = AliasGenerator::with_rng(SysRng);

const DEFAULT_LEASE_MS: i64 = 10_000;
const DEFAULT_DEADLINE_OFFSET_MS: u64 = 60_000;
const DEFAULT_ACTION: &str = "audit_action";
const DEFAULT_VERSION: &str = "1.0.0";

type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// Named actor roles available in audit log scenarios.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ActorRole {
    Requester,
    WorkerA,
    WorkerB,
}

/// Protocol boundary for audit log and history operations.
trait PromiseAuditProtocol: Send + Sync {
    fn now_ms(&self) -> u64;
    fn advance_ms(&self, delta_ms: u64);
    fn configure(&mut self, config: PromiseConfig);
    fn actor_public_key(&self, role: ActorRole) -> ActorPublicKey;

    fn create_promise(
        &self,
        actor: ActorRole,
        req: CreatePromiseRequest,
    ) -> BoxFuture<'_, Result<CreateOutcome, PromiseStoreError>>;

    fn create_task(
        &self,
        actor: ActorRole,
        req: CreateTaskRequest,
    ) -> BoxFuture<'_, Result<CreateOutcome, PromiseStoreError>>;

    fn lock_task(
        &self,
        actor: ActorRole,
        req: LockTaskRequest,
    ) -> BoxFuture<'_, Result<Promise, PromiseStoreError>>;

    fn renew_lease(
        &self,
        actor: ActorRole,
        req: RenewLeaseRequest,
    ) -> BoxFuture<'_, Result<Promise, PromiseStoreError>>;

    fn release_lock(
        &self,
        actor: ActorRole,
        req: ReleaseLockRequest,
    ) -> BoxFuture<'_, Result<Promise, PromiseStoreError>>;

    fn expire_lease(&self, id: PromiseId) -> BoxFuture<'_, Result<Promise, PromiseStoreError>>;

    fn expire_deadline(&self, id: PromiseId) -> BoxFuture<'_, Result<Promise, PromiseStoreError>>;

    fn settle_promise(
        &self,
        actor: ActorRole,
        req: SettlePromiseRequest,
    ) -> BoxFuture<'_, Result<Promise, PromiseStoreError>>;

    fn settle_task(
        &self,
        actor: ActorRole,
        req: SettleTaskRequest,
    ) -> BoxFuture<'_, Result<Promise, PromiseStoreError>>;

    fn cancel(
        &self,
        actor: ActorRole,
        req: CancelPromiseRequest,
    ) -> BoxFuture<'_, Result<Promise, PromiseStoreError>>;

    fn update_document(
        &self,
        actor: ActorRole,
        req: UpdateDocumentRequest,
    ) -> BoxFuture<'_, Result<Promise, PromiseStoreError>>;

    fn list_audit_events(
        &self,
        query: AuditEventQuery,
    ) -> BoxFuture<'_, Result<AuditEventPage, PromiseStoreError>>;

    fn client_schedule_and_list_audit_events(
        &self,
        root_id: String,
    ) -> BoxFuture<'_, Result<(PromiseId, AuditEventPage), String>>;
}

/// Protocol driver wired to [`MemoryPromiseStore`] and [`DurableTaskClient`] via [`PromiseFixture`].
struct MemoryAuditDriver {
    fixture: PromiseFixture,
    store: Arc<MemoryPromiseStore>,
}

impl Default for MemoryAuditDriver {
    fn default() -> Self {
        Self::new()
    }
}

impl MemoryAuditDriver {
    fn new() -> Self {
        Self::with_config(PromiseConfig::default())
    }

    fn with_config(config: PromiseConfig) -> Self {
        let fixture = PromiseFixture::with_config(config.clone());
        let store = Arc::new(MemoryPromiseStore::new(
            &fixture.ctx,
            fixture.verifier.clone(),
            config,
        ));
        Self { fixture, store }
    }

    fn signer(&self, role: ActorRole) -> &TestActorSigner {
        match role {
            ActorRole::Requester => &self.fixture.requester,
            ActorRole::WorkerA => &self.fixture.worker_a,
            ActorRole::WorkerB => &self.fixture.worker_b,
        }
    }

    fn sign<T: CanonicalSigningPayload>(&self, role: ActorRole, payload: T) -> SignedRequest<T> {
        SignedRequest::sign(self.signer(role), payload).expect("test signer must sign request")
    }
}

impl PromiseAuditProtocol for MemoryAuditDriver {
    fn now_ms(&self) -> u64 {
        self.fixture.now_ms()
    }

    fn advance_ms(&self, delta_ms: u64) {
        self.fixture.advance_ms(delta_ms);
    }

    fn configure(&mut self, config: PromiseConfig) {
        self.fixture = PromiseFixture::with_config(config.clone());
        self.store = Arc::new(MemoryPromiseStore::new(
            &self.fixture.ctx,
            self.fixture.verifier.clone(),
            config,
        ));
    }

    fn actor_public_key(&self, role: ActorRole) -> ActorPublicKey {
        self.signer(role).public_key().clone()
    }

    fn create_promise(
        &self,
        actor: ActorRole,
        req: CreatePromiseRequest,
    ) -> BoxFuture<'_, Result<CreateOutcome, PromiseStoreError>> {
        let signed = self.sign(actor, req);
        Box::pin(async move { self.store.create_promise(signed).await })
    }

    fn create_task(
        &self,
        actor: ActorRole,
        req: CreateTaskRequest,
    ) -> BoxFuture<'_, Result<CreateOutcome, PromiseStoreError>> {
        let signed = self.sign(actor, req);
        Box::pin(async move { self.store.create_task(signed).await })
    }

    fn lock_task(
        &self,
        actor: ActorRole,
        req: LockTaskRequest,
    ) -> BoxFuture<'_, Result<Promise, PromiseStoreError>> {
        let signed = self.sign(actor, req);
        Box::pin(async move { self.store.lock_task(signed).await })
    }

    fn renew_lease(
        &self,
        actor: ActorRole,
        req: RenewLeaseRequest,
    ) -> BoxFuture<'_, Result<Promise, PromiseStoreError>> {
        let signed = self.sign(actor, req);
        Box::pin(async move { self.store.renew_lease(signed).await })
    }

    fn release_lock(
        &self,
        actor: ActorRole,
        req: ReleaseLockRequest,
    ) -> BoxFuture<'_, Result<Promise, PromiseStoreError>> {
        let signed = self.sign(actor, req);
        Box::pin(async move { self.store.release_lock(signed).await })
    }

    fn expire_lease(&self, id: PromiseId) -> BoxFuture<'_, Result<Promise, PromiseStoreError>> {
        Box::pin(async move { self.store.expire_lease(id).await })
    }

    fn expire_deadline(&self, id: PromiseId) -> BoxFuture<'_, Result<Promise, PromiseStoreError>> {
        Box::pin(async move { self.store.expire_deadline(id).await })
    }

    fn settle_promise(
        &self,
        actor: ActorRole,
        req: SettlePromiseRequest,
    ) -> BoxFuture<'_, Result<Promise, PromiseStoreError>> {
        let signed = self.sign(actor, req);
        Box::pin(async move { self.store.settle_promise(signed).await })
    }

    fn settle_task(
        &self,
        actor: ActorRole,
        req: SettleTaskRequest,
    ) -> BoxFuture<'_, Result<Promise, PromiseStoreError>> {
        let signed = self.sign(actor, req);
        Box::pin(async move { self.store.settle_task(signed).await })
    }

    fn cancel(
        &self,
        actor: ActorRole,
        req: CancelPromiseRequest,
    ) -> BoxFuture<'_, Result<Promise, PromiseStoreError>> {
        let signed = self.sign(actor, req);
        Box::pin(async move { self.store.cancel(signed).await })
    }

    fn update_document(
        &self,
        actor: ActorRole,
        req: UpdateDocumentRequest,
    ) -> BoxFuture<'_, Result<Promise, PromiseStoreError>> {
        let signed = self.sign(actor, req);
        Box::pin(async move { self.store.update_document(signed).await })
    }

    fn list_audit_events(
        &self,
        query: AuditEventQuery,
    ) -> BoxFuture<'_, Result<AuditEventPage, PromiseStoreError>> {
        Box::pin(async move { self.store.list_audit_events(query).await })
    }

    fn client_schedule_and_list_audit_events(
        &self,
        root_id: String,
    ) -> BoxFuture<'_, Result<(PromiseId, AuditEventPage), String>> {
        let transport = Arc::new(LocalStoreTransport::new(self.store.clone()));
        let signer: Arc<dyn ActorSigner> = Arc::new(self.fixture.requester.clone());
        let client = DurableTaskClient::new(
            transport,
            signer,
            self.fixture.ctx.fork(),
            ClientConfig::default(),
        );
        Box::pin(async move {
            let handle = client
                .create_remote(DEFAULT_ACTION, DEFAULT_VERSION, PromisePayload::empty())
                .with_root_id(root_id)
                .schedule()
                .await
                .map_err(|err| format!("schedule failed: {err}"))?;
            let promise_id = handle.id();
            let page = client
                .list_audit_events(AuditEventQuery::default().for_promise(promise_id))
                .await
                .map_err(|err| format!("list_audit_events failed: {err}"))?;
            Ok((promise_id, page))
        })
    }
}

fn encode_hex32(bytes: &[u8; 32]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(64);
    for &byte in bytes {
        out.push(HEX[(byte >> 4) as usize] as char);
        out.push(HEX[(byte & 0x0f) as usize] as char);
    }
    out
}

/// Domain-Specific Language (DSL) owning aliases, fixtures, and assertions for audit scenarios.
struct PromiseAuditDsl<'a, D: PromiseAuditProtocol> {
    driver: &'a mut D,
    aliases: CachedAlias<SysRng>,
    promises: BTreeMap<String, Promise>,
    timestamps: BTreeMap<String, u64>,
    outcomes: BTreeMap<String, CreateOutcome>,
    errors: BTreeMap<String, PromiseStoreError>,
    pages: BTreeMap<String, AuditEventPage>,
    collected_pages: Vec<AuditEventPage>,
    expected_hashes: BTreeMap<String, String>,
    client_result: Option<(PromiseId, AuditEventPage)>,
}

impl<'a, D: PromiseAuditProtocol> PromiseAuditDsl<'a, D> {
    fn new(driver: &'a mut D) -> Self {
        Self {
            driver,
            aliases: CachedAlias::with_generator(ALIAS_GENERATOR.clone()),
            promises: BTreeMap::new(),
            timestamps: BTreeMap::new(),
            outcomes: BTreeMap::new(),
            errors: BTreeMap::new(),
            pages: BTreeMap::new(),
            collected_pages: Vec::new(),
            expected_hashes: BTreeMap::new(),
            client_result: None,
        }
    }

    fn root_name(&self, label: &str) -> String {
        self.aliases
            .identity(label)
            .name()
            .replace(['.', ':', ' '], "_")
    }

    fn stored(&self, label: &str) -> &Promise {
        self.promises
            .get(label)
            .unwrap_or_else(|| panic!("missing stored promise for label `{label}`"))
    }

    fn assert_event_id_deterministic(event: &PromiseAuditEvent) {
        let expected =
            PromiseAuditEvent::derive_event_id(event.promise_id, event.seq, event.event_type);
        assert_eq!(
            event.event_id, expected,
            "event_id must match deterministic derivation for seq {}",
            event.seq
        );
    }

    fn assert_strict_seq_order(events: &[PromiseAuditEvent]) {
        for pair in events.windows(2) {
            assert!(
                pair[0].seq < pair[1].seq,
                "seq must strictly increase: {} >= {}",
                pair[0].seq,
                pair[1].seq
            );
        }
    }

    // -------------------------------------------------------------------------
    // Given steps
    // -------------------------------------------------------------------------

    fn given_default_store(&mut self) {
        self.driver.configure(PromiseConfig::default());
    }

    fn given_store_with_config(&mut self, config: PromiseConfig) {
        self.driver.configure(config);
    }

    async fn given_created_task(&mut self, label: &str, deadline_offset_ms: u64) {
        let unique_name = self.root_name(label);
        let now = self.driver.now_ms();
        let req = CreateTaskRequest {
            unique_name: unique_name.clone(),
            root_scope: unique_name,
            parent: None,
            parent_fence: None,
            detached: false,
            action_name: String::from(DEFAULT_ACTION),
            version: String::from(DEFAULT_VERSION),
            data: PromisePayload::json(json!({"label": label})),
            metadata: BTreeMap::new(),
            start_at: None,
            deadline: Some(now.saturating_add(deadline_offset_ms)),
            document: PromiseDocument::None,
            retry_policy: None,
            quarantine_policy: None,
            ancestry_group_id: None,
            awaiting_trigger: false,
            scope: None,
        };
        let outcome = self
            .driver
            .create_task(ActorRole::Requester, req)
            .await
            .expect("create_task must succeed");
        assert!(outcome.is_created(), "expected Created outcome");
        self.timestamps.insert(format!("{label}:created"), now);
        self.promises
            .insert(label.to_owned(), outcome.into_promise());
    }

    async fn given_created_taskless_promise(&mut self, label: &str, deadline_offset_ms: u64) {
        let unique_name = self.root_name(label);
        let now = self.driver.now_ms();
        let req = CreatePromiseRequest {
            unique_name: unique_name.clone(),
            root_scope: unique_name,
            parent: None,
            parent_fence: None,
            detached: false,
            action_name: String::from(DEFAULT_ACTION),
            version: Some(String::from(DEFAULT_VERSION)),
            data: PromisePayload::json(json!({"label": label})),
            metadata: BTreeMap::new(),
            start_at: None,
            deadline: Some(now.saturating_add(deadline_offset_ms)),
            document: PromiseDocument::None,
            quarantine_policy: None,
            ancestry_group_id: None,
            awaiting_trigger: false,
            scope: None,
        };
        let outcome = self
            .driver
            .create_promise(ActorRole::Requester, req)
            .await
            .expect("create_promise must succeed");
        assert!(outcome.is_created(), "expected Created outcome");
        self.timestamps.insert(format!("{label}:created"), now);
        self.promises
            .insert(label.to_owned(), outcome.into_promise());
    }

    async fn given_locked_task(&mut self, label: &str, worker: ActorRole, lease_ms: i64) {
        let id = self.stored(label).id;
        let now = self.driver.now_ms();
        let locked = self
            .driver
            .lock_task(
                worker,
                LockTaskRequest {
                    promise_id: id,
                    lease_duration_ms: lease_ms,
                },
            )
            .await
            .expect("lock_task must succeed");
        self.timestamps.insert(format!("{label}:locked"), now);
        self.promises.insert(label.to_owned(), locked);
    }

    async fn given_parent_and_child_tasks_with_deadline(
        &mut self,
        root_label: &str,
        child_label: &str,
        deadline_offset_ms: u64,
    ) {
        self.given_created_task(root_label, deadline_offset_ms)
            .await;
        self.given_locked_task(root_label, ActorRole::WorkerA, DEFAULT_LEASE_MS)
            .await;

        let root = self.stored(root_label).clone();
        let root_fence = root.task.as_ref().expect("root task").fence;
        let child_name = format!("{}.step1", root.unique_name);
        let now = self.driver.now_ms();
        let child_outcome = self
            .driver
            .create_task(
                ActorRole::WorkerA,
                CreateTaskRequest {
                    unique_name: child_name,
                    root_scope: root.root_scope.clone(),
                    parent: Some(root.id),
                    parent_fence: Some(root_fence),
                    detached: false,
                    action_name: String::from("step1"),
                    version: String::from(DEFAULT_VERSION),
                    data: PromisePayload::empty(),
                    metadata: BTreeMap::new(),
                    start_at: None,
                    deadline: Some(now.saturating_add(deadline_offset_ms)),
                    document: PromiseDocument::None,
                    retry_policy: None,
                    quarantine_policy: None,
                    ancestry_group_id: None,
                    awaiting_trigger: false,
                    scope: None,
                },
            )
            .await
            .expect("child create_task must succeed");
        self.promises
            .insert(child_label.to_owned(), child_outcome.into_promise());
        self.given_locked_task(child_label, ActorRole::WorkerB, DEFAULT_LEASE_MS)
            .await;
    }

    async fn given_three_level_tree(&mut self, root_label: &str) {
        self.given_created_task(root_label, DEFAULT_DEADLINE_OFFSET_MS)
            .await;
        self.given_locked_task(root_label, ActorRole::WorkerA, DEFAULT_LEASE_MS)
            .await;

        let root = self.stored(root_label).clone();
        let root_fence = root.task.as_ref().expect("root task").fence;
        let child_name = format!("{}.charge", root.unique_name);
        let now = self.driver.now_ms();
        let child_outcome = self
            .driver
            .create_task(
                ActorRole::WorkerA,
                CreateTaskRequest {
                    unique_name: child_name,
                    root_scope: root.root_scope.clone(),
                    parent: Some(root.id),
                    parent_fence: Some(root_fence),
                    detached: false,
                    action_name: String::from("charge"),
                    version: String::from(DEFAULT_VERSION),
                    data: PromisePayload::empty(),
                    metadata: BTreeMap::new(),
                    start_at: None,
                    deadline: Some(now.saturating_add(DEFAULT_DEADLINE_OFFSET_MS)),
                    document: PromiseDocument::None,
                    retry_policy: None,
                    quarantine_policy: None,
                    ancestry_group_id: None,
                    awaiting_trigger: false,
                    scope: None,
                },
            )
            .await
            .expect("child create_task must succeed");
        self.promises
            .insert(String::from("child"), child_outcome.into_promise());
        self.given_locked_task("child", ActorRole::WorkerB, DEFAULT_LEASE_MS)
            .await;

        let child = self.stored("child").clone();
        let child_fence = child.task.as_ref().expect("child task").fence;
        let sub_name = format!("{}::receipt", child.unique_name);
        let sub_outcome = self
            .driver
            .create_task(
                ActorRole::WorkerB,
                CreateTaskRequest {
                    unique_name: sub_name,
                    root_scope: root.root_scope.clone(),
                    parent: Some(child.id),
                    parent_fence: Some(child_fence),
                    detached: false,
                    action_name: String::from("receipt"),
                    version: String::from(DEFAULT_VERSION),
                    data: PromisePayload::empty(),
                    metadata: BTreeMap::new(),
                    start_at: None,
                    deadline: Some(now.saturating_add(DEFAULT_DEADLINE_OFFSET_MS)),
                    document: PromiseDocument::None,
                    retry_policy: None,
                    quarantine_policy: None,
                    ancestry_group_id: None,
                    awaiting_trigger: false,
                    scope: None,
                },
            )
            .await
            .expect("sub-child create_task must succeed");
        self.promises
            .insert(String::from("sub_child"), sub_outcome.into_promise());
    }

    async fn given_promise_with_four_lifecycle_events(&mut self, label: &str) {
        self.given_created_task(label, DEFAULT_DEADLINE_OFFSET_MS)
            .await;
        self.given_locked_task(label, ActorRole::WorkerA, DEFAULT_LEASE_MS)
            .await;
        let p = self.stored(label).clone();
        let fence1 = p.task.as_ref().expect("task").fence;
        let released = self
            .driver
            .release_lock(
                ActorRole::WorkerA,
                ReleaseLockRequest {
                    promise_id: p.id,
                    fence: fence1,
                },
            )
            .await
            .expect("release_lock must succeed");
        self.promises.insert(label.to_owned(), released);
        self.given_locked_task(label, ActorRole::WorkerB, DEFAULT_LEASE_MS)
            .await;
    }

    // -------------------------------------------------------------------------
    // When steps
    // -------------------------------------------------------------------------

    async fn when_task_completes_full_lifecycle(&mut self, label: &str) {
        self.given_created_task(label, DEFAULT_DEADLINE_OFFSET_MS)
            .await;

        self.driver.advance_ms(1_000);
        let t_lock1 = self.driver.now_ms();
        let p = self.stored(label).clone();
        let locked1 = self
            .driver
            .lock_task(
                ActorRole::WorkerA,
                LockTaskRequest {
                    promise_id: p.id,
                    lease_duration_ms: DEFAULT_LEASE_MS,
                },
            )
            .await
            .expect("first lock_task must succeed");
        self.timestamps.insert(format!("{label}:lock1"), t_lock1);
        let fence1 = locked1.task.as_ref().expect("task").fence;

        self.driver.advance_ms(1_000);
        let t_unlock = self.driver.now_ms();
        let _unlocked = self
            .driver
            .release_lock(
                ActorRole::WorkerA,
                ReleaseLockRequest {
                    promise_id: p.id,
                    fence: fence1,
                },
            )
            .await
            .expect("release_lock must succeed");
        self.timestamps.insert(format!("{label}:unlock"), t_unlock);

        self.driver.advance_ms(1_000);
        let t_lock2 = self.driver.now_ms();
        let locked2 = self
            .driver
            .lock_task(
                ActorRole::WorkerB,
                LockTaskRequest {
                    promise_id: p.id,
                    lease_duration_ms: DEFAULT_LEASE_MS,
                },
            )
            .await
            .expect("second lock_task must succeed");
        self.timestamps.insert(format!("{label}:lock2"), t_lock2);
        let fence2 = locked2.task.as_ref().expect("task").fence;

        self.driver.advance_ms(1_000);
        let t_settle = self.driver.now_ms();
        let settled = self
            .driver
            .settle_task(
                ActorRole::WorkerB,
                SettleTaskRequest {
                    promise_id: p.id,
                    fence: fence2,
                    version: String::from(DEFAULT_VERSION),
                    status: TaskStatus::Fulfilled,
                    result: Some(PromisePayload::json(json!({"ok": true}))),
                    retryable: false,
                },
            )
            .await
            .expect("settle_task must succeed");
        self.timestamps.insert(format!("{label}:settle"), t_settle);
        self.promises.insert(label.to_owned(), settled);
    }

    async fn when_replay_and_rejected_mutations_run(&mut self, label: &str) {
        let existing = self.stored(label).clone();

        // 1. Idempotent replay with matching parameters.
        let replay = self
            .driver
            .create_task(
                ActorRole::Requester,
                CreateTaskRequest {
                    unique_name: existing.unique_name.clone(),
                    root_scope: existing.root_scope.clone(),
                    parent: None,
                    parent_fence: None,
                    detached: false,
                    action_name: existing.action_name.clone(),
                    version: existing.version.clone(),
                    data: existing.data.clone(),
                    metadata: existing.metadata.clone(),
                    start_at: None,
                    deadline: Some(existing.deadline),
                    document: PromiseDocument::None,
                    retry_policy: None,
                    quarantine_policy: None,
                    ancestry_group_id: None,
                    awaiting_trigger: false,
                    scope: None,
                },
            )
            .await
            .expect("idempotent replay must succeed");
        self.outcomes.insert(String::from("replay"), replay);

        // 2. Stale fence / wrong worker settle_task rejection.
        let stale_err = self
            .driver
            .settle_task(
                ActorRole::WorkerB,
                SettleTaskRequest {
                    promise_id: existing.id,
                    fence: 99,
                    version: existing.version.clone(),
                    status: TaskStatus::Fulfilled,
                    result: None,
                    retryable: false,
                },
            )
            .await
            .expect_err("unauthorized settle_task must fail");
        self.errors.insert(String::from("stale_settle"), stale_err);

        // 3. Parameter conflict create_task rejection.
        let conflict_err = self
            .driver
            .create_task(
                ActorRole::Requester,
                CreateTaskRequest {
                    unique_name: existing.unique_name.clone(),
                    root_scope: existing.root_scope.clone(),
                    parent: None,
                    parent_fence: None,
                    detached: false,
                    action_name: String::from("different_action"),
                    version: existing.version.clone(),
                    data: existing.data.clone(),
                    metadata: existing.metadata.clone(),
                    start_at: None,
                    deadline: Some(existing.deadline),
                    document: PromiseDocument::None,
                    retry_policy: None,
                    quarantine_policy: None,
                    ancestry_group_id: None,
                    awaiting_trigger: false,
                    scope: None,
                },
            )
            .await
            .expect_err("conflicting create_task must fail");
        self.errors
            .insert(String::from("conflict_create"), conflict_err);
    }

    async fn when_requester_cancels(&mut self, label: &str) {
        let p = self.stored(label).clone();
        let now = self.driver.now_ms();
        let cancelled = self
            .driver
            .cancel(
                ActorRole::Requester,
                CancelPromiseRequest {
                    promise_id: p.id,
                    fence: None,
                    result: None,
                },
            )
            .await
            .expect("cancel must succeed");
        self.timestamps.insert(format!("{label}:cancelled"), now);
        self.promises.insert(label.to_owned(), cancelled);
    }

    async fn when_worker_renews_lease(&mut self, label: &str, lease_ms: i64) {
        self.driver.advance_ms(1_000);
        let p = self.stored(label).clone();
        let fence = p.task.as_ref().expect("task").fence;
        let now = self.driver.now_ms();
        let renewed = self
            .driver
            .renew_lease(
                ActorRole::WorkerA,
                RenewLeaseRequest {
                    promise_id: p.id,
                    fence,
                    lease_duration_ms: lease_ms,
                },
            )
            .await
            .expect("renew_lease must succeed");
        self.timestamps.insert(format!("{label}:renewed"), now);
        self.promises.insert(label.to_owned(), renewed);
    }

    async fn when_lease_and_deadline_expire_including_lazy_paths(
        &mut self,
        task_label: &str,
        lazy_promise_label: &str,
    ) {
        let task_promise = self.stored(task_label).clone();
        // Advance past first 10s lease and run explicit expire_lease.
        self.driver.advance_ms(10_000);
        let expired_lease = self
            .driver
            .expire_lease(task_promise.id)
            .await
            .expect("expire_lease must succeed");
        self.promises.insert(task_label.to_owned(), expired_lease);

        // Re-lock with 5s lease, advance 5s, and trigger lazy LeaseExpired via renew_lease.
        let relocked = self
            .driver
            .lock_task(
                ActorRole::WorkerB,
                LockTaskRequest {
                    promise_id: task_promise.id,
                    lease_duration_ms: 5_000,
                },
            )
            .await
            .expect("re-lock must succeed");
        let fence = relocked.task.as_ref().expect("task").fence;
        self.driver.advance_ms(5_000);
        let lazy_lease_err = self
            .driver
            .renew_lease(
                ActorRole::WorkerB,
                RenewLeaseRequest {
                    promise_id: task_promise.id,
                    fence,
                    lease_duration_ms: 5_000,
                },
            )
            .await
            .expect_err("renew_lease after lease expiry must return LeaseExpired");
        self.errors
            .insert(String::from("lazy_lease_expired"), lazy_lease_err);

        // Advance past 30s deadline and run expire_deadline twice.
        self.driver.advance_ms(15_000);
        let expired_dl = self
            .driver
            .expire_deadline(task_promise.id)
            .await
            .expect("first expire_deadline must succeed");
        self.promises.insert(task_label.to_owned(), expired_dl);

        let repeat_err = self
            .driver
            .expire_deadline(task_promise.id)
            .await
            .expect_err("repeated expire_deadline must return AlreadySettled");
        self.errors
            .insert(String::from("repeat_expire_deadline"), repeat_err);

        // Trigger lazy DeadlineExpired on the second pending promise via authorized settle_promise.
        let lazy_p = self.stored(lazy_promise_label).clone();
        let lazy_dl_err = self
            .driver
            .settle_promise(
                ActorRole::Requester,
                SettlePromiseRequest {
                    promise_id: lazy_p.id,
                    version: lazy_p.version,
                    status: PromiseStatus::Resolved,
                    result: None,
                },
            )
            .await
            .expect_err("settle_promise past deadline must return DeadlineExpired");
        self.errors
            .insert(String::from("lazy_deadline_expired"), lazy_dl_err);
    }

    async fn when_requester_attaches_inline_document(&mut self, label: &str, bytes: &[u8]) {
        let p = self.stored(label).clone();
        let digest = Blake3Hasher::hash_bytes(bytes);
        let hex_hash = encode_hex32(&digest);
        self.expected_hashes.insert(label.to_owned(), hex_hash);

        let doc = PromiseDocument::Inline {
            blob: bytes.to_vec(),
            metadata: DocumentMetadata {
                content_type: String::from("text/plain"),
                byte_length: u64::try_from(bytes.len()).expect("len fits u64"),
                content_hash: Some(digest),
                storage_uri: None,
                attributes: BTreeMap::new(),
            },
        };
        let updated = self
            .driver
            .update_document(
                ActorRole::Requester,
                UpdateDocumentRequest {
                    promise_id: p.id,
                    expected_fence: None,
                    expected_document_version: 0,
                    document: doc,
                },
            )
            .await
            .expect("update_document must succeed");
        self.promises.insert(label.to_owned(), updated);
    }

    async fn when_sub_child_expands_ancestor_deadlines(
        &mut self,
        child_label: &str,
        sub_label: &str,
        expanded_offset_ms: u64,
    ) {
        let child = self.stored(child_label).clone();
        let child_fence = child.task.as_ref().expect("child task").fence;
        let now = self.driver.now_ms();
        let new_deadline = now.saturating_add(expanded_offset_ms);
        self.timestamps
            .insert(String::from("expanded_deadline"), new_deadline);

        let sub_name = format!("{}::sub", child.unique_name);
        let outcome = self
            .driver
            .create_task(
                ActorRole::WorkerB,
                CreateTaskRequest {
                    unique_name: sub_name,
                    root_scope: child.root_scope.clone(),
                    parent: Some(child.id),
                    parent_fence: Some(child_fence),
                    detached: false,
                    action_name: String::from("sub_step"),
                    version: String::from(DEFAULT_VERSION),
                    data: PromisePayload::empty(),
                    metadata: BTreeMap::new(),
                    start_at: None,
                    deadline: Some(new_deadline),
                    document: PromiseDocument::None,
                    retry_policy: None,
                    quarantine_policy: None,
                    ancestry_group_id: None,
                    awaiting_trigger: false,
                    scope: None,
                },
            )
            .await
            .expect("sub-child create_task must succeed");
        self.promises
            .insert(sub_label.to_owned(), outcome.into_promise());
    }

    async fn when_querying_by_root_scope_promise_id_and_both(&mut self, root_label: &str) {
        let root = self.stored(root_label).clone();
        let child = self.stored("child").clone();
        let uppercase_scope = root.root_scope.to_uppercase();

        let scope_page = self
            .driver
            .list_audit_events(AuditEventQuery::default().for_root_scope(uppercase_scope.clone()))
            .await
            .expect("root_scope query must succeed");
        self.pages.insert(String::from("by_scope"), scope_page);

        let child_page = self
            .driver
            .list_audit_events(AuditEventQuery::default().for_promise(child.id))
            .await
            .expect("promise_id query must succeed");
        self.pages.insert(String::from("by_promise"), child_page);

        let combined_match = self
            .driver
            .list_audit_events(
                AuditEventQuery::default()
                    .for_root_scope(uppercase_scope)
                    .for_promise(child.id),
            )
            .await
            .expect("combined matching query must succeed");
        self.pages
            .insert(String::from("combined_match"), combined_match);

        let combined_miss = self
            .driver
            .list_audit_events(
                AuditEventQuery::default()
                    .for_root_scope("nonexistent_scope")
                    .for_promise(child.id),
            )
            .await
            .expect("combined non-matching query must succeed");
        self.pages
            .insert(String::from("combined_miss"), combined_miss);
    }

    async fn when_paginating_zero_exact_boundary_and_clamped_five(&mut self, label: &str) {
        let p = self.stored(label).clone();

        // 1. limit == Some(0) returns empty page with next_after_seq: None.
        let zero_page = self
            .driver
            .list_audit_events(AuditEventQuery::default().for_promise(p.id).with_limit(0))
            .await
            .expect("limit 0 query must succeed");
        self.pages.insert(String::from("zero_limit"), zero_page);

        // 2. Exact boundary check with 4 events and max_audit_page_size == 2.
        let exact_p1 = self
            .driver
            .list_audit_events(AuditEventQuery::default().for_promise(p.id).with_limit(2))
            .await
            .expect("exact page 1 must succeed");
        let exact_cursor = exact_p1
            .next_after_seq
            .expect("exact page 1 must have cursor");
        let exact_p2 = self
            .driver
            .list_audit_events(
                AuditEventQuery::default()
                    .for_promise(p.id)
                    .after_seq(exact_cursor)
                    .with_limit(2),
            )
            .await
            .expect("exact page 2 must succeed");
        self.pages.insert(String::from("exact_p1"), exact_p1);
        self.pages.insert(String::from("exact_p2"), exact_p2);

        // 3. Add a 5th event (Settled) and paginate with limit 10 (clamped to 2).
        let fence = p.task.as_ref().expect("task").fence;
        let _settled = self
            .driver
            .settle_task(
                ActorRole::WorkerB,
                SettleTaskRequest {
                    promise_id: p.id,
                    fence,
                    version: String::from(DEFAULT_VERSION),
                    status: TaskStatus::Fulfilled,
                    result: None,
                    retryable: false,
                },
            )
            .await
            .expect("settle_task must succeed");

        let mut cursor: Option<u64> = None;
        self.collected_pages.clear();
        loop {
            let mut q = AuditEventQuery::default().for_promise(p.id).with_limit(10);
            if let Some(after) = cursor {
                q = q.after_seq(after);
            }
            let page = self
                .driver
                .list_audit_events(q)
                .await
                .expect("clamped page query must succeed");
            cursor = page.next_after_seq;
            self.collected_pages.push(page);
            if cursor.is_none() {
                break;
            }
            assert!(
                self.collected_pages.len() <= 10,
                "pagination loop did not terminate"
            );
        }
    }

    async fn when_client_schedules_and_lists_audit_events(&mut self, label: &str) {
        let root_id = self.root_name(label);
        let result = self
            .driver
            .client_schedule_and_list_audit_events(root_id)
            .await
            .expect("client schedule and list_audit_events must succeed");
        self.client_result = Some(result);
    }

    // -------------------------------------------------------------------------
    // Then / And steps
    // -------------------------------------------------------------------------

    async fn then_full_lifecycle_events_are_ordered_and_complete(&self, label: &str) {
        let p = self.stored(label);
        let task_id = p.task.as_ref().expect("task").id;
        let page = self
            .driver
            .list_audit_events(AuditEventQuery::default().for_promise(p.id))
            .await
            .expect("list_audit_events must succeed");

        assert_eq!(page.events.len(), 5, "expected 5 lifecycle audit events");
        assert_eq!(page.next_after_seq, None);
        Self::assert_strict_seq_order(&page.events);
        for ev in &page.events {
            Self::assert_event_id_deterministic(ev);
            assert_eq!(ev.promise_id, p.id);
            assert_eq!(ev.root_scope, p.root_scope);
            assert_eq!(ev.task_id, Some(task_id));
        }

        let types: Vec<AuditEventType> = page.events.iter().map(|e| e.event_type).collect();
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

        let requester = self.driver.actor_public_key(ActorRole::Requester);
        let worker_a = self.driver.actor_public_key(ActorRole::WorkerA);
        let worker_b = self.driver.actor_public_key(ActorRole::WorkerB);

        // 0: Created
        assert_eq!(page.events[0].actor_identity, Some(requester));
        assert_eq!(page.events[0].fence, Some(0));
        assert_eq!(page.events[0].from_status, None);
        assert_eq!(page.events[0].to_status, "pending");
        assert_eq!(
            page.events[0].occurred_at,
            self.timestamps[&format!("{label}:created")]
        );
        assert_eq!(
            page.events[0].details,
            json!({"detached": false, "has_task": true})
        );

        // 1: Locked by WorkerA (fence 1)
        assert_eq!(page.events[1].actor_identity, Some(worker_a.clone()));
        assert_eq!(page.events[1].fence, Some(1));
        assert_eq!(page.events[1].from_status.as_deref(), Some("pending"));
        assert_eq!(page.events[1].to_status, "locked");
        assert_eq!(
            page.events[1].occurred_at,
            self.timestamps[&format!("{label}:lock1")]
        );

        // 2: Unlocked by WorkerA (fence 2)
        assert_eq!(page.events[2].actor_identity, Some(worker_a));
        assert_eq!(page.events[2].fence, Some(2));
        assert_eq!(page.events[2].from_status.as_deref(), Some("locked"));
        assert_eq!(page.events[2].to_status, "unlocked");
        assert_eq!(
            page.events[2].occurred_at,
            self.timestamps[&format!("{label}:unlock")]
        );

        // 3: Locked by WorkerB (fence 3)
        assert_eq!(page.events[3].actor_identity, Some(worker_b.clone()));
        assert_eq!(page.events[3].fence, Some(3));
        assert_eq!(page.events[3].from_status.as_deref(), Some("unlocked"));
        assert_eq!(page.events[3].to_status, "locked");
        assert_eq!(
            page.events[3].occurred_at,
            self.timestamps[&format!("{label}:lock2")]
        );

        // 4: Settled by WorkerB (fence 3)
        assert_eq!(page.events[4].actor_identity, Some(worker_b));
        assert_eq!(page.events[4].fence, Some(3));
        assert_eq!(page.events[4].from_status.as_deref(), Some("pending"));
        assert_eq!(page.events[4].to_status, "resolved");
        assert_eq!(
            page.events[4].occurred_at,
            self.timestamps[&format!("{label}:settle")]
        );
    }

    async fn then_replay_and_rejections_wrote_zero_duplicate_rows(&self, label: &str) {
        assert!(
            self.outcomes["replay"].is_existing(),
            "replay must return Existing"
        );
        assert!(self.errors.contains_key("stale_settle"));
        assert_eq!(
            self.errors.get("conflict_create"),
            Some(&PromiseStoreError::ParameterConflict)
        );

        let p = self.stored(label);
        let page = self
            .driver
            .list_audit_events(AuditEventQuery::default().for_promise(p.id))
            .await
            .expect("list_audit_events must succeed");
        let types: Vec<AuditEventType> = page.events.iter().map(|e| e.event_type).collect();
        assert_eq!(types, vec![AuditEventType::Created, AuditEventType::Locked]);
    }

    async fn then_cancelled_event_is_recorded(&self, label: &str) {
        let p = self.stored(label);
        let page = self
            .driver
            .list_audit_events(AuditEventQuery::default().for_promise(p.id))
            .await
            .expect("list_audit_events must succeed");
        let types: Vec<AuditEventType> = page.events.iter().map(|e| e.event_type).collect();
        assert_eq!(
            types,
            vec![AuditEventType::Created, AuditEventType::Cancelled]
        );

        let cancelled = &page.events[1];
        Self::assert_event_id_deterministic(cancelled);
        assert_eq!(
            cancelled.actor_identity,
            Some(self.driver.actor_public_key(ActorRole::Requester))
        );
        assert_eq!(cancelled.from_status.as_deref(), Some("pending"));
        assert_eq!(cancelled.to_status, "rejected_cancelled");
        assert_eq!(
            cancelled.occurred_at,
            self.timestamps[&format!("{label}:cancelled")]
        );
    }

    async fn then_no_heartbeat_event_recorded(&self, label: &str) {
        let p = self.stored(label);
        let page = self
            .driver
            .list_audit_events(AuditEventQuery::default().for_promise(p.id))
            .await
            .expect("list_audit_events must succeed");
        assert!(
            page.events
                .iter()
                .all(|e| e.event_type != AuditEventType::Heartbeated),
            "Heartbeated must be skipped when audit_heartbeats is false"
        );
    }

    async fn then_heartbeat_event_recorded_with_fence_and_expiry(&self, label: &str) {
        let p = self.stored(label);
        let expected_exp = p
            .task
            .as_ref()
            .expect("task")
            .lock_expires_at
            .expect("lock_expires_at");
        let expected_fence = p.task.as_ref().expect("task").fence;
        let page = self
            .driver
            .list_audit_events(AuditEventQuery::default().for_promise(p.id))
            .await
            .expect("list_audit_events must succeed");
        let hb = page
            .events
            .iter()
            .find(|e| e.event_type == AuditEventType::Heartbeated)
            .expect("Heartbeated event must be recorded when audit_heartbeats is true");
        Self::assert_event_id_deterministic(hb);
        assert_eq!(
            hb.actor_identity,
            Some(self.driver.actor_public_key(ActorRole::WorkerA))
        );
        assert_eq!(hb.fence, Some(expected_fence));
        assert_eq!(hb.from_status.as_deref(), Some("locked"));
        assert_eq!(hb.to_status, "locked");
        assert_eq!(hb.details["lock_expires_at"], json!(expected_exp));
    }

    async fn then_system_expiries_record_none_actor_and_repeat_writes_nothing(
        &self,
        task_label: &str,
        lazy_promise_label: &str,
    ) {
        assert_eq!(
            self.errors.get("lazy_lease_expired"),
            Some(&PromiseStoreError::LeaseExpired)
        );
        assert!(
            matches!(
                self.errors.get("repeat_expire_deadline"),
                Some(PromiseStoreError::AlreadySettled(_))
            ),
            "repeated expire_deadline must return AlreadySettled"
        );
        assert_eq!(
            self.errors.get("lazy_deadline_expired"),
            Some(&PromiseStoreError::DeadlineExpired)
        );

        let task_p = self.stored(task_label);
        let page = self
            .driver
            .list_audit_events(AuditEventQuery::default().for_promise(task_p.id))
            .await
            .expect("list_audit_events must succeed");
        let types: Vec<AuditEventType> = page.events.iter().map(|e| e.event_type).collect();
        assert_eq!(
            types,
            vec![
                AuditEventType::Created,
                AuditEventType::Locked,
                AuditEventType::LeaseExpired,
                AuditEventType::Locked,
                AuditEventType::LeaseExpired,
                AuditEventType::Expired,
            ]
        );
        for lease_exp in [&page.events[2], &page.events[4]] {
            assert_eq!(lease_exp.actor_identity, None);
            assert_eq!(lease_exp.to_status, "unlocked");
        }
        let expired = &page.events[5];
        assert_eq!(expired.actor_identity, None);
        assert_eq!(expired.from_status.as_deref(), Some("pending"));
        assert_eq!(expired.to_status, "rejected_timeout");

        // Lazy deadline expiry on the second promise also wrote Expired with actor_identity: None.
        let lazy_p = self.stored(lazy_promise_label);
        let lazy_page = self
            .driver
            .list_audit_events(AuditEventQuery::default().for_promise(lazy_p.id))
            .await
            .expect("list_audit_events for lazy promise must succeed");
        let lazy_types: Vec<AuditEventType> =
            lazy_page.events.iter().map(|e| e.event_type).collect();
        assert_eq!(
            lazy_types,
            vec![AuditEventType::Created, AuditEventType::Expired]
        );
        assert_eq!(lazy_page.events[1].actor_identity, None);
        assert_eq!(lazy_page.events[1].to_status, "rejected_timeout");
    }

    async fn then_document_updated_event_records_version_and_hash(&self, label: &str) {
        let p = self.stored(label);
        let expected_hash = &self.expected_hashes[label];
        let page = self
            .driver
            .list_audit_events(AuditEventQuery::default().for_promise(p.id))
            .await
            .expect("list_audit_events must succeed");
        let types: Vec<AuditEventType> = page.events.iter().map(|e| e.event_type).collect();
        assert_eq!(
            types,
            vec![AuditEventType::Created, AuditEventType::DocumentUpdated]
        );
        let doc_ev = &page.events[1];
        Self::assert_event_id_deterministic(doc_ev);
        assert_eq!(
            doc_ev.actor_identity,
            Some(self.driver.actor_public_key(ActorRole::Requester))
        );
        assert_eq!(doc_ev.from_status.as_deref(), Some("pending"));
        assert_eq!(doc_ev.to_status, "pending");
        assert_eq!(doc_ev.details["document_version"], json!(1));
        assert_eq!(doc_ev.details["content_hash"], json!(expected_hash));
    }

    async fn then_bottom_up_deadline_expanded_events_precede_child_created(
        &self,
        root_label: &str,
        child_label: &str,
        sub_label: &str,
    ) {
        let root = self.stored(root_label);
        let child = self.stored(child_label);
        let sub = self.stored(sub_label);
        let expected_new = self.timestamps["expanded_deadline"];

        let page = self
            .driver
            .list_audit_events(AuditEventQuery::default().for_root_scope(&root.root_scope))
            .await
            .expect("list_audit_events must succeed");
        Self::assert_strict_seq_order(&page.events);

        let tail = &page.events[page.events.len().saturating_sub(3)..];
        assert_eq!(tail.len(), 3, "expected 2 DeadlineExpanded + 1 Created");

        // Bottom-up: child expanded first, then root expanded, then sub-child Created.
        assert_eq!(tail[0].event_type, AuditEventType::DeadlineExpanded);
        assert_eq!(tail[0].promise_id, child.id);
        assert_eq!(tail[0].details["old_deadline"], json!(child.deadline));
        assert_eq!(tail[0].details["new_deadline"], json!(expected_new));
        assert_eq!(
            tail[0].details["trigger_child_id"],
            json!(sub.id.to_string())
        );

        assert_eq!(tail[1].event_type, AuditEventType::DeadlineExpanded);
        assert_eq!(tail[1].promise_id, root.id);
        assert_eq!(tail[1].details["old_deadline"], json!(root.deadline));
        assert_eq!(tail[1].details["new_deadline"], json!(expected_new));
        assert_eq!(
            tail[1].details["trigger_child_id"],
            json!(sub.id.to_string())
        );

        assert_eq!(tail[2].event_type, AuditEventType::Created);
        assert_eq!(tail[2].promise_id, sub.id);
    }

    fn then_scope_promise_and_combined_queries_match_expected_events(&self, root_label: &str) {
        let root = self.stored(root_label);
        let child = self.stored("child");
        let sub = self.stored("sub_child");

        let scope_page = &self.pages["by_scope"];
        Self::assert_strict_seq_order(&scope_page.events);
        assert!(scope_page.events.iter().any(|e| e.promise_id == root.id));
        assert!(scope_page.events.iter().any(|e| e.promise_id == child.id));
        assert!(scope_page.events.iter().any(|e| e.promise_id == sub.id));

        let child_page = &self.pages["by_promise"];
        assert!(
            !child_page.events.is_empty(),
            "child promise query must return events"
        );
        assert!(child_page.events.iter().all(|e| e.promise_id == child.id));

        let combined_match = &self.pages["combined_match"];
        assert_eq!(combined_match.events, child_page.events);

        let combined_miss = &self.pages["combined_miss"];
        assert!(
            combined_miss.events.is_empty(),
            "combining mismatched root_scope and promise_id must return empty"
        );
        assert_eq!(combined_miss.next_after_seq, None);
    }

    fn then_pagination_respects_zero_exact_boundary_and_clamp(&self) {
        let zero = &self.pages["zero_limit"];
        assert!(
            zero.events.is_empty(),
            "limit 0 query must return empty events"
        );
        assert_eq!(zero.next_after_seq, None);

        let exact_p1 = &self.pages["exact_p1"];
        let exact_p2 = &self.pages["exact_p2"];
        assert_eq!(exact_p1.events.len(), 2);
        assert_eq!(exact_p2.events.len(), 2);
        assert_eq!(
            exact_p2.next_after_seq, None,
            "exact boundary page must return next_after_seq: None"
        );

        assert_eq!(
            self.collected_pages.len(),
            3,
            "5 events clamped to max_audit_page_size 2 must span 3 pages"
        );
        assert_eq!(self.collected_pages[0].events.len(), 2);
        assert!(self.collected_pages[0].next_after_seq.is_some());
        assert_eq!(self.collected_pages[1].events.len(), 2);
        assert!(self.collected_pages[1].next_after_seq.is_some());
        assert_eq!(self.collected_pages[2].events.len(), 1);
        assert_eq!(self.collected_pages[2].next_after_seq, None);

        let all: Vec<PromiseAuditEvent> = self
            .collected_pages
            .iter()
            .flat_map(|page| page.events.iter().cloned())
            .collect();
        assert_eq!(all.len(), 5);
        Self::assert_strict_seq_order(&all);
    }

    fn then_client_returned_created_audit_event(&self) {
        let (promise_id, page) = self
            .client_result
            .as_ref()
            .expect("client_result must be set");
        assert_eq!(page.events.len(), 1);
        assert_eq!(page.next_after_seq, None);
        assert_eq!(page.events[0].promise_id, *promise_id);
        assert_eq!(page.events[0].event_type, AuditEventType::Created);
        Self::assert_event_id_deterministic(&page.events[0]);
    }
}

/// Async fixture owning one audit protocol driver instance.
struct AuditFixture<D> {
    driver: D,
}

impl<D: Default + PromiseAuditProtocol> AsyncFixture for AuditFixture<D> {
    type ProtocolDriver = D;

    fn setup() -> impl Future<Output = Self> {
        core::future::ready(Self {
            driver: D::default(),
        })
    }

    fn protocol_driver(&mut self) -> &mut D {
        &mut self.driver
    }

    fn shutdown(self) -> impl Future<Output = ()> {
        core::future::ready(())
    }
}

/// Executable specification for Story 6 Feature 01: Append-only audit log and chronological history queries.
struct PromiseAuditSpec<'a, D: PromiseAuditProtocol> {
    dsl: PromiseAuditDsl<'a, D>,
}

impl<'a, D: PromiseAuditProtocol> Deref for PromiseAuditSpec<'a, D> {
    type Target = PromiseAuditDsl<'a, D>;

    fn deref(&self) -> &Self::Target {
        &self.dsl
    }
}

impl<D: PromiseAuditProtocol> DerefMut for PromiseAuditSpec<'_, D> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.dsl
    }
}

#[specification(tests = audit_cases, async_fixture)]
impl<'a, D> PromiseAuditSpec<'a, D>
where
    D: PromiseAuditProtocol,
{
    pub(crate) fn new(fixture: &'a mut AuditFixture<D>) -> Self {
        Self {
            dsl: PromiseAuditDsl::new(&mut fixture.driver),
        }
    }

    #[scenario]
    #[valtron::test]
    pub async fn full_lifecycle_records_ordered_created_locked_unlocked_locked_settled(&mut self) {
        self.given_default_store();
        self.when_task_completes_full_lifecycle("order_1").await;
        self.then_full_lifecycle_events_are_ordered_and_complete("order_1")
            .await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn idempotent_replays_and_rejected_mutations_write_zero_duplicate_rows(&mut self) {
        self.given_created_task("order_2", DEFAULT_DEADLINE_OFFSET_MS)
            .await;
        self.given_locked_task("order_2", ActorRole::WorkerA, DEFAULT_LEASE_MS)
            .await;
        self.when_replay_and_rejected_mutations_run("order_2").await;
        self.then_replay_and_rejections_wrote_zero_duplicate_rows("order_2")
            .await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn heartbeat_auditing_is_disabled_by_default_and_enabled_when_configured(&mut self) {
        self.given_default_store();
        self.given_created_task("hb_off", DEFAULT_DEADLINE_OFFSET_MS)
            .await;
        self.given_locked_task("hb_off", ActorRole::WorkerA, DEFAULT_LEASE_MS)
            .await;
        self.when_worker_renews_lease("hb_off", DEFAULT_LEASE_MS)
            .await;
        self.then_no_heartbeat_event_recorded("hb_off").await;

        self.given_store_with_config(PromiseConfig::default().with_audit_heartbeats(true));
        self.given_created_task("hb_on", DEFAULT_DEADLINE_OFFSET_MS)
            .await;
        self.given_locked_task("hb_on", ActorRole::WorkerA, DEFAULT_LEASE_MS)
            .await;
        self.when_worker_renews_lease("hb_on", DEFAULT_LEASE_MS)
            .await;
        self.then_heartbeat_event_recorded_with_fence_and_expiry("hb_on")
            .await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn lease_expired_and_expired_record_none_actor_and_repeat_writes_zero_rows(
        &mut self,
    ) {
        self.given_created_task("exp_1", 30_000).await;
        self.given_locked_task("exp_1", ActorRole::WorkerA, 10_000)
            .await;
        self.given_created_taskless_promise("exp_lazy", 30_000)
            .await;
        self.when_lease_and_deadline_expire_including_lazy_paths("exp_1", "exp_lazy")
            .await;
        self.then_system_expiries_record_none_actor_and_repeat_writes_nothing("exp_1", "exp_lazy")
            .await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn document_updated_records_document_version_and_content_hash(&mut self) {
        self.given_created_taskless_promise("doc_1", DEFAULT_DEADLINE_OFFSET_MS)
            .await;
        self.when_requester_attaches_inline_document("doc_1", b"audit-doc-payload")
            .await;
        self.then_document_updated_event_records_version_and_hash("doc_1")
            .await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn non_detached_child_deadline_expansion_records_bottom_up_events(&mut self) {
        self.given_parent_and_child_tasks_with_deadline("wf_1", "wf_1_step1", 60_000)
            .await;
        self.when_sub_child_expands_ancestor_deadlines("wf_1_step1", "wf_1_sub", 120_000)
            .await;
        self.then_bottom_up_deadline_expanded_events_precede_child_created(
            "wf_1",
            "wf_1_step1",
            "wf_1_sub",
        )
        .await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn root_scope_and_promise_id_queries_filter_and_combine_with_and(&mut self) {
        self.given_three_level_tree("order_scope").await;
        self.when_querying_by_root_scope_promise_id_and_both("order_scope")
            .await;
        self.then_scope_promise_and_combined_queries_match_expected_events("order_scope");
    }

    #[scenario]
    #[valtron::test]
    pub async fn cursor_pagination_respects_limit_zero_exact_boundary_and_clamp(&mut self) {
        self.given_store_with_config(PromiseConfig::default().with_max_audit_page_size(2));
        self.given_promise_with_four_lifecycle_events("paged_1")
            .await;
        self.when_paginating_zero_exact_boundary_and_clamped_five("paged_1")
            .await;
        self.then_pagination_respects_zero_exact_boundary_and_clamp();
    }

    #[scenario]
    #[valtron::test]
    pub async fn cancelling_pending_promise_records_cancelled_with_actor_and_status(&mut self) {
        self.given_created_taskless_promise("order_3", DEFAULT_DEADLINE_OFFSET_MS)
            .await;
        self.when_requester_cancels("order_3").await;
        self.then_cancelled_event_is_recorded("order_3").await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn durable_task_client_lists_audit_events_through_local_store_transport(&mut self) {
        self.given_default_store();
        self.when_client_schedules_and_lists_audit_events("client_audit")
            .await;
        self.then_client_returned_created_audit_event();
    }
}

type MemoryAuditFixture = AuditFixture<MemoryAuditDriver>;
audit_cases!(memory, MemoryAuditFixture);
