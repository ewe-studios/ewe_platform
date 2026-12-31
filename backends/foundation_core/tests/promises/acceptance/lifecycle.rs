//! Executable specification for Story 1 Feature 01: Promise and task lifecycle.
//!
//! Structure:
//! - [`PromiseLifecycleProtocol`] defines the typed domain boundary with no business assertions.
//! - [`MemoryPromiseDriver`] adapts [`MemoryPromiseStore`] via [`PromiseFixture`].
//! - [`PromiseLifecycleDsl`] owns aliases, role defaults, step ordering, and all assertions.
//! - [`PromiseLifecycleSpec`] runs all 44 feature scenarios against [`MemoryPromiseDriver`].

use super::valtron;
use crate::infra::fixtures::promise_fixture::PromiseFixture;
use crate::infra::helpers::promise_signer::TestActorSigner;
use core::future::Future;
use core::ops::{Deref, DerefMut};
use core::pin::Pin;
use ewe_specs::{scenario, specification, AliasGenerator, AsyncFixture, CachedAlias};
use foundation_compact::crypto::{ActorPublicKey, ActorSigner};
use foundation_compact::rng::SysRng;
use foundation_core::durable::promises::shared::{
    CancelPromiseRequest, CanonicalSigningPayload, CreateOutcome, CreatePromiseRequest,
    CreateTaskRequest, LockTaskRequest, Promise, PromiseDocument, PromiseId, PromisePayload,
    PromiseStatus, PromiseStore, PromiseStoreError, ReleaseLockRequest, RenewLeaseRequest,
    SettlePromiseRequest, SettleTaskRequest, SignedRequest, TaskId, TaskStatus,
};
use std::collections::BTreeMap;

static ALIAS_GENERATOR: AliasGenerator<SysRng> = AliasGenerator::with_rng(SysRng);

const DEFAULT_LEASE_MS: i64 = 10_000;
const DEFAULT_DEADLINE_OFFSET_MS: u64 = 60_000;
const DEFAULT_ACTION: &str = "process_order";
const DEFAULT_VERSION: &str = "1.0.0";
const DEFAULT_TASKLESS_VERSION: &str = "0.0.1";

type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// Named actor roles available in lifecycle scenarios.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ActorRole {
    Requester,
    WorkerA,
    WorkerB,
    UnrelatedCaller,
}

/// Protocol boundary for promise and task lifecycle operations.
///
/// Drivers perform typed operations and return raw observations without business assertions.
trait PromiseLifecycleProtocol: Send + Sync {
    fn now_ms(&self) -> u64;
    fn advance_ms(&self, millis: u64);
    fn actor_public_key(&self, role: ActorRole) -> ActorPublicKey;

    fn create_promise(
        &self,
        actor: ActorRole,
        req: CreatePromiseRequest,
    ) -> BoxFuture<'_, Result<Promise, PromiseStoreError>>;

    fn create_task(
        &self,
        actor: ActorRole,
        req: CreateTaskRequest,
    ) -> BoxFuture<'_, Result<Promise, PromiseStoreError>>;

    fn get_by_name<'a>(
        &'a self,
        unique_name: &'a str,
    ) -> BoxFuture<'a, Result<Option<Promise>, PromiseStoreError>>;

    fn get_by_id(&self, id: PromiseId)
        -> BoxFuture<'_, Result<Option<Promise>, PromiseStoreError>>;

    fn lock_task(
        &self,
        actor: ActorRole,
        req: LockTaskRequest,
    ) -> BoxFuture<'_, Result<Promise, PromiseStoreError>>;

    fn lock_task_concurrent(
        &self,
        first: ActorRole,
        second: ActorRole,
        req: LockTaskRequest,
    ) -> BoxFuture<
        '_,
        (
            Result<Promise, PromiseStoreError>,
            Result<Promise, PromiseStoreError>,
        ),
    >;

    fn renew_lease(
        &self,
        actor: ActorRole,
        req: RenewLeaseRequest,
    ) -> BoxFuture<'_, Result<Promise, PromiseStoreError>>;

    fn renew_lease_forged(
        &self,
        claimed_actor: ActorRole,
        actual_signer: ActorRole,
        req: RenewLeaseRequest,
    ) -> BoxFuture<'_, Result<Promise, PromiseStoreError>>;

    fn release_lock(
        &self,
        actor: ActorRole,
        req: ReleaseLockRequest,
    ) -> BoxFuture<'_, Result<Promise, PromiseStoreError>>;

    fn expire_lease(&self, id: PromiseId) -> BoxFuture<'_, Result<Promise, PromiseStoreError>>;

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

    fn expire_deadline(&self, id: PromiseId) -> BoxFuture<'_, Result<Promise, PromiseStoreError>>;
}

/// Protocol driver wired to [`MemoryPromiseStore`] via [`PromiseFixture`].
struct MemoryPromiseDriver {
    fixture: PromiseFixture,
}

impl Default for MemoryPromiseDriver {
    fn default() -> Self {
        Self::new()
    }
}

impl MemoryPromiseDriver {
    fn new() -> Self {
        Self {
            fixture: PromiseFixture::new(),
        }
    }

    fn signer(&self, role: ActorRole) -> &TestActorSigner {
        match role {
            ActorRole::Requester => &self.fixture.requester,
            ActorRole::WorkerA => &self.fixture.worker_a,
            ActorRole::WorkerB => &self.fixture.worker_b,
            ActorRole::UnrelatedCaller => &self.fixture.unrelated_caller,
        }
    }

    fn sign<T: CanonicalSigningPayload>(&self, role: ActorRole, payload: T) -> SignedRequest<T> {
        SignedRequest::sign(self.signer(role), payload).expect("test signer must sign request")
    }
}

impl PromiseLifecycleProtocol for MemoryPromiseDriver {
    fn now_ms(&self) -> u64 {
        self.fixture.now_ms()
    }

    fn advance_ms(&self, millis: u64) {
        self.fixture.advance_ms(millis);
    }

    fn actor_public_key(&self, role: ActorRole) -> ActorPublicKey {
        self.signer(role).public_key().clone()
    }

    fn create_promise(
        &self,
        actor: ActorRole,
        req: CreatePromiseRequest,
    ) -> BoxFuture<'_, Result<Promise, PromiseStoreError>> {
        let signed = self.sign(actor, req);
        Box::pin(async move {
            self.fixture
                .store
                .create_promise(signed)
                .await
                .map(CreateOutcome::into_promise)
        })
    }

    fn create_task(
        &self,
        actor: ActorRole,
        req: CreateTaskRequest,
    ) -> BoxFuture<'_, Result<Promise, PromiseStoreError>> {
        let signed = self.sign(actor, req);
        Box::pin(async move {
            self.fixture
                .store
                .create_task(signed)
                .await
                .map(CreateOutcome::into_promise)
        })
    }

    fn get_by_name<'a>(
        &'a self,
        unique_name: &'a str,
    ) -> BoxFuture<'a, Result<Option<Promise>, PromiseStoreError>> {
        Box::pin(async move { self.fixture.store.get_by_name(unique_name).await })
    }

    fn get_by_id(
        &self,
        id: PromiseId,
    ) -> BoxFuture<'_, Result<Option<Promise>, PromiseStoreError>> {
        Box::pin(async move { self.fixture.store.get_by_id(id).await })
    }

    fn lock_task(
        &self,
        actor: ActorRole,
        req: LockTaskRequest,
    ) -> BoxFuture<'_, Result<Promise, PromiseStoreError>> {
        let signed = self.sign(actor, req);
        Box::pin(async move { self.fixture.store.lock_task(signed).await })
    }

    fn lock_task_concurrent(
        &self,
        first: ActorRole,
        second: ActorRole,
        req: LockTaskRequest,
    ) -> BoxFuture<
        '_,
        (
            Result<Promise, PromiseStoreError>,
            Result<Promise, PromiseStoreError>,
        ),
    > {
        let signed_first = self.sign(first, req.clone());
        let signed_second = self.sign(second, req);
        Box::pin(async move {
            let fut_first = self.fixture.store.lock_task(signed_first);
            let fut_second = self.fixture.store.lock_task(signed_second);
            futures_lite::future::zip(fut_first, fut_second).await
        })
    }

    fn renew_lease(
        &self,
        actor: ActorRole,
        req: RenewLeaseRequest,
    ) -> BoxFuture<'_, Result<Promise, PromiseStoreError>> {
        let signed = self.sign(actor, req);
        Box::pin(async move { self.fixture.store.renew_lease(signed).await })
    }

    fn renew_lease_forged(
        &self,
        claimed_actor: ActorRole,
        actual_signer: ActorRole,
        req: RenewLeaseRequest,
    ) -> BoxFuture<'_, Result<Promise, PromiseStoreError>> {
        let bytes = req.signing_bytes();
        let forged_signature = self
            .signer(actual_signer)
            .sign(&bytes)
            .expect("test signer must sign bytes");
        let forged = SignedRequest {
            actor: self.actor_public_key(claimed_actor),
            payload: req,
            signature: forged_signature,
        };
        Box::pin(async move { self.fixture.store.renew_lease(forged).await })
    }

    fn release_lock(
        &self,
        actor: ActorRole,
        req: ReleaseLockRequest,
    ) -> BoxFuture<'_, Result<Promise, PromiseStoreError>> {
        let signed = self.sign(actor, req);
        Box::pin(async move { self.fixture.store.release_lock(signed).await })
    }

    fn expire_lease(&self, id: PromiseId) -> BoxFuture<'_, Result<Promise, PromiseStoreError>> {
        Box::pin(async move { self.fixture.store.expire_lease(id).await })
    }

    fn settle_promise(
        &self,
        actor: ActorRole,
        req: SettlePromiseRequest,
    ) -> BoxFuture<'_, Result<Promise, PromiseStoreError>> {
        let signed = self.sign(actor, req);
        Box::pin(async move { self.fixture.store.settle_promise(signed).await })
    }

    fn settle_task(
        &self,
        actor: ActorRole,
        req: SettleTaskRequest,
    ) -> BoxFuture<'_, Result<Promise, PromiseStoreError>> {
        let signed = self.sign(actor, req);
        Box::pin(async move { self.fixture.store.settle_task(signed).await })
    }

    fn cancel(
        &self,
        actor: ActorRole,
        req: CancelPromiseRequest,
    ) -> BoxFuture<'_, Result<Promise, PromiseStoreError>> {
        let signed = self.sign(actor, req);
        Box::pin(async move { self.fixture.store.cancel(signed).await })
    }

    fn expire_deadline(&self, id: PromiseId) -> BoxFuture<'_, Result<Promise, PromiseStoreError>> {
        Box::pin(async move { self.fixture.store.expire_deadline(id).await })
    }
}

/// Domain-specific language (DSL) for promise and task lifecycle scenarios.
///
/// Owns scenario aliases, request defaults, captured observations, and all assertions.
struct PromiseLifecycleDsl<'a, D: PromiseLifecycleProtocol> {
    driver: &'a mut D,
    aliases: CachedAlias<SysRng>,
    promises: BTreeMap<String, Promise>,
    attempted_names: BTreeMap<String, String>,
    last_result: Option<Result<Promise, PromiseStoreError>>,
    last_errors: Vec<PromiseStoreError>,
    concurrent_lock_results: Option<(
        Result<Promise, PromiseStoreError>,
        Result<Promise, PromiseStoreError>,
    )>,
    saved_fence: Option<u64>,
    saved_lock_expires_at: Option<u64>,
    saved_deadline: Option<u64>,
}

impl<'a, D: PromiseLifecycleProtocol> PromiseLifecycleDsl<'a, D> {
    fn new(driver: &'a mut D) -> Self {
        let aliases = CachedAlias::with_generator(ALIAS_GENERATOR.clone());
        Self {
            driver,
            aliases,
            promises: BTreeMap::new(),
            attempted_names: BTreeMap::new(),
            last_result: None,
            last_errors: Vec::new(),
            concurrent_lock_results: None,
            saved_fence: None,
            saved_lock_expires_at: None,
            saved_deadline: None,
        }
    }

    fn unique_name(&self, key: &str) -> String {
        self.aliases
            .identity(key)
            .name()
            .replace(['.', ':', ' '], "_")
    }

    fn child_unique_name(&self, parent: &Promise, child_label: &str) -> String {
        let seg = self.unique_name(child_label);
        if parent.unique_name.contains('.') {
            format!("{}::{seg}", parent.unique_name)
        } else {
            format!("{}.{seg}", parent.unique_name)
        }
    }

    fn root_scope(&self, key: &str) -> String {
        format!("root_{}", self.unique_name(key))
    }

    fn stored(&self, label: &str) -> &Promise {
        self.promises
            .get(label)
            .unwrap_or_else(|| panic!("expected scenario promise `{label}` to exist"))
    }

    fn future_deadline(&self) -> u64 {
        self.driver
            .now_ms()
            .saturating_add(DEFAULT_DEADLINE_OFFSET_MS)
    }

    // -------------------------------------------------------------------------
    // Given steps
    // -------------------------------------------------------------------------

    fn given_the_durable_store_is_ready(&mut self) {
        assert!(self.driver.now_ms() > 0 || self.driver.now_ms() == 0);
    }

    async fn given_a_pending_taskless_promise(&mut self, label: &str) {
        let name = self.unique_name(label);
        let root_scope = name.clone();
        let deadline = self.future_deadline();
        let req = CreatePromiseRequest {
            unique_name: name,
            root_scope,
            parent: None,
            parent_fence: None,
            detached: false,
            action_name: String::from(DEFAULT_ACTION),
            version: None,
            data: PromisePayload::binary(b"payload"),
            metadata: BTreeMap::new(),
            start_at: None,
            deadline: Some(deadline),
            document: PromiseDocument::None,
            quarantine_policy: None,
            ancestry_group_id: None,
            awaiting_trigger: false,
            scope: None,
        };
        let promise = self
            .driver
            .create_promise(ActorRole::Requester, req)
            .await
            .expect("given pending taskless promise must succeed");
        assert_eq!(promise.status, PromiseStatus::Pending);
        assert!(promise.task.is_none());
        self.saved_deadline = Some(promise.deadline);
        self.promises.insert(label.to_owned(), promise);
    }

    async fn given_a_resolved_taskless_promise(&mut self, label: &str, result: &[u8]) {
        self.given_a_pending_taskless_promise(label).await;
        let promise = self.stored(label).clone();
        let settled = self
            .driver
            .settle_promise(
                ActorRole::Requester,
                SettlePromiseRequest {
                    promise_id: promise.id,
                    version: promise.version,
                    status: PromiseStatus::Resolved,
                    result: Some(PromisePayload::binary(result)),
                },
            )
            .await
            .expect("given resolved promise must settle");
        assert_eq!(settled.status, PromiseStatus::Resolved);
        self.promises.insert(label.to_owned(), settled);
    }

    async fn given_a_pending_task(&mut self, label: &str) {
        let name = self.unique_name(label);
        let root_scope = name.clone();
        let deadline = self.future_deadline();
        let req = CreateTaskRequest {
            unique_name: name,
            root_scope,
            parent: None,
            parent_fence: None,
            detached: false,
            action_name: String::from(DEFAULT_ACTION),
            version: String::from(DEFAULT_VERSION),
            data: PromisePayload::binary(b"task-payload"),
            metadata: BTreeMap::new(),
            start_at: None,
            deadline: Some(deadline),
            document: PromiseDocument::None,
            retry_policy: None,
            quarantine_policy: None,
            ancestry_group_id: None,
            awaiting_trigger: false,
            scope: None,
        };
        let promise = self
            .driver
            .create_task(ActorRole::Requester, req)
            .await
            .expect("given pending task must succeed");
        assert_eq!(promise.status, PromiseStatus::Pending);
        let task = promise.task.as_ref().expect("task must exist");
        assert_eq!(task.status, TaskStatus::Pending);
        self.saved_deadline = Some(promise.deadline);
        self.promises.insert(label.to_owned(), promise);
    }

    async fn given_a_locked_task(&mut self, label: &str, worker: ActorRole) {
        self.given_a_pending_task(label).await;
        let promise_id = self.stored(label).id;
        let locked = self
            .driver
            .lock_task(
                worker,
                LockTaskRequest {
                    promise_id,
                    lease_duration_ms: DEFAULT_LEASE_MS,
                },
            )
            .await
            .expect("given locked task must lock");
        let task = locked.task.as_ref().expect("task must exist");
        assert_eq!(task.status, TaskStatus::Locked);
        self.saved_fence = Some(task.fence);
        self.saved_lock_expires_at = task.lock_expires_at;
        self.promises.insert(label.to_owned(), locked);
    }

    async fn given_an_unlocked_task_after_lease_expiry(&mut self, label: &str) {
        self.given_a_locked_task(label, ActorRole::WorkerA).await;
        let promise_id = self.stored(label).id;
        self.driver
            .advance_ms(u64::try_from(DEFAULT_LEASE_MS).unwrap_or(0) + 1);
        let unlocked = self
            .driver
            .expire_lease(promise_id)
            .await
            .expect("given lease expiry must unlock task");
        let task = unlocked.task.as_ref().expect("task must exist");
        assert_eq!(task.status, TaskStatus::Unlocked);
        assert!(task.locked_by.is_none());
        assert!(task.lock_expires_at.is_none());
        self.saved_fence = Some(task.fence);
        self.promises.insert(label.to_owned(), unlocked);
    }

    async fn given_a_blocked_parent_with_pending_child(
        &mut self,
        parent_label: &str,
        child_label: &str,
        worker: ActorRole,
    ) {
        self.given_a_locked_task(parent_label, worker).await;
        let parent = self.stored(parent_label).clone();
        let parent_fence = parent.task.as_ref().expect("parent task").fence;
        let child_req = CreatePromiseRequest {
            unique_name: self.child_unique_name(&parent, child_label),
            root_scope: parent.root_scope.clone(),
            parent: Some(parent.id),
            parent_fence: Some(parent_fence),
            detached: false,
            action_name: String::from("child_step"),
            version: None,
            data: PromisePayload::binary(b"child-data"),
            metadata: BTreeMap::new(),
            start_at: None,
            deadline: Some(self.future_deadline()),
            document: PromiseDocument::None,
            quarantine_policy: None,
            ancestry_group_id: None,
            awaiting_trigger: false,
            scope: None,
        };
        let child = self
            .driver
            .create_promise(worker, child_req)
            .await
            .expect("given pending child must succeed");
        self.promises.insert(child_label.to_owned(), child);

        let refreshed_parent = self
            .driver
            .get_by_id(parent.id)
            .await
            .expect("read parent")
            .expect("parent must exist");
        let parent_task = refreshed_parent.task.as_ref().expect("parent task");
        assert_eq!(parent_task.status, TaskStatus::Blocked);
        self.saved_fence = Some(parent_task.fence);
        self.saved_lock_expires_at = parent_task.lock_expires_at;
        self.promises
            .insert(parent_label.to_owned(), refreshed_parent);
    }

    async fn given_a_blocked_parent_with_pending_child_task(
        &mut self,
        parent_label: &str,
        child_label: &str,
        worker: ActorRole,
    ) {
        self.given_a_locked_task(parent_label, worker).await;
        let parent = self.stored(parent_label).clone();
        let parent_fence = parent.task.as_ref().expect("parent task").fence;
        let child_req = CreateTaskRequest {
            unique_name: self.child_unique_name(&parent, child_label),
            root_scope: parent.root_scope.clone(),
            parent: Some(parent.id),
            parent_fence: Some(parent_fence),
            detached: false,
            action_name: String::from("child_step"),
            version: String::from("1.0.0"),
            data: PromisePayload::binary(b"child-data"),
            metadata: BTreeMap::new(),
            start_at: None,
            deadline: Some(self.future_deadline()),
            document: PromiseDocument::None,
            retry_policy: None,
            quarantine_policy: None,
            ancestry_group_id: None,
            awaiting_trigger: false,
            scope: None,
        };
        let child = self
            .driver
            .create_task(worker, child_req)
            .await
            .expect("given pending child task must succeed");
        self.promises.insert(child_label.to_owned(), child);

        let refreshed_parent = self
            .driver
            .get_by_id(parent.id)
            .await
            .expect("read parent")
            .expect("parent must exist");
        let parent_task = refreshed_parent.task.as_ref().expect("parent task");
        assert_eq!(parent_task.status, TaskStatus::Blocked);
        self.saved_fence = Some(parent_task.fence);
        self.saved_lock_expires_at = parent_task.lock_expires_at;
        self.promises
            .insert(parent_label.to_owned(), refreshed_parent);
    }

    async fn given_a_blocked_parent_with_two_pending_children(
        &mut self,
        parent_label: &str,
        child1_label: &str,
        child2_label: &str,
        worker: ActorRole,
    ) {
        self.given_a_blocked_parent_with_pending_child(parent_label, child1_label, worker)
            .await;
        let parent = self.stored(parent_label).clone();
        let parent_fence = parent.task.as_ref().expect("parent task").fence;
        let child2_req = CreatePromiseRequest {
            unique_name: self.child_unique_name(&parent, child2_label),
            root_scope: parent.root_scope.clone(),
            parent: Some(parent.id),
            parent_fence: Some(parent_fence),
            detached: false,
            action_name: String::from("child_step_2"),
            version: None,
            data: PromisePayload::binary(b"child-data-2"),
            metadata: BTreeMap::new(),
            start_at: None,
            deadline: Some(self.future_deadline()),
            document: PromiseDocument::None,
            quarantine_policy: None,
            ancestry_group_id: None,
            awaiting_trigger: false,
            scope: None,
        };
        let child2 = self
            .driver
            .create_promise(worker, child2_req)
            .await
            .expect("given second pending child must succeed");
        self.promises.insert(child2_label.to_owned(), child2);
    }

    async fn given_a_blocked_parent_with_null_lock_and_pending_child(
        &mut self,
        parent_label: &str,
        child_label: &str,
    ) {
        self.given_a_blocked_parent_with_pending_child(
            parent_label,
            child_label,
            ActorRole::WorkerA,
        )
        .await;
        let parent_id = self.stored(parent_label).id;
        self.driver
            .advance_ms(u64::try_from(DEFAULT_LEASE_MS).unwrap_or(0) + 1);
        let expired_lock = self
            .driver
            .expire_lease(parent_id)
            .await
            .expect("given lease expiry while blocked must succeed");
        let task = expired_lock.task.as_ref().expect("parent task");
        assert_eq!(task.status, TaskStatus::Blocked);
        assert!(task.locked_by.is_none());
        self.saved_fence = Some(task.fence);
        self.promises.insert(parent_label.to_owned(), expired_lock);
    }

    async fn given_worker_b_took_over_after_worker_a_lost_lease(&mut self, label: &str) {
        self.given_a_locked_task(label, ActorRole::WorkerA).await;
        let old_fence = self.saved_fence.expect("saved fence");
        let promise_id = self.stored(label).id;
        self.driver
            .advance_ms(u64::try_from(DEFAULT_LEASE_MS).unwrap_or(0) + 1);
        let _unlocked = self
            .driver
            .expire_lease(promise_id)
            .await
            .expect("lease expiry");
        let locked_by_b = self
            .driver
            .lock_task(
                ActorRole::WorkerB,
                LockTaskRequest {
                    promise_id,
                    lease_duration_ms: DEFAULT_LEASE_MS,
                },
            )
            .await
            .expect("worker B locks task");
        self.promises.insert(label.to_owned(), locked_by_b);
        self.saved_fence = Some(old_fence);
    }

    async fn given_a_parent_with_pending_and_resolved_children(
        &mut self,
        parent_label: &str,
        pending_child_label: &str,
        resolved_child_label: &str,
    ) {
        self.given_a_blocked_parent_with_two_pending_children(
            parent_label,
            pending_child_label,
            resolved_child_label,
            ActorRole::WorkerA,
        )
        .await;
        let child2 = self.stored(resolved_child_label).clone();
        let resolved = self
            .driver
            .settle_promise(
                ActorRole::Requester,
                SettlePromiseRequest {
                    promise_id: child2.id,
                    version: child2.version,
                    status: PromiseStatus::Resolved,
                    result: Some(PromisePayload::binary(b"done-child-2")),
                },
            )
            .await
            .expect("resolve child 2");
        self.promises
            .insert(resolved_child_label.to_owned(), resolved);
    }

    // -------------------------------------------------------------------------
    // When steps
    // -------------------------------------------------------------------------

    async fn when_requester_creates_taskless_promise(
        &mut self,
        label: &str,
        data: &[u8],
        deadline: Option<u64>,
    ) {
        let name = self.unique_name(label);
        self.attempted_names.insert(label.to_owned(), name.clone());
        let req = CreatePromiseRequest {
            unique_name: name.clone(),
            root_scope: name,
            parent: None,
            parent_fence: None,
            detached: false,
            action_name: String::from(DEFAULT_ACTION),
            version: None,
            data: PromisePayload::binary(data),
            metadata: BTreeMap::new(),
            start_at: None,
            deadline,
            document: PromiseDocument::None,
            quarantine_policy: None,
            ancestry_group_id: None,
            awaiting_trigger: false,
            scope: None,
        };
        let res = self.driver.create_promise(ActorRole::Requester, req).await;
        if let Ok(ref promise) = res {
            self.promises.insert(label.to_owned(), promise.clone());
        }
        self.last_result = Some(res);
    }

    async fn when_requester_creates_task(
        &mut self,
        label: &str,
        version: &str,
        data: &[u8],
        deadline: Option<u64>,
    ) {
        let name = self.unique_name(label);
        self.attempted_names.insert(label.to_owned(), name.clone());
        let req = CreateTaskRequest {
            unique_name: name.clone(),
            root_scope: name,
            parent: None,
            parent_fence: None,
            detached: false,
            action_name: String::from(DEFAULT_ACTION),
            version: version.to_owned(),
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
        };
        let res = self.driver.create_task(ActorRole::Requester, req).await;
        if let Ok(ref promise) = res {
            self.promises.insert(label.to_owned(), promise.clone());
        }
        self.last_result = Some(res);
    }

    async fn when_another_caller_replays_matching_promise(&mut self, label: &str) {
        let existing = self.stored(label).clone();
        let past_deadline = self.driver.now_ms().saturating_sub(1_000);
        let req = CreatePromiseRequest {
            unique_name: existing.unique_name,
            root_scope: existing.root_scope,
            parent: existing.parent,
            parent_fence: None,
            detached: existing.detached,
            action_name: existing.action_name,
            version: Some(existing.version),
            data: existing.data,
            metadata: existing.metadata,
            start_at: None,
            deadline: Some(past_deadline),
            document: PromiseDocument::None,
            quarantine_policy: None,
            ancestry_group_id: None,
            awaiting_trigger: false,
            scope: None,
        };
        let res = self
            .driver
            .create_promise(ActorRole::UnrelatedCaller, req)
            .await;
        self.last_result = Some(res);
    }

    #[allow(clippy::too_many_lines)]
    async fn when_another_caller_creates_conflicting_variants(&mut self, label: &str) {
        let existing = self.stored(label).clone();
        self.last_errors.clear();

        let different_data = CreatePromiseRequest {
            unique_name: existing.unique_name.clone(),
            root_scope: existing.root_scope.clone(),
            parent: None,
            parent_fence: None,
            detached: false,
            action_name: existing.action_name.clone(),
            version: Some(existing.version.clone()),
            data: PromisePayload::binary(b"different-data"),
            metadata: BTreeMap::new(),
            start_at: None,
            deadline: Some(self.future_deadline()),
            document: PromiseDocument::None,
            quarantine_policy: None,
            ancestry_group_id: None,
            awaiting_trigger: false,
            scope: None,
        };
        let err_data = self
            .driver
            .create_promise(ActorRole::UnrelatedCaller, different_data)
            .await
            .expect_err("different data hash must fail");
        self.last_errors.push(err_data);

        let different_action = CreatePromiseRequest {
            unique_name: existing.unique_name.clone(),
            root_scope: existing.root_scope.clone(),
            parent: None,
            parent_fence: None,
            detached: false,
            action_name: String::from("other_action"),
            version: Some(existing.version.clone()),
            data: existing.data.clone(),
            metadata: BTreeMap::new(),
            start_at: None,
            deadline: Some(self.future_deadline()),
            document: PromiseDocument::None,
            quarantine_policy: None,
            ancestry_group_id: None,
            awaiting_trigger: false,
            scope: None,
        };
        let err_action = self
            .driver
            .create_promise(ActorRole::UnrelatedCaller, different_action)
            .await
            .expect_err("different action_name must fail");
        self.last_errors.push(err_action);

        let different_version = CreatePromiseRequest {
            unique_name: existing.unique_name.clone(),
            root_scope: existing.root_scope.clone(),
            parent: None,
            parent_fence: None,
            detached: false,
            action_name: existing.action_name.clone(),
            version: Some(String::from("9.9.9")),
            data: existing.data.clone(),
            metadata: BTreeMap::new(),
            start_at: None,
            deadline: Some(self.future_deadline()),
            document: PromiseDocument::None,
            quarantine_policy: None,
            ancestry_group_id: None,
            awaiting_trigger: false,
            scope: None,
        };
        let err_version = self
            .driver
            .create_promise(ActorRole::UnrelatedCaller, different_version)
            .await
            .expect_err("different version must fail");
        self.last_errors.push(err_version);

        let different_shape = CreateTaskRequest {
            unique_name: existing.unique_name,
            root_scope: existing.root_scope,
            parent: None,
            parent_fence: None,
            detached: false,
            action_name: existing.action_name,
            version: existing.version,
            data: existing.data,
            metadata: BTreeMap::new(),
            start_at: None,
            deadline: Some(self.future_deadline()),
            document: PromiseDocument::None,
            retry_policy: None,
            quarantine_policy: None,
            ancestry_group_id: None,
            awaiting_trigger: false,
            scope: None,
        };
        let err_shape = self
            .driver
            .create_task(ActorRole::UnrelatedCaller, different_shape)
            .await
            .expect_err("different task shape must fail");
        self.last_errors.push(err_shape);
    }

    async fn when_worker_locks_and_renews_task(&mut self, label: &str, worker: ActorRole) {
        let promise_id = self.stored(label).id;
        let locked = self
            .driver
            .lock_task(
                worker,
                LockTaskRequest {
                    promise_id,
                    lease_duration_ms: DEFAULT_LEASE_MS,
                },
            )
            .await
            .expect("worker must lock pending task");
        let task = locked.task.as_ref().expect("task must exist");
        let fence = task.fence;
        self.saved_fence = Some(fence);
        self.saved_lock_expires_at = task.lock_expires_at;

        self.driver.advance_ms(2_000);

        let renewed = self
            .driver
            .renew_lease(
                worker,
                RenewLeaseRequest {
                    promise_id,
                    fence,
                    lease_duration_ms: DEFAULT_LEASE_MS * 10,
                },
            )
            .await;
        if let Ok(ref promise) = renewed {
            self.promises.insert(label.to_owned(), promise.clone());
        }
        self.last_result = Some(renewed);
    }

    async fn when_worker_attempts_zero_and_negative_lease(&mut self, label: &str) {
        let promise_id = self.stored(label).id;
        self.last_errors.clear();

        let err_lock_zero = self
            .driver
            .lock_task(
                ActorRole::WorkerA,
                LockTaskRequest {
                    promise_id,
                    lease_duration_ms: 0,
                },
            )
            .await
            .expect_err("zero lock lease must fail");
        self.last_errors.push(err_lock_zero);

        let err_lock_neg = self
            .driver
            .lock_task(
                ActorRole::WorkerA,
                LockTaskRequest {
                    promise_id,
                    lease_duration_ms: -500,
                },
            )
            .await
            .expect_err("negative lock lease must fail");
        self.last_errors.push(err_lock_neg);

        let locked = self
            .driver
            .lock_task(
                ActorRole::WorkerA,
                LockTaskRequest {
                    promise_id,
                    lease_duration_ms: DEFAULT_LEASE_MS,
                },
            )
            .await
            .expect("positive lock must succeed");
        let fence = locked.task.as_ref().expect("task").fence;
        self.promises.insert(label.to_owned(), locked);

        let err_renew_zero = self
            .driver
            .renew_lease(
                ActorRole::WorkerA,
                RenewLeaseRequest {
                    promise_id,
                    fence,
                    lease_duration_ms: 0,
                },
            )
            .await
            .expect_err("zero renew lease must fail");
        self.last_errors.push(err_renew_zero);

        let err_renew_neg = self
            .driver
            .renew_lease(
                ActorRole::WorkerA,
                RenewLeaseRequest {
                    promise_id,
                    fence,
                    lease_duration_ms: -1,
                },
            )
            .await
            .expect_err("negative renew lease must fail");
        self.last_errors.push(err_renew_neg);
    }

    async fn when_worker_releases_lock(&mut self, label: &str, worker: ActorRole) {
        let promise = self.stored(label).clone();
        let fence = promise.task.as_ref().expect("task").fence;
        self.saved_fence = Some(fence);
        let res = self
            .driver
            .release_lock(
                worker,
                ReleaseLockRequest {
                    promise_id: promise.id,
                    fence,
                },
            )
            .await;
        if let Ok(ref updated) = res {
            self.promises.insert(label.to_owned(), updated.clone());
        }
        self.last_result = Some(res);
    }

    async fn when_workers_lock_concurrently(&mut self, label: &str) {
        let promise_id = self.stored(label).id;
        let outcomes = self
            .driver
            .lock_task_concurrent(
                ActorRole::WorkerA,
                ActorRole::WorkerB,
                LockTaskRequest {
                    promise_id,
                    lease_duration_ms: DEFAULT_LEASE_MS,
                },
            )
            .await;
        self.concurrent_lock_results = Some(outcomes);
    }

    async fn when_worker_locks_task(&mut self, label: &str, worker: ActorRole) {
        let promise_id = self.stored(label).id;
        let res = self
            .driver
            .lock_task(
                worker,
                LockTaskRequest {
                    promise_id,
                    lease_duration_ms: DEFAULT_LEASE_MS,
                },
            )
            .await;
        if let Ok(ref updated) = res {
            self.promises.insert(label.to_owned(), updated.clone());
        }
        self.last_result = Some(res);
    }

    async fn when_lease_expires_before_deadline(&mut self, label: &str) {
        let promise_id = self.stored(label).id;
        self.driver
            .advance_ms(u64::try_from(DEFAULT_LEASE_MS).unwrap_or(0) + 1);
        let res = self.driver.expire_lease(promise_id).await;
        if let Ok(ref updated) = res {
            self.promises.insert(label.to_owned(), updated.clone());
        }
        self.last_result = Some(res);
    }

    async fn when_stale_worker_attempts_renew_after_lease_expiry(&mut self, label: &str) {
        let promise_id = self.stored(label).id;
        let old_fence = self.saved_fence.expect("saved fence");
        self.driver
            .advance_ms(u64::try_from(DEFAULT_LEASE_MS).unwrap_or(0) + 1);
        let res = self
            .driver
            .renew_lease(
                ActorRole::WorkerA,
                RenewLeaseRequest {
                    promise_id,
                    fence: old_fence,
                    lease_duration_ms: DEFAULT_LEASE_MS,
                },
            )
            .await;
        self.last_result = Some(res);
    }

    async fn when_worker_attempts_settle_task(
        &mut self,
        label: &str,
        worker: ActorRole,
        fence: u64,
        status: TaskStatus,
        result: Option<Vec<u8>>,
    ) {
        let promise = self.stored(label).clone();
        let res = self
            .driver
            .settle_task(
                worker,
                SettleTaskRequest {
                    promise_id: promise.id,
                    fence,
                    version: promise.version,
                    status,
                    result: result.map(PromisePayload::binary),
                    retryable: false,
                },
            )
            .await;
        if let Ok(ref updated) = res {
            self.promises.insert(label.to_owned(), updated.clone());
        }
        self.last_result = Some(res);
    }

    async fn when_other_worker_spoofs_locked_task(&mut self, label: &str) {
        let promise = self.stored(label).clone();
        let fence = promise.task.as_ref().expect("task").fence;
        self.last_errors.clear();

        let err_renew = self
            .driver
            .renew_lease(
                ActorRole::WorkerB,
                RenewLeaseRequest {
                    promise_id: promise.id,
                    fence,
                    lease_duration_ms: DEFAULT_LEASE_MS,
                },
            )
            .await
            .expect_err("spoofed renew must fail");
        self.last_errors.push(err_renew);

        let err_child = self
            .driver
            .create_promise(
                ActorRole::WorkerB,
                CreatePromiseRequest {
                    unique_name: self.child_unique_name(&promise, "spoof_child"),
                    root_scope: promise.root_scope.clone(),
                    parent: Some(promise.id),
                    parent_fence: Some(fence),
                    detached: false,
                    action_name: String::from("spoof_action"),
                    version: None,
                    data: PromisePayload::empty(),
                    metadata: BTreeMap::new(),
                    start_at: None,
                    deadline: Some(self.future_deadline()),
                    document: PromiseDocument::None,
                    quarantine_policy: None,
                    ancestry_group_id: None,
                    awaiting_trigger: false,
                    scope: None,
                },
            )
            .await
            .expect_err("spoofed child creation must fail");
        self.last_errors.push(err_child);

        let err_settle = self
            .driver
            .settle_task(
                ActorRole::WorkerB,
                SettleTaskRequest {
                    promise_id: promise.id,
                    fence,
                    version: promise.version,
                    status: TaskStatus::Fulfilled,
                    result: Some(PromisePayload::binary(b"spoofed")),
                    retryable: false,
                },
            )
            .await
            .expect_err("spoofed settle must fail");
        self.last_errors.push(err_settle);
    }

    async fn when_forged_request_claims_worker_a(&mut self, label: &str) {
        let promise = self.stored(label).clone();
        let fence = promise.task.as_ref().expect("task").fence;
        let res = self
            .driver
            .renew_lease_forged(
                ActorRole::WorkerA,
                ActorRole::WorkerB,
                RenewLeaseRequest {
                    promise_id: promise.id,
                    fence,
                    lease_duration_ms: DEFAULT_LEASE_MS,
                },
            )
            .await;
        self.last_result = Some(res);
    }

    async fn when_worker_creates_pending_child(
        &mut self,
        parent_label: &str,
        child_label: &str,
        worker: ActorRole,
        fence: u64,
        detached: bool,
    ) {
        let parent = self.stored(parent_label).clone();
        let child_name = self.child_unique_name(&parent, child_label);
        self.attempted_names
            .insert(child_label.to_owned(), child_name.clone());
        let req = CreatePromiseRequest {
            unique_name: child_name,
            root_scope: parent.root_scope,
            parent: Some(parent.id),
            parent_fence: Some(fence),
            detached,
            action_name: String::from("child_work"),
            version: None,
            data: PromisePayload::binary(b"child-payload"),
            metadata: BTreeMap::new(),
            start_at: None,
            deadline: Some(self.future_deadline()),
            document: PromiseDocument::None,
            quarantine_policy: None,
            ancestry_group_id: None,
            awaiting_trigger: false,
            scope: None,
        };
        let res = self.driver.create_promise(worker, req).await;
        if let Ok(ref child) = res {
            self.promises.insert(child_label.to_owned(), child.clone());
        }
        self.last_result = Some(res);
    }

    async fn when_worker_creates_past_deadline_child(
        &mut self,
        parent_label: &str,
        child_label: &str,
    ) {
        let parent = self.stored(parent_label).clone();
        let fence = parent.task.as_ref().expect("parent task").fence;
        let child_name = self.child_unique_name(&parent, child_label);
        self.attempted_names
            .insert(child_label.to_owned(), child_name.clone());
        let req = CreatePromiseRequest {
            unique_name: child_name,
            root_scope: parent.root_scope,
            parent: Some(parent.id),
            parent_fence: Some(fence),
            detached: false,
            action_name: String::from("instant_child"),
            version: None,
            data: PromisePayload::empty(),
            metadata: BTreeMap::new(),
            start_at: None,
            deadline: Some(self.driver.now_ms()),
            document: PromiseDocument::None,
            quarantine_policy: None,
            ancestry_group_id: None,
            awaiting_trigger: false,
            scope: None,
        };
        let res = self.driver.create_promise(ActorRole::WorkerA, req).await;
        if let Ok(ref child) = res {
            self.promises.insert(child_label.to_owned(), child.clone());
        }
        self.last_result = Some(res);
    }

    async fn when_worker_attempts_invalid_lineage_children(&mut self, parent_label: &str) {
        let parent = self.stored(parent_label).clone();
        let fence = parent.task.as_ref().expect("parent task").fence;
        self.last_errors.clear();

        let cross_root = self
            .driver
            .create_promise(
                ActorRole::WorkerA,
                CreatePromiseRequest {
                    unique_name: self.child_unique_name(&parent, "cross_root_child"),
                    root_scope: self.root_scope("other_root"),
                    parent: Some(parent.id),
                    parent_fence: Some(fence),
                    detached: false,
                    action_name: String::from("bad_root"),
                    version: None,
                    data: PromisePayload::empty(),
                    metadata: BTreeMap::new(),
                    start_at: None,
                    deadline: Some(self.future_deadline()),
                    document: PromiseDocument::None,
                    quarantine_policy: None,
                    ancestry_group_id: None,
                    awaiting_trigger: false,
                    scope: None,
                },
            )
            .await
            .expect_err("different root must fail");
        self.last_errors.push(cross_root);

        let self_parent_name = self.unique_name("self_cycle");
        let self_parent_id = PromiseId::from_unique_name(&self_parent_name);
        let self_cycle = self
            .driver
            .create_promise(
                ActorRole::WorkerA,
                CreatePromiseRequest {
                    unique_name: self_parent_name.clone(),
                    root_scope: self_parent_name,
                    parent: Some(self_parent_id),
                    parent_fence: Some(fence),
                    detached: false,
                    action_name: String::from("self_cycle"),
                    version: None,
                    data: PromisePayload::empty(),
                    metadata: BTreeMap::new(),
                    start_at: None,
                    deadline: Some(self.future_deadline()),
                    document: PromiseDocument::None,
                    quarantine_policy: None,
                    ancestry_group_id: None,
                    awaiting_trigger: false,
                    scope: None,
                },
            )
            .await
            .expect_err("self-parent must fail");
        self.last_errors.push(self_cycle);
    }

    async fn when_caller_settles_taskless_promise(
        &mut self,
        label: &str,
        version: &str,
        status: PromiseStatus,
        result: Option<Vec<u8>>,
    ) {
        let promise_id = self.stored(label).id;
        let res = self
            .driver
            .settle_promise(
                ActorRole::Requester,
                SettlePromiseRequest {
                    promise_id,
                    version: version.to_owned(),
                    status,
                    result: result.map(PromisePayload::binary),
                },
            )
            .await;
        if let Ok(ref settled) = res {
            self.promises.insert(label.to_owned(), settled.clone());
        }
        self.last_result = Some(res);
    }

    async fn when_deadline_passes_and_late_mutations_run(&mut self, label: &str) {
        let promise = self.stored(label).clone();
        let fence = promise.task.as_ref().expect("task").fence;
        self.driver.advance_ms(DEFAULT_DEADLINE_OFFSET_MS + 1);
        self.last_errors.clear();

        let err_renew = self
            .driver
            .renew_lease(
                ActorRole::WorkerA,
                RenewLeaseRequest {
                    promise_id: promise.id,
                    fence,
                    lease_duration_ms: DEFAULT_LEASE_MS,
                },
            )
            .await
            .expect_err("late renew must fail");
        self.last_errors.push(err_renew);

        let err_settle = self
            .driver
            .settle_task(
                ActorRole::WorkerA,
                SettleTaskRequest {
                    promise_id: promise.id,
                    fence,
                    version: promise.version,
                    status: TaskStatus::Fulfilled,
                    result: Some(PromisePayload::binary(b"late")),
                    retryable: false,
                },
            )
            .await
            .expect_err("late settle must fail");
        self.last_errors.push(err_settle);
    }

    async fn when_server_expires_deadline(&mut self, label: &str) {
        let promise_id = self.stored(label).id;
        self.driver.advance_ms(DEFAULT_DEADLINE_OFFSET_MS + 1);
        let res = self.driver.expire_deadline(promise_id).await;
        if let Ok(ref expired) = res {
            self.promises.insert(label.to_owned(), expired.clone());
        }
        self.last_result = Some(res);
    }

    async fn when_actor_cancels_promise(
        &mut self,
        label: &str,
        actor: ActorRole,
        fence: Option<u64>,
    ) {
        let promise_id = self.stored(label).id;
        let res = self
            .driver
            .cancel(
                actor,
                CancelPromiseRequest {
                    promise_id,
                    fence,
                    result: Some(PromisePayload::binary(b"cancelled")),
                },
            )
            .await;
        if let Ok(ref cancelled) = res {
            self.promises.insert(label.to_owned(), cancelled.clone());
        }
        self.last_result = Some(res);
    }

    // -------------------------------------------------------------------------
    // Then steps (all business assertions live here)
    // -------------------------------------------------------------------------

    fn then_taskless_promise_is_created_pending(&self, label: &str, expected_data: &[u8]) {
        let promise = self
            .last_result
            .as_ref()
            .expect("last result")
            .as_ref()
            .expect("create_promise must succeed");
        let expected_name = self.unique_name(label);
        assert_eq!(promise.id, PromiseId::from_unique_name(&expected_name));
        assert_eq!(promise.unique_name, expected_name);
        assert!(promise.parent.is_none());
        assert!(promise.root.is_none());
        assert_eq!(promise.status, PromiseStatus::Pending);
        assert_eq!(promise.version, DEFAULT_TASKLESS_VERSION);
        assert_eq!(
            promise.data_hash,
            PromisePayload::binary(expected_data)
                .compute_blake3_hash()
                .expect("hash expected_data")
        );
        assert!(promise.task.is_none());
        assert!(promise.result.is_none());
    }

    fn then_promise_and_linked_task_are_created_atomically(
        &self,
        label: &str,
        expected_version: &str,
    ) {
        let promise = self
            .last_result
            .as_ref()
            .expect("last result")
            .as_ref()
            .expect("create_task must succeed");
        let expected_name = self.unique_name(label);
        assert_eq!(promise.id, PromiseId::from_unique_name(&expected_name));
        assert!(promise.parent.is_none());
        assert!(promise.root.is_none());
        assert_eq!(promise.status, PromiseStatus::Pending);
        assert_eq!(promise.version, expected_version);

        let task = promise.task.as_ref().expect("linked task must exist");
        assert_eq!(task.id, TaskId::from_promise_name(&expected_name));
        assert_eq!(task.task_name, TaskId::task_name_for(&expected_name));
        assert_eq!(task.status, TaskStatus::Pending);
        assert_eq!(task.fence, 0);
        assert!(task.locked_by.is_none());
        assert!(task.lock_expires_at.is_none());
    }

    fn then_returned_promise_matches_existing_unchanged(&self, label: &str) {
        let expected = self.stored(label);
        let actual = self
            .last_result
            .as_ref()
            .expect("last result")
            .as_ref()
            .expect("idempotent replay must succeed");
        assert_eq!(actual, expected);
    }

    async fn then_all_conflicts_fail_and_existing_is_unchanged(&self, label: &str) {
        assert_eq!(self.last_errors.len(), 4);
        for err in &self.last_errors {
            assert_eq!(err, &PromiseStoreError::ParameterConflict);
        }
        let existing = self.stored(label);
        let reread = self
            .driver
            .get_by_id(existing.id)
            .await
            .expect("read existing")
            .expect("existing promise must remain");
        assert_eq!(&reread, existing);
    }

    fn then_promise_is_born_resolved_with_null_result(&self) {
        let promise = self
            .last_result
            .as_ref()
            .expect("last result")
            .as_ref()
            .expect("past-deadline taskless promise must resolve");
        assert_eq!(promise.status, PromiseStatus::Resolved);
        assert!(promise.result.is_none());
        assert!(promise.task.is_none());
    }

    fn then_last_operation_failed_with(&self, expected: &PromiseStoreError) {
        let err = self
            .last_result
            .as_ref()
            .expect("last result")
            .as_ref()
            .expect_err("operation must fail");
        assert_eq!(err, expected);
    }

    async fn then_no_promise_is_stored_for(&self, label: &str) {
        let name = self
            .attempted_names
            .get(label)
            .cloned()
            .unwrap_or_else(|| self.unique_name(label));
        let stored = self
            .driver
            .get_by_name(&name)
            .await
            .expect("get_by_name must succeed");
        assert!(stored.is_none());
    }

    fn then_task_is_locked_and_renewed_capped_at_deadline(&self, worker: ActorRole) {
        let promise = self
            .last_result
            .as_ref()
            .expect("last result")
            .as_ref()
            .expect("renew must succeed");
        let task = promise.task.as_ref().expect("task");
        assert_eq!(task.status, TaskStatus::Locked);
        assert_eq!(task.fence, self.saved_fence.expect("saved fence"));
        assert_eq!(task.locked_by, Some(self.driver.actor_public_key(worker)));
        let renewed_exp = task.lock_expires_at.expect("lock_expires_at");
        let prev_exp = self.saved_lock_expires_at.expect("prev lock_expires_at");
        assert!(renewed_exp > prev_exp);
        assert!(renewed_exp <= promise.deadline);
    }

    async fn then_all_zero_and_negative_leases_fail_unchanged(&self, label: &str) {
        assert_eq!(self.last_errors.len(), 4);
        for err in &self.last_errors {
            assert_eq!(err, &PromiseStoreError::InvalidLeaseDuration);
        }
        let expected = self.stored(label);
        let current = self
            .driver
            .get_by_id(expected.id)
            .await
            .expect("read")
            .expect("exists");
        assert_eq!(&current, expected);
    }

    fn then_task_is_unlocked_with_incremented_fence(&self) {
        let promise = self
            .last_result
            .as_ref()
            .expect("last result")
            .as_ref()
            .expect("operation must succeed");
        let task = promise.task.as_ref().expect("task");
        assert_eq!(task.status, TaskStatus::Unlocked);
        assert!(task.locked_by.is_none());
        assert!(task.lock_expires_at.is_none());
        assert!(task.fence > self.saved_fence.expect("saved fence"));
    }

    fn then_exactly_one_concurrent_worker_wins(&self) {
        let (first, second) = self
            .concurrent_lock_results
            .as_ref()
            .expect("concurrent lock results");
        let wins = [first.is_ok(), second.is_ok()]
            .into_iter()
            .filter(|ok| *ok)
            .count();
        assert_eq!(wins, 1, "exactly one worker must win the lock");
        let winner = first.as_ref().or(second.as_ref()).expect("one winner");
        let task = winner.task.as_ref().expect("task");
        assert_eq!(task.status, TaskStatus::Locked);
        assert!(task.locked_by.is_some());
        assert!(task.fence >= 1);
    }

    fn then_task_is_locked_by_with_incremented_fence(&self, worker: ActorRole) {
        let promise = self
            .last_result
            .as_ref()
            .expect("last result")
            .as_ref()
            .expect("lock must succeed");
        let task = promise.task.as_ref().expect("task");
        assert_eq!(task.status, TaskStatus::Locked);
        assert_eq!(task.locked_by, Some(self.driver.actor_public_key(worker)));
        assert!(task.lock_expires_at.is_some());
        assert!(task.fence > self.saved_fence.expect("saved fence"));
    }

    async fn then_task_remains_in_status(&self, label: &str, expected_status: TaskStatus) {
        let promise_id = self.stored(label).id;
        let current = self
            .driver
            .get_by_id(promise_id)
            .await
            .expect("read")
            .expect("exists");
        let task = current.task.as_ref().expect("task");
        assert_eq!(task.status, expected_status);
    }

    async fn then_stale_renew_failed_and_task_is_unlocked(&self, label: &str) {
        let err = self
            .last_result
            .as_ref()
            .expect("last result")
            .as_ref()
            .expect_err("stale renew must fail");
        assert_eq!(err, &PromiseStoreError::LeaseExpired);
        let promise_id = self.stored(label).id;
        let current = self
            .driver
            .get_by_id(promise_id)
            .await
            .expect("read")
            .expect("exists");
        let task = current.task.as_ref().expect("task");
        assert_eq!(task.status, TaskStatus::Unlocked);
        assert!(task.locked_by.is_none());
        assert!(task.lock_expires_at.is_none());
        assert!(task.fence > self.saved_fence.expect("old fence"));
    }

    async fn then_worker_b_retains_ownership_and_promise_stays_pending(&self, label: &str) {
        let promise_id = self.stored(label).id;
        let current = self
            .driver
            .get_by_id(promise_id)
            .await
            .expect("read")
            .expect("exists");
        assert_eq!(current.status, PromiseStatus::Pending);
        let task = current.task.as_ref().expect("task");
        assert_eq!(task.status, TaskStatus::Locked);
        assert_eq!(
            task.locked_by,
            Some(self.driver.actor_public_key(ActorRole::WorkerB))
        );
    }

    fn then_all_spoofed_operations_fail_with_not_owner(&self) {
        assert_eq!(self.last_errors.len(), 3);
        for err in &self.last_errors {
            assert_eq!(err, &PromiseStoreError::NotOwner);
        }
    }

    async fn then_promise_state_is_unchanged(&self, label: &str) {
        let expected = self.stored(label);
        let current = self
            .driver
            .get_by_id(expected.id)
            .await
            .expect("read")
            .expect("exists");
        assert_eq!(&current, expected);
    }

    async fn then_parent_is_blocked_preserving_worker_lock(
        &self,
        parent_label: &str,
        child_labels: &[&str],
        worker: ActorRole,
    ) {
        let parent_id = self.stored(parent_label).id;
        let current_parent = self
            .driver
            .get_by_id(parent_id)
            .await
            .expect("read parent")
            .expect("parent exists");
        let task = current_parent.task.as_ref().expect("parent task");
        assert_eq!(task.status, TaskStatus::Blocked);
        assert_eq!(task.locked_by, Some(self.driver.actor_public_key(worker)));
        assert_eq!(task.fence, self.saved_fence.expect("preserved fence"));
        assert_eq!(task.lock_expires_at, self.saved_lock_expires_at);

        for label in child_labels {
            let child = self.stored(label);
            assert_eq!(child.parent, Some(parent_id));
            assert_eq!(child.root, Some(parent_id));
            assert_eq!(child.status, PromiseStatus::Pending);
        }
    }

    async fn then_blocked_parent_cleared_lock_and_rejects_new_lock(&self, parent_label: &str) {
        let parent_id = self.stored(parent_label).id;
        let current = self
            .driver
            .get_by_id(parent_id)
            .await
            .expect("read parent")
            .expect("parent exists");
        let task = current.task.as_ref().expect("parent task");
        assert_eq!(task.status, TaskStatus::Blocked);
        assert!(task.locked_by.is_none());
        assert!(task.lock_expires_at.is_none());
        assert!(task.fence > self.saved_fence.expect("previous fence"));

        let lock_err = self
            .driver
            .lock_task(
                ActorRole::WorkerB,
                LockTaskRequest {
                    promise_id: parent_id,
                    lease_duration_ms: DEFAULT_LEASE_MS,
                },
            )
            .await
            .expect_err("another worker must not lock blocked parent");
        assert_eq!(lock_err, PromiseStoreError::BlockedByPendingChildren);
    }

    async fn then_parent_returned_to_locked_with_intact_lock(
        &self,
        parent_label: &str,
        worker: ActorRole,
    ) {
        let parent_id = self.stored(parent_label).id;
        let current = self
            .driver
            .get_by_id(parent_id)
            .await
            .expect("read parent")
            .expect("parent exists");
        let task = current.task.as_ref().expect("parent task");
        assert_eq!(task.status, TaskStatus::Locked);
        assert_eq!(task.locked_by, Some(self.driver.actor_public_key(worker)));
        assert_eq!(task.fence, self.saved_fence.expect("saved fence"));
        assert_eq!(task.lock_expires_at, self.saved_lock_expires_at);
    }

    async fn then_parent_moved_to_pending_with_incremented_fence(&self, parent_label: &str) {
        let parent_id = self.stored(parent_label).id;
        let current = self
            .driver
            .get_by_id(parent_id)
            .await
            .expect("read parent")
            .expect("parent exists");
        let task = current.task.as_ref().expect("parent task");
        assert_eq!(task.status, TaskStatus::Pending);
        assert!(task.locked_by.is_none());
        assert!(task.lock_expires_at.is_none());
        assert!(task.fence > self.saved_fence.expect("previous fence"));
    }

    async fn then_detached_child_is_pending_and_parent_can_settle(
        &mut self,
        parent_label: &str,
        child_label: &str,
    ) {
        let parent = self.stored(parent_label).clone();
        let child = self.stored(child_label);
        assert!(child.detached);
        assert_eq!(child.status, PromiseStatus::Pending);
        assert_eq!(child.parent, Some(parent.id));
        assert_eq!(child.root, Some(parent.id));

        let current_parent = self
            .driver
            .get_by_id(parent.id)
            .await
            .expect("read parent")
            .expect("parent exists");
        let task = current_parent.task.as_ref().expect("parent task");
        assert_eq!(task.status, TaskStatus::Locked);

        let settled = self
            .driver
            .settle_task(
                ActorRole::WorkerA,
                SettleTaskRequest {
                    promise_id: parent.id,
                    fence: task.fence,
                    version: parent.version,
                    status: TaskStatus::Fulfilled,
                    result: Some(PromisePayload::binary(b"parent-ok")),
                    retryable: false,
                },
            )
            .await
            .expect("parent with only detached child must settle");
        assert_eq!(settled.status, PromiseStatus::Resolved);
    }

    fn then_all_lineage_errors_fail_with_invalid_lineage(&self) {
        assert_eq!(self.last_errors.len(), 2);
        for err in &self.last_errors {
            assert_eq!(err, &PromiseStoreError::InvalidLineage);
        }
    }

    fn then_promise_settled_with(&self, expected_status: PromiseStatus, expected_result: &[u8]) {
        let promise = self
            .last_result
            .as_ref()
            .expect("last result")
            .as_ref()
            .expect("settlement must succeed");
        assert_eq!(promise.status, expected_status);
        assert_eq!(
            promise.result.as_ref(),
            Some(&PromisePayload::binary(expected_result))
        );
    }

    fn then_task_and_promise_settled_atomically(
        &self,
        expected_task_status: TaskStatus,
        expected_promise_status: PromiseStatus,
        expected_result: &[u8],
    ) {
        let promise = self
            .last_result
            .as_ref()
            .expect("last result")
            .as_ref()
            .expect("settle_task must succeed");
        assert_eq!(promise.status, expected_promise_status);
        assert_eq!(
            promise.result.as_ref(),
            Some(&PromisePayload::binary(expected_result))
        );
        let task = promise.task.as_ref().expect("task");
        assert_eq!(task.status, expected_task_status);
        assert!(task.locked_by.is_none());
        assert!(task.lock_expires_at.is_none());
    }

    async fn then_already_settled_is_returned_and_record_stays_readable(&self, label: &str) {
        let expected = self.stored(label).clone();
        let err = self
            .last_result
            .as_ref()
            .expect("last result")
            .as_ref()
            .expect_err("operation on settled promise must fail");
        assert_eq!(
            err,
            &PromiseStoreError::AlreadySettled(Box::new(expected.clone()))
        );
        let reread = self
            .driver
            .get_by_id(expected.id)
            .await
            .expect("read")
            .expect("settled promise must stay durable");
        assert_eq!(reread, expected);
    }

    async fn then_overdue_promise_timed_out_and_late_mutations_failed(&self, label: &str) {
        assert_eq!(self.last_errors.len(), 2);
        for err in &self.last_errors {
            assert_eq!(err, &PromiseStoreError::DeadlineExpired);
        }
        let promise_id = self.stored(label).id;
        let current = self
            .driver
            .get_by_id(promise_id)
            .await
            .expect("read")
            .expect("exists");
        assert_eq!(current.status, PromiseStatus::RejectedTimeout);
        let task = current.task.as_ref().expect("task");
        assert_eq!(task.status, TaskStatus::Expired);
        assert!(task.locked_by.is_none());
        assert!(task.lock_expires_at.is_none());
        assert!(task.fence > self.saved_fence.unwrap_or(0));
    }

    fn then_task_expired_and_promise_timed_out(&self) {
        let promise = self
            .last_result
            .as_ref()
            .expect("last result")
            .as_ref()
            .expect("expire_deadline must succeed");
        assert_eq!(promise.status, PromiseStatus::RejectedTimeout);
        let task = promise.task.as_ref().expect("task");
        assert_eq!(task.status, TaskStatus::Expired);
        assert!(task.locked_by.is_none());
        assert!(task.lock_expires_at.is_none());
        assert!(task.fence > self.saved_fence.unwrap_or(0));
    }

    async fn then_cancel_cascaded_to_pending_only(
        &self,
        parent_label: &str,
        pending_child_label: &str,
        resolved_child_label: &str,
    ) {
        let parent_id = self.stored(parent_label).id;
        let child1_id = self.stored(pending_child_label).id;
        let child2_expected = self.stored(resolved_child_label).clone();

        let parent = self
            .driver
            .get_by_id(parent_id)
            .await
            .expect("read parent")
            .expect("parent exists");
        assert_eq!(parent.status, PromiseStatus::RejectedCancelled);
        let parent_task = parent.task.as_ref().expect("parent task");
        assert_eq!(parent_task.status, TaskStatus::Cancelled);
        assert!(parent_task.locked_by.is_none());
        assert!(parent_task.lock_expires_at.is_none());
        assert!(parent_task.fence > self.saved_fence.unwrap_or(0));

        let child1 = self
            .driver
            .get_by_id(child1_id)
            .await
            .expect("read child1")
            .expect("child1 exists");
        assert_eq!(child1.status, PromiseStatus::RejectedCancelled);

        let child2 = self
            .driver
            .get_by_id(child2_expected.id)
            .await
            .expect("read child2")
            .expect("child2 exists");
        assert_eq!(child2, child2_expected);

        let late_renew = self
            .driver
            .renew_lease(
                ActorRole::WorkerA,
                RenewLeaseRequest {
                    promise_id: parent_id,
                    fence: self.saved_fence.unwrap_or(1),
                    lease_duration_ms: DEFAULT_LEASE_MS,
                },
            )
            .await;
        assert!(late_renew.is_err());
    }

    async fn then_child_cancelled_and_parent_unblocked_with_sibling_intact(
        &self,
        parent_label: &str,
        cancelled_child_label: &str,
        resolved_child_label: &str,
    ) {
        let child1 = self
            .driver
            .get_by_id(self.stored(cancelled_child_label).id)
            .await
            .expect("read child1")
            .expect("child1 exists");
        assert_eq!(child1.status, PromiseStatus::RejectedCancelled);

        let child2_expected = self.stored(resolved_child_label);
        let child2 = self
            .driver
            .get_by_id(child2_expected.id)
            .await
            .expect("read child2")
            .expect("child2 exists");
        assert_eq!(&child2, child2_expected);

        let parent = self
            .driver
            .get_by_id(self.stored(parent_label).id)
            .await
            .expect("read parent")
            .expect("parent exists");
        assert_eq!(parent.status, PromiseStatus::Pending);
        let parent_task = parent.task.as_ref().expect("parent task");
        assert_eq!(parent_task.status, TaskStatus::Locked);
    }

    async fn then_worker_cancelled_task_and_descendants(
        &self,
        parent_label: &str,
        child_label: &str,
    ) {
        let parent = self
            .driver
            .get_by_id(self.stored(parent_label).id)
            .await
            .expect("read parent")
            .expect("parent exists");
        assert_eq!(parent.status, PromiseStatus::RejectedCancelled);
        let task = parent.task.as_ref().expect("parent task");
        assert_eq!(task.status, TaskStatus::Cancelled);
        assert!(task.locked_by.is_none());
        assert!(task.lock_expires_at.is_none());
        assert!(task.fence > self.saved_fence.unwrap_or(0));

        let child = self
            .driver
            .get_by_id(self.stored(child_label).id)
            .await
            .expect("read child")
            .expect("child exists");
        assert_eq!(child.status, PromiseStatus::RejectedCancelled);
    }

    async fn when_requester_creates_taskless_promise_with_future_deadline(
        &mut self,
        label: &str,
        data: &[u8],
    ) {
        let deadline = self.future_deadline();
        self.when_requester_creates_taskless_promise(label, data, Some(deadline))
            .await;
    }

    async fn when_requester_creates_taskless_promise_at_current_time(
        &mut self,
        label: &str,
        data: &[u8],
    ) {
        let now = self.driver.now_ms();
        self.when_requester_creates_taskless_promise(label, data, Some(now))
            .await;
    }

    async fn when_requester_creates_task_with_future_deadline(
        &mut self,
        label: &str,
        version: &str,
        data: &[u8],
    ) {
        let deadline = self.future_deadline();
        self.when_requester_creates_task(label, version, data, Some(deadline))
            .await;
    }

    async fn when_requester_creates_task_at_current_time(
        &mut self,
        label: &str,
        version: &str,
        data: &[u8],
    ) {
        let now = self.driver.now_ms();
        self.when_requester_creates_task(label, version, data, Some(now))
            .await;
    }

    async fn when_worker_attempts_settle_task_with_saved_fence(
        &mut self,
        label: &str,
        worker: ActorRole,
        status: TaskStatus,
        result: Option<Vec<u8>>,
    ) {
        let fence = self.saved_fence.expect("saved fence must exist");
        self.when_worker_attempts_settle_task(label, worker, fence, status, result)
            .await;
    }

    async fn when_worker_creates_pending_child_with_saved_fence(
        &mut self,
        parent_label: &str,
        child_label: &str,
        worker: ActorRole,
        detached: bool,
    ) {
        let fence = self.saved_fence.expect("saved fence must exist");
        self.when_worker_creates_pending_child(parent_label, child_label, worker, fence, detached)
            .await;
    }

    async fn when_caller_settles_taskless_promise_with_stored_version(
        &mut self,
        label: &str,
        status: PromiseStatus,
        result: Option<Vec<u8>>,
    ) {
        let version = self.stored(label).version.clone();
        self.when_caller_settles_taskless_promise(label, &version, status, result)
            .await;
    }

    async fn when_actor_cancels_promise_with_saved_fence(&mut self, label: &str, actor: ActorRole) {
        let fence = self.saved_fence.expect("saved fence must exist");
        self.when_actor_cancels_promise(label, actor, Some(fence))
            .await;
    }
}

/// Async fixture owning one lifecycle protocol driver instance.
struct LifecycleFixture<D> {
    driver: D,
}

impl<D: Default + PromiseLifecycleProtocol> AsyncFixture for LifecycleFixture<D> {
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

/// Executable specification for Story 1 Feature 01: Promise and task lifecycle.
struct PromiseLifecycleSpec<'a, D: PromiseLifecycleProtocol> {
    dsl: PromiseLifecycleDsl<'a, D>,
}

impl<'a, D: PromiseLifecycleProtocol> Deref for PromiseLifecycleSpec<'a, D> {
    type Target = PromiseLifecycleDsl<'a, D>;

    fn deref(&self) -> &Self::Target {
        &self.dsl
    }
}

impl<D: PromiseLifecycleProtocol> DerefMut for PromiseLifecycleSpec<'_, D> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.dsl
    }
}

#[specification(tests = lifecycle_cases, async_fixture)]
impl<'a, D> PromiseLifecycleSpec<'a, D>
where
    D: PromiseLifecycleProtocol,
{
    pub(crate) fn new(fixture: &'a mut LifecycleFixture<D>) -> Self {
        Self {
            dsl: PromiseLifecycleDsl::new(&mut fixture.driver),
        }
    }

    #[scenario]
    #[valtron::test]
    pub async fn creating_a_new_taskless_promise_with_a_future_deadline_succeeds(&mut self) {
        self.given_the_durable_store_is_ready();
        self.when_requester_creates_taskless_promise_with_future_deadline("order", b"hello")
            .await;
        self.then_taskless_promise_is_created_pending("order", b"hello");
    }

    #[scenario]
    #[valtron::test]
    pub async fn creating_a_new_task_with_a_future_deadline_creates_both_promise_and_task_atomically(
        &mut self,
    ) {
        self.given_the_durable_store_is_ready();
        self.when_requester_creates_task_with_future_deadline("job", DEFAULT_VERSION, b"input")
            .await;
        self.then_promise_and_linked_task_are_created_atomically("job", DEFAULT_VERSION);
    }

    #[scenario]
    #[valtron::test]
    pub async fn creating_a_promise_or_task_with_an_existing_unique_name_and_matching_parameters_is_idempotent(
        &mut self,
    ) {
        self.given_a_pending_taskless_promise("dup").await;
        self.when_another_caller_replays_matching_promise("dup")
            .await;
        self.then_returned_promise_matches_existing_unchanged("dup");
    }

    #[scenario]
    #[valtron::test]
    pub async fn creating_a_promise_or_task_with_an_existing_unique_name_and_different_parameters_fails(
        &mut self,
    ) {
        self.given_a_pending_taskless_promise("conflict").await;
        self.when_another_caller_creates_conflicting_variants("conflict")
            .await;
        self.then_all_conflicts_fail_and_existing_is_unchanged("conflict")
            .await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn creating_a_promise_or_task_with_an_existing_settled_unique_name_and_matching_parameters_returns_the_settled_record(
        &mut self,
    ) {
        self.given_a_resolved_taskless_promise("settled", b"ok")
            .await;
        self.when_another_caller_replays_matching_promise("settled")
            .await;
        self.then_returned_promise_matches_existing_unchanged("settled");
    }

    #[scenario]
    #[valtron::test]
    pub async fn creating_a_taskless_promise_with_a_past_deadline_resolves_immediately(&mut self) {
        self.given_the_durable_store_is_ready();
        self.when_requester_creates_taskless_promise_at_current_time("past_promise", b"data")
            .await;
        self.then_promise_is_born_resolved_with_null_result();
    }

    #[scenario]
    #[valtron::test]
    pub async fn creating_a_task_with_a_past_deadline_fails(&mut self) {
        self.given_the_durable_store_is_ready();
        self.when_requester_creates_task_at_current_time("past_task", DEFAULT_VERSION, b"data")
            .await;
        self.then_last_operation_failed_with(&PromiseStoreError::PastDeadline);
        self.then_no_promise_is_stored_for("past_task").await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn worker_locks_a_pending_task_and_renews_its_lease(&mut self) {
        self.given_a_pending_task("lockable").await;
        self.when_worker_locks_and_renews_task("lockable", ActorRole::WorkerA)
            .await;
        self.then_task_is_locked_and_renewed_capped_at_deadline(ActorRole::WorkerA);
    }

    #[scenario]
    #[valtron::test]
    pub async fn locking_or_renewing_a_task_with_a_zero_lease_duration_fails_unchanged(&mut self) {
        self.given_a_pending_task("zero_lease").await;
        self.when_worker_attempts_zero_and_negative_lease("zero_lease")
            .await;
        self.then_all_zero_and_negative_leases_fail_unchanged("zero_lease")
            .await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn owning_worker_explicitly_releases_a_locked_task_back_to_unlocked(&mut self) {
        self.given_a_locked_task("releasable", ActorRole::WorkerA)
            .await;
        self.when_worker_releases_lock("releasable", ActorRole::WorkerA)
            .await;
        self.then_task_is_unlocked_with_incremented_fence();
    }

    #[scenario]
    #[valtron::test]
    pub async fn concurrent_lock_attempts_allow_only_one_worker_to_win(&mut self) {
        self.given_a_pending_task("contested").await;
        self.when_workers_lock_concurrently("contested").await;
        self.then_exactly_one_concurrent_worker_wins();
    }

    #[scenario]
    #[valtron::test]
    pub async fn worker_locks_an_unlocked_task_after_a_previous_lease_expired(&mut self) {
        self.given_an_unlocked_task_after_lease_expiry("reclaimable")
            .await;
        self.when_worker_locks_task("reclaimable", ActorRole::WorkerB)
            .await;
        self.then_task_is_locked_by_with_incremented_fence(ActorRole::WorkerB);
    }

    #[scenario]
    #[valtron::test]
    pub async fn worker_cannot_lock_a_blocked_task(&mut self) {
        self.given_a_blocked_parent_with_pending_child("parent", "child", ActorRole::WorkerA)
            .await;
        self.when_worker_locks_task("parent", ActorRole::WorkerB)
            .await;
        self.then_last_operation_failed_with(&PromiseStoreError::BlockedByPendingChildren);
        self.then_task_remains_in_status("parent", TaskStatus::Blocked)
            .await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn server_unlocks_a_locked_task_and_increments_fence_when_lock_expires_at_passes(
        &mut self,
    ) {
        self.given_a_locked_task("expiring_lock", ActorRole::WorkerA)
            .await;
        self.when_lease_expires_before_deadline("expiring_lock")
            .await;
        self.then_task_is_unlocked_with_incremented_fence();
    }

    #[scenario]
    #[valtron::test]
    pub async fn stale_worker_renew_fails_immediately_once_lock_expires_at_passes(&mut self) {
        self.given_a_locked_task("stale_renew", ActorRole::WorkerA)
            .await;
        self.when_stale_worker_attempts_renew_after_lease_expiry("stale_renew")
            .await;
        self.then_stale_renew_failed_and_task_is_unlocked("stale_renew")
            .await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn stale_worker_settle_fails_after_another_worker_locks_the_task(&mut self) {
        self.given_worker_b_took_over_after_worker_a_lost_lease("takeover")
            .await;
        self.when_worker_attempts_settle_task_with_saved_fence(
            "takeover",
            ActorRole::WorkerA,
            TaskStatus::Fulfilled,
            Some(b"stale".to_vec()),
        )
        .await;
        self.then_last_operation_failed_with(&PromiseStoreError::NotOwner);
        self.then_worker_b_retains_ownership_and_promise_stays_pending("takeover")
            .await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn worker_cannot_settle_a_pending_or_unlocked_task_without_locking_it_first(
        &mut self,
    ) {
        self.given_a_pending_task("unlocked_settle").await;
        self.when_worker_attempts_settle_task(
            "unlocked_settle",
            ActorRole::WorkerA,
            0,
            TaskStatus::Fulfilled,
            Some(b"nope".to_vec()),
        )
        .await;
        self.then_last_operation_failed_with(&PromiseStoreError::NotLocked);
    }

    #[scenario]
    #[valtron::test]
    pub async fn another_worker_cannot_spoof_a_locked_task_using_the_current_fence(&mut self) {
        self.given_a_locked_task("spoof_target", ActorRole::WorkerA)
            .await;
        self.when_other_worker_spoofs_locked_task("spoof_target")
            .await;
        self.then_all_spoofed_operations_fail_with_not_owner();
    }

    #[scenario]
    #[valtron::test]
    pub async fn forged_or_invalidly_signed_request_claiming_another_actors_public_key_fails(
        &mut self,
    ) {
        self.given_a_locked_task("forged_target", ActorRole::WorkerA)
            .await;
        self.when_forged_request_claims_worker_a("forged_target")
            .await;
        self.then_last_operation_failed_with(&PromiseStoreError::InvalidSignature);
        self.then_promise_state_is_unchanged("forged_target").await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn creating_one_or_more_pending_children_marks_the_parent_blocked_while_keeping_the_owning_workers_lock(
        &mut self,
    ) {
        self.given_a_locked_task("parent", ActorRole::WorkerA).await;
        self.when_worker_creates_pending_child_with_saved_fence(
            "parent",
            "child1",
            ActorRole::WorkerA,
            false,
        )
        .await;
        self.when_worker_creates_pending_child_with_saved_fence(
            "parent",
            "child2",
            ActorRole::WorkerA,
            false,
        )
        .await;
        self.then_parent_is_blocked_preserving_worker_lock(
            "parent",
            &["child1", "child2"],
            ActorRole::WorkerA,
        )
        .await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn blocked_parent_cannot_settle_while_any_child_remains_pending(&mut self) {
        self.given_a_blocked_parent_with_pending_child("parent", "child", ActorRole::WorkerA)
            .await;
        self.when_worker_attempts_settle_task_with_saved_fence(
            "parent",
            ActorRole::WorkerA,
            TaskStatus::Fulfilled,
            Some(b"early".to_vec()),
        )
        .await;
        self.then_last_operation_failed_with(&PromiseStoreError::BlockedByPendingChildren);
    }

    #[scenario]
    #[valtron::test]
    pub async fn lease_expiry_while_blocked_clears_worker_ownership_and_keeps_the_parent_blocked(
        &mut self,
    ) {
        self.given_a_blocked_parent_with_pending_child_task("parent", "child", ActorRole::WorkerA)
            .await;
        self.when_lease_expires_before_deadline("parent").await;
        self.then_blocked_parent_cleared_lock_and_rejects_new_lock("parent")
            .await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn settling_the_last_pending_child_returns_a_live_locked_parent_to_locked(&mut self) {
        self.given_a_blocked_parent_with_pending_child("parent", "child1", ActorRole::WorkerA)
            .await;
        self.when_caller_settles_taskless_promise_with_stored_version(
            "child1",
            PromiseStatus::Resolved,
            Some(b"ok".to_vec()),
        )
        .await;
        self.then_parent_returned_to_locked_with_intact_lock("parent", ActorRole::WorkerA)
            .await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn settling_the_last_pending_child_moves_an_unlocked_blocked_parent_to_pending(
        &mut self,
    ) {
        self.given_a_blocked_parent_with_null_lock_and_pending_child("parent", "child1")
            .await;
        self.when_caller_settles_taskless_promise_with_stored_version(
            "child1",
            PromiseStatus::Resolved,
            Some(b"ok".to_vec()),
        )
        .await;
        self.then_parent_moved_to_pending_with_incremented_fence("parent")
            .await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn settling_one_of_two_pending_children_keeps_the_parent_blocked_until_both_settle(
        &mut self,
    ) {
        self.given_a_blocked_parent_with_two_pending_children(
            "parent",
            "child1",
            "child2",
            ActorRole::WorkerA,
        )
        .await;
        self.when_caller_settles_taskless_promise_with_stored_version(
            "child1",
            PromiseStatus::Resolved,
            Some(b"1".to_vec()),
        )
        .await;
        self.then_task_remains_in_status("parent", TaskStatus::Blocked)
            .await;
        self.when_caller_settles_taskless_promise_with_stored_version(
            "child2",
            PromiseStatus::Resolved,
            Some(b"2".to_vec()),
        )
        .await;
        self.then_parent_returned_to_locked_with_intact_lock("parent", ActorRole::WorkerA)
            .await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn creating_an_already_settled_child_does_not_block_the_parent(&mut self) {
        self.given_a_locked_task("parent", ActorRole::WorkerA).await;
        self.when_worker_creates_past_deadline_child("parent", "instant_child")
            .await;
        self.then_promise_is_born_resolved_with_null_result();
        self.then_task_remains_in_status("parent", TaskStatus::Locked)
            .await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn creating_a_detached_child_does_not_block_the_parent(&mut self) {
        self.given_a_locked_task("parent", ActorRole::WorkerA).await;
        self.when_worker_creates_pending_child_with_saved_fence(
            "parent",
            "detached_child",
            ActorRole::WorkerA,
            true,
        )
        .await;
        self.then_detached_child_is_pending_and_parent_can_settle("parent", "detached_child")
            .await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn stale_worker_cannot_create_a_child_under_a_parent_task(&mut self) {
        self.given_worker_b_took_over_after_worker_a_lost_lease("parent")
            .await;
        self.when_worker_creates_pending_child_with_saved_fence(
            "parent",
            "stale_child",
            ActorRole::WorkerA,
            false,
        )
        .await;
        self.then_last_operation_failed_with(&PromiseStoreError::NotOwner);
        self.then_no_promise_is_stored_for("stale_child").await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn parent_task_cannot_create_a_child_under_a_different_root_or_create_a_parent_cycle(
        &mut self,
    ) {
        self.given_a_locked_task("parent", ActorRole::WorkerA).await;
        self.when_worker_attempts_invalid_lineage_children("parent")
            .await;
        self.then_all_lineage_errors_fail_with_invalid_lineage();
    }

    #[scenario]
    #[valtron::test]
    pub async fn caller_settles_a_taskless_promise_into_resolved_with_matching_version(&mut self) {
        self.given_a_pending_taskless_promise("resolve_me").await;
        self.when_caller_settles_taskless_promise_with_stored_version(
            "resolve_me",
            PromiseStatus::Resolved,
            Some(b"success".to_vec()),
        )
        .await;
        self.then_promise_settled_with(PromiseStatus::Resolved, b"success");
    }

    #[scenario]
    #[valtron::test]
    pub async fn caller_settles_a_taskless_promise_into_rejected_failed_with_failure_details(
        &mut self,
    ) {
        self.given_a_pending_taskless_promise("fail_me").await;
        self.when_caller_settles_taskless_promise_with_stored_version(
            "fail_me",
            PromiseStatus::RejectedFailed,
            Some(b"boom".to_vec()),
        )
        .await;
        self.then_promise_settled_with(PromiseStatus::RejectedFailed, b"boom");
    }

    #[scenario]
    #[valtron::test]
    pub async fn taskless_promise_rejects_settlement_with_a_mismatched_version(&mut self) {
        self.given_a_pending_taskless_promise("versioned").await;
        self.when_caller_settles_taskless_promise(
            "versioned",
            "0.0.2",
            PromiseStatus::Resolved,
            Some(b"bad".to_vec()),
        )
        .await;
        self.then_last_operation_failed_with(&PromiseStoreError::VersionMismatch);
        self.then_promise_state_is_unchanged("versioned").await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn task_backed_promise_rejects_direct_taskless_settlement(&mut self) {
        self.given_a_pending_task("task_backed").await;
        self.when_caller_settles_taskless_promise_with_stored_version(
            "task_backed",
            PromiseStatus::Resolved,
            Some(b"bypass".to_vec()),
        )
        .await;
        self.then_last_operation_failed_with(&PromiseStoreError::DirectTasklessSettleForbidden);
        self.then_promise_state_is_unchanged("task_backed").await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn owning_worker_fulfills_a_locked_task(&mut self) {
        self.given_a_locked_task("fulfill_task", ActorRole::WorkerA)
            .await;
        self.when_worker_attempts_settle_task_with_saved_fence(
            "fulfill_task",
            ActorRole::WorkerA,
            TaskStatus::Fulfilled,
            Some(b"answer".to_vec()),
        )
        .await;
        self.then_task_and_promise_settled_atomically(
            TaskStatus::Fulfilled,
            PromiseStatus::Resolved,
            b"answer",
        );
    }

    #[scenario]
    #[valtron::test]
    pub async fn owning_worker_fails_a_locked_task(&mut self) {
        self.given_a_locked_task("fail_task", ActorRole::WorkerA)
            .await;
        self.when_worker_attempts_settle_task_with_saved_fence(
            "fail_task",
            ActorRole::WorkerA,
            TaskStatus::Failed,
            Some(b"err-detail".to_vec()),
        )
        .await;
        self.then_task_and_promise_settled_atomically(
            TaskStatus::Failed,
            PromiseStatus::RejectedFailed,
            b"err-detail",
        );
    }

    #[scenario]
    #[valtron::test]
    pub async fn settling_an_already_settled_promise_returns_already_settled_without_modifying_state(
        &mut self,
    ) {
        self.given_a_resolved_taskless_promise("final", b"original")
            .await;
        self.when_caller_settles_taskless_promise_with_stored_version(
            "final",
            PromiseStatus::RejectedFailed,
            Some(b"second".to_vec()),
        )
        .await;
        self.then_already_settled_is_returned_and_record_stays_readable("final")
            .await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn client_cannot_directly_set_rejected_timeout(&mut self) {
        self.given_a_pending_taskless_promise("no_client_timeout")
            .await;
        self.when_caller_settles_taskless_promise_with_stored_version(
            "no_client_timeout",
            PromiseStatus::RejectedTimeout,
            None,
        )
        .await;
        self.then_last_operation_failed_with(&PromiseStoreError::InvalidSettlementStatus);
        self.then_promise_state_is_unchanged("no_client_timeout")
            .await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn overdue_promise_times_out_and_rejects_any_late_mutation(&mut self) {
        self.given_a_locked_task("overdue", ActorRole::WorkerA)
            .await;
        self.when_deadline_passes_and_late_mutations_run("overdue")
            .await;
        self.then_overdue_promise_timed_out_and_late_mutations_failed("overdue")
            .await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn pending_unlocked_or_blocked_overdue_task_expires_when_deadline_passes(&mut self) {
        self.given_a_pending_task("overdue_pending").await;
        self.when_server_expires_deadline("overdue_pending").await;
        self.then_task_expired_and_promise_timed_out();
    }

    #[scenario]
    #[valtron::test]
    pub async fn requester_cancels_a_parent_promise_and_cascades_downward_to_pending_descendants_only(
        &mut self,
    ) {
        self.given_a_parent_with_pending_and_resolved_children("parent", "child1", "child2")
            .await;
        self.when_actor_cancels_promise("parent", ActorRole::Requester, None)
            .await;
        self.then_cancel_cascaded_to_pending_only("parent", "child1", "child2")
            .await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn cancelling_a_child_leaves_its_parent_and_siblings_intact_and_helps_unblock_the_parent(
        &mut self,
    ) {
        self.given_a_parent_with_pending_and_resolved_children("parent", "child1", "child2")
            .await;
        self.when_actor_cancels_promise("child1", ActorRole::Requester, None)
            .await;
        self.then_child_cancelled_and_parent_unblocked_with_sibling_intact(
            "parent", "child1", "child2",
        )
        .await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn owning_worker_cancels_its_own_locked_or_blocked_task(&mut self) {
        self.given_a_blocked_parent_with_pending_child("parent", "child", ActorRole::WorkerA)
            .await;
        self.when_actor_cancels_promise_with_saved_fence("parent", ActorRole::WorkerA)
            .await;
        self.then_worker_cancelled_task_and_descendants("parent", "child")
            .await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn unauthorized_caller_cannot_cancel_another_requesters_promise(&mut self) {
        self.given_a_locked_task("protected", ActorRole::WorkerA)
            .await;
        self.when_actor_cancels_promise("protected", ActorRole::UnrelatedCaller, None)
            .await;
        self.then_last_operation_failed_with(&PromiseStoreError::UnauthorizedCancel);
        self.then_promise_state_is_unchanged("protected").await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn cancelling_an_already_settled_promise_returns_already_settled(&mut self) {
        self.given_a_resolved_taskless_promise("settled_cancel", b"done")
            .await;
        self.when_actor_cancels_promise("settled_cancel", ActorRole::Requester, None)
            .await;
        self.then_already_settled_is_returned_and_record_stays_readable("settled_cancel")
            .await;
    }
}

type MemoryLifecycleFixture = LifecycleFixture<MemoryPromiseDriver>;
lifecycle_cases!(memory, MemoryLifecycleFixture);
