//! Architecture guard for the runtime-neutral promises core and integration tests
//! for the Valtron [`DurablePromises`] wrapper.

use crate::infra::fixtures::promise_fixture::PromiseFixture;
use foundation_core::durable::promises::shared::{
    CancelPromiseRequest, CreatePromiseRequest, CreateTaskRequest, LockTaskRequest,
    MemoryPromiseStore, PromiseConfig, PromiseDocument, PromisePayload, PromiseStatus,
    ReleaseLockRequest, RenewLeaseRequest, SettlePromiseRequest, SettleTaskRequest, SignedRequest,
    TaskStatus,
};
use foundation_core::durable::promises::valtron::DurablePromises;
use foundation_core::valtron::valtron_test;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::sync::Arc;

/// Every source file under `src/durable/promises/shared/` stays runtime-neutral.
#[test]
fn promises_shared_core_contains_no_banned_runtime_or_global_clock_references() {
    let shared_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/durable/promises/shared");
    let entries = fs::read_dir(&shared_dir).expect("read src/durable/promises/shared");

    let mut scanned_files = BTreeSet::new();
    let banned_tokens = [
        "::valtron",
        "use crate::valtron",
        "foundation_http",
        "hyper::",
        "tokio::",
        "systemtime::now",
    ];

    for entry in entries {
        let path = entry.expect("dir entry").path();
        if path.extension().and_then(|ext| ext.to_str()) != Some("rs") {
            continue;
        }
        let file_name = path
            .file_name()
            .and_then(|name| name.to_str())
            .expect("valid utf-8 file name")
            .to_owned();
        let source = fs::read_to_string(&path).expect("read shared source file");
        let lower = source.to_ascii_lowercase();

        for banned in banned_tokens {
            assert!(
                !lower.contains(banned),
                "src/durable/promises/shared/{file_name} must not reference {banned}"
            );
        }
        scanned_files.insert(file_name);
    }

    for required in [
        "mod.rs",
        "types.rs",
        "error.rs",
        "naming.rs",
        "store.rs",
        "memory.rs",
        "client.rs",
        "worker.rs",
    ] {
        assert!(
            scanned_files.contains(required),
            "expected shared module file {required} to be scanned"
        );
    }
}

#[valtron_test]
async fn durable_promises_valtron_wrapper_covers_all_operations_end_to_end() {
    let fixture = PromiseFixture::new();
    let store = Arc::new(MemoryPromiseStore::new(
        &fixture.ctx,
        fixture.verifier.clone(),
        PromiseConfig::default(),
    ));
    let promises = DurablePromises::new(store, fixture.ctx.fork());
    assert_eq!(promises.store().config(), &PromiseConfig::default());
    let _ = promises.ctx().clock().wall_now();

    let deadline = fixture.now_ms() + 30_000;

    // 1. Taskless promise: create_promise, get_by_name, get_by_id, settle_promise.
    let created_promise = promises
        .create_promise(
            SignedRequest::sign(
                &fixture.requester,
                CreatePromiseRequest {
                    unique_name: "valtron_local".to_owned(),
                    root_scope: "valtron_local".to_owned(),
                    parent: None,
                    parent_fence: None,
                    detached: false,
                    action_name: "local_act".to_owned(),
                    version: None,
                    data: PromisePayload::binary(b"input"),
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
        .expect("create_promise")
        .into_promise();

    assert_eq!(
        promises
            .get_by_name("valtron_local")
            .await
            .expect("get_by_name"),
        Some(created_promise.clone())
    );
    assert_eq!(
        promises
            .get_by_id(created_promise.id)
            .await
            .expect("get_by_id"),
        Some(created_promise.clone())
    );

    let settled_promise = promises
        .settle_promise(
            SignedRequest::sign(
                &fixture.requester,
                SettlePromiseRequest {
                    promise_id: created_promise.id,
                    version: created_promise.version.clone(),
                    status: PromiseStatus::Resolved,
                    result: Some(PromisePayload::binary(b"ok")),
                },
            )
            .expect("sign"),
        )
        .await
        .expect("settle_promise");
    assert_eq!(settled_promise.status, PromiseStatus::Resolved);

    // 2. Task lifecycle: create_task, lock_task, renew_lease, release_lock, expire_lease, settle_task.
    let task_p = promises
        .create_task(
            SignedRequest::sign(
                &fixture.requester,
                CreateTaskRequest {
                    unique_name: "valtron_task".to_owned(),
                    root_scope: "valtron_task".to_owned(),
                    parent: None,
                    parent_fence: None,
                    detached: false,
                    action_name: "task_act".to_owned(),
                    version: "1.0.0".to_owned(),
                    data: PromisePayload::binary(b"work"),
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
        .expect("create_task")
        .into_promise();

    let locked = promises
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
    let fence1 = locked.task.as_ref().expect("task").fence;

    fixture.advance_ms(1_000);
    let renewed = promises
        .renew_lease(
            SignedRequest::sign(
                &fixture.worker_a,
                RenewLeaseRequest {
                    promise_id: task_p.id,
                    fence: fence1,
                    lease_duration_ms: 5_000,
                },
            )
            .expect("sign"),
        )
        .await
        .expect("renew_lease");
    assert_eq!(
        renewed.task.as_ref().expect("task").status,
        TaskStatus::Locked
    );

    let released = promises
        .release_lock(
            SignedRequest::sign(
                &fixture.worker_a,
                ReleaseLockRequest {
                    promise_id: task_p.id,
                    fence: fence1,
                },
            )
            .expect("sign"),
        )
        .await
        .expect("release_lock");
    assert_eq!(
        released.task.as_ref().expect("task").status,
        TaskStatus::Unlocked
    );

    // Worker B locks, then lease expires via expire_lease.
    let locked_b = promises
        .lock_task(
            SignedRequest::sign(
                &fixture.worker_b,
                LockTaskRequest {
                    promise_id: task_p.id,
                    lease_duration_ms: 2_000,
                },
            )
            .expect("sign"),
        )
        .await
        .expect("lock_task by worker_b");
    assert_eq!(
        locked_b.task.as_ref().expect("task").status,
        TaskStatus::Locked
    );

    fixture.advance_ms(2_500);
    let lease_expired = promises
        .expire_lease(task_p.id)
        .await
        .expect("expire_lease");
    assert_eq!(
        lease_expired.task.as_ref().expect("task").status,
        TaskStatus::Unlocked
    );

    // Worker A re-locks and settles the task.
    let relocked = promises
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
        .expect("relock_task");
    let final_fence = relocked.task.as_ref().expect("task").fence;

    let settled_task = promises
        .settle_task(
            SignedRequest::sign(
                &fixture.worker_a,
                SettleTaskRequest {
                    promise_id: task_p.id,
                    fence: final_fence,
                    version: "1.0.0".to_owned(),
                    status: TaskStatus::Fulfilled,
                    result: Some(PromisePayload::binary(b"done")),
                    retryable: false,
                },
            )
            .expect("sign"),
        )
        .await
        .expect("settle_task");
    assert_eq!(settled_task.status, PromiseStatus::Resolved);
    assert_eq!(
        settled_task.task.as_ref().expect("task").status,
        TaskStatus::Fulfilled
    );

    // 3. Cancel flow via DurablePromises::cancel.
    let cancel_target = promises
        .create_task(
            SignedRequest::sign(
                &fixture.requester,
                CreateTaskRequest {
                    unique_name: "valtron_cancel_me".to_owned(),
                    root_scope: "valtron_cancel_me".to_owned(),
                    parent: None,
                    parent_fence: None,
                    detached: false,
                    action_name: "cancel_act".to_owned(),
                    version: "1.0.0".to_owned(),
                    data: PromisePayload::empty(),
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
        .expect("create cancel_target")
        .into_promise();

    let cancelled = promises
        .cancel(
            SignedRequest::sign(
                &fixture.requester,
                CancelPromiseRequest {
                    promise_id: cancel_target.id,
                    fence: None,
                    result: Some(PromisePayload::binary(b"stop")),
                },
            )
            .expect("sign"),
        )
        .await
        .expect("cancel");
    assert_eq!(cancelled.status, PromiseStatus::RejectedCancelled);
    assert_eq!(
        cancelled.task.as_ref().expect("task").status,
        TaskStatus::Cancelled
    );

    // 4. Deadline expiry via DurablePromises::expire_deadline.
    let timeout_target = promises
        .create_task(
            SignedRequest::sign(
                &fixture.requester,
                CreateTaskRequest {
                    unique_name: "valtron_timeout_me".to_owned(),
                    root_scope: "valtron_timeout_me".to_owned(),
                    parent: None,
                    parent_fence: None,
                    detached: false,
                    action_name: "timeout_act".to_owned(),
                    version: "1.0.0".to_owned(),
                    data: PromisePayload::empty(),
                    metadata: BTreeMap::new(),
                    start_at: None,
                    deadline: Some(fixture.now_ms() + 2_000),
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
        .expect("create timeout_target")
        .into_promise();

    fixture.advance_ms(3_000);
    let timed_out = promises
        .expire_deadline(timeout_target.id)
        .await
        .expect("expire_deadline");
    assert_eq!(timed_out.status, PromiseStatus::RejectedTimeout);
    assert_eq!(
        timed_out.task.as_ref().expect("task").status,
        TaskStatus::Expired
    );
}
