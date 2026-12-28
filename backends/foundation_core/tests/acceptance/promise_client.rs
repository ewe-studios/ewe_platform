// Tests build simulated clocks and signers on purpose.
#![allow(clippy::disallowed_methods)]
#![cfg(all(feature = "valtron", feature = "test-clock"))]

//! Executable specification for Story 3 Feature 01: Durable task client and execution modes.
//!
//! Covers all 19 scenarios from `01-durable-task-client.md` against
//! [`DurableTaskClient`] backed by [`LocalStoreTransport`] and [`MemoryPromiseStore`].

#[path = "../infra/mod.rs"]
mod infra;

use crate::infra::fixtures::promise_fixture::PromiseFixture;
use core::future::Future;
use core::pin::Pin;
use core::task::{Context, Poll};
use core::time::Duration;
use ewe_specs::{AliasGenerator, CachedAlias};
use foundation_compact::crypto::{ActorSigner, Blake3Hasher};
use foundation_compact::rng::SysRng;
use foundation_core::durable::promises::shared::{
    ActionFuture, CancelPromiseRequest, ClientConfig, ClientError, CompactId, CreatePromiseRequest,
    DocumentMetadata, DurableAction, DurableTaskClient, IntentKey, LocalStoreTransport,
    LockTaskRequest, MemoryPromiseStore, NameLimits, PromiseConfig, PromiseDocument, PromiseId,
    PromisePayload, PromiseStatus, PromiseStore, PromiseStoreError, SettlePromiseRequest,
    SettleTaskRequest, SignedRequest, TaskStatus,
};
use foundation_core::valtron::{valtron_test, SimulatedClock};
use foundation_errstacks::ErrorTrace;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;

static ALIAS_GENERATOR: AliasGenerator<SysRng> = AliasGenerator::with_rng(SysRng);

/// Test harness wiring [`PromiseFixture`], [`MemoryPromiseStore`], and [`DurableTaskClient`].
struct ClientTestEnv {
    fixture: PromiseFixture,
    store: Arc<MemoryPromiseStore>,
    client: DurableTaskClient<LocalStoreTransport<MemoryPromiseStore>>,
    aliases: CachedAlias<SysRng>,
}

impl ClientTestEnv {
    fn new() -> Self {
        let fixture = PromiseFixture::new();
        let store = Arc::new(MemoryPromiseStore::new(
            &fixture.ctx,
            fixture.verifier.clone(),
            PromiseConfig::default(),
        ));
        let transport = Arc::new(LocalStoreTransport::new(store.clone()));
        let signer: Arc<dyn ActorSigner> = Arc::new(fixture.requester.clone());
        let client = DurableTaskClient::new(
            transport,
            signer,
            fixture.ctx.fork(),
            ClientConfig::default(),
        );
        Self {
            fixture,
            store,
            client,
            aliases: CachedAlias::with_generator(ALIAS_GENERATOR.clone()),
        }
    }

    fn root_alias(&self, key: &str) -> String {
        self.aliases
            .identity(key)
            .name()
            .replace(['.', ':', ' '], "_")
    }

    fn now_ms(&self) -> u64 {
        self.fixture.now_ms()
    }

    fn advance_ms(&self, delta_ms: u64) {
        self.fixture.advance_ms(delta_ms);
    }

    fn sign_requester<T: foundation_core::durable::promises::shared::CanonicalSigningPayload>(
        &self,
        payload: T,
    ) -> SignedRequest<T> {
        SignedRequest::sign(&self.fixture.requester, payload).expect("sign requester request")
    }

    fn sign_worker_a<T: foundation_core::durable::promises::shared::CanonicalSigningPayload>(
        &self,
        payload: T,
    ) -> SignedRequest<T> {
        SignedRequest::sign(&self.fixture.worker_a, payload).expect("sign worker_a request")
    }

    async fn assert_nothing_stored(&self, unique_name: &str) {
        let by_name = self
            .store
            .get_by_name(unique_name)
            .await
            .expect("store get_by_name must succeed");
        assert!(by_name.is_none(), "no record may exist for {unique_name}");
        let by_id = self
            .store
            .get_by_id(PromiseId::from_unique_name(unique_name))
            .await
            .expect("store get_by_id must succeed");
        assert!(
            by_id.is_none(),
            "no record may exist by id for {unique_name}"
        );
    }
}

/// Local action that counts executions and returns a fixed `Ok` or `Err` payload.
struct CountingAction {
    name: String,
    version: String,
    runs: Arc<AtomicUsize>,
    outcome: Result<PromisePayload, PromisePayload>,
}

impl CountingAction {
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
                runs: runs.clone(),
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
                runs: runs.clone(),
                outcome: Err(err_payload),
            },
            runs,
        )
    }
}

impl DurableAction for CountingAction {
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

/// Future that never completes and records when it is dropped.
struct PendingForeverFuture {
    dropped: Arc<AtomicBool>,
}

impl Future for PendingForeverFuture {
    type Output = Result<PromisePayload, PromisePayload>;

    fn poll(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<Self::Output> {
        Poll::Pending
    }
}

impl Drop for PendingForeverFuture {
    fn drop(&mut self) {
        self.dropped.store(true, Ordering::SeqCst);
    }
}

/// Local action whose future stays pending until dropped.
struct PendingForeverAction {
    name: String,
    version: String,
    dropped: Arc<AtomicBool>,
}

impl DurableAction for PendingForeverAction {
    fn action_name(&self) -> &str {
        &self.name
    }

    fn version(&self) -> &str {
        &self.version
    }

    fn run(&self, _payload: PromisePayload) -> ActionFuture<'_> {
        Box::pin(PendingForeverFuture {
            dropped: self.dropped.clone(),
        })
    }
}

/// Local action that advances the simulated clock past the deadline before returning.
struct SlowClockAction {
    name: String,
    version: String,
    clock: Arc<SimulatedClock>,
    advance_ms: u64,
}

impl DurableAction for SlowClockAction {
    fn action_name(&self) -> &str {
        &self.name
    }

    fn version(&self) -> &str {
        &self.version
    }

    fn run(&self, _payload: PromisePayload) -> ActionFuture<'_> {
        let delta = Duration::from_millis(self.advance_ms);
        self.clock.advance(delta);
        self.clock.advance_wall(delta);
        Box::pin(async { Ok(PromisePayload::text("late-result")) })
    }
}

/// Simple domain intent key for builder naming scenarios.
struct OrderIntentKey {
    tenant: String,
    order_id: u64,
}

impl IntentKey for OrderIntentKey {
    fn write_intent_bytes(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(self.tenant.as_bytes());
        out.push(0);
        out.extend_from_slice(&self.order_id.to_be_bytes());
    }
}

fn assert_invalid_config(err: &ErrorTrace<ClientError>, context: &str) {
    assert!(
        matches!(err.current_context(), ClientError::InvalidConfig(_)),
        "{context}: expected ClientError::InvalidConfig, got {:?}",
        err.current_context()
    );
}

fn inline_doc(blob: &[u8], content_type: &str) -> PromiseDocument {
    PromiseDocument::Inline {
        blob: blob.to_vec(),
        metadata: DocumentMetadata {
            content_type: content_type.to_owned(),
            byte_length: u64::try_from(blob.len()).unwrap_or(u64::MAX),
            content_hash: None,
            storage_uri: None,
            attributes: BTreeMap::new(),
        },
    }
}

// -----------------------------------------------------------------------------
// Rule 1: Local execution via create(action, payload).execute() runs once,
// settles durably, and returns typed ErrorTrace outcomes (Scenarios 1..=10)
// -----------------------------------------------------------------------------

#[valtron_test]
async fn executing_a_local_action_with_auto_derived_versioned_root_id_runs_once_and_returns_ok_resolved(
) {
    let env = ClientTestEnv::new();
    let payload = PromisePayload::text("order-payload");
    let expected_result = PromisePayload::text("computed-42");
    let (action, runs) =
        CountingAction::succeeding("Compute_Total", "1.0.0", expected_result.clone());

    let payload_hash = payload
        .compute_blake3_hash()
        .expect("compute payload BLAKE3 hash");
    let expected_compact = CompactId::from_bytes("1.0.0", &payload_hash);
    let expected_name = format!("compute_total-{expected_compact}");

    let promise = env
        .client
        .create(action, payload)
        .execute()
        .await
        .expect("local execute must resolve");

    assert_eq!(runs.load(Ordering::SeqCst), 1);
    assert_eq!(promise.status, PromiseStatus::Resolved);
    assert_eq!(promise.unique_name, expected_name);
    assert_eq!(promise.unique_name, promise.unique_name.to_lowercase());
    assert_eq!(promise.version, "1.0.0");
    assert_eq!(promise.result, Some(expected_result));
    assert!(promise.task.is_none());
}

#[valtron_test]
async fn auto_derived_root_ids_for_v1_and_v2_of_the_same_action_and_payload_do_not_collide() {
    let env = ClientTestEnv::new();
    let payload = PromisePayload::text("same-payload");

    let (action_v1, runs_v1) =
        CountingAction::succeeding("price_order", "1.0.0", PromisePayload::text("v1-result"));
    let (action_v2, runs_v2) =
        CountingAction::succeeding("price_order", "2.0.0", PromisePayload::text("v2-result"));

    let p1 = env
        .client
        .create(action_v1, payload.clone())
        .execute()
        .await
        .expect("v1 execute must succeed");
    let p2 = env
        .client
        .create(action_v2, payload)
        .execute()
        .await
        .expect("v2 execute must succeed");

    assert_ne!(p1.unique_name, p2.unique_name);
    assert_ne!(p1.id, p2.id);
    assert_eq!(p1.version, "1.0.0");
    assert_eq!(p2.version, "2.0.0");
    assert_eq!(runs_v1.load(Ordering::SeqCst), 1);
    assert_eq!(runs_v2.load(Ordering::SeqCst), 1);
}

#[valtron_test]
async fn explicit_root_id_is_strictly_unique_across_versions_and_rejects_version_mismatch() {
    let env = ClientTestEnv::new();
    let payload = PromisePayload::text("order-42-body");

    let (action_v1, _) =
        CountingAction::succeeding("process_order", "1.0.0", PromisePayload::text("ok"));
    let (action_v2, runs_v2) =
        CountingAction::succeeding("process_order", "2.0.0", PromisePayload::text("ok"));

    let created = env
        .client
        .create(action_v1, payload.clone())
        .with_root_id("order-42")
        .execute()
        .await
        .expect("v1 creation with explicit root must succeed");
    assert_eq!(created.unique_name, "order-42");

    let err = env
        .client
        .create(action_v2, payload)
        .with_root_id("order-42")
        .execute()
        .await
        .expect_err("v2 creation with same explicit root must fail");

    assert!(
        matches!(
            err.current_context(),
            ClientError::Store(PromiseStoreError::ParameterConflict)
        ),
        "expected ParameterConflict, got {:?}",
        err.current_context()
    );
    assert_eq!(runs_v2.load(Ordering::SeqCst), 0);
}

#[valtron_test]
async fn executing_a_local_action_that_returns_err_settles_rejected_failed_and_returns_err_client_error_failed(
) {
    let env = ClientTestEnv::new();
    let payload = PromisePayload::text("bad-input");
    let err_payload = PromisePayload::text("validation-failed");
    let (failing_action, runs) =
        CountingAction::failing("validate_order", "1.0.0", err_payload.clone());

    let err = env
        .client
        .create(failing_action, payload)
        .execute()
        .await
        .expect_err("failing local action must return Err");

    assert_eq!(runs.load(Ordering::SeqCst), 1);
    match err.current_context() {
        ClientError::Failed(settled) => {
            assert_eq!(settled.status, PromiseStatus::RejectedFailed);
            assert_eq!(settled.result, Some(err_payload));
        }
        other => panic!("expected ClientError::Failed, got {other:?}"),
    }
}

#[valtron_test]
async fn executing_with_explicit_with_root_id_or_with_intent_key_uses_the_callers_root_name_and_last_call_wins(
) {
    let env = ClientTestEnv::new();
    let (action1, _) =
        CountingAction::succeeding("checkout", "1.0.0", PromisePayload::text("done"));

    let p1 = env
        .client
        .create(action1, PromisePayload::empty())
        .with_root_id("first")
        .with_root_id("Order-42")
        .with_metadata("k", "1")
        .with_metadata("k", "2")
        .execute()
        .await
        .expect("execute with explicit root and metadata must succeed");

    assert_eq!(p1.unique_name, "order-42");
    assert_eq!(p1.metadata.get("k").map(String::as_str), Some("2"));

    let intent_key = OrderIntentKey {
        tenant: "acme".to_owned(),
        order_id: 77,
    };
    let expected_segment = intent_key
        .to_segment("Checkout", "1.0.0", NameLimits::in_memory_default())
        .expect("valid intent segment");

    let (action2, _) =
        CountingAction::succeeding("checkout", "1.0.0", PromisePayload::text("done-intent"));
    let p2 = env
        .client
        .create(action2, PromisePayload::empty())
        .with_root_id("ignored-root")
        .with_intent_key("Checkout", &intent_key)
        .execute()
        .await
        .expect("execute with intent key last-call-wins must succeed");
    assert_eq!(p2.unique_name, expected_segment.as_str());

    let (action3, _) =
        CountingAction::succeeding("checkout", "1.0.0", PromisePayload::text("done-root"));
    let p3 = env
        .client
        .create(action3, PromisePayload::empty())
        .with_intent_key("Checkout", &intent_key)
        .with_root_id("Final-Root")
        .execute()
        .await
        .expect("execute with root_id overriding intent_key must succeed");
    assert_eq!(p3.unique_name, "final-root");
}

#[valtron_test]
async fn replaying_execute_on_an_already_settled_promise_skips_action_run_and_returns_ok_or_typed_err(
) {
    let env = ClientTestEnv::new();
    let payload = PromisePayload::text("replay-ok");

    let (action1, runs1) =
        CountingAction::succeeding("idempotent_op", "1.0.0", PromisePayload::text("first-out"));
    let first = env
        .client
        .create(action1, payload.clone())
        .execute()
        .await
        .expect("initial execute must succeed");
    assert_eq!(runs1.load(Ordering::SeqCst), 1);

    let (action2, runs2) =
        CountingAction::succeeding("idempotent_op", "1.0.0", PromisePayload::text("second-out"));
    let replayed = env
        .client
        .create(action2, payload)
        .execute()
        .await
        .expect("replayed execute must return existing resolved promise");
    assert_eq!(runs2.load(Ordering::SeqCst), 0);
    assert_eq!(replayed.id, first.id);
    assert_eq!(replayed.status, PromiseStatus::Resolved);
    assert_eq!(replayed.result, Some(PromisePayload::text("first-out")));

    // Replay on a previously failed promise returns Err(ClientError::Failed) without re-running.
    let fail_payload = PromisePayload::text("replay-fail");
    let (fail1, fail_runs1) =
        CountingAction::failing("idempotent_fail", "1.0.0", PromisePayload::text("err-once"));
    let err1 = env
        .client
        .create(fail1, fail_payload.clone())
        .execute()
        .await
        .expect_err("initial failing execute must return Err");
    assert!(matches!(err1.current_context(), ClientError::Failed(_)));
    assert_eq!(fail_runs1.load(Ordering::SeqCst), 1);

    let (fail2, fail_runs2) = CountingAction::failing(
        "idempotent_fail",
        "1.0.0",
        PromisePayload::text("err-twice"),
    );
    let err2 = env
        .client
        .create(fail2, fail_payload)
        .execute()
        .await
        .expect_err("replayed failing execute must return Err");
    assert_eq!(fail_runs2.load(Ordering::SeqCst), 0);
    match err2.current_context() {
        ClientError::Failed(settled) => {
            assert_eq!(settled.status, PromiseStatus::RejectedFailed);
            assert_eq!(settled.result, Some(PromisePayload::text("err-once")));
        }
        other => panic!("expected ClientError::Failed on replay, got {other:?}"),
    }
}

#[valtron_test]
async fn replaying_execute_while_an_existing_taskless_promise_is_still_pending_awaits_wait_settled_without_re_running(
) {
    let env = ClientTestEnv::new();
    let root = env.root_alias("pending_replay");
    let payload = PromisePayload::text("shared-input");

    let created = env
        .store
        .create_promise(env.sign_requester(CreatePromiseRequest {
            unique_name: root.clone(),
            root_scope: root.clone(),
            parent: None,
            parent_fence: None,
            detached: false,
            action_name: "shared_action".to_owned(),
            version: Some("1.0.0".to_owned()),
            data: payload.clone(),
            metadata: BTreeMap::new(),
            deadline: Some(env.now_ms() + 60_000),
            document: PromiseDocument::None,
        }))
        .await
        .expect("pre-create pending promise")
        .into_promise();
    assert_eq!(created.status, PromiseStatus::Pending);

    let (action, runs) = CountingAction::succeeding(
        "shared_action",
        "1.0.0",
        PromisePayload::text("should-not-run"),
    );
    let mut replay_fut = env
        .client
        .create(action, payload)
        .with_root_id(&root)
        .execute();

    assert!(
        futures_lite::future::poll_once(&mut replay_fut)
            .await
            .is_none(),
        "replayed execute must wait while existing promise is pending"
    );
    assert_eq!(runs.load(Ordering::SeqCst), 0);

    let settled_result = PromisePayload::text("settled-by-first-caller");
    env.store
        .settle_promise(env.sign_requester(SettlePromiseRequest {
            promise_id: created.id,
            version: "1.0.0".to_owned(),
            status: PromiseStatus::Resolved,
            result: Some(settled_result.clone()),
        }))
        .await
        .expect("settle pending promise");

    let resolved = replay_fut
        .await
        .expect("replayed execute must wake with resolved promise");
    assert_eq!(runs.load(Ordering::SeqCst), 0);
    assert_eq!(resolved.id, created.id);
    assert_eq!(resolved.status, PromiseStatus::Resolved);
    assert_eq!(resolved.result, Some(settled_result));
}

#[valtron_test]
async fn cancelling_an_in_flight_local_execute_drops_action_run_immediately_and_returns_err_client_error_cancelled(
) {
    let env = ClientTestEnv::new();
    let root = env.root_alias("cancel_in_flight");
    let dropped = Arc::new(AtomicBool::new(false));
    let action = PendingForeverAction {
        name: "long_local_op".to_owned(),
        version: "1.0.0".to_owned(),
        dropped: dropped.clone(),
    };

    let mut exec_fut = env
        .client
        .create(action, PromisePayload::text("in-flight"))
        .with_root_id(&root)
        .execute();

    assert!(
        futures_lite::future::poll_once(&mut exec_fut)
            .await
            .is_none(),
        "in-flight action future must remain pending before cancel"
    );
    assert!(!dropped.load(Ordering::SeqCst));

    let promise_id = PromiseId::from_unique_name(&root);
    let cancel_payload = PromisePayload::text("operator-cancel");
    env.store
        .cancel(env.sign_requester(CancelPromiseRequest {
            promise_id,
            fence: None,
            result: Some(cancel_payload.clone()),
        }))
        .await
        .expect("cancel in-flight promise");

    let err = exec_fut
        .await
        .expect_err("cancelled execute must return Err");
    assert!(
        dropped.load(Ordering::SeqCst),
        "in-flight action future must be dropped immediately on cancel"
    );
    match err.current_context() {
        ClientError::Cancelled(settled) => {
            assert_eq!(settled.id, promise_id);
            assert_eq!(settled.status, PromiseStatus::RejectedCancelled);
            assert_eq!(settled.result, Some(cancel_payload));
        }
        other => panic!("expected ClientError::Cancelled, got {other:?}"),
    }
}

#[valtron_test]
async fn timing_out_an_in_flight_local_execute_returns_err_client_error_timed_out() {
    let env = ClientTestEnv::new();
    let root = env.root_alias("timeout_in_flight");
    let action = SlowClockAction {
        name: "slow_local_op".to_owned(),
        version: "1.0.0".to_owned(),
        clock: env.fixture.clock.clone(),
        advance_ms: 5_000,
    };

    let err = env
        .client
        .create(action, PromisePayload::text("slow"))
        .with_root_id(&root)
        .with_deadline_ms(1_000)
        .execute()
        .await
        .expect_err("timed out local execute must return Err");

    match err.current_context() {
        ClientError::TimedOut(settled) => {
            assert_eq!(settled.status, PromiseStatus::RejectedTimeout);
        }
        other => panic!("expected ClientError::TimedOut, got {other:?}"),
    }
}

#[valtron_test]
async fn executing_with_a_past_deadline_creates_a_resolved_promise_without_invoking_action_run() {
    let env = ClientTestEnv::new();
    env.advance_ms(10_000);
    let past_ms = env.now_ms() - 1;
    let root = env.root_alias("past_deadline_exec");

    let (action, runs) =
        CountingAction::succeeding("past_op", "1.0.0", PromisePayload::text("should-not-run"));
    let promise = env
        .client
        .create(action, PromisePayload::text("payload"))
        .with_root_id(&root)
        .with_deadline_at(past_ms)
        .execute()
        .await
        .expect("past deadline taskless execute must return Ok(Resolved)");

    assert_eq!(runs.load(Ordering::SeqCst), 0);
    assert_eq!(promise.status, PromiseStatus::Resolved);
}

// -----------------------------------------------------------------------------
// Rule 2: Remote scheduling via create(...).schedule() and
// create_remote(...).schedule() returns TaskHandle (Scenarios 11..=15)
// -----------------------------------------------------------------------------

#[valtron_test]
async fn scheduling_via_create_action_payload_schedule_creates_a_task_backed_promise_without_running_locally(
) {
    let env = ClientTestEnv::new();
    let (action, runs) =
        CountingAction::succeeding("remote_job", "1.0.0", PromisePayload::text("never-local"));

    let handle = env
        .client
        .create(action, PromisePayload::text("job-1-data"))
        .with_root_id("job-1")
        .schedule()
        .await
        .expect("schedule must succeed");

    assert!(handle.is_created());
    assert!(!handle.is_existing());
    assert_eq!(runs.load(Ordering::SeqCst), 0);
    assert!(handle.task_id().is_some());
    assert_eq!(handle.handle().task_id, handle.task_id());
    assert_eq!(handle.initial_promise().unique_name, "job-1");
    assert_eq!(
        handle
            .initial_promise()
            .task
            .as_ref()
            .expect("linked task must exist")
            .status,
        TaskStatus::Pending
    );
}

#[valtron_test]
async fn scheduling_via_create_remote_name_version_payload_schedule_works_without_a_local_action_implementation(
) {
    let env = ClientTestEnv::new();

    let handle = env
        .client
        .create_remote("charge_card", "1.0.0", PromisePayload::text("card-123"))
        .with_root_id("job-2")
        .schedule()
        .await
        .expect("create_remote schedule must succeed");

    assert!(handle.is_created());
    assert_eq!(handle.initial_promise().unique_name, "job-2");
    assert_eq!(handle.initial_promise().action_name, "charge_card");
    assert_eq!(handle.initial_promise().version, "1.0.0");
    assert!(handle.task_id().is_some());
}

#[valtron_test]
async fn replaying_schedule_with_matching_parameters_returns_task_handle_marked_existing() {
    let env = ClientTestEnv::new();
    let payload = PromisePayload::text("job-1-data");

    let first = env
        .client
        .create_remote("charge_card", "1.0.0", payload.clone())
        .with_root_id("job-1")
        .schedule()
        .await
        .expect("first schedule must succeed");
    assert!(first.is_created());

    let replay = env
        .client
        .create_remote("charge_card", "1.0.0", payload)
        .with_root_id("job-1")
        .schedule()
        .await
        .expect("replayed schedule must succeed");
    assert!(replay.is_existing());
    assert!(!replay.is_created());
    assert_eq!(replay.id(), first.id());
    assert_eq!(replay.task_id(), first.task_id());
}

#[valtron_test]
async fn task_handle_wait_wakes_on_settlement_and_returns_ok_on_resolved_or_typed_err_on_failed_cancelled(
) {
    let env = ClientTestEnv::new();

    // 1. Fulfilled -> Ok(Resolved).
    let root_ok = env.root_alias("wait_fulfilled");
    let handle_ok = env
        .client
        .create_remote("worker_job", "1.0.0", PromisePayload::text("ok-work"))
        .with_root_id(&root_ok)
        .schedule()
        .await
        .expect("schedule ok handle");
    let mut wait_ok = handle_ok.wait();
    assert!(
        futures_lite::future::poll_once(&mut wait_ok)
            .await
            .is_none(),
        "wait() must stay pending until settled"
    );

    let locked_ok = env
        .store
        .lock_task(env.sign_worker_a(LockTaskRequest {
            promise_id: handle_ok.id(),
            lease_duration_ms: 5_000,
        }))
        .await
        .expect("worker_a locks ok task");
    let fence_ok = locked_ok.task.as_ref().expect("task").fence;
    let ok_result = PromisePayload::text("worker-done");
    env.store
        .settle_task(env.sign_worker_a(SettleTaskRequest {
            promise_id: handle_ok.id(),
            fence: fence_ok,
            version: "1.0.0".to_owned(),
            status: TaskStatus::Fulfilled,
            result: Some(ok_result.clone()),
        }))
        .await
        .expect("worker_a fulfills task");

    let resolved = wait_ok.await.expect("wait() must return Ok(Resolved)");
    assert_eq!(resolved.status, PromiseStatus::Resolved);
    assert_eq!(resolved.result, Some(ok_result));

    // 2. Cancelled -> Err(ClientError::Cancelled).
    let root_cancel = env.root_alias("wait_cancelled");
    let handle_cancel = env
        .client
        .create_remote("worker_job", "1.0.0", PromisePayload::text("cancel-work"))
        .with_root_id(&root_cancel)
        .schedule()
        .await
        .expect("schedule cancel handle");
    let mut wait_cancel = handle_cancel.wait();
    assert!(
        futures_lite::future::poll_once(&mut wait_cancel)
            .await
            .is_none(),
        "wait() must stay pending before cancel"
    );

    let cancel_payload = PromisePayload::text("cancelled-while-waiting");
    env.store
        .cancel(env.sign_requester(CancelPromiseRequest {
            promise_id: handle_cancel.id(),
            fence: None,
            result: Some(cancel_payload.clone()),
        }))
        .await
        .expect("cancel scheduled task");

    let cancel_err = wait_cancel
        .await
        .expect_err("wait() on cancelled handle must return Err");
    match cancel_err.current_context() {
        ClientError::Cancelled(settled) => {
            assert_eq!(settled.status, PromiseStatus::RejectedCancelled);
            assert_eq!(settled.result, Some(cancel_payload));
        }
        other => panic!("expected ClientError::Cancelled, got {other:?}"),
    }

    // 3. Failed via into_future() -> Err(ClientError::Failed).
    let root_fail = env.root_alias("wait_failed");
    let handle_fail = env
        .client
        .create_remote("worker_job", "1.0.0", PromisePayload::text("fail-work"))
        .with_root_id(&root_fail)
        .schedule()
        .await
        .expect("schedule fail handle");
    let fail_id = handle_fail.id();
    let mut wait_fail = handle_fail.into_future();
    assert!(
        futures_lite::future::poll_once(&mut wait_fail)
            .await
            .is_none(),
        "into_future() must stay pending before failure"
    );

    let locked_fail = env
        .store
        .lock_task(env.sign_worker_a(LockTaskRequest {
            promise_id: fail_id,
            lease_duration_ms: 5_000,
        }))
        .await
        .expect("worker_a locks fail task");
    let fence_fail = locked_fail.task.as_ref().expect("task").fence;
    let fail_payload = PromisePayload::text("worker-failed");
    env.store
        .settle_task(env.sign_worker_a(SettleTaskRequest {
            promise_id: fail_id,
            fence: fence_fail,
            version: "1.0.0".to_owned(),
            status: TaskStatus::Failed,
            result: Some(fail_payload.clone()),
        }))
        .await
        .expect("worker_a fails task");

    let fail_err = wait_fail
        .await
        .expect_err("into_future() on failed handle must return Err");
    match fail_err.current_context() {
        ClientError::Failed(settled) => {
            assert_eq!(settled.status, PromiseStatus::RejectedFailed);
            assert_eq!(settled.result, Some(fail_payload));
        }
        other => panic!("expected ClientError::Failed, got {other:?}"),
    }
}

#[valtron_test]
async fn task_handle_cancel_and_refresh_sign_and_forward_through_transport() {
    let env = ClientTestEnv::new();
    let root = env.root_alias("handle_cancel_refresh");
    let handle = env
        .client
        .create_remote("batch_export", "1.0.0", PromisePayload::empty())
        .with_root_id(&root)
        .schedule()
        .await
        .expect("schedule handle");

    let cancel_payload = PromisePayload::text("abort-export");
    let cancelled = handle
        .cancel(Some(cancel_payload.clone()))
        .await
        .expect("handle.cancel must succeed");
    assert_eq!(cancelled.status, PromiseStatus::RejectedCancelled);
    assert_eq!(cancelled.result, Some(cancel_payload.clone()));

    let refreshed = handle.refresh().await.expect("handle.refresh must succeed");
    assert_eq!(refreshed.status, PromiseStatus::RejectedCancelled);
    assert_eq!(refreshed.result, Some(cancel_payload));
}

// -----------------------------------------------------------------------------
// Rule 3: Client validates inputs, deadline bounds, and lookups cleanly
// (Scenarios 16..=19)
// -----------------------------------------------------------------------------

#[valtron_test]
async fn zero_relative_deadline_or_timestamp_overflow_fails_with_client_error_invalid_config() {
    let env = ClientTestEnv::new();
    env.advance_ms(1_000);

    let cfg_err = ClientConfig::new(0).expect_err("ClientConfig::new(0) must fail");
    assert_invalid_config(&cfg_err, "ClientConfig::new(0)");

    let root_zero_exec = env.root_alias("zero_exec");
    let (action_z1, runs_z1) = CountingAction::succeeding("op", "1.0.0", PromisePayload::empty());
    let err = env
        .client
        .create(action_z1, PromisePayload::empty())
        .with_root_id(&root_zero_exec)
        .with_deadline_ms(0)
        .execute()
        .await
        .expect_err("execute with deadline_ms(0) must fail");
    assert_invalid_config(&err, "execute with_deadline_ms(0)");
    assert_eq!(runs_z1.load(Ordering::SeqCst), 0);
    env.assert_nothing_stored(&root_zero_exec).await;

    let root_zero_sched = env.root_alias("zero_sched");
    let err = env
        .client
        .create_remote("op", "1.0.0", PromisePayload::empty())
        .with_root_id(&root_zero_sched)
        .with_deadline_ms(0)
        .schedule()
        .await
        .expect_err("schedule with deadline_ms(0) must fail");
    assert_invalid_config(&err, "schedule with_deadline_ms(0)");
    env.assert_nothing_stored(&root_zero_sched).await;

    let root_ovf_exec = env.root_alias("ovf_exec");
    let (action_o1, runs_o1) = CountingAction::succeeding("op", "1.0.0", PromisePayload::empty());
    let err = env
        .client
        .create(action_o1, PromisePayload::empty())
        .with_root_id(&root_ovf_exec)
        .with_deadline_ms(u64::MAX)
        .execute()
        .await
        .expect_err("execute with deadline_ms(u64::MAX) must fail");
    assert_invalid_config(&err, "execute with_deadline_ms(u64::MAX)");
    assert_eq!(runs_o1.load(Ordering::SeqCst), 0);
    env.assert_nothing_stored(&root_ovf_exec).await;

    let root_ovf_sched = env.root_alias("ovf_sched");
    let err = env
        .client
        .create_remote("op", "1.0.0", PromisePayload::empty())
        .with_root_id(&root_ovf_sched)
        .with_deadline_ms(u64::MAX)
        .schedule()
        .await
        .expect_err("schedule with deadline_ms(u64::MAX) must fail");
    assert_invalid_config(&err, "schedule with_deadline_ms(u64::MAX)");
    env.assert_nothing_stored(&root_ovf_sched).await;
}

#[valtron_test]
async fn invalid_root_id_fails_before_touching_the_store() {
    let env = ClientTestEnv::new();
    let (action, runs) = CountingAction::succeeding("op", "1.0.0", PromisePayload::empty());

    let exec_err = env
        .client
        .create(action, PromisePayload::empty())
        .with_root_id("bad.root")
        .execute()
        .await
        .expect_err("execute with bad.root must fail");
    assert!(
        matches!(
            exec_err.current_context(),
            ClientError::Store(PromiseStoreError::InvalidSegment)
        ),
        "expected InvalidSegment, got {:?}",
        exec_err.current_context()
    );
    assert_eq!(runs.load(Ordering::SeqCst), 0);
    env.assert_nothing_stored("bad.root").await;

    let sched_err = env
        .client
        .create_remote("op", "1.0.0", PromisePayload::empty())
        .with_root_id("bad.root")
        .schedule()
        .await
        .expect_err("schedule with bad.root must fail");
    assert!(
        matches!(
            sched_err.current_context(),
            ClientError::Store(PromiseStoreError::InvalidSegment)
        ),
        "expected InvalidSegment, got {:?}",
        sched_err.current_context()
    );
    env.assert_nothing_stored("bad.root").await;
}

#[valtron_test]
async fn client_attaches_initial_metadata_and_promise_document_through_builder_methods() {
    let env = ClientTestEnv::new();
    let root = env.root_alias("meta_and_doc");
    let bytes = br#"{"invoice":99}"#;
    let expected_hash = Blake3Hasher::hash_bytes(bytes);

    let handle = env
        .client
        .create_remote("send_invoice", "1.0.0", PromisePayload::text("inv-99"))
        .with_root_id(&root)
        .with_metadata("tenant", "acme")
        .with_document(inline_doc(bytes, "application/json"))
        .schedule()
        .await
        .expect("schedule with metadata and document must succeed");

    let stored = env
        .store
        .get_by_id(handle.id())
        .await
        .expect("store get_by_id must succeed")
        .expect("scheduled promise must exist");
    assert_eq!(
        stored.metadata.get("tenant").map(String::as_str),
        Some("acme")
    );
    match stored.document {
        PromiseDocument::Inline { blob, metadata } => {
            assert_eq!(blob, bytes);
            assert_eq!(metadata.content_type, "application/json");
            assert_eq!(metadata.content_hash, Some(expected_hash));
        }
        other => panic!("expected validated Inline document, got {other:?}"),
    }
}

#[valtron_test]
async fn client_get_by_name_and_get_by_id_look_up_existing_promises_cleanly() {
    let env = ClientTestEnv::new();
    let handle = env
        .client
        .create_remote("fulfill_order", "1.0.0", PromisePayload::text("order-99"))
        .with_root_id("Order-99")
        .schedule()
        .await
        .expect("schedule Order-99 must succeed");

    let by_name = env
        .client
        .get_by_name("order-99")
        .await
        .expect("client get_by_name must succeed")
        .expect("promise must be found by lowercase name");
    let by_id = env
        .client
        .get_by_id(handle.id())
        .await
        .expect("client get_by_id must succeed")
        .expect("promise must be found by id");

    assert_eq!(by_name, *handle.initial_promise());
    assert_eq!(by_id, *handle.initial_promise());
}
