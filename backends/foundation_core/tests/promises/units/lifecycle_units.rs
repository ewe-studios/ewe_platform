//! Unit tests, property model oracle, and deterministic simulation tests (DST)
//! for durable promises and tasks.

use crate::infra::fixtures::promise_fixture::PromiseFixture;
use crate::infra::helpers::promise_signer::TestActorSigner;
use core::time::Duration;
use foundation_compact::crypto::{ActorSigner, Blake3Hasher};
use foundation_compact::uuid::UuidV8;
use foundation_core::durable::promises::shared::{
    CancelPromiseRequest, CreatePromiseRequest, CreateTaskRequest, LockTaskRequest, Promise,
    PromiseConfig, PromiseDocument, PromiseId, PromisePayload, PromiseStatus, PromiseStore,
    PromiseStoreError, ReleaseLockRequest, RenewLeaseRequest, SettlePromiseRequest,
    SettleTaskRequest, SignedRequest, TaskId, TaskStatus,
};
use foundation_core::valtron::valtron_test;
use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::str::FromStr;

fn sign_create_promise(
    signer: &TestActorSigner,
    unique_name: &str,
    root_scope: &str,
    deadline: Option<u64>,
) -> SignedRequest<CreatePromiseRequest> {
    SignedRequest::sign(
        signer,
        CreatePromiseRequest {
            unique_name: unique_name.to_owned(),
            root_scope: root_scope.to_owned(),
            parent: None,
            parent_fence: None,
            detached: false,
            action_name: "run_action".to_owned(),
            version: None,
            data: PromisePayload::binary(b"payload"),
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
    .expect("sign create_promise")
}

fn sign_create_task(
    signer: &TestActorSigner,
    unique_name: &str,
    root_scope: &str,
    deadline: Option<u64>,
) -> SignedRequest<CreateTaskRequest> {
    SignedRequest::sign(
        signer,
        CreateTaskRequest {
            unique_name: unique_name.to_owned(),
            root_scope: root_scope.to_owned(),
            parent: None,
            parent_fence: None,
            detached: false,
            action_name: "run_task".to_owned(),
            version: "1.0.0".to_owned(),
            data: PromisePayload::binary(b"task-payload"),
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
    .expect("sign create_task")
}

#[test]
fn promise_id_and_task_id_are_deterministic_and_roundtrip() {
    let p1 = PromiseId::from_unique_name("order/42");
    let p2 = PromiseId::from_unique_name("order/42");
    let p3 = PromiseId::from_unique_name("order/43");
    assert_eq!(p1, p2);
    assert_ne!(p1, p3);

    let p_str = p1.to_string();
    let parsed_p = UuidV8::from_str(&p_str).expect("parse PromiseId UuidV8");
    assert_eq!(PromiseId::from_uuid(parsed_p), p1);
    assert_eq!(p1.as_uuid(), &parsed_p);
    assert_eq!(p1.as_uuid().as_uuid().get_version_num(), 8);

    let p_json = serde_json::to_string(&p1).expect("serialize PromiseId");
    let p_de: PromiseId = serde_json::from_str(&p_json).expect("deserialize PromiseId");
    assert_eq!(p_de, p1);

    let t1 = TaskId::from_promise_name("order/42");
    let t2 = TaskId::from_promise_name("order/42");
    let t3 = TaskId::from_promise_name("order/43");
    assert_eq!(t1, t2);
    assert_ne!(t1, t3);
    assert_eq!(TaskId::task_name_for("order/42"), "task::order/42");
    assert_ne!(t1.as_uuid(), p1.as_uuid());

    let t_str = t1.to_string();
    let parsed_t = UuidV8::from_str(&t_str).expect("parse TaskId UuidV8");
    assert_eq!(TaskId::from_uuid(parsed_t), t1);
    assert_eq!(t1.as_uuid(), &parsed_t);
    assert_eq!(t1.as_uuid().as_uuid().get_version_num(), 8);

    let t_json = serde_json::to_string(&t1).expect("serialize TaskId");
    let t_de: TaskId = serde_json::from_str(&t_json).expect("deserialize TaskId");
    assert_eq!(t_de, t1);
}

#[test]
fn status_terminal_predicates_match_all_variants() {
    assert!(!PromiseStatus::Pending.is_terminal());
    assert!(PromiseStatus::Resolved.is_terminal());
    assert!(PromiseStatus::RejectedFailed.is_terminal());
    assert!(PromiseStatus::RejectedTimeout.is_terminal());
    assert!(PromiseStatus::RejectedCancelled.is_terminal());

    assert!(!TaskStatus::Pending.is_terminal());
    assert!(!TaskStatus::Locked.is_terminal());
    assert!(!TaskStatus::Unlocked.is_terminal());
    assert!(!TaskStatus::Blocked.is_terminal());
    assert!(TaskStatus::Fulfilled.is_terminal());
    assert!(TaskStatus::Failed.is_terminal());
    assert!(TaskStatus::Expired.is_terminal());
    assert!(TaskStatus::Cancelled.is_terminal());
}

#[test]
fn promise_config_defaults_and_builder_overrides() {
    let default_cfg = PromiseConfig::default();
    assert_eq!(default_cfg.default_deadline, Duration::from_hours(24));
    assert_eq!(default_cfg.default_taskless_version, "0.0.1");
    assert_eq!(default_cfg.max_name_bytes, 1024);
    assert_eq!(default_cfg.max_data_bytes, 1_048_576);
    assert_eq!(default_cfg.max_result_bytes, 1_048_576);
    assert_eq!(default_cfg.max_metadata_bytes, 65_536);
    assert_eq!(default_cfg.max_lease_duration, Duration::from_hours(1));

    let custom = PromiseConfig::default()
        .with_default_deadline(Duration::from_secs(300))
        .with_default_taskless_version("2.1.0")
        .with_max_name_bytes(32)
        .with_max_data_bytes(64)
        .with_max_result_bytes(48)
        .with_max_metadata_bytes(24)
        .with_max_lease_duration(Duration::from_secs(15));

    assert_eq!(custom.default_deadline, Duration::from_secs(300));
    assert_eq!(custom.default_taskless_version, "2.1.0");
    assert_eq!(custom.max_name_bytes, 32);
    assert_eq!(custom.max_data_bytes, 64);
    assert_eq!(custom.max_result_bytes, 48);
    assert_eq!(custom.max_metadata_bytes, 24);
    assert_eq!(custom.max_lease_duration, Duration::from_secs(15));
}

#[test]
#[allow(clippy::too_many_lines)]
fn promise_store_error_display_and_std_error_formatting() {
    let sample_promise = Promise {
        id: PromiseId::from_unique_name("sample"),
        unique_name: "sample".to_owned(),
        root_scope: "root".to_owned(),
        root: None,
        parent: None,
        detached: false,
        action_name: "act".to_owned(),
        version: "1.0.0".to_owned(),
        data: PromisePayload::empty(),
        data_hash: Blake3Hasher::hash_bytes(&[]),
        metadata: BTreeMap::new(),
        requester_identity: TestActorSigner::from_name("req").public_key().clone(),
        settled_by: None,
        result: None,
        start_at: None,
        deadline: 1_000,
        status: PromiseStatus::Resolved,
        task: None,
        document: PromiseDocument::None,
        document_version: 0,
        quarantine_policy: None,
        ancestry_group_id: None,
        awaiting_trigger: false,
        trigger_payload: None,
        triggered_at: None,
        scope: None,
    };

    let cases: Vec<(PromiseStoreError, &str)> = vec![
        (
            PromiseStoreError::ParameterConflict,
            "parameter conflict with existing record",
        ),
        (
            PromiseStoreError::PastDeadline,
            "deadline is at or before server time",
        ),
        (
            PromiseStoreError::InvalidLeaseDuration,
            "lease duration must be greater than zero",
        ),
        (PromiseStoreError::NotFound, "promise or task not found"),
        (PromiseStoreError::NotLocked, "task is not locked"),
        (
            PromiseStoreError::NotOwner,
            "caller is not the owning worker",
        ),
        (
            PromiseStoreError::FenceMismatch,
            "task fence does not match",
        ),
        (PromiseStoreError::LeaseExpired, "task lease has expired"),
        (
            PromiseStoreError::DeadlineExpired,
            "promise deadline has expired",
        ),
        (
            PromiseStoreError::BlockedByPendingChildren,
            "parent task is blocked by pending children",
        ),
        (
            PromiseStoreError::VersionMismatch,
            "version does not match promise version",
        ),
        (
            PromiseStoreError::DirectTasklessSettleForbidden,
            "task-backed promise rejects direct taskless settlement",
        ),
        (
            PromiseStoreError::AlreadySettled(Box::new(sample_promise)),
            "promise is already settled",
        ),
        (
            PromiseStoreError::UnauthorizedCancel,
            "caller is not authorized to cancel promise",
        ),
        (
            PromiseStoreError::InvalidSignature,
            "request signature is invalid",
        ),
        (
            PromiseStoreError::InvalidLineage,
            "invalid parent-child lineage",
        ),
        (
            PromiseStoreError::InvalidSettlementStatus,
            "invalid settlement status",
        ),
        (
            PromiseStoreError::LimitExceeded,
            "configured limit exceeded",
        ),
        (
            PromiseStoreError::MissingContext,
            "required context is missing",
        ),
        (
            PromiseStoreError::Storage("disk full".to_owned()),
            "storage error: disk full",
        ),
    ];

    for (err, expected) in cases {
        assert_eq!(err.to_string(), expected);
        assert!(err.source().is_none());
    }
}

#[valtron_test]
async fn config_limits_enforce_size_caps_and_lease_duration_cap() {
    let config = PromiseConfig::default()
        .with_default_deadline(Duration::from_secs(60))
        .with_default_taskless_version("9.9.9")
        .with_max_name_bytes(16)
        .with_max_data_bytes(32)
        .with_max_result_bytes(24)
        .with_max_metadata_bytes(10)
        .with_max_lease_duration(Duration::from_millis(500));
    let fixture = PromiseFixture::with_config(config.clone());
    assert_eq!(fixture.store.config(), &config);

    let deadline = fixture.now_ms() + 10_000;

    // Over-limit unique_name.
    let err = fixture
        .store
        .create_promise(sign_create_promise(
            &fixture.requester,
            "this_unique_name_is_too_long",
            "this_unique_name_is_too_long",
            Some(deadline),
        ))
        .await
        .expect_err("over-limit unique_name must fail");
    assert_eq!(err, PromiseStoreError::LimitExceeded);

    // Empty unique_name.
    let err = fixture
        .store
        .create_promise(sign_create_promise(
            &fixture.requester,
            "",
            "root",
            Some(deadline),
        ))
        .await
        .expect_err("empty unique_name must fail");
    assert_eq!(err, PromiseStoreError::InvalidPromiseName);

    // Over-limit root_scope.
    let err = fixture
        .store
        .create_promise(sign_create_promise(
            &fixture.requester,
            "root_scope_too_long",
            "root_scope_too_long",
            Some(deadline),
        ))
        .await
        .expect_err("over-limit root_scope must fail");
    assert_eq!(err, PromiseStoreError::LimitExceeded);

    // Dotted root_scope violates lineage rule.
    let err = fixture
        .store
        .create_promise(sign_create_promise(
            &fixture.requester,
            "ok_name_dot",
            "bad.scope",
            Some(deadline),
        ))
        .await
        .expect_err("dotted root_scope must fail");
    assert_eq!(err, PromiseStoreError::InvalidLineage);

    // Over-limit action_name.
    let over_action = SignedRequest::sign(
        &fixture.requester,
        CreatePromiseRequest {
            unique_name: "ok_act".to_owned(),
            root_scope: "ok_act".to_owned(),
            parent: None,
            parent_fence: None,
            detached: false,
            action_name: "action_name_exceeds_sixteen".to_owned(),
            version: None,
            data: PromisePayload::empty(),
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
        fixture.store.create_promise(over_action).await.unwrap_err(),
        PromiseStoreError::LimitExceeded
    );

    // Over-limit version.
    let over_version = SignedRequest::sign(
        &fixture.requester,
        CreateTaskRequest {
            unique_name: "ok_ver".to_owned(),
            root_scope: "ok_ver".to_owned(),
            parent: None,
            parent_fence: None,
            detached: false,
            action_name: "act".to_owned(),
            version: "1.2.3.4.5.6.7.8.9.0".to_owned(),
            data: PromisePayload::empty(),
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
        fixture.store.create_task(over_version).await.unwrap_err(),
        PromiseStoreError::LimitExceeded
    );

    // Over-limit data.
    let over_data = SignedRequest::sign(
        &fixture.requester,
        CreatePromiseRequest {
            unique_name: "ok_data".to_owned(),
            root_scope: "ok_data".to_owned(),
            parent: None,
            parent_fence: None,
            detached: false,
            action_name: "act".to_owned(),
            version: None,
            data: PromisePayload::binary(vec![1u8; 33]),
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
        fixture.store.create_promise(over_data).await.unwrap_err(),
        PromiseStoreError::LimitExceeded
    );

    // Over-limit metadata.
    let mut big_meta = BTreeMap::new();
    big_meta.insert("key123".to_owned(), "val123".to_owned());
    let over_meta = SignedRequest::sign(
        &fixture.requester,
        CreatePromiseRequest {
            unique_name: "ok_meta".to_owned(),
            root_scope: "ok_meta".to_owned(),
            parent: None,
            parent_fence: None,
            detached: false,
            action_name: "act".to_owned(),
            version: None,
            data: PromisePayload::empty(),
            metadata: big_meta,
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
        fixture.store.create_promise(over_meta).await.unwrap_err(),
        PromiseStoreError::LimitExceeded
    );

    // Valid taskless promise uses configured default deadline and version.
    let now = fixture.now_ms();
    let created = fixture
        .store
        .create_promise(sign_create_promise(
            &fixture.requester,
            "local_p",
            "local_p",
            None,
        ))
        .await
        .expect("create_promise")
        .into_promise();
    assert_eq!(created.version, "9.9.9");
    assert_eq!(created.deadline, now + 60_000);

    // Over-limit result on settle_promise.
    let over_settle = SignedRequest::sign(
        &fixture.requester,
        SettlePromiseRequest {
            promise_id: created.id,
            version: "9.9.9".to_owned(),
            status: PromiseStatus::Resolved,
            result: Some(PromisePayload::binary(vec![b'x'; 25])),
        },
    )
    .expect("sign");
    assert_eq!(
        fixture.store.settle_promise(over_settle).await.unwrap_err(),
        PromiseStoreError::LimitExceeded
    );

    // Over-limit result on cancel.
    let over_cancel = SignedRequest::sign(
        &fixture.requester,
        CancelPromiseRequest {
            promise_id: created.id,
            fence: None,
            result: Some(PromisePayload::binary(vec![b'c'; 25])),
        },
    )
    .expect("sign");
    assert_eq!(
        fixture.store.cancel(over_cancel).await.unwrap_err(),
        PromiseStoreError::LimitExceeded
    );

    // Valid task with max_lease_duration capping on lock and renew.
    let task_p = fixture
        .store
        .create_task(
            SignedRequest::sign(
                &fixture.requester,
                CreateTaskRequest {
                    unique_name: "capped_task".to_owned(),
                    root_scope: "capped_task".to_owned(),
                    parent: None,
                    parent_fence: None,
                    detached: false,
                    action_name: "act".to_owned(),
                    version: "1.0.0".to_owned(),
                    data: PromisePayload::binary(b"ok"),
                    metadata: BTreeMap::new(),
                    start_at: None,
                    deadline: Some(fixture.now_ms() + 10_000),
                    document: PromiseDocument::None,
                    retry_policy: None,
                    quarantine_policy: None,
                    ancestry_group_id: None,
                    awaiting_trigger: false,
                    scope: None,
                },
            )
            .expect("sign"),
        )
        .await
        .expect("create_task")
        .into_promise();

    let lock_now = fixture.now_ms();
    let locked = fixture
        .store
        .lock_task(
            SignedRequest::sign(
                &fixture.worker_a,
                LockTaskRequest {
                    promise_id: task_p.id,
                    lease_duration_ms: 5_000,
                },
            )
            .expect("sign"),
        )
        .await
        .expect("lock_task");
    let task = locked.task.as_ref().expect("task");
    assert_eq!(task.lock_expires_at, Some(lock_now + 500));

    fixture.advance_ms(200);
    let renew_now = fixture.now_ms();
    let renewed = fixture
        .store
        .renew_lease(
            SignedRequest::sign(
                &fixture.worker_a,
                RenewLeaseRequest {
                    promise_id: task_p.id,
                    fence: task.fence,
                    lease_duration_ms: 5_000,
                },
            )
            .expect("sign"),
        )
        .await
        .expect("renew_lease");
    assert_eq!(
        renewed.task.as_ref().expect("task").lock_expires_at,
        Some(renew_now + 500)
    );

    // Over-limit result on settle_task.
    let over_task_settle = SignedRequest::sign(
        &fixture.worker_a,
        SettleTaskRequest {
            promise_id: task_p.id,
            fence: task.fence,
            version: "1.0.0".to_owned(),
            status: TaskStatus::Fulfilled,
            result: Some(PromisePayload::binary(vec![b'z'; 25])),
            retryable: false,
        },
    )
    .expect("sign");
    assert_eq!(
        fixture
            .store
            .settle_task(over_task_settle)
            .await
            .unwrap_err(),
        PromiseStoreError::LimitExceeded
    );
}

#[valtron_test]
async fn multi_level_lineage_unblocking_and_three_level_cancel_cascade() {
    let fixture = PromiseFixture::new();
    let deadline = fixture.now_ms() + 120_000;

    // Level 0: root task.
    let root = fixture
        .store
        .create_task(sign_create_task(
            &fixture.requester,
            "tree",
            "tree",
            Some(deadline),
        ))
        .await
        .expect("create root")
        .into_promise();
    assert_eq!(root.root, None);
    assert_eq!(root.parent, None);

    let root_locked = fixture
        .store
        .lock_task(
            SignedRequest::sign(
                &fixture.worker_a,
                LockTaskRequest {
                    promise_id: root.id,
                    lease_duration_ms: 30_000,
                },
            )
            .expect("sign"),
        )
        .await
        .expect("lock root");
    let root_fence = root_locked.task.as_ref().expect("task").fence;

    // Level 1: child task under root.
    let child = fixture
        .store
        .create_task(
            SignedRequest::sign(
                &fixture.worker_a,
                CreateTaskRequest {
                    unique_name: "tree.child".to_owned(),
                    root_scope: "tree".to_owned(),
                    parent: Some(root.id),
                    parent_fence: Some(root_fence),
                    detached: false,
                    action_name: "child_act".to_owned(),
                    version: "1.0.0".to_owned(),
                    data: PromisePayload::binary(b"c"),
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
            .expect("sign"),
        )
        .await
        .expect("create child")
        .into_promise();
    assert_eq!(child.root, Some(root.id));
    assert_eq!(child.parent, Some(root.id));

    let child_locked = fixture
        .store
        .lock_task(
            SignedRequest::sign(
                &fixture.worker_b,
                LockTaskRequest {
                    promise_id: child.id,
                    lease_duration_ms: 30_000,
                },
            )
            .expect("sign"),
        )
        .await
        .expect("lock child");
    let child_fence = child_locked.task.as_ref().expect("task").fence;

    // Level 2: grandchild task under child.
    let grandchild = fixture
        .store
        .create_task(
            SignedRequest::sign(
                &fixture.worker_b,
                CreateTaskRequest {
                    unique_name: "tree.child::grandchild".to_owned(),
                    root_scope: "tree".to_owned(),
                    parent: Some(child.id),
                    parent_fence: Some(child_fence),
                    detached: false,
                    action_name: "grandchild_act".to_owned(),
                    version: "1.0.0".to_owned(),
                    data: PromisePayload::binary(b"g"),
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
            .expect("sign"),
        )
        .await
        .expect("create grandchild")
        .into_promise();
    assert_eq!(grandchild.root, Some(root.id));
    assert_eq!(grandchild.parent, Some(child.id));

    let gc_locked = fixture
        .store
        .lock_task(
            SignedRequest::sign(
                &fixture.worker_a,
                LockTaskRequest {
                    promise_id: grandchild.id,
                    lease_duration_ms: 30_000,
                },
            )
            .expect("sign"),
        )
        .await
        .expect("lock grandchild");
    let gc_fence = gc_locked.task.as_ref().expect("task").fence;

    // Level 3: great-grandchild taskless promise under grandchild.
    let great_grandchild = fixture
        .store
        .create_promise(
            SignedRequest::sign(
                &fixture.worker_a,
                CreatePromiseRequest {
                    unique_name: "tree.child::grandchild::great_grandchild".to_owned(),
                    root_scope: "tree".to_owned(),
                    parent: Some(grandchild.id),
                    parent_fence: Some(gc_fence),
                    detached: false,
                    action_name: "ggc_act".to_owned(),
                    version: Some("1.0.0".to_owned()),
                    data: PromisePayload::binary(b"gg"),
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
            .expect("sign"),
        )
        .await
        .expect("create great_grandchild")
        .into_promise();
    assert_eq!(great_grandchild.root, Some(root.id));
    assert_eq!(great_grandchild.parent, Some(grandchild.id));

    // Settle great-grandchild: unblocks grandchild only, not child or root.
    fixture
        .store
        .settle_promise(
            SignedRequest::sign(
                &fixture.worker_a,
                SettlePromiseRequest {
                    promise_id: great_grandchild.id,
                    version: "1.0.0".to_owned(),
                    status: PromiseStatus::Resolved,
                    result: Some(PromisePayload::binary(b"gg-ok")),
                },
            )
            .expect("sign"),
        )
        .await
        .expect("settle great_grandchild");

    assert_eq!(
        fixture
            .store
            .get_by_id(grandchild.id)
            .await
            .expect("get")
            .expect("some")
            .task
            .expect("task")
            .status,
        TaskStatus::Locked
    );
    assert_eq!(
        fixture
            .store
            .get_by_id(child.id)
            .await
            .expect("get")
            .expect("some")
            .task
            .expect("task")
            .status,
        TaskStatus::Blocked
    );
    assert_eq!(
        fixture
            .store
            .get_by_id(root.id)
            .await
            .expect("get")
            .expect("some")
            .task
            .expect("task")
            .status,
        TaskStatus::Blocked
    );

    // Settle grandchild: unblocks child without unblocking root.
    fixture
        .store
        .settle_task(
            SignedRequest::sign(
                &fixture.worker_a,
                SettleTaskRequest {
                    promise_id: grandchild.id,
                    fence: gc_fence,
                    version: "1.0.0".to_owned(),
                    status: TaskStatus::Fulfilled,
                    result: Some(PromisePayload::binary(b"g-ok")),
                    retryable: false,
                },
            )
            .expect("sign"),
        )
        .await
        .expect("settle grandchild");

    assert_eq!(
        fixture
            .store
            .get_by_id(child.id)
            .await
            .expect("get")
            .expect("some")
            .task
            .expect("task")
            .status,
        TaskStatus::Locked
    );
    assert_eq!(
        fixture
            .store
            .get_by_id(root.id)
            .await
            .expect("get")
            .expect("some")
            .task
            .expect("task")
            .status,
        TaskStatus::Blocked
    );

    // Spawn a fresh pending 3-level branch under child, then cancel root.
    let branch_l2 = fixture
        .store
        .create_task(
            SignedRequest::sign(
                &fixture.worker_b,
                CreateTaskRequest {
                    unique_name: "tree.child::branch_l2".to_owned(),
                    root_scope: "tree".to_owned(),
                    parent: Some(child.id),
                    parent_fence: Some(child_fence),
                    detached: false,
                    action_name: "b2".to_owned(),
                    version: "1.0.0".to_owned(),
                    data: PromisePayload::empty(),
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
            .expect("sign"),
        )
        .await
        .expect("create branch_l2")
        .into_promise();
    let b2_locked = fixture
        .store
        .lock_task(
            SignedRequest::sign(
                &fixture.worker_a,
                LockTaskRequest {
                    promise_id: branch_l2.id,
                    lease_duration_ms: 30_000,
                },
            )
            .expect("sign"),
        )
        .await
        .expect("lock branch_l2");
    let branch_l3 = fixture
        .store
        .create_task(
            SignedRequest::sign(
                &fixture.worker_a,
                CreateTaskRequest {
                    unique_name: "tree.child::branch_l2::branch_l3".to_owned(),
                    root_scope: "tree".to_owned(),
                    parent: Some(branch_l2.id),
                    parent_fence: Some(b2_locked.task.as_ref().expect("task").fence),
                    detached: false,
                    action_name: "b3".to_owned(),
                    version: "1.0.0".to_owned(),
                    data: PromisePayload::empty(),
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
            .expect("sign"),
        )
        .await
        .expect("create branch_l3")
        .into_promise();
    assert_eq!(branch_l3.root, Some(root.id));

    // Root requester cancels root: cascades to child, branch_l2, and branch_l3;
    // already-settled grandchild and great_grandchild remain Resolved.
    fixture
        .store
        .cancel(
            SignedRequest::sign(
                &fixture.requester,
                CancelPromiseRequest {
                    promise_id: root.id,
                    fence: None,
                    result: Some(PromisePayload::binary(b"abort")),
                },
            )
            .expect("sign"),
        )
        .await
        .expect("cancel root");

    for cancelled_id in [root.id, child.id, branch_l2.id, branch_l3.id] {
        let p = fixture
            .store
            .get_by_id(cancelled_id)
            .await
            .expect("get")
            .expect("some");
        assert_eq!(p.status, PromiseStatus::RejectedCancelled);
        assert_eq!(p.result.as_ref(), Some(&PromisePayload::binary(b"abort")));
        let t = p.task.expect("task");
        assert_eq!(t.status, TaskStatus::Cancelled);
        assert!(t.locked_by.is_none());
        assert!(t.lock_expires_at.is_none());
    }

    for settled_id in [grandchild.id, great_grandchild.id] {
        let p = fixture
            .store
            .get_by_id(settled_id)
            .await
            .expect("get")
            .expect("some");
        assert_eq!(p.status, PromiseStatus::Resolved);
    }
}

#[valtron_test]
async fn lookup_and_not_found_errors_cover_all_operations() {
    let fixture = PromiseFixture::new();
    let missing_id = PromiseId::from_unique_name("does/not/exist");

    assert_eq!(
        fixture
            .store
            .get_by_id(missing_id)
            .await
            .expect("get_by_id"),
        None
    );
    assert_eq!(
        fixture
            .store
            .get_by_name("does/not/exist")
            .await
            .expect("get_by_name"),
        None
    );

    assert_eq!(
        fixture
            .store
            .lock_task(
                SignedRequest::sign(
                    &fixture.worker_a,
                    LockTaskRequest {
                        promise_id: missing_id,
                        lease_duration_ms: 1_000,
                    },
                )
                .expect("sign"),
            )
            .await
            .unwrap_err(),
        PromiseStoreError::NotFound
    );
    assert_eq!(
        fixture
            .store
            .renew_lease(
                SignedRequest::sign(
                    &fixture.worker_a,
                    RenewLeaseRequest {
                        promise_id: missing_id,
                        fence: 1,
                        lease_duration_ms: 1_000,
                    },
                )
                .expect("sign"),
            )
            .await
            .unwrap_err(),
        PromiseStoreError::NotFound
    );
    assert_eq!(
        fixture
            .store
            .release_lock(
                SignedRequest::sign(
                    &fixture.worker_a,
                    ReleaseLockRequest {
                        promise_id: missing_id,
                        fence: 1,
                    },
                )
                .expect("sign"),
            )
            .await
            .unwrap_err(),
        PromiseStoreError::NotFound
    );
    assert_eq!(
        fixture.store.expire_lease(missing_id).await.unwrap_err(),
        PromiseStoreError::NotFound
    );
    assert_eq!(
        fixture
            .store
            .settle_promise(
                SignedRequest::sign(
                    &fixture.requester,
                    SettlePromiseRequest {
                        promise_id: missing_id,
                        version: "0.0.1".to_owned(),
                        status: PromiseStatus::Resolved,
                        result: None,
                    },
                )
                .expect("sign"),
            )
            .await
            .unwrap_err(),
        PromiseStoreError::NotFound
    );
    assert_eq!(
        fixture
            .store
            .settle_task(
                SignedRequest::sign(
                    &fixture.worker_a,
                    SettleTaskRequest {
                        promise_id: missing_id,
                        fence: 1,
                        version: "1.0.0".to_owned(),
                        status: TaskStatus::Fulfilled,
                        result: None,
                        retryable: false,
                    },
                )
                .expect("sign"),
            )
            .await
            .unwrap_err(),
        PromiseStoreError::NotFound
    );
    assert_eq!(
        fixture
            .store
            .cancel(
                SignedRequest::sign(
                    &fixture.requester,
                    CancelPromiseRequest {
                        promise_id: missing_id,
                        fence: None,
                        result: None,
                    },
                )
                .expect("sign"),
            )
            .await
            .unwrap_err(),
        PromiseStoreError::NotFound
    );
    assert_eq!(
        fixture.store.expire_deadline(missing_id).await.unwrap_err(),
        PromiseStoreError::NotFound
    );

    // Create a promise and verify get_by_id and get_by_name both return Some.
    let created = fixture
        .store
        .create_promise(sign_create_promise(
            &fixture.requester,
            "present_item",
            "present_item",
            Some(fixture.now_ms() + 10_000),
        ))
        .await
        .expect("create_promise")
        .into_promise();
    assert_eq!(
        fixture
            .store
            .get_by_id(created.id)
            .await
            .expect("get_by_id"),
        Some(created.clone())
    );
    assert_eq!(
        fixture
            .store
            .get_by_name("present_item")
            .await
            .expect("get_by_name"),
        Some(created.clone())
    );

    // Locking a taskless promise returns NotFound; task ops return NotLocked.
    assert_eq!(
        fixture
            .store
            .lock_task(
                SignedRequest::sign(
                    &fixture.worker_a,
                    LockTaskRequest {
                        promise_id: created.id,
                        lease_duration_ms: 1_000,
                    },
                )
                .expect("sign"),
            )
            .await
            .unwrap_err(),
        PromiseStoreError::NotFound
    );
    assert_eq!(
        fixture
            .store
            .release_lock(
                SignedRequest::sign(
                    &fixture.worker_a,
                    ReleaseLockRequest {
                        promise_id: created.id,
                        fence: 0,
                    },
                )
                .expect("sign"),
            )
            .await
            .unwrap_err(),
        PromiseStoreError::NotLocked
    );
}

#[valtron_test]
async fn release_lock_on_blocked_task_clears_lock_increments_fence_and_stays_blocked() {
    let fixture = PromiseFixture::new();
    let deadline = fixture.now_ms() + 60_000;

    let parent = fixture
        .store
        .create_task(sign_create_task(
            &fixture.requester,
            "blk",
            "blk",
            Some(deadline),
        ))
        .await
        .expect("create parent")
        .into_promise();

    let locked = fixture
        .store
        .lock_task(
            SignedRequest::sign(
                &fixture.worker_a,
                LockTaskRequest {
                    promise_id: parent.id,
                    lease_duration_ms: 20_000,
                },
            )
            .expect("sign"),
        )
        .await
        .expect("lock parent");
    let fence_locked = locked.task.as_ref().expect("task").fence;
    assert_eq!(fence_locked, 1);

    let child = fixture
        .store
        .create_promise(
            SignedRequest::sign(
                &fixture.worker_a,
                CreatePromiseRequest {
                    unique_name: "blk.child".to_owned(),
                    root_scope: "blk".to_owned(),
                    parent: Some(parent.id),
                    parent_fence: Some(fence_locked),
                    detached: false,
                    action_name: "child".to_owned(),
                    version: Some("0.0.1".to_owned()),
                    data: PromisePayload::empty(),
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
            .expect("sign"),
        )
        .await
        .expect("create child")
        .into_promise();

    // Parent is now Blocked while still locked by worker_a.
    let blocked = fixture
        .store
        .get_by_id(parent.id)
        .await
        .expect("get")
        .expect("some");
    assert_eq!(
        blocked.task.as_ref().expect("task").status,
        TaskStatus::Blocked
    );
    assert_eq!(
        blocked.task.as_ref().expect("task").locked_by.as_ref(),
        Some(fixture.worker_a.public_key())
    );

    // Worker releases lock while Blocked.
    let released = fixture
        .store
        .release_lock(
            SignedRequest::sign(
                &fixture.worker_a,
                ReleaseLockRequest {
                    promise_id: parent.id,
                    fence: fence_locked,
                },
            )
            .expect("sign"),
        )
        .await
        .expect("release_lock on Blocked");
    let released_task = released.task.as_ref().expect("task");
    assert_eq!(released_task.status, TaskStatus::Blocked);
    assert_eq!(released_task.locked_by, None);
    assert_eq!(released_task.lock_expires_at, None);
    assert_eq!(released_task.fence, fence_locked + 1);

    // Settling the child unblocks the parent into Pending (no live lock) and increments fence.
    fixture
        .store
        .settle_promise(
            SignedRequest::sign(
                &fixture.worker_a,
                SettlePromiseRequest {
                    promise_id: child.id,
                    version: "0.0.1".to_owned(),
                    status: PromiseStatus::Resolved,
                    result: Some(PromisePayload::binary(b"done")),
                },
            )
            .expect("sign"),
        )
        .await
        .expect("settle child");

    let unblocked = fixture
        .store
        .get_by_id(parent.id)
        .await
        .expect("get")
        .expect("some");
    let unblocked_task = unblocked.task.as_ref().expect("task");
    assert_eq!(unblocked_task.status, TaskStatus::Pending);
    assert_eq!(unblocked_task.locked_by, None);
    assert_eq!(unblocked_task.lock_expires_at, None);
    assert_eq!(unblocked_task.fence, fence_locked + 2);
}

#[valtron_test]
async fn dst_seeded_multi_actor_workflow_replays_byte_for_byte_identically() {
    #[allow(clippy::too_many_lines)]
    async fn run_seeded_workflow(seed: u64) -> Vec<Promise> {
        let fixture = PromiseFixture::new();
        let mut rng = fastrand::Rng::with_seed(seed);
        let mut names: Vec<String> = Vec::new();
        let actors = [
            &fixture.requester,
            &fixture.worker_a,
            &fixture.worker_b,
            &fixture.unrelated_caller,
        ];

        for step in 0..45usize {
            let actor = actors[rng.usize(0..actors.len())];
            let now = fixture.now_ms();
            let action = rng.u8(0..10);

            match action {
                0 => {
                    let name = format!("dst_p_{}", rng.u8(0..6));
                    let offset = i64::from(rng.i16(-100..5_000));
                    let deadline = if offset >= 0 {
                        now.saturating_add(u64::try_from(offset).unwrap_or(0))
                    } else {
                        now.saturating_sub(u64::try_from(-offset).unwrap_or(0))
                    };
                    let _ = fixture
                        .store
                        .create_promise(sign_create_promise(actor, &name, &name, Some(deadline)))
                        .await;
                    if !names.contains(&name) {
                        names.push(name);
                    }
                }
                1 | 2 => {
                    let name = format!("dst_t_{}", rng.u8(0..6));
                    let deadline = now + u64::from(rng.u16(500..8_000));
                    let _ = fixture
                        .store
                        .create_task(sign_create_task(actor, &name, &name, Some(deadline)))
                        .await;
                    if !names.contains(&name) {
                        names.push(name);
                    }
                }
                3 if !names.is_empty() => {
                    let parent_name = names[rng.usize(0..names.len())].clone();
                    if let Ok(Some(parent)) = fixture.store.get_by_name(&parent_name).await {
                        let parent_fence = parent.task.as_ref().map(|t| t.fence);
                        let child_name = if parent.unique_name.contains('.') {
                            format!("{}::c_{step}", parent.unique_name)
                        } else {
                            format!("{}.c_{step}", parent.unique_name)
                        };
                        let detached = rng.bool();
                        let res = fixture
                            .store
                            .create_task(
                                SignedRequest::sign(
                                    actor,
                                    CreateTaskRequest {
                                        unique_name: child_name.clone(),
                                        root_scope: parent.root_scope.clone(),
                                        parent: Some(parent.id),
                                        parent_fence,
                                        detached,
                                        action_name: "child_act".to_owned(),
                                        version: "1.0.0".to_owned(),
                                        data: PromisePayload::binary(vec![u8::try_from(
                                            step % 251,
                                        )
                                        .unwrap_or(0)]),
                                        metadata: BTreeMap::new(),
                                        start_at: None,
                                        deadline: Some(now + 4_000),
                                        document: PromiseDocument::None,
                                        retry_policy: None,
                                        quarantine_policy: None,
                                        ancestry_group_id: None,
                                        awaiting_trigger: false,
                                        scope: None,
                                    },
                                )
                                .expect("sign"),
                            )
                            .await;
                        if res.is_ok() {
                            names.push(child_name);
                        }
                    }
                }
                4 if !names.is_empty() => {
                    let target = &names[rng.usize(0..names.len())];
                    let id = PromiseId::from_unique_name(target);
                    let lease = i64::from(rng.u16(200..2_500));
                    let _ = fixture
                        .store
                        .lock_task(
                            SignedRequest::sign(
                                actor,
                                LockTaskRequest {
                                    promise_id: id,
                                    lease_duration_ms: lease,
                                },
                            )
                            .expect("sign"),
                        )
                        .await;
                }
                5 if !names.is_empty() => {
                    let target = &names[rng.usize(0..names.len())];
                    if let Ok(Some(p)) = fixture.store.get_by_name(target).await {
                        let fence = p.task.as_ref().map_or(0, |t| t.fence);
                        let _ = fixture
                            .store
                            .renew_lease(
                                SignedRequest::sign(
                                    actor,
                                    RenewLeaseRequest {
                                        promise_id: p.id,
                                        fence,
                                        lease_duration_ms: 1_500,
                                    },
                                )
                                .expect("sign"),
                            )
                            .await;
                    }
                }
                6 if !names.is_empty() => {
                    let target = &names[rng.usize(0..names.len())];
                    if let Ok(Some(p)) = fixture.store.get_by_name(target).await {
                        let fence = p.task.as_ref().map_or(0, |t| t.fence);
                        let _ = fixture
                            .store
                            .release_lock(
                                SignedRequest::sign(
                                    actor,
                                    ReleaseLockRequest {
                                        promise_id: p.id,
                                        fence,
                                    },
                                )
                                .expect("sign"),
                            )
                            .await;
                    }
                }
                7 if !names.is_empty() => {
                    let target = &names[rng.usize(0..names.len())];
                    if let Ok(Some(p)) = fixture.store.get_by_name(target).await {
                        if let Some(t) = p.task.as_ref() {
                            let status = if rng.bool() {
                                TaskStatus::Fulfilled
                            } else {
                                TaskStatus::Failed
                            };
                            let _ = fixture
                                .store
                                .settle_task(
                                    SignedRequest::sign(
                                        actor,
                                        SettleTaskRequest {
                                            promise_id: p.id,
                                            fence: t.fence,
                                            version: p.version.clone(),
                                            status,
                                            result: Some(PromisePayload::binary(vec![
                                                u8::try_from(step % 251).unwrap_or(0),
                                            ])),
                                            retryable: false,
                                        },
                                    )
                                    .expect("sign"),
                                )
                                .await;
                        } else {
                            let status = if rng.bool() {
                                PromiseStatus::Resolved
                            } else {
                                PromiseStatus::RejectedFailed
                            };
                            let _ = fixture
                                .store
                                .settle_promise(
                                    SignedRequest::sign(
                                        actor,
                                        SettlePromiseRequest {
                                            promise_id: p.id,
                                            version: p.version.clone(),
                                            status,
                                            result: Some(PromisePayload::binary(vec![
                                                u8::try_from(step % 251).unwrap_or(0),
                                            ])),
                                        },
                                    )
                                    .expect("sign"),
                                )
                                .await;
                        }
                    }
                }
                8 if !names.is_empty() => {
                    let target = &names[rng.usize(0..names.len())];
                    if let Ok(Some(p)) = fixture.store.get_by_name(target).await {
                        let fence = p.task.as_ref().map(|t| t.fence);
                        let _ = fixture
                            .store
                            .cancel(
                                SignedRequest::sign(
                                    actor,
                                    CancelPromiseRequest {
                                        promise_id: p.id,
                                        fence,
                                        result: Some(PromisePayload::binary(b"cancel")),
                                    },
                                )
                                .expect("sign"),
                            )
                            .await;
                    }
                }
                _ => {
                    let delta = u64::from(rng.u16(50..900));
                    fixture.advance_ms(delta);
                    if !names.is_empty() {
                        let target = &names[rng.usize(0..names.len())];
                        let id = PromiseId::from_unique_name(target);
                        if rng.bool() {
                            let _ = fixture.store.expire_lease(id).await;
                        } else {
                            let _ = fixture.store.expire_deadline(id).await;
                        }
                    }
                }
            }
        }

        names.sort();
        names.dedup();
        let mut snapshot = Vec::new();
        for name in &names {
            if let Some(p) = fixture.store.get_by_name(name).await.expect("get_by_name") {
                snapshot.push(p);
            }
        }
        snapshot
    }

    let first = run_seeded_workflow(0x5EED_0001).await;
    let second = run_seeded_workflow(0x5EED_0001).await;
    assert_ne!(first.len(), 0);
    assert_eq!(first, second);

    let bytes_first = serde_json::to_vec(&first).expect("serialize first");
    let bytes_second = serde_json::to_vec(&second).expect("serialize second");
    assert_eq!(bytes_first, bytes_second);

    let other_seed = run_seeded_workflow(0x5EED_0002).await;
    assert_ne!(first, other_seed);
}

#[cfg(not(target_arch = "wasm32"))]
mod property_oracle {
    use super::*;
    use proptest::prelude::*;

    #[derive(Clone, Copy, Debug)]
    enum ActorChoice {
        Requester,
        WorkerA,
        WorkerB,
        Unrelated,
    }

    #[derive(Clone, Debug)]
    enum Op {
        CreatePromise {
            slot: u8,
            actor: ActorChoice,
            version_alt: bool,
            data_byte: u8,
            deadline_delta_ms: i16,
        },
        CreateTask {
            slot: u8,
            actor: ActorChoice,
            version_alt: bool,
            data_byte: u8,
            deadline_delta_ms: i16,
        },
        CreateChildTask {
            slot: u8,
            parent_slot: u8,
            actor: ActorChoice,
            use_valid_fence: bool,
        },
        CreateDetachedChild {
            slot: u8,
            parent_slot: u8,
            actor: ActorChoice,
            is_task: bool,
            use_valid_fence: bool,
        },
        LockTask {
            slot: u8,
            actor: ActorChoice,
            lease_ms: i16,
        },
        RenewLease {
            slot: u8,
            actor: ActorChoice,
            lease_ms: i16,
            use_valid_fence: bool,
        },
        ReleaseLock {
            slot: u8,
            actor: ActorChoice,
            use_valid_fence: bool,
        },
        ExpireLease {
            slot: u8,
        },
        SettlePromise {
            slot: u8,
            actor: ActorChoice,
            resolve: bool,
            use_valid_version: bool,
        },
        SettleTask {
            slot: u8,
            actor: ActorChoice,
            fulfill: bool,
            use_valid_fence: bool,
            use_valid_version: bool,
        },
        Cancel {
            slot: u8,
            actor: ActorChoice,
            use_valid_fence: bool,
        },
        AdvanceClock {
            delta_ms: u16,
        },
        ExpireDeadline {
            slot: u8,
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
    fn op_strategy() -> impl Strategy<Value = Op> {
        prop_oneof![
            (
                0u8..8,
                actor_strategy(),
                any::<bool>(),
                any::<u8>(),
                -200i16..4000
            )
                .prop_map(
                    |(slot, actor, version_alt, data_byte, deadline_delta_ms)| Op::CreatePromise {
                        slot,
                        actor,
                        version_alt,
                        data_byte,
                        deadline_delta_ms,
                    }
                ),
            (
                0u8..8,
                actor_strategy(),
                any::<bool>(),
                any::<u8>(),
                -200i16..4000
            )
                .prop_map(
                    |(slot, actor, version_alt, data_byte, deadline_delta_ms)| Op::CreateTask {
                        slot,
                        actor,
                        version_alt,
                        data_byte,
                        deadline_delta_ms,
                    }
                ),
            (0u8..8, 0u8..8, actor_strategy(), any::<bool>()).prop_map(
                |(slot, parent_slot, actor, use_valid_fence)| Op::CreateChildTask {
                    slot,
                    parent_slot,
                    actor,
                    use_valid_fence,
                }
            ),
            (
                0u8..8,
                0u8..8,
                actor_strategy(),
                any::<bool>(),
                any::<bool>()
            )
                .prop_map(|(slot, parent_slot, actor, is_task, use_valid_fence)| {
                    Op::CreateDetachedChild {
                        slot,
                        parent_slot,
                        actor,
                        is_task,
                        use_valid_fence,
                    }
                }),
            (0u8..8, actor_strategy(), -50i16..2000).prop_map(|(slot, actor, lease_ms)| {
                Op::LockTask {
                    slot,
                    actor,
                    lease_ms,
                }
            }),
            (0u8..8, actor_strategy(), -50i16..2000, any::<bool>()).prop_map(
                |(slot, actor, lease_ms, use_valid_fence)| Op::RenewLease {
                    slot,
                    actor,
                    lease_ms,
                    use_valid_fence,
                }
            ),
            (0u8..8, actor_strategy(), any::<bool>()).prop_map(|(slot, actor, use_valid_fence)| {
                Op::ReleaseLock {
                    slot,
                    actor,
                    use_valid_fence,
                }
            }),
            (0u8..8).prop_map(|slot| Op::ExpireLease { slot }),
            (0u8..8, actor_strategy(), any::<bool>(), any::<bool>()).prop_map(
                |(slot, actor, resolve, use_valid_version)| Op::SettlePromise {
                    slot,
                    actor,
                    resolve,
                    use_valid_version,
                }
            ),
            (
                0u8..8,
                actor_strategy(),
                any::<bool>(),
                any::<bool>(),
                any::<bool>(),
            )
                .prop_map(
                    |(slot, actor, fulfill, use_valid_fence, use_valid_version)| {
                        Op::SettleTask {
                            slot,
                            actor,
                            fulfill,
                            use_valid_fence,
                            use_valid_version,
                        }
                    }
                ),
            (0u8..8, actor_strategy(), any::<bool>()).prop_map(|(slot, actor, use_valid_fence)| {
                Op::Cancel {
                    slot,
                    actor,
                    use_valid_fence,
                }
            }),
            (1u16..1500).prop_map(|delta_ms| Op::AdvanceClock { delta_ms }),
            (0u8..8).prop_map(|slot| Op::ExpireDeadline { slot }),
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

    fn slot_name(slot: u8) -> String {
        format!("prop_slot_{slot}")
    }

    struct OracleModel {
        known_names: BTreeSet<String>,
        is_task_by_id: BTreeMap<PromiseId, bool>,
        settled_snapshot: BTreeMap<PromiseId, Promise>,
        last_fence: BTreeMap<PromiseId, u64>,
    }

    impl OracleModel {
        fn new() -> Self {
            Self {
                known_names: BTreeSet::new(),
                is_task_by_id: BTreeMap::new(),
                settled_snapshot: BTreeMap::new(),
                last_fence: BTreeMap::new(),
            }
        }

        fn record_created(&mut self, promise: &Promise, is_task: bool) {
            self.known_names.insert(promise.unique_name.clone());
            self.is_task_by_id.entry(promise.id).or_insert(is_task);
        }

        #[allow(clippy::too_many_lines)]
        async fn check_all_invariants(&mut self, fixture: &PromiseFixture) {
            let mut snapshot: BTreeMap<PromiseId, Promise> = BTreeMap::new();

            // I8: every created promise stays readable by name and by id.
            for name in &self.known_names {
                let by_name = fixture
                    .store
                    .get_by_name(name)
                    .await
                    .expect("get_by_name")
                    .expect("known promise must remain readable by name");
                let by_id = fixture
                    .store
                    .get_by_id(by_name.id)
                    .await
                    .expect("get_by_id")
                    .expect("known promise must remain readable by id");
                assert_eq!(by_name, by_id, "I8: get_by_name and get_by_id must match");
                snapshot.insert(by_name.id, by_name);
            }

            // Build direct children map for I6.
            let mut children_by_parent: BTreeMap<PromiseId, Vec<PromiseId>> = BTreeMap::new();
            for p in snapshot.values() {
                if let Some(pid) = p.parent {
                    children_by_parent.entry(pid).or_default().push(p.id);
                }
            }

            for p in snapshot.values() {
                // I1: deterministic IDs.
                assert_eq!(
                    p.id,
                    PromiseId::from_unique_name(&p.unique_name),
                    "I1: promise id must be deterministic"
                );
                if let Some(ref task) = p.task {
                    assert_eq!(
                        task.id,
                        TaskId::from_promise_name(&p.unique_name),
                        "I1: task id must be deterministic"
                    );
                    assert_eq!(
                        task.task_name,
                        TaskId::task_name_for(&p.unique_name),
                        "I1: task name must match canonical prefix"
                    );
                }

                // I2: settled promises never change.
                if let Some(prev_settled) = self.settled_snapshot.get(&p.id) {
                    assert_eq!(prev_settled, p, "I2: settled promise must never mutate");
                } else if p.status.is_terminal() {
                    self.settled_snapshot.insert(p.id, p.clone());
                }

                // I3: task exists iff created with create_task.
                let expected_is_task = *self
                    .is_task_by_id
                    .get(&p.id)
                    .expect("known promise has is_task record");
                assert_eq!(
                    p.task.is_some(),
                    expected_is_task,
                    "I3: task presence must match create_task"
                );

                // I4, I5, I6, L3 for task-backed promises.
                if let Some(ref task) = p.task {
                    // L3: monotonic fence.
                    if let Some(&prev_fence) = self.last_fence.get(&p.id) {
                        assert!(
                            task.fence >= prev_fence,
                            "L3: fence must never decrease (prev={prev_fence}, now={})",
                            task.fence
                        );
                    }
                    self.last_fence.insert(p.id, task.fence);

                    // I4: promise/task terminal coupling.
                    match p.status {
                        PromiseStatus::Pending => assert!(
                            matches!(
                                task.status,
                                TaskStatus::Pending
                                    | TaskStatus::Locked
                                    | TaskStatus::Unlocked
                                    | TaskStatus::Blocked
                            ),
                            "I4: pending promise must have non-terminal task"
                        ),
                        PromiseStatus::Resolved => {
                            assert_eq!(
                                task.status,
                                TaskStatus::Fulfilled,
                                "I4: Resolved/Fulfilled"
                            );
                        }
                        PromiseStatus::RejectedFailed => {
                            assert_eq!(
                                task.status,
                                TaskStatus::Failed,
                                "I4: RejectedFailed/Failed"
                            );
                        }
                        PromiseStatus::RejectedTimeout => {
                            assert_eq!(
                                task.status,
                                TaskStatus::Expired,
                                "I4: RejectedTimeout/Expired"
                            );
                        }
                        PromiseStatus::RejectedCancelled => {
                            assert_eq!(
                                task.status,
                                TaskStatus::Cancelled,
                                "I4: RejectedCancelled/Cancelled"
                            );
                        }
                    }

                    // I5: lock fields invariant.
                    match task.status {
                        TaskStatus::Locked => {
                            assert!(task.locked_by.is_some(), "I5: Locked must have locked_by");
                            let exp = task
                                .lock_expires_at
                                .expect("I5: Locked must have lock_expires_at");
                            assert!(exp <= p.deadline, "I5: lock_expires_at must be <= deadline");
                        }
                        TaskStatus::Blocked => {
                            assert_eq!(
                                task.locked_by.is_some(),
                                task.lock_expires_at.is_some(),
                                "I5: Blocked lock fields must match"
                            );
                            if let Some(exp) = task.lock_expires_at {
                                assert!(
                                    exp <= p.deadline,
                                    "I5: Blocked lock_expires_at must be <= deadline"
                                );
                            }
                        }
                        _ => {
                            assert!(task.locked_by.is_none(), "I5: non-locked task has no owner");
                            assert!(
                                task.lock_expires_at.is_none(),
                                "I5: non-locked task has no lease"
                            );
                        }
                    }

                    // I6: Blocked iff >= 1 pending non-detached direct child.
                    if p.status == PromiseStatus::Pending {
                        let has_pending_child = children_by_parent.get(&p.id).is_some_and(|kids| {
                            kids.iter().any(|kid_id| {
                                snapshot.get(kid_id).is_some_and(|kid| {
                                    !kid.detached && kid.status == PromiseStatus::Pending
                                })
                            })
                        });
                        assert_eq!(
                            task.status == TaskStatus::Blocked,
                            has_pending_child,
                            "I6: Blocked status must match pending non-detached direct children"
                        );
                    }
                }

                // I7: same-root acyclic parent/root pointers.
                match p.parent {
                    None => assert_eq!(p.root, None, "I7: root promise has root == None"),
                    Some(parent_id) => {
                        let parent = snapshot
                            .get(&parent_id)
                            .expect("I7: parent must exist in store");
                        assert_eq!(
                            parent.root_scope, p.root_scope,
                            "I7: child must share parent root_scope"
                        );
                        let expected_root = parent.root.unwrap_or(parent.id);
                        assert_eq!(
                            p.root,
                            Some(expected_root),
                            "I7: root pointer must match top ancestor"
                        );
                        let mut seen = BTreeSet::new();
                        seen.insert(p.id);
                        let mut cursor = p.parent;
                        while let Some(anc_id) = cursor {
                            assert!(seen.insert(anc_id), "I7: parent lineage must be acyclic");
                            cursor = snapshot.get(&anc_id).and_then(|anc| anc.parent);
                        }
                    }
                }
            }
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(64))]

        #[test]
        fn all_eight_invariants_and_monotonic_fence_hold_after_every_operation(
            ops in prop::collection::vec(op_strategy(), 1..40),
        ) {
            foundation_core::valtron::block_on_future_scoped(async {
                let fixture = PromiseFixture::new();
                let mut model = OracleModel::new();

                for op in ops {
                    match op {
                        Op::CreatePromise {
                            slot,
                            actor,
                            version_alt,
                            data_byte,
                            deadline_delta_ms,
                        } => {
                            let name = slot_name(slot);
                            let now = fixture.now_ms();
                            let deadline = if deadline_delta_ms >= 0 {
                                now.saturating_add(u64::try_from(deadline_delta_ms).unwrap_or(0))
                            } else {
                                now.saturating_sub(u64::try_from(-deadline_delta_ms).unwrap_or(0))
                            };
                            let req = SignedRequest::sign(
                                pick_actor(&fixture, actor),
                                CreatePromiseRequest {
                                    unique_name: name.clone(),
                                    root_scope: name,
                                    parent: None,
                                    parent_fence: None,
                                    detached: false,
                                    action_name: "act".to_owned(),
                                    version: Some(if version_alt {
                                        "2.0.0".to_owned()
                                    } else {
                                        "1.0.0".to_owned()
                                    }),
                                    data: PromisePayload::binary(vec![data_byte]),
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
                            if let Ok(p) = fixture.store.create_promise(req).await {
                                model.record_created(p.promise(), false);
                            }
                        }
                        Op::CreateTask {
                            slot,
                            actor,
                            version_alt,
                            data_byte,
                            deadline_delta_ms,
                        } => {
                            let name = slot_name(slot);
                            let now = fixture.now_ms();
                            let deadline = if deadline_delta_ms >= 0 {
                                now.saturating_add(u64::try_from(deadline_delta_ms).unwrap_or(0))
                            } else {
                                now.saturating_sub(u64::try_from(-deadline_delta_ms).unwrap_or(0))
                            };
                            let req = SignedRequest::sign(
                                pick_actor(&fixture, actor),
                                CreateTaskRequest {
                                    unique_name: name.clone(),
                                    root_scope: name,
                                    parent: None,
                                    parent_fence: None,
                                    detached: false,
                                    action_name: "act".to_owned(),
                                    version: if version_alt {
                                        "2.0.0".to_owned()
                                    } else {
                                        "1.0.0".to_owned()
                                    },
                                    data: PromisePayload::binary(vec![data_byte]),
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
                            if let Ok(p) = fixture.store.create_task(req).await {
                                model.record_created(p.promise(), true);
                            }
                        }
                        Op::CreateChildTask {
                            slot,
                            parent_slot,
                            actor,
                            use_valid_fence,
                        } => {
                            let parent_name = slot_name(parent_slot);
                            let parent_id = PromiseId::from_unique_name(&parent_name);
                            let parent_record =
                                fixture.store.get_by_id(parent_id).await.ok().flatten();
                            let parent_fence = if use_valid_fence {
                                parent_record
                                    .as_ref()
                                    .and_then(|p| p.task.as_ref().map(|t| t.fence))
                            } else {
                                Some(999)
                            };
                            let (child_name, root_scope) = match parent_record {
                                Some(ref p) => (
                                    format!("{}.c_{slot}", p.unique_name),
                                    p.root_scope.clone(),
                                ),
                                None => (format!("{parent_name}.c_{slot}"), parent_name),
                            };
                            let req = SignedRequest::sign(
                                pick_actor(&fixture, actor),
                                CreateTaskRequest {
                                    unique_name: child_name,
                                    root_scope,
                                    parent: Some(parent_id),
                                    parent_fence,
                                    detached: false,
                                    action_name: "child_act".to_owned(),
                                    version: "1.0.0".to_owned(),
                                    data: PromisePayload::binary(vec![slot]),
                                    metadata: BTreeMap::new(),
                                    start_at: None,
                                    deadline: Some(fixture.now_ms() + 3_000),
                                    document: PromiseDocument::None,
                                    retry_policy: None,
                                    quarantine_policy: None,
                                    ancestry_group_id: None,
                                    awaiting_trigger: false,
                                    scope: None,
                                },
                            )
                            .expect("sign");
                            if let Ok(p) = fixture.store.create_task(req).await {
                                model.record_created(p.promise(), true);
                            }
                        }
                        Op::CreateDetachedChild {
                            slot,
                            parent_slot,
                            actor,
                            is_task,
                            use_valid_fence,
                        } => {
                            let parent_name = slot_name(parent_slot);
                            let parent_id = PromiseId::from_unique_name(&parent_name);
                            let parent_record =
                                fixture.store.get_by_id(parent_id).await.ok().flatten();
                            let parent_fence = if use_valid_fence {
                                parent_record
                                    .as_ref()
                                    .and_then(|p| p.task.as_ref().map(|t| t.fence))
                            } else {
                                Some(999)
                            };
                            let (child_name, root_scope) = match parent_record {
                                Some(ref p) => (
                                    format!("{}.d_{slot}", p.unique_name),
                                    p.root_scope.clone(),
                                ),
                                None => (format!("{parent_name}.d_{slot}"), parent_name),
                            };
                            if is_task {
                                let req = SignedRequest::sign(
                                    pick_actor(&fixture, actor),
                                    CreateTaskRequest {
                                        unique_name: child_name,
                                        root_scope,
                                        parent: Some(parent_id),
                                        parent_fence,
                                        detached: true,
                                        action_name: "det_task".to_owned(),
                                        version: "1.0.0".to_owned(),
                                        data: PromisePayload::binary(vec![slot]),
                                        metadata: BTreeMap::new(),
                                        start_at: None,
                                        deadline: Some(fixture.now_ms() + 3_000),
                                        document: PromiseDocument::None,
                                        retry_policy: None,
                                        quarantine_policy: None,
                                        ancestry_group_id: None,
                                        awaiting_trigger: false,
                                        scope: None,
                                    },
                                )
                                .expect("sign");
                                if let Ok(p) = fixture.store.create_task(req).await {
                                    model.record_created(p.promise(), true);
                                }
                            } else {
                                let req = SignedRequest::sign(
                                    pick_actor(&fixture, actor),
                                    CreatePromiseRequest {
                                        unique_name: child_name,
                                        root_scope,
                                        parent: Some(parent_id),
                                        parent_fence,
                                        detached: true,
                                        action_name: "det_prom".to_owned(),
                                        version: Some("1.0.0".to_owned()),
                                        data: PromisePayload::binary(vec![slot]),
                                        metadata: BTreeMap::new(),
                                        start_at: None,
                                        deadline: Some(fixture.now_ms() + 3_000),
                                        document: PromiseDocument::None,
                                        quarantine_policy: None,
                                        ancestry_group_id: None,
                                        awaiting_trigger: false,
                                        scope: None,
                                    },
                                )
                                .expect("sign");
                                if let Ok(p) = fixture.store.create_promise(req).await {
                                    model.record_created(p.promise(), false);
                                }
                            }
                        }
                        Op::LockTask {
                            slot,
                            actor,
                            lease_ms,
                        } => {
                            let id = PromiseId::from_unique_name(&slot_name(slot));
                            let req = SignedRequest::sign(
                                pick_actor(&fixture, actor),
                                LockTaskRequest {
                                    promise_id: id,
                                    lease_duration_ms: i64::from(lease_ms),
                                },
                            )
                            .expect("sign");
                            let _ = fixture.store.lock_task(req).await;
                        }
                        Op::RenewLease {
                            slot,
                            actor,
                            lease_ms,
                            use_valid_fence,
                        } => {
                            let id = PromiseId::from_unique_name(&slot_name(slot));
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
                                999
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
                            let _ = fixture.store.renew_lease(req).await;
                        }
                        Op::ReleaseLock {
                            slot,
                            actor,
                            use_valid_fence,
                        } => {
                            let id = PromiseId::from_unique_name(&slot_name(slot));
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
                                999
                            };
                            let req = SignedRequest::sign(
                                pick_actor(&fixture, actor),
                                ReleaseLockRequest {
                                    promise_id: id,
                                    fence,
                                },
                            )
                            .expect("sign");
                            let _ = fixture.store.release_lock(req).await;
                        }
                        Op::ExpireLease { slot } => {
                            let id = PromiseId::from_unique_name(&slot_name(slot));
                            let _ = fixture.store.expire_lease(id).await;
                        }
                        Op::SettlePromise {
                            slot,
                            actor,
                            resolve,
                            use_valid_version,
                        } => {
                            let id = PromiseId::from_unique_name(&slot_name(slot));
                            let version = if use_valid_version {
                                fixture
                                    .store
                                    .get_by_id(id)
                                    .await
                                    .ok()
                                    .flatten()
                                    .map_or_else(|| "1.0.0".to_owned(), |p| p.version)
                            } else {
                                "wrong-ver".to_owned()
                            };
                            let req = SignedRequest::sign(
                                pick_actor(&fixture, actor),
                                SettlePromiseRequest {
                                    promise_id: id,
                                    version,
                                    status: if resolve {
                                        PromiseStatus::Resolved
                                    } else {
                                        PromiseStatus::RejectedFailed
                                    },
                                    result: Some(PromisePayload::binary(vec![slot])),
                                },
                            )
                            .expect("sign");
                            let _ = fixture.store.settle_promise(req).await;
                        }
                        Op::SettleTask {
                            slot,
                            actor,
                            fulfill,
                            use_valid_fence,
                            use_valid_version,
                        } => {
                            let id = PromiseId::from_unique_name(&slot_name(slot));
                            let existing = fixture.store.get_by_id(id).await.ok().flatten();
                            let fence = if use_valid_fence {
                                existing
                                    .as_ref()
                                    .and_then(|p| p.task.as_ref().map(|t| t.fence))
                                    .unwrap_or(0)
                            } else {
                                999
                            };
                            let version = if use_valid_version {
                                existing.map_or_else(|| "1.0.0".to_owned(), |p| p.version)
                            } else {
                                "wrong-ver".to_owned()
                            };
                            let req = SignedRequest::sign(
                                pick_actor(&fixture, actor),
                                SettleTaskRequest {
                                    promise_id: id,
                                    fence,
                                    version,
                                    status: if fulfill {
                                        TaskStatus::Fulfilled
                                    } else {
                                        TaskStatus::Failed
                                    },
                                    result: Some(PromisePayload::binary(vec![slot])),
                                    retryable: false,
                                },
                            )
                            .expect("sign");
                            let _ = fixture.store.settle_task(req).await;
                        }
                        Op::Cancel {
                            slot,
                            actor,
                            use_valid_fence,
                        } => {
                            let id = PromiseId::from_unique_name(&slot_name(slot));
                            let fence = if use_valid_fence {
                                fixture
                                    .store
                                    .get_by_id(id)
                                    .await
                                    .ok()
                                    .flatten()
                                    .and_then(|p| p.task.map(|t| t.fence))
                            } else {
                                Some(999)
                            };
                            let req = SignedRequest::sign(
                                pick_actor(&fixture, actor),
                                CancelPromiseRequest {
                                    promise_id: id,
                                    fence,
                                    result: Some(PromisePayload::binary(b"cancelled")),
                                },
                            )
                            .expect("sign");
                            let _ = fixture.store.cancel(req).await;
                        }
                        Op::AdvanceClock { delta_ms } => {
                            fixture.advance_ms(u64::from(delta_ms));
                        }
                        Op::ExpireDeadline { slot } => {
                            let id = PromiseId::from_unique_name(&slot_name(slot));
                            let _ = fixture.store.expire_deadline(id).await;
                        }
                    }

                    model.check_all_invariants(&fixture).await;
                }
            });
        }
    }
}

#[test]
fn promise_payload_all_six_variants_round_trip_and_validate() {
    let mut meta = BTreeMap::new();
    meta.insert("trace_id".to_owned(), "abc-123".to_owned());
    meta.insert("source".to_owned(), "unit-test".to_owned());

    let empty = PromisePayload::default();
    assert_eq!(empty, PromisePayload::empty());

    let variants = vec![
        (
            "json",
            false,
            PromisePayload::Json {
                value: serde_json::json!({"order_id": 42, "items": ["a", "b"]}),
                metadata: meta.clone(),
            },
        ),
        (
            "text",
            false,
            PromisePayload::Text {
                value: "hello durable promises".to_owned(),
                content_type: Some("text/plain; charset=utf-8".to_owned()),
                metadata: meta.clone(),
            },
        ),
        (
            "binary",
            true,
            PromisePayload::Binary {
                data: vec![0x00, 0x01, 0xFE, 0xFF],
                content_type: Some("application/octet-stream".to_owned()),
                metadata: meta.clone(),
            },
        ),
        (
            "protobuf",
            true,
            PromisePayload::Protobuf {
                schema: "ewe.orders.v1.CreateOrder".to_owned(),
                data: vec![0x0A, 0x05, b'o', b'r', b'd', b'e', b'r'],
                metadata: meta.clone(),
            },
        ),
        (
            "flatbuffers",
            true,
            PromisePayload::Flatbuffers {
                schema: "ewe.orders.v1.OrderTable".to_owned(),
                data: vec![0x10, 0x00, 0x00, 0x00, 0xAA, 0xBB],
                metadata: meta.clone(),
            },
        ),
        (
            "arrow",
            true,
            PromisePayload::Arrow {
                schema: Some("ewe.analytics.v1.Batch".to_owned()),
                data: vec![b'A', b'R', b'R', b'O', b'W', b'1', 0x00, 0x01],
                metadata: meta,
            },
        ),
    ];

    let mut seen_hashes = BTreeSet::new();
    for (expected_kind, expects_blob, payload) in variants {
        let (json_text, blob) = payload.encode_for_storage().expect("encode_for_storage");
        let parsed_json: serde_json::Value =
            serde_json::from_str(&json_text).expect("valid descriptor JSON");
        assert_eq!(parsed_json["kind"], expected_kind);
        assert_eq!(blob.is_some(), expects_blob);
        assert_eq!(
            payload.encoded_byte_len(),
            json_text.len() + blob.as_ref().map_or(0, Vec::len)
        );

        let decoded =
            PromisePayload::decode_from_storage(&json_text, blob.clone()).expect("decode");
        assert_eq!(decoded, payload);

        let hash = payload.compute_blake3_hash().expect("compute_blake3_hash");
        assert_eq!(
            hash,
            decoded.compute_blake3_hash().expect("decoded hash matches")
        );
        assert!(seen_hashes.insert(hash), "each variant hash must be unique");

        if expects_blob {
            let err = PromisePayload::decode_from_storage(&json_text, None)
                .expect_err("binary kind without blob must fail");
            assert!(matches!(err, PromiseStoreError::InvalidPayload(_)));
        } else {
            let err = PromisePayload::decode_from_storage(&json_text, Some(vec![1, 2, 3]))
                .expect_err("text/json kind with unexpected blob must fail");
            assert!(matches!(err, PromiseStoreError::InvalidPayload(_)));
        }
    }

    let bad_json = PromisePayload::decode_from_storage("not-json", None)
        .expect_err("malformed JSON must fail");
    assert!(matches!(bad_json, PromiseStoreError::InvalidPayload(_)));
}
