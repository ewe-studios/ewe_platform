//! Unit tests, `proptest` naming invariants (`L1`–`L9`, `I1`–`I7`), Resonate-inspired
//! conformance property oracle (`WF1`–`WF6`, `CS1`–`CS4`, `MT1`–`MT5`), and the
//! seven edge-case categories for durable promises and tasks.

use crate::infra::fixtures::promise_fixture::PromiseFixture;
use crate::infra::helpers::promise_signer::TestActorSigner;
use core::task::{Context, Poll, Waker};
use foundation_compact::crypto::{ActorSigner, RequestSignature};
use foundation_compact::uuid::UuidV8;
use foundation_core::durable::promises::shared::{
    CancelPromiseRequest, CompactId, CreatePromiseRequest, CreateTaskRequest, IntentKey,
    LockTaskRequest, MemoryPromiseStore, NameLimits, NameSegment, Promise, PromiseConfig,
    PromiseDocument, PromiseId, PromiseName, PromisePayload, PromiseStatus, PromiseStore,
    PromiseStoreError, ReleaseLockRequest, RenewLeaseRequest, SettlePromiseRequest,
    SettleTaskRequest, SignedRequest, TaskStatus,
};
use foundation_core::durable::promises::valtron::DurablePromises;
use foundation_core::valtron::valtron_test;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::task::Wake;

struct CountingWaker {
    wakes: AtomicUsize,
}

impl CountingWaker {
    fn new() -> Arc<Self> {
        Arc::new(Self {
            wakes: AtomicUsize::new(0),
        })
    }

    fn count(&self) -> usize {
        self.wakes.load(Ordering::SeqCst)
    }
}

impl Wake for CountingWaker {
    fn wake(self: Arc<Self>) {
        self.wakes.fetch_add(1, Ordering::SeqCst);
    }

    fn wake_by_ref(self: &Arc<Self>) {
        self.wakes.fetch_add(1, Ordering::SeqCst);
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
// Edge-Case Category 1: Exact boundary ticks (deadline - 1 vs deadline,
// lock_expires_at - 1 vs lock_expires_at)
// =========================================================================

#[valtron_test]
async fn edge_case_1_exact_deadline_and_lease_boundary_ticks() {
    let fixture = PromiseFixture::new();
    let start = fixture.now_ms();
    let deadline = start + 1_000;

    // Taskless promise settles at deadline - 1.
    let p_ok = fixture
        .store
        .create_promise(sign_root_promise(
            &fixture.requester,
            "tick_deadline_ok",
            b"ok",
            Some(deadline),
        ))
        .await
        .expect("create p_ok")
        .into_promise();

    // Second taskless promise expires at exact deadline.
    let p_exp = fixture
        .store
        .create_promise(sign_root_promise(
            &fixture.requester,
            "tick_deadline_exp",
            b"exp",
            Some(deadline),
        ))
        .await
        .expect("create p_exp")
        .into_promise();

    // Advance to deadline - 1: mutation succeeds.
    fixture.advance_ms(999);
    assert_eq!(fixture.now_ms(), deadline - 1);
    let settled = fixture
        .store
        .settle_promise(
            SignedRequest::sign(
                &fixture.requester,
                SettlePromiseRequest {
                    promise_id: p_ok.id,
                    version: "1.0.0".to_owned(),
                    status: PromiseStatus::Resolved,
                    result: Some(PromisePayload::binary(b"in-time")),
                },
            )
            .expect("sign settle"),
        )
        .await
        .expect("settle at deadline - 1 must succeed");
    assert_eq!(settled.status, PromiseStatus::Resolved);

    // Advance 1 ms to exact deadline: mutation fails with DeadlineExpired.
    fixture.advance_ms(1);
    assert_eq!(fixture.now_ms(), deadline);
    let err = fixture
        .store
        .settle_promise(
            SignedRequest::sign(
                &fixture.requester,
                SettlePromiseRequest {
                    promise_id: p_exp.id,
                    version: "1.0.0".to_owned(),
                    status: PromiseStatus::Resolved,
                    result: Some(PromisePayload::binary(b"too-late")),
                },
            )
            .expect("sign settle"),
        )
        .await
        .expect_err("settle at exact deadline must fail");
    assert_eq!(err, PromiseStoreError::DeadlineExpired);
    let expired_record = fixture
        .store
        .get_by_id(p_exp.id)
        .await
        .expect("get")
        .expect("record");
    assert_eq!(expired_record.status, PromiseStatus::RejectedTimeout);

    // Task lease boundary: lock_expires_at - 1 succeeds, lock_expires_at expires.
    let task_now = fixture.now_ms();
    let task_deadline = task_now + 10_000;
    let task_p = fixture
        .store
        .create_task(sign_root_task(
            &fixture.requester,
            "tick_lease",
            b"lease",
            Some(task_deadline),
        ))
        .await
        .expect("create task")
        .into_promise();

    let locked = fixture
        .store
        .lock_task(sign_lock(&fixture.worker_a, task_p.id, 500))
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
    fixture.advance_ms(499);
    assert_eq!(fixture.now_ms(), first_expiry - 1);
    let renewed = fixture
        .store
        .renew_lease(
            SignedRequest::sign(
                &fixture.worker_a,
                RenewLeaseRequest {
                    promise_id: task_p.id,
                    fence: fence1,
                    lease_duration_ms: 500,
                },
            )
            .expect("sign renew"),
        )
        .await
        .expect("renew at lock_expires_at - 1 must succeed");
    let renewed_task = renewed.task.as_ref().expect("task");
    assert_eq!(renewed_task.fence, fence1);
    let second_expiry = renewed_task.lock_expires_at.expect("second expiry");
    assert_eq!(second_expiry, fixture.now_ms() + 500);

    // At exact lock_expires_at: settle_task fails with LeaseExpired and increments fence.
    fixture.advance_ms(500);
    assert_eq!(fixture.now_ms(), second_expiry);
    let err = fixture
        .store
        .settle_task(
            SignedRequest::sign(
                &fixture.worker_a,
                SettleTaskRequest {
                    promise_id: task_p.id,
                    fence: fence1,
                    version: "1.0.0".to_owned(),
                    status: TaskStatus::Fulfilled,
                    result: Some(PromisePayload::binary(b"late")),
                    retryable: false,
                },
            )
            .expect("sign settle"),
        )
        .await
        .expect_err("settle at exact lock_expires_at must fail");
    assert_eq!(err, PromiseStoreError::LeaseExpired);

    let after_exp = fixture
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
}

// =========================================================================
// Edge-Case Category 2: Blocked lease expiry and dual unblock paths
// =========================================================================

#[valtron_test]
async fn edge_case_2_blocked_lease_expiry_and_dual_unblock_paths() {
    let fixture = PromiseFixture::new();
    let deadline = fixture.now_ms() + 20_000;

    // Path A: Child settles before lock_expires_at -> Parent returns to Locked with unchanged fence.
    let parent_a = fixture
        .store
        .create_task(sign_root_task(
            &fixture.requester,
            "path_a",
            b"a",
            Some(deadline),
        ))
        .await
        .expect("create parent_a")
        .into_promise();
    let locked_a = fixture
        .store
        .lock_task(sign_lock(&fixture.worker_a, parent_a.id, 1_000))
        .await
        .expect("lock parent_a");
    let fence_a = locked_a.task.as_ref().expect("task").fence;

    let child_a = fixture
        .store
        .create_promise(sign_child_promise(
            &fixture.worker_a,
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

    let blocked_a = fixture
        .store
        .get_by_id(parent_a.id)
        .await
        .expect("get")
        .expect("parent_a");
    assert_eq!(
        blocked_a.task.as_ref().expect("task").status,
        TaskStatus::Blocked
    );

    // Advance to lock_expires_at - 1 and settle child_a.
    fixture.advance_ms(999);
    fixture
        .store
        .settle_promise(
            SignedRequest::sign(
                &fixture.worker_a,
                SettlePromiseRequest {
                    promise_id: child_a.id,
                    version: "1.0.0".to_owned(),
                    status: PromiseStatus::Resolved,
                    result: Some(PromisePayload::binary(b"done")),
                },
            )
            .expect("sign settle"),
        )
        .await
        .expect("settle child_a");

    let unblocked_a = fixture
        .store
        .get_by_id(parent_a.id)
        .await
        .expect("get")
        .expect("parent_a");
    let task_a = unblocked_a.task.as_ref().expect("task");
    assert_eq!(task_a.status, TaskStatus::Locked);
    assert_eq!(
        task_a.locked_by.as_ref(),
        Some(fixture.worker_a.public_key())
    );
    assert_eq!(task_a.fence, fence_a);

    // Path B: Worker A's lease expires while Blocked -> Blocked with locked_by = None and fence + 1;
    // when child settles -> Pending with fence + 2.
    let parent_b = fixture
        .store
        .create_task(sign_root_task(
            &fixture.requester,
            "path_b",
            b"b",
            Some(deadline),
        ))
        .await
        .expect("create parent_b")
        .into_promise();
    let locked_b = fixture
        .store
        .lock_task(sign_lock(&fixture.worker_a, parent_b.id, 500))
        .await
        .expect("lock parent_b");
    let fence_b = locked_b.task.as_ref().expect("task").fence;

    let child_b = fixture
        .store
        .create_promise(sign_child_promise(
            &fixture.worker_a,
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

    // Advance past lease expiry and run expire_lease while Blocked.
    fixture.advance_ms(500);
    let after_exp_b = fixture
        .store
        .expire_lease(parent_b.id)
        .await
        .expect("expire_lease while blocked");
    let task_b_exp = after_exp_b.task.as_ref().expect("task");
    assert_eq!(task_b_exp.status, TaskStatus::Blocked);
    assert_eq!(task_b_exp.locked_by, None);
    assert_eq!(task_b_exp.lock_expires_at, None);
    assert_eq!(task_b_exp.fence, fence_b + 1);

    // Settle child_b: parent_b moves to Pending with fence + 2.
    fixture
        .store
        .settle_promise(
            SignedRequest::sign(
                &fixture.worker_a,
                SettlePromiseRequest {
                    promise_id: child_b.id,
                    version: "1.0.0".to_owned(),
                    status: PromiseStatus::Resolved,
                    result: Some(PromisePayload::binary(b"done")),
                },
            )
            .expect("sign settle"),
        )
        .await
        .expect("settle child_b");

    let unblocked_b = fixture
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
}

// =========================================================================
// Edge-Case Category 3: Stale worker fencing race across all mutators
// =========================================================================

#[valtron_test]
async fn edge_case_3_stale_worker_fencing_race_across_all_mutators() {
    let fixture = PromiseFixture::new();
    let deadline = fixture.now_ms() + 30_000;

    let root = fixture
        .store
        .create_task(sign_root_task(
            &fixture.requester,
            "race_root",
            b"race",
            Some(deadline),
        ))
        .await
        .expect("create root")
        .into_promise();

    // Worker A locks with fence 1 and lease 500 ms.
    let locked_a = fixture
        .store
        .lock_task(sign_lock(&fixture.worker_a, root.id, 500))
        .await
        .expect("worker_a lock");
    let stale_fence = locked_a.task.as_ref().expect("task").fence;

    // Lease expires and Worker B claims with newer fence.
    fixture.advance_ms(500);
    let locked_b = fixture
        .store
        .lock_task(sign_lock(&fixture.worker_b, root.id, 5_000))
        .await
        .expect("worker_b lock");
    let b_fence = locked_b.task.as_ref().expect("task").fence;
    assert!(b_fence > stale_fence);

    // 1. Stale create_promise (child) fails.
    let err = fixture
        .store
        .create_promise(sign_child_promise(
            &fixture.worker_a,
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
    assert!(fixture
        .store
        .get_by_name("race_root.stale_p")
        .await
        .expect("get")
        .is_none());

    // 2. Stale create_task (child) fails.
    let err = fixture
        .store
        .create_task(sign_child_task(
            &fixture.worker_a,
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
    assert!(fixture
        .store
        .get_by_name("race_root.stale_t")
        .await
        .expect("get")
        .is_none());

    // 3. Stale renew_lease fails.
    let err = fixture
        .store
        .renew_lease(
            SignedRequest::sign(
                &fixture.worker_a,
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
    let err = fixture
        .store
        .release_lock(
            SignedRequest::sign(
                &fixture.worker_a,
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
    let err = fixture
        .store
        .settle_task(
            SignedRequest::sign(
                &fixture.worker_a,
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
    let err = fixture
        .store
        .cancel(
            SignedRequest::sign(
                &fixture.worker_a,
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

    // Worker B's state is completely preserved.
    let current = fixture
        .store
        .get_by_id(root.id)
        .await
        .expect("get")
        .expect("root");
    assert_eq!(current, locked_b);
}

// =========================================================================
// Edge-Case Category 4: Idempotent replay after settlement
// =========================================================================

#[valtron_test]
async fn edge_case_4_idempotent_replay_after_settlement() {
    let fixture = PromiseFixture::new();
    let deadline = fixture.now_ms() + 10_000;

    // Create and settle a taskless promise.
    let req_p = sign_root_promise(&fixture.requester, "idem_p", b"payload-1", Some(deadline));
    let created_p = fixture
        .store
        .create_promise(req_p.clone())
        .await
        .expect("create_promise");
    assert!(created_p.is_created());
    let settled_p = fixture
        .store
        .settle_promise(
            SignedRequest::sign(
                &fixture.requester,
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

    // Exact replay returns Existing(settled_p) unchanged.
    let replay_p = fixture
        .store
        .create_promise(req_p)
        .await
        .expect("replay after settle");
    assert!(replay_p.is_existing());
    assert_eq!(replay_p.promise(), &settled_p);

    // Replay with changed data_hash fails with ParameterConflict.
    let diff_data = sign_root_promise(&fixture.requester, "idem_p", b"payload-2", Some(deadline));
    assert_eq!(
        fixture
            .store
            .create_promise(diff_data)
            .await
            .expect_err("data mismatch must conflict"),
        PromiseStoreError::ParameterConflict
    );

    // Replay with changed action_name fails with ParameterConflict.
    let diff_action = SignedRequest::sign(
        &fixture.requester,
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
        fixture
            .store
            .create_promise(diff_action)
            .await
            .expect_err("action mismatch must conflict"),
        PromiseStoreError::ParameterConflict
    );

    // Replay with changed version fails with ParameterConflict.
    let diff_version = SignedRequest::sign(
        &fixture.requester,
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
        fixture
            .store
            .create_promise(diff_version)
            .await
            .expect_err("version mismatch must conflict"),
        PromiseStoreError::ParameterConflict
    );

    // Replay with mismatched task shape (create_task on taskless promise) fails with ParameterConflict.
    let wrong_shape = SignedRequest::sign(
        &fixture.requester,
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
        fixture
            .store
            .create_task(wrong_shape)
            .await
            .expect_err("task shape mismatch must conflict"),
        PromiseStoreError::ParameterConflict
    );

    // Create, lock, and settle a task-backed promise, then replay.
    let req_t = sign_root_task(&fixture.requester, "idem_t", b"task-data", Some(deadline));
    let created_t = fixture
        .store
        .create_task(req_t.clone())
        .await
        .expect("create_task");
    assert!(created_t.is_created());
    let locked_t = fixture
        .store
        .lock_task(sign_lock(&fixture.worker_a, created_t.id(), 5_000))
        .await
        .expect("lock_task");
    let settled_t = fixture
        .store
        .settle_task(
            SignedRequest::sign(
                &fixture.worker_a,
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

    let replay_t = fixture
        .store
        .create_task(req_t)
        .await
        .expect("replay task after settle");
    assert!(replay_t.is_existing());
    assert_eq!(replay_t.promise(), &settled_t);
}

// =========================================================================
// Edge-Case Category 5: Deep mixed cancel cascade
// =========================================================================

#[valtron_test]
async fn edge_case_5_deep_mixed_cancel_cascade() {
    let fixture = PromiseFixture::new();
    let deadline = fixture.now_ms() + 60_000;

    // R -> c1 -> c1::c2 -> c1::c2::c3, plus resolved sibling R.c1::done and detached R.c1::detached.
    let root = fixture
        .store
        .create_task(sign_root_task(
            &fixture.requester,
            "R",
            b"r",
            Some(deadline),
        ))
        .await
        .expect("create R")
        .into_promise();
    let root_locked = fixture
        .store
        .lock_task(sign_lock(&fixture.worker_a, root.id, 30_000))
        .await
        .expect("lock R");
    let root_fence = root_locked.task.as_ref().expect("task").fence;

    let c1 = fixture
        .store
        .create_task(sign_child_task(
            &fixture.worker_a,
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
    let c1_locked = fixture
        .store
        .lock_task(sign_lock(&fixture.worker_b, c1.id, 30_000))
        .await
        .expect("lock c1");
    let c1_fence = c1_locked.task.as_ref().expect("task").fence;

    // Already-resolved sibling under c1.
    let c1_done = fixture
        .store
        .create_promise(sign_child_promise(
            &fixture.worker_b,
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
    fixture
        .store
        .settle_promise(
            SignedRequest::sign(
                &fixture.worker_b,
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

    // Detached branch under c1 (stays pending while c1 stays Locked).
    let c1_detached = fixture
        .store
        .create_task(sign_child_task(
            &fixture.worker_b,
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

    // Pending nested chain: c1::c2 -> c1::c2::c3.
    let c2 = fixture
        .store
        .create_task(sign_child_task(
            &fixture.worker_b,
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
    let c2_locked = fixture
        .store
        .lock_task(sign_lock(&fixture.worker_a, c2.id, 30_000))
        .await
        .expect("lock c2");
    let c2_fence = c2_locked.task.as_ref().expect("task").fence;

    let c3 = fixture
        .store
        .create_task(sign_child_task(
            &fixture.worker_a,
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

    // Cancel c1 as its requester (worker_a created c1).
    let cancelled_c1 = fixture
        .store
        .cancel(
            SignedRequest::sign(
                &fixture.worker_a,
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

    // Verify c1, c2, c3, and c1::detached are all RejectedCancelled with Cancelled task and no lock.
    for id in [c1.id, c2.id, c3.id, c1_detached.id] {
        let rec = fixture
            .store
            .get_by_id(id)
            .await
            .expect("get")
            .expect("record");
        assert_eq!(rec.status, PromiseStatus::RejectedCancelled);
        let task = rec.task.expect("task");
        assert_eq!(task.status, TaskStatus::Cancelled);
        assert_eq!(task.locked_by, None);
        assert_eq!(task.lock_expires_at, None);
    }

    // Already-resolved sibling c1::done keeps its Resolved status and result.
    let done_after = fixture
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

    // Root R is unblocked (Locked for worker_a), never cancelled.
    let root_after = fixture
        .store
        .get_by_id(root.id)
        .await
        .expect("get")
        .expect("root");
    assert_eq!(root_after.status, PromiseStatus::Pending);
    let root_task = root_after.task.expect("root task");
    assert_eq!(root_task.status, TaskStatus::Locked);
    assert_eq!(
        root_task.locked_by.as_ref(),
        Some(fixture.worker_a.public_key())
    );
}

// =========================================================================
// Edge-Case Category 6: Future wakeups on every terminal state
// =========================================================================

#[valtron_test]
async fn edge_case_6_create_outcome_and_bound_outcome_future_wakeups() {
    let fixture = PromiseFixture::new();
    let store = Arc::new(MemoryPromiseStore::new(
        &fixture.ctx,
        fixture.verifier.clone(),
        PromiseConfig::default(),
    ));
    let durable = DurablePromises::new(Arc::clone(&store), fixture.ctx.fork());
    let deadline = fixture.now_ms() + 10_000;

    // 1. Immediate resolution on already-settled promise via both CreateOutcome and BoundCreateOutcome.
    let created = durable
        .create_promise(sign_root_promise(
            &fixture.requester,
            "fut_immediate",
            b"imm",
            Some(deadline),
        ))
        .await
        .expect("create");
    durable
        .settle_promise(
            SignedRequest::sign(
                &fixture.requester,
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
        .create_promise(sign_root_promise(
            &fixture.requester,
            "fut_immediate",
            b"imm",
            Some(deadline),
        ))
        .await
        .expect("replay");
    assert!(existing_bound.is_existing());
    let mut fut_bound = existing_bound.into_future();
    let counter = CountingWaker::new();
    let waker = Waker::from(Arc::clone(&counter));
    let mut cx = Context::from_waker(&waker);
    match fut_bound.as_mut().poll(&mut cx) {
        Poll::Ready(Ok(p)) => assert_eq!(p.status, PromiseStatus::Resolved),
        other => panic!("expected immediate Poll::Ready(Ok), got {other:?}"),
    }

    let existing_raw = store
        .create_promise(sign_root_promise(
            &fixture.requester,
            "fut_immediate",
            b"imm",
            Some(deadline),
        ))
        .await
        .expect("raw replay");
    let mut fut_raw = existing_raw.into_future(Arc::clone(&store));
    match fut_raw.as_mut().poll(&mut cx) {
        Poll::Ready(Ok(p)) => assert_eq!(p.status, PromiseStatus::Resolved),
        other => panic!("expected immediate Poll::Ready(Ok), got {other:?}"),
    }

    // 2. Waker wakeup on settle_promise (Resolved).
    let out_resolve = durable
        .create_promise(sign_root_promise(
            &fixture.requester,
            "fut_resolve",
            b"1",
            Some(deadline),
        ))
        .await
        .expect("create");
    let resolve_id = out_resolve.id();
    let mut fut = out_resolve.into_future();
    let wake_count = CountingWaker::new();
    let waker = Waker::from(Arc::clone(&wake_count));
    let mut cx = Context::from_waker(&waker);
    assert!(matches!(fut.as_mut().poll(&mut cx), Poll::Pending));
    assert_eq!(wake_count.count(), 0);

    durable
        .settle_promise(
            SignedRequest::sign(
                &fixture.requester,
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
    assert_eq!(wake_count.count(), 1);
    match fut.as_mut().poll(&mut cx) {
        Poll::Ready(Ok(p)) => assert_eq!(p.status, PromiseStatus::Resolved),
        other => panic!("expected Resolved after wake, got {other:?}"),
    }

    // 3. Waker wakeup on settle_task (Failed).
    let out_fail = store
        .create_task(sign_root_task(
            &fixture.requester,
            "fut_fail_task",
            b"2",
            Some(deadline),
        ))
        .await
        .expect("create");
    let fail_id = out_fail.id();
    let mut fut = out_fail.into_future(Arc::clone(&store));
    let wake_count = CountingWaker::new();
    let waker = Waker::from(Arc::clone(&wake_count));
    let mut cx = Context::from_waker(&waker);
    assert!(matches!(fut.as_mut().poll(&mut cx), Poll::Pending));

    let locked = store
        .lock_task(sign_lock(&fixture.worker_a, fail_id, 5_000))
        .await
        .expect("lock");
    store
        .settle_task(
            SignedRequest::sign(
                &fixture.worker_a,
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
    assert_eq!(wake_count.count(), 1);
    match fut.as_mut().poll(&mut cx) {
        Poll::Ready(Ok(p)) => assert_eq!(p.status, PromiseStatus::RejectedFailed),
        other => panic!("expected RejectedFailed after wake, got {other:?}"),
    }

    // 4. Waker wakeup on cancel.
    let out_cancel = durable
        .create_promise(sign_root_promise(
            &fixture.requester,
            "fut_cancel",
            b"3",
            Some(deadline),
        ))
        .await
        .expect("create");
    let cancel_id = out_cancel.id();
    let mut fut = out_cancel.into_future();
    let wake_count = CountingWaker::new();
    let waker = Waker::from(Arc::clone(&wake_count));
    let mut cx = Context::from_waker(&waker);
    assert!(matches!(fut.as_mut().poll(&mut cx), Poll::Pending));

    durable
        .cancel(
            SignedRequest::sign(
                &fixture.requester,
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
    assert_eq!(wake_count.count(), 1);
    match fut.as_mut().poll(&mut cx) {
        Poll::Ready(Ok(p)) => assert_eq!(p.status, PromiseStatus::RejectedCancelled),
        other => panic!("expected RejectedCancelled after wake, got {other:?}"),
    }

    // 5. Waker wakeup on expire_deadline.
    let out_timeout = durable
        .create_promise(sign_root_promise(
            &fixture.requester,
            "fut_timeout",
            b"4",
            Some(deadline),
        ))
        .await
        .expect("create");
    let timeout_id = out_timeout.id();
    let mut fut = out_timeout.into_future();
    let wake_count = CountingWaker::new();
    let waker = Waker::from(Arc::clone(&wake_count));
    let mut cx = Context::from_waker(&waker);
    assert!(matches!(fut.as_mut().poll(&mut cx), Poll::Pending));

    fixture.advance_ms(10_000);
    durable
        .expire_deadline(timeout_id)
        .await
        .expect("expire_deadline");
    assert_eq!(wake_count.count(), 1);
    match fut.as_mut().poll(&mut cx) {
        Poll::Ready(Ok(p)) => assert_eq!(p.status, PromiseStatus::RejectedTimeout),
        other => panic!("expected RejectedTimeout after wake, got {other:?}"),
    }
}

// =========================================================================
// Edge-Case Category 7: Naming and Unicode boundaries
// =========================================================================

#[valtron_test]
async fn edge_case_7_naming_unicode_and_tightened_limits_boundaries() {
    let default_limits = NameLimits::in_memory_default();

    // Leading task:: fails first with ReservedTaskPrefix even if uppercase or malformed.
    for raw in [
        "task::order",
        "TASK::order",
        "Task::Order",
        "task::",
        "task::bad..name",
        "task::a:b",
    ] {
        assert_eq!(
            PromiseName::parse(raw, default_limits).expect_err("task:: prefix must fail"),
            PromiseStoreError::ReservedTaskPrefix,
            "raw={raw}"
        );
    }

    // Lowercase normalization checks bounds against normalized UTF-8 bytes.
    assert_eq!(
        NameSegment::parse("Order-1", default_limits)
            .expect("Order-1 segment")
            .as_str(),
        "order-1"
    );
    let normalized_name =
        PromiseName::parse("Order-1.Step_A::Sub_B", default_limits).expect("mixed-case name");
    assert_eq!(normalized_name.as_str(), "order-1.step_a::sub_b");
    assert_eq!(normalized_name.root_name(), "order-1");
    assert_eq!(normalized_name.parent_name(), Some("order-1.step_a"));

    // U+0130 is 2 UTF-8 bytes uppercase and 3 UTF-8 bytes lowercase ("i\u{0307}").
    let two_byte_limits = NameLimits::new(2, 2, 1).expect("valid 2-byte limits");
    assert_eq!(
        NameSegment::parse("\u{0130}", two_byte_limits)
            .expect_err("normalized lowercase bytes exceed max_segment_bytes"),
        PromiseStoreError::SegmentTooLong
    );
    assert_eq!(
        PromiseName::parse("\u{0130}", two_byte_limits)
            .expect_err("normalized lowercase bytes exceed max_name_bytes"),
        PromiseStoreError::NameTooLong
    );

    // Bare "task" is allowed as root and child.
    let bare_root = PromiseName::parse("task", default_limits).expect("bare task root");
    assert_eq!(bare_root.depth(), 0);
    assert_eq!(bare_root.root_name(), "task");
    assert_eq!(bare_root.parent_name(), None);
    assert_eq!(bare_root.task_name().as_str(), "task::task");

    let bare_child = PromiseName::parse("order.task", default_limits).expect("bare task child");
    assert_eq!(bare_child.depth(), 1);
    assert_eq!(bare_child.root_name(), "order");
    assert_eq!(bare_child.parent_name(), Some("order"));
    assert_eq!(bare_child.task_name().as_str(), "task::order.task");

    // Malformed punctuation: single colon, triple colon, second dot.
    assert_eq!(
        PromiseName::parse("order.a:b", default_limits).expect_err("single colon"),
        PromiseStoreError::InvalidSegment
    );
    assert_eq!(
        PromiseName::parse("order.a:::b", default_limits).expect_err("triple colon"),
        PromiseStoreError::InvalidSegment
    );
    assert_eq!(
        PromiseName::parse("order.a.b", default_limits).expect_err("second dot"),
        PromiseStoreError::InvalidPromiseName
    );
    assert_eq!(
        PromiseName::parse("order.a::", default_limits).expect_err("trailing ::"),
        PromiseStoreError::InvalidPromiseName
    );
    assert_eq!(
        PromiseName::parse("order.::a", default_limits).expect_err("leading ::"),
        PromiseStoreError::InvalidPromiseName
    );

    // Unicode format and control characters: zero-width joiner, bidi override, soft hyphen, BOM, ASCII control, whitespace.
    let forbidden_chars = [
        '\u{200D}', // Zero-width joiner (Cf)
        '\u{202E}', // Right-to-left override (Cf)
        '\u{00AD}', // Soft hyphen (Cf)
        '\u{FEFF}', // Byte order mark (Cf)
        '\u{0007}', // Bell control (Cc)
        ' ',        // Space
        '\t',       // Tab
        '\n',       // Newline
        '\u{00A0}', // Non-breaking space
    ];
    for ch in forbidden_chars {
        let bad = format!("seg{ch}x");
        assert_eq!(
            NameSegment::parse(&bad, default_limits).expect_err("forbidden char must fail"),
            PromiseStoreError::InvalidSegment,
            "char={ch:?}"
        );
        assert_eq!(
            PromiseName::parse(&bad, default_limits).expect_err("forbidden char in name"),
            PromiseStoreError::InvalidSegment,
            "char={ch:?}"
        );
    }

    // Exact max_segment_bytes vs max_segment_bytes + 1.
    let tight = NameLimits::new(32, 8, 3).expect("valid tight limits");
    let exact_seg = NameSegment::parse("abcdefgh", tight).expect("exact 8-byte segment");
    assert_eq!(exact_seg.as_str().len(), 8);
    assert_eq!(
        NameSegment::parse("abcdefghi", tight).expect_err("9-byte segment exceeds limit"),
        PromiseStoreError::SegmentTooLong
    );

    // Exact max_name_bytes (with task_name at max_name_bytes + 6) vs + 1.
    let exact_name_str = "aaaaaaaa.bbbbbbbb::cccccc::ddddd"; // 8 + 1 + 8 + 2 + 6 + 2 + 5 = 32 bytes, depth 3
    assert_eq!(exact_name_str.len(), 32);
    let exact_name = PromiseName::parse(exact_name_str, tight).expect("exact 32-byte name");
    assert_eq!(exact_name.as_str().len(), 32);
    assert_eq!(exact_name.task_name().len(), tight.max_task_name_bytes());
    assert_eq!(exact_name.task_name().len(), 38);
    assert_eq!(exact_name.depth(), 3);

    // Exceed max_name_bytes by 1.
    let over_name_str = "aaaaaaaa.bbbbbbbb::ccccccc::ddddd"; // 33 bytes
    assert_eq!(over_name_str.len(), 33);
    assert_eq!(
        PromiseName::parse(over_name_str, tight).expect_err("33-byte name exceeds limit"),
        PromiseStoreError::NameTooLong
    );

    // Exceed max_nesting_depth by 1 (depth 4 when max is 3).
    let over_depth = "a.b::c::d::e";
    assert_eq!(
        PromiseName::parse(over_depth, tight).expect_err("depth 4 exceeds max 3"),
        PromiseStoreError::NestingDepthExceeded
    );

    // Read compatibility after tightened NameLimits.
    let fixture = PromiseFixture::new();
    let deadline = fixture.now_ms() + 10_000;
    let long_root = "very_long_root_name_stored_under_default_limits";
    let stored = fixture
        .store
        .create_promise(sign_root_promise(
            &fixture.requester,
            long_root,
            b"compat",
            Some(deadline),
        ))
        .await
        .expect("store long root")
        .into_promise();

    let tightened_store = fixture
        .store
        .clone_with_name_limits(NameLimits::new(16, 8, 2).expect("tight"))
        .expect("clone_with_name_limits");
    assert_eq!(tightened_store.name_limits().max_name_bytes, 16);

    // Reads succeed despite tightened limits.
    let by_name = tightened_store
        .get_by_name(long_root)
        .await
        .expect("get_by_name")
        .expect("existing");
    let by_id = tightened_store
        .get_by_id(stored.id)
        .await
        .expect("get_by_id")
        .expect("existing");
    assert_eq!(by_name, stored);
    assert_eq!(by_id, stored);

    // New writes over tightened limits fail without mutating state.
    let err = tightened_store
        .create_promise(sign_root_promise(
            &fixture.requester,
            "another_too_long_name_for_tight_store",
            b"new",
            Some(deadline),
        ))
        .await
        .expect_err("new over-limit write must fail");
    assert_eq!(err, PromiseStoreError::NameTooLong);
}

// =========================================================================
// Unit checks for CompactId, IntentKey, NameLimits, and 5-step ordering
// =========================================================================

#[valtron_test]
async fn five_step_validation_order_and_compact_id_bounds() {
    // I7: NameLimits rejects invalid bounds.
    assert_eq!(
        NameLimits::new(128, 0, 4).expect_err("zero segment"),
        PromiseStoreError::InvalidNameLimits
    );
    assert_eq!(
        NameLimits::new(16, 32, 4).expect_err("name < segment"),
        PromiseStoreError::InvalidNameLimits
    );

    // L6: CompactId length bounds 1..=128.
    assert_eq!(
        CompactId::from_bytes_with_len("1.0.0", b"abc", 0).expect_err("len 0"),
        PromiseStoreError::InvalidCompactIdLength
    );
    assert_eq!(
        CompactId::from_bytes_with_len("1.0.0", b"abc", 129).expect_err("len 129"),
        PromiseStoreError::InvalidCompactIdLength
    );
    let len_1 = CompactId::from_bytes_with_len("1.0.0", b"abc", 1).expect("len 1");
    let len_128 = CompactId::from_bytes_with_len("1.0.0", b"abc", 128).expect("len 128");
    assert_eq!(len_1.as_str().len(), 1);
    assert_eq!(len_128.as_str().len(), 128);

    // L5: UUID and IntentKey deterministic segment building.
    let limits = NameLimits::in_memory_default();
    let uuid = UuidV8::from_blake3_seed(b"uuid-seed");
    let cid_uuid = CompactId::from_uuid(uuid);
    assert_eq!(cid_uuid.as_str().len(), 26);
    assert!(cid_uuid
        .as_str()
        .bytes()
        .all(|b| matches!(b, b'a'..=b'z' | b'2'..=b'7')));
    let seg_uuid =
        NameSegment::from_label_and_uuid("Step", *uuid.as_uuid().as_bytes(), limits).expect("seg");
    assert_eq!(seg_uuid.as_str(), format!("step-{}", cid_uuid.as_str()));

    let intent = SampleIntent {
        namespace: "billing".to_owned(),
        key: 42,
    };
    let seg_intent_1 = intent
        .to_segment("Charge", "1.0.0", limits)
        .expect("intent seg");
    let seg_intent_2 = NameSegment::from_label_and_intent("charge", "1.0.0", &intent, limits)
        .expect("intent seg 2");
    assert_eq!(seg_intent_1, seg_intent_2);
    assert!(seg_intent_1.as_str().starts_with("charge-"));

    // L7: Step 1 (invalid signature) precedes Step 2 (ReservedTaskPrefix / bad name).
    let fixture = PromiseFixture::new();
    let mut bad_sig = sign_root_promise(
        &fixture.requester,
        "task::bad..name",
        b"x",
        Some(fixture.now_ms() + 1_000),
    );
    bad_sig.signature = RequestSignature::new(vec![0u8; 32]);
    assert_eq!(
        fixture
            .store
            .create_promise(bad_sig)
            .await
            .expect_err("invalid signature must fail first"),
        PromiseStoreError::InvalidSignature
    );
}

// =========================================================================
// Native Proptest Suite: Naming Invariants (L1-L9, I1-I7) + Conformance
// Property Oracle (WF1-WF6, CS1-CS4, MT1-MT5)
// =========================================================================

#[cfg(not(target_arch = "wasm32"))]
mod proptest_suite {
    use super::*;
    use proptest::prelude::*;

    fn valid_segment_strategy() -> impl Strategy<Value = String> {
        "[A-Za-z0-9_-]{1,18}"
    }

    fn is_lowercase_base32_no_pad(s: &str) -> bool {
        s.bytes().all(|b| matches!(b, b'a'..=b'z' | b'2'..=b'7'))
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(128))]

        // L1, L2, L3, L4, I1, I2, I3, I5: Build + format + parse round-trip across arbitrary depths.
        #[test]
        fn proptest_promise_name_roundtrip_and_structural_invariants(
            root_raw in valid_segment_strategy(),
            children_raw in prop::collection::vec(valid_segment_strategy(), 0..10),
        ) {
            let limits = NameLimits::in_memory_default();
            let root_seg = NameSegment::parse(&root_raw, limits).expect("valid root segment");
            let mut name = PromiseName::root(root_seg, limits).expect("valid root name");

            for child_raw in &children_raw {
                let child_seg = NameSegment::parse(child_raw, limits).expect("valid child segment");
                name = name.child(child_seg, limits).expect("valid child name");
            }

            // I1: root_name never contains '.' or ':'.
            prop_assert!(!name.root_name().contains('.'));
            prop_assert!(!name.root_name().contains(':'));

            // I2: at most one '.' in full promise name.
            let dot_count = name.as_str().bytes().filter(|&b| b == b'.').count();
            if children_raw.is_empty() {
                prop_assert_eq!(dot_count, 0);
            } else {
                prop_assert_eq!(dot_count, 1);
            }

            // L2: byte and depth bounds.
            prop_assert!(name.as_str().len() <= limits.max_name_bytes);
            prop_assert!(name.task_name().len() <= limits.max_task_name_bytes());
            prop_assert_eq!(name.depth(), children_raw.len());
            prop_assert!(name.depth() <= limits.max_nesting_depth);

            // L4 / I5: linked task_name is always task::{promise_name}.
            let task_name = name.task_name();
            prop_assert_eq!(task_name.as_str(), format!("task::{}", name.as_str()));
            prop_assert_eq!(
                PromiseName::parse(task_name.as_str(), limits).expect_err("task:: rejected"),
                PromiseStoreError::ReservedTaskPrefix
            );

            // L3: format and re-parse preserves every field and deterministic ID.
            let formatted = name.to_string();
            let reparsed = PromiseName::parse(&formatted, limits).expect("reparse succeeds");
            prop_assert_eq!(reparsed.as_str(), name.as_str());
            prop_assert_eq!(reparsed.root_name(), name.root_name());
            prop_assert_eq!(reparsed.parent_name(), name.parent_name());
            prop_assert_eq!(reparsed.segments(), name.segments());
            prop_assert_eq!(reparsed.depth(), name.depth());
            prop_assert_eq!(reparsed.task_name(), name.task_name());
            prop_assert_eq!(reparsed.promise_id(), name.promise_id());
            prop_assert_eq!(reparsed.task_id(), name.task_id());
        }

        // L5, L6, I3, I6: CompactId and IntentKey determinism, alphabet, length bounds, and no truncation.
        #[test]
        fn proptest_compact_id_and_intent_key_invariants(
            label in valid_segment_strategy(),
            payload_a in prop::collection::vec(any::<u8>(), 0..96),
            payload_b in prop::collection::vec(any::<u8>(), 0..96),
            custom_len in 1usize..=128usize,
            tight_seg_limit in 1usize..=40usize,
        ) {
            let cid_a1 = CompactId::from_bytes("1.0.0", &payload_a);
            let cid_a2 = CompactId::from_bytes("1.0.0", &payload_a);
            prop_assert_eq!(&cid_a1, &cid_a2);
            prop_assert_eq!(cid_a1.as_str().len(), 26);
            prop_assert!(is_lowercase_base32_no_pad(cid_a1.as_str()));

            if payload_a != payload_b {
                let cid_b = CompactId::from_bytes("1.0.0", &payload_b);
                prop_assert_ne!(cid_a1.as_str(), cid_b.as_str());
            }

            let custom = CompactId::from_bytes_with_len("1.0.0", &payload_a, custom_len).expect("valid len");
            prop_assert_eq!(custom.as_str().len(), custom_len);
            prop_assert!(is_lowercase_base32_no_pad(custom.as_str()));

            // I3 / L6: tight max_segment_bytes rejects instead of truncating.
            let tight = NameLimits::new(tight_seg_limit.max(64), tight_seg_limit, 4).expect("limits");
            let normalized_label = label.to_lowercase();
            let expected_len = normalized_label.len() + 1 + cid_a1.as_str().len();
            let res = NameSegment::from_label_and_compact_id(&label, &cid_a1, tight);
            if expected_len <= tight_seg_limit {
                let seg = res.expect("must fit within tight limit");
                prop_assert_eq!(seg.as_str().len(), expected_len);
                prop_assert_eq!(seg.as_str(), format!("{normalized_label}-{}", cid_a1.as_str()));
            } else {
                prop_assert_eq!(res.expect_err("must reject without truncating"), PromiseStoreError::SegmentTooLong);
            }
        }

        // I7: NameLimits construction invariants.
        #[test]
        fn proptest_name_limits_bounds(
            max_name in 0usize..2048usize,
            max_seg in 0usize..2048usize,
            max_depth in 0usize..64usize,
        ) {
            let result = NameLimits::new(max_name, max_seg, max_depth);
            if max_seg >= 1 && max_name >= max_seg {
                let limits = result.expect("valid limits");
                prop_assert_eq!(limits.max_task_name_bytes(), max_name + 6);
            } else {
                prop_assert_eq!(result.expect_err("invalid limits"), PromiseStoreError::InvalidNameLimits);
            }
        }
    }

    // =========================================================================
    // Resonate-Inspired Conformance Property Oracle (WF1-WF6, CS1-CS4, MT1-MT5)
    // =========================================================================

    #[derive(Clone, Copy, Debug)]
    enum ActorChoice {
        Requester,
        WorkerA,
        WorkerB,
        Unrelated,
    }

    #[derive(Clone, Debug)]
    enum TraceOp {
        CreateRoot {
            slot: u8,
            actor: ActorChoice,
            is_task: bool,
            data_byte: u8,
            deadline_ms: u16,
            corrupt_sig: bool,
        },
        CreateChild {
            parent_idx: usize,
            child_tag: u8,
            actor: ActorChoice,
            is_task: bool,
            detached: bool,
            use_valid_fence: bool,
            bad_lineage: bool,
        },
        Lock {
            target_idx: usize,
            actor: ActorChoice,
            lease_ms: u16,
        },
        Renew {
            target_idx: usize,
            actor: ActorChoice,
            lease_ms: u16,
            use_valid_fence: bool,
        },
        Release {
            target_idx: usize,
            actor: ActorChoice,
            use_valid_fence: bool,
        },
        ExpireLease {
            target_idx: usize,
        },
        SettlePromise {
            target_idx: usize,
            actor: ActorChoice,
            resolve: bool,
        },
        SettleTask {
            target_idx: usize,
            actor: ActorChoice,
            fulfill: bool,
            use_valid_fence: bool,
        },
        Cancel {
            target_idx: usize,
            actor: ActorChoice,
            use_valid_fence: bool,
        },
        AdvanceClock {
            delta_ms: u16,
        },
        ExpireDeadline {
            target_idx: usize,
        },
    }

    fn actor_strategy() -> impl Strategy<Value = ActorChoice> {
        prop_oneof![
            Just(ActorChoice::Requester),
            Just(ActorChoice::WorkerA),
            Just(ActorChoice::WorkerB),
            Just(ActorChoice::Unrelated),
        ]
    }

    #[allow(clippy::too_many_lines)]
    fn trace_op_strategy() -> impl Strategy<Value = TraceOp> {
        prop_oneof![
            (
                0u8..4,
                actor_strategy(),
                any::<bool>(),
                0u8..3,
                500u16..5_000,
                prop::bool::weighted(0.1),
            )
                .prop_map(
                    |(slot, actor, is_task, data_byte, deadline_ms, corrupt_sig)| {
                        TraceOp::CreateRoot {
                            slot,
                            actor,
                            is_task,
                            data_byte,
                            deadline_ms,
                            corrupt_sig,
                        }
                    }
                ),
            (
                0usize..12,
                0u8..6,
                actor_strategy(),
                any::<bool>(),
                any::<bool>(),
                prop::bool::weighted(0.85),
                prop::bool::weighted(0.1),
            )
                .prop_map(
                    |(
                        parent_idx,
                        child_tag,
                        actor,
                        is_task,
                        detached,
                        use_valid_fence,
                        bad_lineage,
                    )| TraceOp::CreateChild {
                        parent_idx,
                        child_tag,
                        actor,
                        is_task,
                        detached,
                        use_valid_fence,
                        bad_lineage,
                    }
                ),
            (0usize..12, actor_strategy(), 100u16..2_000).prop_map(
                |(target_idx, actor, lease_ms)| TraceOp::Lock {
                    target_idx,
                    actor,
                    lease_ms,
                }
            ),
            (
                0usize..12,
                actor_strategy(),
                100u16..2_000,
                prop::bool::weighted(0.8)
            )
                .prop_map(|(target_idx, actor, lease_ms, use_valid_fence)| {
                    TraceOp::Renew {
                        target_idx,
                        actor,
                        lease_ms,
                        use_valid_fence,
                    }
                }),
            (0usize..12, actor_strategy(), prop::bool::weighted(0.8)).prop_map(
                |(target_idx, actor, use_valid_fence)| TraceOp::Release {
                    target_idx,
                    actor,
                    use_valid_fence,
                }
            ),
            (0usize..12).prop_map(|target_idx| TraceOp::ExpireLease { target_idx }),
            (0usize..12, actor_strategy(), any::<bool>()).prop_map(
                |(target_idx, actor, resolve)| TraceOp::SettlePromise {
                    target_idx,
                    actor,
                    resolve,
                }
            ),
            (
                0usize..12,
                actor_strategy(),
                any::<bool>(),
                prop::bool::weighted(0.85)
            )
                .prop_map(|(target_idx, actor, fulfill, use_valid_fence)| {
                    TraceOp::SettleTask {
                        target_idx,
                        actor,
                        fulfill,
                        use_valid_fence,
                    }
                }),
            (0usize..12, actor_strategy(), prop::bool::weighted(0.8)).prop_map(
                |(target_idx, actor, use_valid_fence)| TraceOp::Cancel {
                    target_idx,
                    actor,
                    use_valid_fence,
                }
            ),
            (50u16..1_200).prop_map(|delta_ms| TraceOp::AdvanceClock { delta_ms }),
            (0usize..12).prop_map(|target_idx| TraceOp::ExpireDeadline { target_idx }),
        ]
    }

    fn pick_actor(fixture: &PromiseFixture, choice: ActorChoice) -> &TestActorSigner {
        match choice {
            ActorChoice::Requester => &fixture.requester,
            ActorChoice::WorkerA => &fixture.worker_a,
            ActorChoice::WorkerB => &fixture.worker_b,
            ActorChoice::Unrelated => &fixture.unrelated_caller,
        }
    }

    /// Errors that must leave all stored promises, tasks, and fences completely unchanged (MT5).
    fn is_pure_no_mutation_error(err: &PromiseStoreError) -> bool {
        matches!(
            err,
            PromiseStoreError::InvalidSignature
                | PromiseStoreError::ReservedTaskPrefix
                | PromiseStoreError::InvalidPromiseName
                | PromiseStoreError::InvalidSegment
                | PromiseStoreError::SegmentTooLong
                | PromiseStoreError::NameTooLong
                | PromiseStoreError::NestingDepthExceeded
                | PromiseStoreError::InvalidLineage
                | PromiseStoreError::ParameterConflict
                | PromiseStoreError::PastDeadline
                | PromiseStoreError::InvalidLeaseDuration
                | PromiseStoreError::NotFound
                | PromiseStoreError::NotLocked
                | PromiseStoreError::NotOwner
                | PromiseStoreError::FenceMismatch
                | PromiseStoreError::BlockedByPendingChildren
                | PromiseStoreError::VersionMismatch
                | PromiseStoreError::DirectTasklessSettleForbidden
                | PromiseStoreError::AlreadySettled(_)
                | PromiseStoreError::UnauthorizedCancel
                | PromiseStoreError::InvalidSettlementStatus
                | PromiseStoreError::LimitExceeded
        )
    }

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

        fn record_known(&mut self, p: &Promise) {
            if self.known_name_set.insert(p.unique_name.clone()) {
                self.known_names.push(p.unique_name.clone());
            }
            self.initial_records
                .entry(p.id)
                .or_insert_with(|| p.clone());
        }

        fn pick_name(&self, idx: usize) -> Option<&str> {
            if self.known_names.is_empty() {
                None
            } else {
                Some(&self.known_names[idx % self.known_names.len()])
            }
        }

        async fn read_snapshot(&self, fixture: &PromiseFixture) -> BTreeMap<PromiseId, Promise> {
            let mut snap = BTreeMap::new();
            for name in &self.known_names {
                let by_name = fixture
                    .store
                    .get_by_name(name)
                    .await
                    .expect("get_by_name")
                    .expect("MT1: created promise must never disappear");
                let by_id = fixture
                    .store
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
        async fn check_step(
            &mut self,
            fixture: &PromiseFixture,
            pure_error: bool,
            cancelled_target: Option<PromiseId>,
            strict_fence_bump_id: Option<PromiseId>,
        ) {
            let snap = self.read_snapshot(fixture).await;

            // MT5: pure rejection errors leave every stored promise, task, and fence unchanged.
            if pure_error {
                assert_eq!(
                    snap, self.prev_snapshot,
                    "MT5: rejected request must not mutate store state"
                );
            }

            // Build direct children map for CS1, CS2, CS4.
            let mut children_by_parent: BTreeMap<PromiseId, Vec<PromiseId>> = BTreeMap::new();
            for p in snap.values() {
                if let Some(pid) = p.parent {
                    children_by_parent.entry(pid).or_default().push(p.id);
                }
            }

            // CS4: if a cancel succeeded on `target`, verify every previously Pending descendant is
            // RejectedCancelled and every previously terminal descendant is unchanged.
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
                            if let Some(ref t) = now_p.task {
                                assert_eq!(
                                    t.status,
                                    TaskStatus::Cancelled,
                                    "CS4: cancelled descendant task must be Cancelled"
                                );
                                assert!(t.locked_by.is_none());
                                assert!(t.lock_expires_at.is_none());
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

            // Permissive limits for WF5 read-compatibility parsing.
            let read_limits = NameLimits::in_memory_default();

            for p in snap.values() {
                // WF5: unique_name parses cleanly and matches deterministic IDs.
                let parsed = PromiseName::parse(&p.unique_name, read_limits)
                    .expect("WF5: stored unique_name must parse");
                assert_eq!(parsed.promise_id(), p.id, "WF5: deterministic PromiseId");
                if let Some(ref t) = p.task {
                    assert_eq!(parsed.task_id(), t.id, "WF5: deterministic TaskId");
                    assert_eq!(parsed.task_name().as_str(), t.task_name);
                }

                // WF6 & CS3: root and parent pointers + root_scope lineage.
                assert_eq!(
                    parsed.root_name(),
                    p.root_scope,
                    "CS3: parsed root_name must equal root_scope"
                );
                match p.parent {
                    None => {
                        assert_eq!(p.root, None, "WF6: root has root == None");
                        assert_eq!(parsed.depth(), 0, "WF6: root has depth 0");
                    }
                    Some(parent_id) => {
                        assert!(parsed.depth() >= 1, "WF6: child has depth >= 1");
                        let parent = snap.get(&parent_id).expect("WF6: parent exists");
                        let expected_root = parent.root.unwrap_or(parent.id);
                        assert_eq!(
                            p.root,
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
                if let Some(init) = self.initial_records.get(&p.id) {
                    assert_eq!(p.id, init.id, "MT2: id immutable");
                    assert_eq!(
                        p.unique_name, init.unique_name,
                        "MT2: unique_name immutable"
                    );
                    assert_eq!(p.root_scope, init.root_scope, "MT2: root_scope immutable");
                    assert_eq!(p.root, init.root, "MT2: root immutable");
                    assert_eq!(p.parent, init.parent, "MT2: parent immutable");
                    assert_eq!(
                        p.action_name, init.action_name,
                        "MT2: action_name immutable"
                    );
                    assert_eq!(p.version, init.version, "MT2: version immutable");
                    assert_eq!(p.data, init.data, "MT2: data immutable");
                    assert_eq!(p.data_hash, init.data_hash, "MT2: data_hash immutable");
                    assert_eq!(
                        p.requester_identity, init.requester_identity,
                        "MT2: requester_identity immutable"
                    );
                    assert_eq!(p.detached, init.detached, "MT2: detached immutable");
                    assert!(
                        p.deadline >= init.deadline,
                        "MT2: deadline is monotonic and never decreases"
                    );
                }

                // MT3: terminal settlement is permanent.
                if let Some(prev_term) = self.terminal_records.get(&p.id) {
                    assert_eq!(p.status, prev_term.status, "MT3: terminal status immutable");
                    assert_eq!(p.result, prev_term.result, "MT3: terminal result immutable");
                    assert_eq!(
                        p.task.as_ref().map(|t| t.status),
                        prev_term.task.as_ref().map(|t| t.status),
                        "MT3: terminal task status immutable"
                    );
                } else if p.status.is_terminal() {
                    self.terminal_records.insert(p.id, p.clone());
                }

                // Task predicates: WF1, WF2, WF3, WF4, CS1, CS2, MT4.
                if let Some(ref task) = p.task {
                    // WF1, WF2, WF3: lock pair & lease cap.
                    match task.status {
                        TaskStatus::Locked => {
                            assert!(task.locked_by.is_some(), "WF1: Locked requires locked_by");
                            let exp = task
                                .lock_expires_at
                                .expect("WF1: Locked requires lock_expires_at");
                            assert!(exp <= p.deadline, "WF3: lock_expires_at <= deadline");
                        }
                        TaskStatus::Blocked => {
                            assert_eq!(
                                task.locked_by.is_some(),
                                task.lock_expires_at.is_some(),
                                "WF2: Blocked lock pair must be both Some or both None"
                            );
                            if let Some(exp) = task.lock_expires_at {
                                assert!(exp <= p.deadline, "WF3: Blocked lease <= deadline");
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
                    match p.status {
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

                    // CS1 & CS2: Blocked iff >= 1 direct non-detached pending child.
                    if p.status == PromiseStatus::Pending {
                        let has_blocking_child =
                            children_by_parent.get(&p.id).is_some_and(|kids| {
                                kids.iter().any(|kid_id| {
                                    snap.get(kid_id).is_some_and(|kid| {
                                        !kid.detached && kid.status == PromiseStatus::Pending
                                    })
                                })
                            });
                        assert_eq!(
                            task.status == TaskStatus::Blocked,
                            has_blocking_child,
                            "CS1/CS2: Blocked status must match non-detached pending children"
                        );
                    }

                    // MT4: monotonic task fence (strict > on lock, release, lease expiry, unlock-on-unblock, cancel).
                    if let Some(prev_task) = self
                        .prev_snapshot
                        .get(&p.id)
                        .and_then(|prev_p| prev_p.task.as_ref())
                    {
                        assert!(
                            task.fence >= prev_task.fence,
                            "MT4: fence must never decrease"
                        );
                        if strict_fence_bump_id == Some(p.id) {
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

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(48))]

        #[test]
        fn resonate_conformance_oracle_holds_across_randomized_traces(
            ops in prop::collection::vec(trace_op_strategy(), 1..45),
        ) {
            foundation_core::valtron::block_on_future_scoped(async {
                let fixture = PromiseFixture::new();
                let mut oracle = ConformanceOracle::new();

                for op in ops {
                    let mut pure_error = false;
                    let mut cancelled_target = None;
                    let mut strict_fence_bump = None;

                    match op {
                        TraceOp::CreateRoot {
                            slot,
                            actor,
                            is_task,
                            data_byte,
                            deadline_ms,
                            corrupt_sig,
                        } => {
                            let name = format!("root_{slot}");
                            let deadline = fixture.now_ms() + u64::from(deadline_ms);
                            if is_task {
                                let mut req = sign_root_task(
                                    pick_actor(&fixture, actor),
                                    &name,
                                    &[data_byte],
                                    Some(deadline),
                                );
                                if corrupt_sig {
                                    req.signature = RequestSignature::new(vec![9u8; 32]);
                                }
                                match fixture.store.create_task(req).await {
                                    Ok(out) => oracle.record_known(out.promise()),
                                    Err(err) => pure_error = is_pure_no_mutation_error(&err),
                                }
                            } else {
                                let mut req = sign_root_promise(
                                    pick_actor(&fixture, actor),
                                    &name,
                                    &[data_byte],
                                    Some(deadline),
                                );
                                if corrupt_sig {
                                    req.signature = RequestSignature::new(vec![9u8; 32]);
                                }
                                match fixture.store.create_promise(req).await {
                                    Ok(out) => oracle.record_known(out.promise()),
                                    Err(err) => pure_error = is_pure_no_mutation_error(&err),
                                }
                            }
                        }
                        TraceOp::CreateChild {
                            parent_idx,
                            child_tag,
                            actor,
                            is_task,
                            detached,
                            use_valid_fence,
                            bad_lineage,
                        } => {
                            if let Some(parent_name) = oracle.pick_name(parent_idx).map(str::to_owned) {
                                let parent_id = PromiseId::from_unique_name(&parent_name);
                                if let Some(parent_rec) =
                                    fixture.store.get_by_id(parent_id).await.ok().flatten()
                                {
                                    let sep = if parent_rec.parent.is_none() { "." } else { "::" };
                                    let child_name = if bad_lineage {
                                        format!("wrongroot.c_{child_tag}")
                                    } else {
                                        format!("{parent_name}{sep}c_{child_tag}")
                                    };
                                    let fence = if use_valid_fence {
                                        parent_rec.task.as_ref().map_or(0, |t| t.fence)
                                    } else {
                                        9_999
                                    };
                                    let deadline = fixture.now_ms() + 3_000;
                                    if is_task {
                                        let req = sign_child_task(
                                            pick_actor(&fixture, actor),
                                            &child_name,
                                            &parent_rec.root_scope,
                                            parent_id,
                                            fence,
                                            detached,
                                            &[child_tag],
                                            deadline,
                                        );
                                        match fixture.store.create_task(req).await {
                                            Ok(out) => oracle.record_known(out.promise()),
                                            Err(err) => pure_error = is_pure_no_mutation_error(&err),
                                        }
                                    } else {
                                        let req = sign_child_promise(
                                            pick_actor(&fixture, actor),
                                            &child_name,
                                            &parent_rec.root_scope,
                                            parent_id,
                                            fence,
                                            detached,
                                            &[child_tag],
                                            deadline,
                                        );
                                        match fixture.store.create_promise(req).await {
                                            Ok(out) => oracle.record_known(out.promise()),
                                            Err(err) => pure_error = is_pure_no_mutation_error(&err),
                                        }
                                    }
                                }
                            }
                        }
                        TraceOp::Lock {
                            target_idx,
                            actor,
                            lease_ms,
                        } => {
                            if let Some(name) = oracle.pick_name(target_idx) {
                                let id = PromiseId::from_unique_name(name);
                                let req = sign_lock(
                                    pick_actor(&fixture, actor),
                                    id,
                                    i64::from(lease_ms),
                                );
                                match fixture.store.lock_task(req).await {
                                    Ok(_) => strict_fence_bump = Some(id),
                                    Err(err) => pure_error = is_pure_no_mutation_error(&err),
                                }
                            }
                        }
                        TraceOp::Renew {
                            target_idx,
                            actor,
                            lease_ms,
                            use_valid_fence,
                        } => {
                            if let Some(name) = oracle.pick_name(target_idx) {
                                let id = PromiseId::from_unique_name(name);
                                let fence = if use_valid_fence {
                                    fixture
                                        .store
                                        .get_by_id(id)
                                        .await
                                        .ok()
                                        .flatten()
                                        .and_then(|p| p.task.map(|t| t.fence))
                                        .unwrap_or(0)
                                } else {
                                    9_999
                                };
                                let req = SignedRequest::sign(
                                    pick_actor(&fixture, actor),
                                    RenewLeaseRequest {
                                        promise_id: id,
                                        fence,
                                        lease_duration_ms: i64::from(lease_ms),
                                    },
                                )
                                .expect("sign");
                                if let Err(err) = fixture.store.renew_lease(req).await {
                                    pure_error = is_pure_no_mutation_error(&err);
                                }
                            }
                        }
                        TraceOp::Release {
                            target_idx,
                            actor,
                            use_valid_fence,
                        } => {
                            if let Some(name) = oracle.pick_name(target_idx) {
                                let id = PromiseId::from_unique_name(name);
                                let fence = if use_valid_fence {
                                    fixture
                                        .store
                                        .get_by_id(id)
                                        .await
                                        .ok()
                                        .flatten()
                                        .and_then(|p| p.task.map(|t| t.fence))
                                        .unwrap_or(0)
                                } else {
                                    9_999
                                };
                                let req = SignedRequest::sign(
                                    pick_actor(&fixture, actor),
                                    ReleaseLockRequest {
                                        promise_id: id,
                                        fence,
                                    },
                                )
                                .expect("sign");
                                match fixture.store.release_lock(req).await {
                                    Ok(_) => strict_fence_bump = Some(id),
                                    Err(err) => pure_error = is_pure_no_mutation_error(&err),
                                }
                            }
                        }
                        TraceOp::ExpireLease { target_idx } => {
                            if let Some(name) = oracle.pick_name(target_idx) {
                                let id = PromiseId::from_unique_name(name);
                                let had_expired_lock = fixture
                                    .store
                                    .get_by_id(id)
                                    .await
                                    .ok()
                                    .flatten()
                                    .and_then(|p| p.task)
                                    .is_some_and(|t| {
                                        t.locked_by.is_some()
                                            && t.lock_expires_at
                                                .is_some_and(|exp| fixture.now_ms() >= exp)
                                    });
                                match fixture.store.expire_lease(id).await {
                                    Ok(_) if had_expired_lock => strict_fence_bump = Some(id),
                                    Ok(_) => {}
                                    Err(err) => pure_error = is_pure_no_mutation_error(&err),
                                }
                            }
                        }
                        TraceOp::SettlePromise {
                            target_idx,
                            actor,
                            resolve,
                        } => {
                            if let Some(name) = oracle.pick_name(target_idx) {
                                let id = PromiseId::from_unique_name(name);
                                let req = SignedRequest::sign(
                                    pick_actor(&fixture, actor),
                                    SettlePromiseRequest {
                                        promise_id: id,
                                        version: "1.0.0".to_owned(),
                                        status: if resolve {
                                            PromiseStatus::Resolved
                                        } else {
                                            PromiseStatus::RejectedFailed
                                        },
                                        result: Some(PromisePayload::binary(b"res")),
                                    },
                                )
                                .expect("sign");
                                if let Err(err) = fixture.store.settle_promise(req).await {
                                    pure_error = is_pure_no_mutation_error(&err);
                                }
                            }
                        }
                        TraceOp::SettleTask {
                            target_idx,
                            actor,
                            fulfill,
                            use_valid_fence,
                        } => {
                            if let Some(name) = oracle.pick_name(target_idx) {
                                let id = PromiseId::from_unique_name(name);
                                let fence = if use_valid_fence {
                                    fixture
                                        .store
                                        .get_by_id(id)
                                        .await
                                        .ok()
                                        .flatten()
                                        .and_then(|p| p.task.map(|t| t.fence))
                                        .unwrap_or(0)
                                } else {
                                    9_999
                                };
                                let req = SignedRequest::sign(
                                    pick_actor(&fixture, actor),
                                    SettleTaskRequest {
                                        promise_id: id,
                                        fence,
                                        version: "1.0.0".to_owned(),
                                        status: if fulfill {
                                            TaskStatus::Fulfilled
                                        } else {
                                            TaskStatus::Failed
                                        },
                                        result: Some(PromisePayload::binary(b"res")),
                                        retryable: false,
                                    },
                                )
                                .expect("sign");
                                if let Err(err) = fixture.store.settle_task(req).await {
                                    pure_error = is_pure_no_mutation_error(&err);
                                }
                            }
                        }
                        TraceOp::Cancel {
                            target_idx,
                            actor,
                            use_valid_fence,
                        } => {
                            if let Some(name) = oracle.pick_name(target_idx) {
                                let id = PromiseId::from_unique_name(name);
                                let existing = fixture.store.get_by_id(id).await.ok().flatten();
                                let was_task = existing.as_ref().is_some_and(|p| p.task.is_some());
                                let fence = if use_valid_fence {
                                    existing.and_then(|p| p.task.map(|t| t.fence))
                                } else {
                                    Some(9_999)
                                };
                                let req = SignedRequest::sign(
                                    pick_actor(&fixture, actor),
                                    CancelPromiseRequest {
                                        promise_id: id,
                                        fence,
                                        result: Some(PromisePayload::binary(b"cancel")),
                                    },
                                )
                                .expect("sign");
                                match fixture.store.cancel(req).await {
                                    Ok(_) => {
                                        cancelled_target = Some(id);
                                        if was_task {
                                            strict_fence_bump = Some(id);
                                        }
                                    }
                                    Err(err) => pure_error = is_pure_no_mutation_error(&err),
                                }
                            }
                        }
                        TraceOp::AdvanceClock { delta_ms } => {
                            fixture.advance_ms(u64::from(delta_ms));
                        }
                        TraceOp::ExpireDeadline { target_idx } => {
                            if let Some(name) = oracle.pick_name(target_idx) {
                                let id = PromiseId::from_unique_name(name);
                                if let Err(err) = fixture.store.expire_deadline(id).await {
                                    pure_error = is_pure_no_mutation_error(&err);
                                }
                            }
                        }
                    }

                    oracle
                        .check_step(&fixture, pure_error, cancelled_target, strict_fence_bump)
                        .await;
                }
            });
        }
    }
}
