//! Executable specification for Story 3 Feature 01: Durable task client and execution modes.
//!
//! Covers all 19 scenarios from `01-durable-task-client.md` against
//! [`DurableTaskClient`] backed by [`LocalStoreTransport`] and [`MemoryPromiseStore`].

use super::valtron;
use crate::infra::fixtures::promise_fixture::PromiseFixture;
use core::future::Future;
use core::ops::{Deref, DerefMut};
use core::pin::Pin;
use core::task::{Context, Poll};
use core::time::Duration;
use ewe_specs::{scenario, specification, AliasGenerator, AsyncFixture, CachedAlias};
use foundation_compact::crypto::{ActorSigner, Blake3Hasher};
use foundation_compact::rng::SysRng;
use foundation_core::durable::promises::shared::{
    ActionFuture, CancelPromiseRequest, ClientConfig, ClientError, CompactId, CreatePromiseRequest,
    DocumentMetadata, DurableAction, DurableTaskClient, IntentKey, LocalStoreTransport,
    LockTaskRequest, MemoryPromiseStore, NameLimits, Promise, PromiseConfig, PromiseDocument,
    PromiseId, PromisePayload, PromiseStatus, PromiseStore, PromiseStoreError,
    SettlePromiseRequest, SettleTaskRequest, SignedRequest, TaskHandle, TaskStatus,
};
use foundation_core::valtron::SimulatedClock;
use foundation_errstacks::ErrorTrace;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;

static ALIAS_GENERATOR: AliasGenerator<SysRng> = AliasGenerator::with_rng(SysRng);

/// Test harness wiring [`PromiseFixture`], [`MemoryPromiseStore`], and [`DurableTaskClient`].
struct ClientTestDriver {
    fixture: PromiseFixture,
    store: Arc<MemoryPromiseStore>,
    client: DurableTaskClient<LocalStoreTransport<MemoryPromiseStore>>,
    aliases: CachedAlias<SysRng>,
}

impl Default for ClientTestDriver {
    fn default() -> Self {
        Self::new()
    }
}

impl ClientTestDriver {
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

/// Domain-specific language (DSL) for durable task client acceptance scenarios.
struct PromiseClientDsl<'a> {
    env: &'a mut ClientTestDriver,
    promises: BTreeMap<String, Promise>,
    handles: BTreeMap<String, TaskHandle<LocalStoreTransport<MemoryPromiseStore>>>,
    run_counts: BTreeMap<String, Arc<AtomicUsize>>,
    errors: BTreeMap<String, ErrorTrace<ClientError>>,
    strings: BTreeMap<String, String>,
    dropped_flag: Option<Arc<AtomicBool>>,
}

impl<'a> PromiseClientDsl<'a> {
    fn new(env: &'a mut ClientTestDriver) -> Self {
        Self {
            env,
            promises: BTreeMap::new(),
            handles: BTreeMap::new(),
            run_counts: BTreeMap::new(),
            errors: BTreeMap::new(),
            strings: BTreeMap::new(),
            dropped_flag: None,
        }
    }

    // -------------------------------------------------------------------------
    // Given steps
    // -------------------------------------------------------------------------

    fn given_a_durable_task_client(&mut self) {
        assert!(self.env.now_ms() > 0 || self.env.now_ms() == 0);
    }

    fn given_client_clock_advanced_by(&mut self, delta_ms: u64) {
        self.env.advance_ms(delta_ms);
    }

    async fn given_an_executed_explicit_root_v1_promise(&mut self, root_id: &str) {
        let payload = PromisePayload::text("order-42-body");
        let (action_v1, _) =
            CountingAction::succeeding("process_order", "1.0.0", PromisePayload::text("ok"));
        let created = self
            .env
            .client
            .create(action_v1, payload)
            .with_root_id(root_id)
            .execute()
            .await
            .expect("v1 creation with explicit root must succeed");
        assert_eq!(created.unique_name, root_id);
        self.promises.insert("v1".to_owned(), created);
    }

    async fn given_a_pre_created_pending_taskless_promise(&mut self, key: &str) {
        let root = self.env.root_alias(key);
        let payload = PromisePayload::text("shared-input");
        let created = self
            .env
            .store
            .create_promise(self.env.sign_requester(CreatePromiseRequest {
                unique_name: root.clone(),
                root_scope: root.clone(),
                parent: None,
                parent_fence: None,
                detached: false,
                action_name: "shared_action".to_owned(),
                version: Some("1.0.0".to_owned()),
                data: payload,
                metadata: BTreeMap::new(),
                start_at: None,
                deadline: Some(self.env.now_ms() + 60_000),
                document: PromiseDocument::None,
                quarantine_policy: None,
                ancestry_group_id: None,
                awaiting_trigger: false,
                scope: None,
            }))
            .await
            .expect("pre-create pending promise")
            .into_promise();
        assert_eq!(created.status, PromiseStatus::Pending);
        self.strings.insert(key.to_owned(), root);
        self.promises.insert(key.to_owned(), created);
    }

    async fn given_a_scheduled_remote_handle(&mut self, label: &str, action: &str, root_id: &str) {
        let handle = self
            .env
            .client
            .create_remote(action, "1.0.0", PromisePayload::text("job-1-data"))
            .with_root_id(root_id)
            .schedule()
            .await
            .expect("initial schedule must succeed");
        assert!(handle.is_created());
        self.handles.insert(label.to_owned(), handle);
    }

    // -------------------------------------------------------------------------
    // When steps
    // -------------------------------------------------------------------------

    async fn when_executing_local_action_with_auto_derived_root_id(&mut self) {
        let payload = PromisePayload::text("order-payload");
        let expected_result = PromisePayload::text("computed-42");
        let (action, runs) = CountingAction::succeeding("Compute_Total", "1.0.0", expected_result);
        let payload_hash = payload
            .compute_blake3_hash()
            .expect("compute payload BLAKE3 hash");
        let expected_compact = CompactId::from_bytes("1.0.0", &payload_hash);
        self.strings.insert(
            "expected_name".to_owned(),
            format!("compute_total-{expected_compact}"),
        );

        let promise = self
            .env
            .client
            .create(action, payload)
            .execute()
            .await
            .expect("local execute must resolve");
        self.run_counts.insert("main".to_owned(), runs);
        self.promises.insert("main".to_owned(), promise);
    }

    async fn when_executing_v1_and_v2_of_same_action_and_payload(&mut self) {
        let payload = PromisePayload::text("same-payload");
        let (action_v1, runs_v1) =
            CountingAction::succeeding("price_order", "1.0.0", PromisePayload::text("v1-result"));
        let (action_v2, runs_v2) =
            CountingAction::succeeding("price_order", "2.0.0", PromisePayload::text("v2-result"));

        let p1 = self
            .env
            .client
            .create(action_v1, payload.clone())
            .execute()
            .await
            .expect("v1 execute must succeed");
        let p2 = self
            .env
            .client
            .create(action_v2, payload)
            .execute()
            .await
            .expect("v2 execute must succeed");

        self.run_counts.insert("v1".to_owned(), runs_v1);
        self.run_counts.insert("v2".to_owned(), runs_v2);
        self.promises.insert("v1".to_owned(), p1);
        self.promises.insert("v2".to_owned(), p2);
    }

    async fn when_executing_v2_with_same_explicit_root(&mut self, root_id: &str) {
        let payload = PromisePayload::text("order-42-body");
        let (action_v2, runs_v2) =
            CountingAction::succeeding("process_order", "2.0.0", PromisePayload::text("ok"));
        let err = self
            .env
            .client
            .create(action_v2, payload)
            .with_root_id(root_id)
            .execute()
            .await
            .expect_err("v2 creation with same explicit root must fail");
        self.run_counts.insert("v2".to_owned(), runs_v2);
        self.errors.insert("v2".to_owned(), err);
    }

    async fn when_executing_failing_local_action(&mut self) {
        let payload = PromisePayload::text("bad-input");
        let err_payload = PromisePayload::text("validation-failed");
        let (failing_action, runs) =
            CountingAction::failing("validate_order", "1.0.0", err_payload);
        let err = self
            .env
            .client
            .create(failing_action, payload)
            .execute()
            .await
            .expect_err("failing local action must return Err");
        self.run_counts.insert("fail".to_owned(), runs);
        self.errors.insert("fail".to_owned(), err);
    }

    async fn when_executing_with_root_id_intent_key_and_metadata_overrides(&mut self) {
        let (action1, _) =
            CountingAction::succeeding("checkout", "1.0.0", PromisePayload::text("done"));
        let p1 = self
            .env
            .client
            .create(action1, PromisePayload::empty())
            .with_root_id("first")
            .with_root_id("Order-42")
            .with_metadata("k", "1")
            .with_metadata("k", "2")
            .execute()
            .await
            .expect("execute with explicit root and metadata must succeed");
        self.promises.insert("p1".to_owned(), p1);

        let intent_key = OrderIntentKey {
            tenant: "acme".to_owned(),
            order_id: 77,
        };
        let expected_segment = intent_key
            .to_segment("Checkout", "1.0.0", NameLimits::in_memory_default())
            .expect("valid intent segment");
        self.strings.insert(
            "intent_seg".to_owned(),
            expected_segment.as_str().to_owned(),
        );

        let (action2, _) =
            CountingAction::succeeding("checkout", "1.0.0", PromisePayload::text("done-intent"));
        let p2 = self
            .env
            .client
            .create(action2, PromisePayload::empty())
            .with_root_id("ignored-root")
            .with_intent_key("Checkout", &intent_key)
            .execute()
            .await
            .expect("execute with intent key last-call-wins must succeed");
        self.promises.insert("p2".to_owned(), p2);

        let (action3, _) =
            CountingAction::succeeding("checkout", "1.0.0", PromisePayload::text("done-root"));
        let p3 = self
            .env
            .client
            .create(action3, PromisePayload::empty())
            .with_intent_key("Checkout", &intent_key)
            .with_root_id("Final-Root")
            .execute()
            .await
            .expect("execute with root_id overriding intent_key must succeed");
        self.promises.insert("p3".to_owned(), p3);
    }

    async fn when_executing_and_replaying_settled_ok_and_failed_actions(&mut self) {
        let payload = PromisePayload::text("replay-ok");
        let (action1, runs1) =
            CountingAction::succeeding("idempotent_op", "1.0.0", PromisePayload::text("first-out"));
        let first = self
            .env
            .client
            .create(action1, payload.clone())
            .execute()
            .await
            .expect("initial execute must succeed");
        let (action2, runs2) = CountingAction::succeeding(
            "idempotent_op",
            "1.0.0",
            PromisePayload::text("second-out"),
        );
        let replayed = self
            .env
            .client
            .create(action2, payload)
            .execute()
            .await
            .expect("replayed execute must return existing resolved promise");
        self.run_counts.insert("ok1".to_owned(), runs1);
        self.run_counts.insert("ok2".to_owned(), runs2);
        self.promises.insert("ok_first".to_owned(), first);
        self.promises.insert("ok_replay".to_owned(), replayed);

        let fail_payload = PromisePayload::text("replay-fail");
        let (fail1, fail_runs1) =
            CountingAction::failing("idempotent_fail", "1.0.0", PromisePayload::text("err-once"));
        let err1 = self
            .env
            .client
            .create(fail1, fail_payload.clone())
            .execute()
            .await
            .expect_err("initial failing execute must return Err");
        let (fail2, fail_runs2) = CountingAction::failing(
            "idempotent_fail",
            "1.0.0",
            PromisePayload::text("err-twice"),
        );
        let err2 = self
            .env
            .client
            .create(fail2, fail_payload)
            .execute()
            .await
            .expect_err("replayed failing execute must return Err");
        self.run_counts.insert("fail1".to_owned(), fail_runs1);
        self.run_counts.insert("fail2".to_owned(), fail_runs2);
        self.errors.insert("fail1".to_owned(), err1);
        self.errors.insert("fail2".to_owned(), err2);
    }

    async fn when_replaying_execute_while_pending_and_settling_externally(&mut self, key: &str) {
        let root = self.strings.get(key).expect("root").clone();
        let created = self.promises.get(key).expect("created").clone();
        let (action, runs) = CountingAction::succeeding(
            "shared_action",
            "1.0.0",
            PromisePayload::text("should-not-run"),
        );
        let mut replay_fut = self
            .env
            .client
            .create(action, PromisePayload::text("shared-input"))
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
        self.env
            .store
            .settle_promise(self.env.sign_requester(SettlePromiseRequest {
                promise_id: created.id,
                version: "1.0.0".to_owned(),
                status: PromiseStatus::Resolved,
                result: Some(settled_result),
            }))
            .await
            .expect("settle pending promise");

        let resolved = replay_fut
            .await
            .expect("replayed execute must wake with resolved promise");
        self.run_counts.insert("replay".to_owned(), runs);
        self.promises.insert("resolved".to_owned(), resolved);
    }

    async fn when_cancelling_an_in_flight_pending_local_action(&mut self) {
        let root = self.env.root_alias("cancel_in_flight");
        let dropped = Arc::new(AtomicBool::new(false));
        let action = PendingForeverAction {
            name: "long_local_op".to_owned(),
            version: "1.0.0".to_owned(),
            dropped: dropped.clone(),
        };
        let mut exec_fut = self
            .env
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
        self.env
            .store
            .cancel(self.env.sign_requester(CancelPromiseRequest {
                promise_id,
                fence: None,
                result: Some(PromisePayload::text("operator-cancel")),
            }))
            .await
            .expect("cancel in-flight promise");

        let err = exec_fut
            .await
            .expect_err("cancelled execute must return Err");
        self.strings.insert("cancel_root".to_owned(), root);
        self.dropped_flag = Some(dropped);
        self.errors.insert("cancel".to_owned(), err);
    }

    async fn when_executing_slow_local_action_that_exceeds_deadline(&mut self) {
        let root = self.env.root_alias("timeout_in_flight");
        let action = SlowClockAction {
            name: "slow_local_op".to_owned(),
            version: "1.0.0".to_owned(),
            clock: self.env.fixture.clock.clone(),
            advance_ms: 5_000,
        };
        let err = self
            .env
            .client
            .create(action, PromisePayload::text("slow"))
            .with_root_id(&root)
            .with_deadline_ms(1_000)
            .execute()
            .await
            .expect_err("timed out local execute must return Err");
        self.errors.insert("timeout".to_owned(), err);
    }

    async fn when_executing_local_action_with_past_deadline(&mut self) {
        let past_ms = self.env.now_ms() - 1;
        let root = self.env.root_alias("past_deadline_exec");
        let (action, runs) =
            CountingAction::succeeding("past_op", "1.0.0", PromisePayload::text("should-not-run"));
        let promise = self
            .env
            .client
            .create(action, PromisePayload::text("payload"))
            .with_root_id(&root)
            .with_deadline_at(past_ms)
            .execute()
            .await
            .expect("past deadline taskless execute must return Ok(Resolved)");
        self.run_counts.insert("past".to_owned(), runs);
        self.promises.insert("past".to_owned(), promise);
    }

    async fn when_scheduling_local_action_remotely(&mut self) {
        let (action, runs) =
            CountingAction::succeeding("remote_job", "1.0.0", PromisePayload::text("never-local"));
        let handle = self
            .env
            .client
            .create(action, PromisePayload::text("job-1-data"))
            .with_root_id("job-1")
            .schedule()
            .await
            .expect("schedule must succeed");
        self.run_counts.insert("remote".to_owned(), runs);
        self.handles.insert("remote".to_owned(), handle);
    }

    async fn when_scheduling_via_create_remote(&mut self) {
        let handle = self
            .env
            .client
            .create_remote("charge_card", "1.0.0", PromisePayload::text("card-123"))
            .with_root_id("job-2")
            .schedule()
            .await
            .expect("create_remote schedule must succeed");
        self.handles.insert("job2".to_owned(), handle);
    }

    async fn when_replaying_matching_schedule(&mut self, action: &str, root_id: &str) {
        let replay = self
            .env
            .client
            .create_remote(action, "1.0.0", PromisePayload::text("job-1-data"))
            .with_root_id(root_id)
            .schedule()
            .await
            .expect("replayed schedule must succeed");
        self.handles.insert("replay".to_owned(), replay);
    }

    async fn when_cancelling_and_refreshing_scheduled_handle(&mut self) {
        let root = self.env.root_alias("handle_cancel_refresh");
        let handle = self
            .env
            .client
            .create_remote("batch_export", "1.0.0", PromisePayload::empty())
            .with_root_id(&root)
            .schedule()
            .await
            .expect("schedule handle");

        let cancelled = handle
            .cancel(Some(PromisePayload::text("abort-export")))
            .await
            .expect("handle.cancel must succeed");
        let refreshed = handle.refresh().await.expect("handle.refresh must succeed");
        self.promises.insert("cancelled".to_owned(), cancelled);
        self.promises.insert("refreshed".to_owned(), refreshed);
    }

    async fn when_scheduling_with_metadata_and_inline_document(&mut self) {
        let root = self.env.root_alias("meta_and_doc");
        let bytes = br#"{"invoice":99}"#;
        let handle = self
            .env
            .client
            .create_remote("send_invoice", "1.0.0", PromisePayload::text("inv-99"))
            .with_root_id(&root)
            .with_metadata("tenant", "acme")
            .with_document(inline_doc(bytes, "application/json"))
            .schedule()
            .await
            .expect("schedule with metadata and document must succeed");
        self.handles.insert("meta_doc".to_owned(), handle);
    }

    async fn when_scheduling_mixed_case_order_for_lookup(&mut self) {
        let handle = self
            .env
            .client
            .create_remote("fulfill_order", "1.0.0", PromisePayload::text("order-99"))
            .with_root_id("Order-99")
            .schedule()
            .await
            .expect("schedule Order-99 must succeed");
        self.handles.insert("lookup".to_owned(), handle);
    }

    // -------------------------------------------------------------------------
    // Then steps
    // -------------------------------------------------------------------------

    fn then_auto_derived_local_action_ran_once_and_resolved(&self) {
        let runs = self.run_counts.get("main").expect("runs");
        let promise = self.promises.get("main").expect("promise");
        let expected_name = self.strings.get("expected_name").expect("expected name");
        assert_eq!(runs.load(Ordering::SeqCst), 1);
        assert_eq!(promise.status, PromiseStatus::Resolved);
        assert_eq!(&promise.unique_name, expected_name);
        assert_eq!(promise.unique_name, promise.unique_name.to_lowercase());
        assert_eq!(promise.version, "1.0.0");
        assert_eq!(promise.result, Some(PromisePayload::text("computed-42")));
        assert!(promise.task.is_none());
    }

    fn then_v1_and_v2_derived_distinct_names_and_both_ran_once(&self) {
        let p1 = self.promises.get("v1").expect("v1");
        let p2 = self.promises.get("v2").expect("v2");
        assert_ne!(p1.unique_name, p2.unique_name);
        assert_ne!(p1.id, p2.id);
        assert_eq!(p1.version, "1.0.0");
        assert_eq!(p2.version, "2.0.0");
        assert_eq!(
            self.run_counts
                .get("v1")
                .expect("v1")
                .load(Ordering::SeqCst),
            1
        );
        assert_eq!(
            self.run_counts
                .get("v2")
                .expect("v2")
                .load(Ordering::SeqCst),
            1
        );
    }

    fn then_v2_failed_with_parameter_conflict_without_running(&self) {
        let err = self.errors.get("v2").expect("v2 err");
        assert!(
            matches!(
                err.current_context(),
                ClientError::Store(PromiseStoreError::ParameterConflict)
            ),
            "expected ParameterConflict, got {:?}",
            err.current_context()
        );
        assert_eq!(
            self.run_counts
                .get("v2")
                .expect("v2")
                .load(Ordering::SeqCst),
            0
        );
    }

    fn then_failing_local_action_settled_rejected_failed(&self) {
        assert_eq!(
            self.run_counts
                .get("fail")
                .expect("runs")
                .load(Ordering::SeqCst),
            1
        );
        let err = self.errors.get("fail").expect("err");
        match err.current_context() {
            ClientError::Failed(settled) => {
                assert_eq!(settled.status, PromiseStatus::RejectedFailed);
                assert_eq!(
                    settled.result,
                    Some(PromisePayload::text("validation-failed"))
                );
            }
            other => panic!("expected ClientError::Failed, got {other:?}"),
        }
    }

    fn then_builder_last_call_wins_for_root_intent_and_metadata(&self) {
        let p1 = self.promises.get("p1").expect("p1");
        assert_eq!(p1.unique_name, "order-42");
        assert_eq!(p1.metadata.get("k").map(String::as_str), Some("2"));

        let p2 = self.promises.get("p2").expect("p2");
        assert_eq!(
            p2.unique_name,
            self.strings.get("intent_seg").expect("intent_seg").as_str()
        );

        let p3 = self.promises.get("p3").expect("p3");
        assert_eq!(p3.unique_name, "final-root");
    }

    fn then_replays_skipped_action_run_and_returned_original_outcomes(&self) {
        assert_eq!(
            self.run_counts
                .get("ok1")
                .expect("ok1")
                .load(Ordering::SeqCst),
            1
        );
        assert_eq!(
            self.run_counts
                .get("ok2")
                .expect("ok2")
                .load(Ordering::SeqCst),
            0
        );
        let first = self.promises.get("ok_first").expect("ok_first");
        let replayed = self.promises.get("ok_replay").expect("ok_replay");
        assert_eq!(replayed.id, first.id);
        assert_eq!(replayed.status, PromiseStatus::Resolved);
        assert_eq!(replayed.result, Some(PromisePayload::text("first-out")));

        assert!(matches!(
            self.errors.get("fail1").expect("fail1").current_context(),
            ClientError::Failed(_)
        ));
        assert_eq!(
            self.run_counts
                .get("fail1")
                .expect("fail1")
                .load(Ordering::SeqCst),
            1
        );
        assert_eq!(
            self.run_counts
                .get("fail2")
                .expect("fail2")
                .load(Ordering::SeqCst),
            0
        );
        match self.errors.get("fail2").expect("fail2").current_context() {
            ClientError::Failed(settled) => {
                assert_eq!(settled.status, PromiseStatus::RejectedFailed);
                assert_eq!(settled.result, Some(PromisePayload::text("err-once")));
            }
            other => panic!("expected ClientError::Failed on replay, got {other:?}"),
        }
    }

    fn then_replayed_execute_woke_with_settled_result_without_running(&self, key: &str) {
        let created = self.promises.get(key).expect("created");
        let resolved = self.promises.get("resolved").expect("resolved");
        assert_eq!(
            self.run_counts
                .get("replay")
                .expect("replay")
                .load(Ordering::SeqCst),
            0
        );
        assert_eq!(resolved.id, created.id);
        assert_eq!(resolved.status, PromiseStatus::Resolved);
        assert_eq!(
            resolved.result,
            Some(PromisePayload::text("settled-by-first-caller"))
        );
    }

    fn then_in_flight_action_was_dropped_and_returned_cancelled(&self) {
        assert!(
            self.dropped_flag
                .as_ref()
                .expect("dropped flag")
                .load(Ordering::SeqCst),
            "in-flight action future must be dropped immediately on cancel"
        );
        let promise_id =
            PromiseId::from_unique_name(self.strings.get("cancel_root").expect("cancel root"));
        match self.errors.get("cancel").expect("cancel").current_context() {
            ClientError::Cancelled(settled) => {
                assert_eq!(settled.id, promise_id);
                assert_eq!(settled.status, PromiseStatus::RejectedCancelled);
                assert_eq!(
                    settled.result,
                    Some(PromisePayload::text("operator-cancel"))
                );
            }
            other => panic!("expected ClientError::Cancelled, got {other:?}"),
        }
    }

    fn then_slow_action_returned_timed_out(&self) {
        match self
            .errors
            .get("timeout")
            .expect("timeout")
            .current_context()
        {
            ClientError::TimedOut(settled) => {
                assert_eq!(settled.status, PromiseStatus::RejectedTimeout);
            }
            other => panic!("expected ClientError::TimedOut, got {other:?}"),
        }
    }

    fn then_past_deadline_execute_resolved_without_running(&self) {
        assert_eq!(
            self.run_counts
                .get("past")
                .expect("past")
                .load(Ordering::SeqCst),
            0
        );
        assert_eq!(
            self.promises.get("past").expect("past").status,
            PromiseStatus::Resolved
        );
    }

    fn then_scheduled_handle_is_created_pending_without_local_run(&self) {
        let handle = self.handles.get("remote").expect("remote handle");
        assert!(handle.is_created());
        assert!(!handle.is_existing());
        assert_eq!(
            self.run_counts
                .get("remote")
                .expect("runs")
                .load(Ordering::SeqCst),
            0
        );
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

    fn then_remote_only_handle_is_created_with_expected_metadata(&self) {
        let handle = self.handles.get("job2").expect("job2");
        assert!(handle.is_created());
        assert_eq!(handle.initial_promise().unique_name, "job-2");
        assert_eq!(handle.initial_promise().action_name, "charge_card");
        assert_eq!(handle.initial_promise().version, "1.0.0");
        assert!(handle.task_id().is_some());
    }

    fn then_replayed_schedule_handle_is_marked_existing_with_same_ids(&self, first_label: &str) {
        let first = self.handles.get(first_label).expect("first");
        let replay = self.handles.get("replay").expect("replay");
        assert!(replay.is_existing());
        assert!(!replay.is_created());
        assert_eq!(replay.id(), first.id());
        assert_eq!(replay.task_id(), first.task_id());
    }

    async fn when_waiting_for_fulfilled_task_handle(&mut self) {
        let root_ok = self.env.root_alias("wait_fulfilled");
        let handle_ok = self
            .env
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

        let locked_ok = self
            .env
            .store
            .lock_task(self.env.sign_worker_a(LockTaskRequest {
                promise_id: handle_ok.id(),
                lease_duration_ms: 5_000,
            }))
            .await
            .expect("worker_a locks ok task");
        let fence_ok = locked_ok.task.as_ref().expect("task").fence;
        let ok_result = PromisePayload::text("worker-done");
        self.env
            .store
            .settle_task(self.env.sign_worker_a(SettleTaskRequest {
                promise_id: handle_ok.id(),
                fence: fence_ok,
                version: "1.0.0".to_owned(),
                status: TaskStatus::Fulfilled,
                result: Some(ok_result),
                retryable: false,
            }))
            .await
            .expect("worker_a fulfills task");
        let resolved = wait_ok.await.expect("wait() must return Ok(Resolved)");
        self.promises.insert("wait_ok".to_owned(), resolved);
    }

    async fn and_waiting_for_cancelled_task_handle(&mut self) {
        let root_cancel = self.env.root_alias("wait_cancelled");
        let handle_cancel = self
            .env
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
        self.env
            .store
            .cancel(self.env.sign_requester(CancelPromiseRequest {
                promise_id: handle_cancel.id(),
                fence: None,
                result: Some(cancel_payload),
            }))
            .await
            .expect("cancel scheduled task");
        let cancel_err = wait_cancel
            .await
            .expect_err("wait() on cancelled handle must return Err");
        self.errors.insert("wait_cancel".to_owned(), cancel_err);
    }

    async fn and_waiting_for_failed_task_handle(&mut self) {
        let root_fail = self.env.root_alias("wait_failed");
        let handle_fail = self
            .env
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

        let locked_fail = self
            .env
            .store
            .lock_task(self.env.sign_worker_a(LockTaskRequest {
                promise_id: fail_id,
                lease_duration_ms: 5_000,
            }))
            .await
            .expect("worker_a locks fail task");
        let fence_fail = locked_fail.task.as_ref().expect("task").fence;
        let fail_payload = PromisePayload::text("worker-failed");
        self.env
            .store
            .settle_task(self.env.sign_worker_a(SettleTaskRequest {
                promise_id: fail_id,
                fence: fence_fail,
                version: "1.0.0".to_owned(),
                status: TaskStatus::Failed,
                result: Some(fail_payload),
                retryable: false,
            }))
            .await
            .expect("worker_a fails task");
        let fail_err = wait_fail
            .await
            .expect_err("into_future() on failed handle must return Err");
        self.errors.insert("wait_fail".to_owned(), fail_err);
    }

    fn then_task_handle_wait_woke_on_fulfilled(&self) {
        let resolved = self.promises.get("wait_ok").expect("wait_ok");
        assert_eq!(resolved.status, PromiseStatus::Resolved);
        assert_eq!(resolved.result, Some(PromisePayload::text("worker-done")));
    }

    fn and_task_handle_wait_woke_on_cancelled(&self) {
        let cancel_err = self.errors.get("wait_cancel").expect("wait_cancel");
        match cancel_err.current_context() {
            ClientError::Cancelled(settled) => {
                assert_eq!(settled.status, PromiseStatus::RejectedCancelled);
                assert_eq!(
                    settled.result,
                    Some(PromisePayload::text("cancelled-while-waiting"))
                );
            }
            other => panic!("expected ClientError::Cancelled, got {other:?}"),
        }
    }

    fn and_task_handle_into_future_woke_on_failed(&self) {
        let fail_err = self.errors.get("wait_fail").expect("wait_fail");
        match fail_err.current_context() {
            ClientError::Failed(settled) => {
                assert_eq!(settled.status, PromiseStatus::RejectedFailed);
                assert_eq!(settled.result, Some(PromisePayload::text("worker-failed")));
            }
            other => panic!("expected ClientError::Failed, got {other:?}"),
        }
    }

    fn then_handle_cancel_and_refresh_both_report_cancelled(&self) {
        let cancel_payload = PromisePayload::text("abort-export");
        let cancelled = self.promises.get("cancelled").expect("cancelled");
        let refreshed = self.promises.get("refreshed").expect("refreshed");
        assert_eq!(cancelled.status, PromiseStatus::RejectedCancelled);
        assert_eq!(cancelled.result, Some(cancel_payload.clone()));
        assert_eq!(refreshed.status, PromiseStatus::RejectedCancelled);
        assert_eq!(refreshed.result, Some(cancel_payload));
    }

    async fn when_submitting_zero_and_overflow_deadlines(&mut self) {
        let cfg_err = ClientConfig::new(0).expect_err("ClientConfig::new(0) must fail");
        self.errors.insert("cfg_zero".to_owned(), cfg_err);

        let root_zero_exec = self.env.root_alias("zero_exec");
        let (zero_action, zero_runs) =
            CountingAction::succeeding("op", "1.0.0", PromisePayload::empty());
        let err = self
            .env
            .client
            .create(zero_action, PromisePayload::empty())
            .with_root_id(&root_zero_exec)
            .with_deadline_ms(0)
            .execute()
            .await
            .expect_err("execute with deadline_ms(0) must fail");
        self.errors.insert("zero_exec".to_owned(), err);
        self.run_counts.insert("zero_exec".to_owned(), zero_runs);
        self.strings.insert("zero_exec".to_owned(), root_zero_exec);

        let root_zero_sched = self.env.root_alias("zero_sched");
        let err = self
            .env
            .client
            .create_remote("op", "1.0.0", PromisePayload::empty())
            .with_root_id(&root_zero_sched)
            .with_deadline_ms(0)
            .schedule()
            .await
            .expect_err("schedule with deadline_ms(0) must fail");
        self.errors.insert("zero_sched".to_owned(), err);
        self.strings
            .insert("zero_sched".to_owned(), root_zero_sched);

        let root_ovf_exec = self.env.root_alias("ovf_exec");
        let (overflow_action, overflow_runs) =
            CountingAction::succeeding("op", "1.0.0", PromisePayload::empty());
        let err = self
            .env
            .client
            .create(overflow_action, PromisePayload::empty())
            .with_root_id(&root_ovf_exec)
            .with_deadline_ms(u64::MAX)
            .execute()
            .await
            .expect_err("execute with deadline_ms(u64::MAX) must fail");
        self.errors.insert("ovf_exec".to_owned(), err);
        self.run_counts.insert("ovf_exec".to_owned(), overflow_runs);
        self.strings.insert("ovf_exec".to_owned(), root_ovf_exec);

        let root_ovf_sched = self.env.root_alias("ovf_sched");
        let err = self
            .env
            .client
            .create_remote("op", "1.0.0", PromisePayload::empty())
            .with_root_id(&root_ovf_sched)
            .with_deadline_ms(u64::MAX)
            .schedule()
            .await
            .expect_err("schedule with deadline_ms(u64::MAX) must fail");
        self.errors.insert("ovf_sched".to_owned(), err);
        self.strings.insert("ovf_sched".to_owned(), root_ovf_sched);
    }

    async fn then_zero_and_overflow_deadlines_fail_with_invalid_config_and_no_writes(&self) {
        assert_invalid_config(
            self.errors.get("cfg_zero").expect("cfg_zero"),
            "ClientConfig::new(0)",
        );
        assert_invalid_config(
            self.errors.get("zero_exec").expect("zero_exec"),
            "execute with_deadline_ms(0)",
        );
        assert_eq!(
            self.run_counts
                .get("zero_exec")
                .expect("zero_exec runs")
                .load(Ordering::SeqCst),
            0
        );
        self.env
            .assert_nothing_stored(self.strings.get("zero_exec").expect("zero_exec root"))
            .await;

        assert_invalid_config(
            self.errors.get("zero_sched").expect("zero_sched"),
            "schedule with_deadline_ms(0)",
        );
        self.env
            .assert_nothing_stored(self.strings.get("zero_sched").expect("zero_sched root"))
            .await;

        assert_invalid_config(
            self.errors.get("ovf_exec").expect("ovf_exec"),
            "execute with_deadline_ms(u64::MAX)",
        );
        assert_eq!(
            self.run_counts
                .get("ovf_exec")
                .expect("ovf_exec runs")
                .load(Ordering::SeqCst),
            0
        );
        self.env
            .assert_nothing_stored(self.strings.get("ovf_exec").expect("ovf_exec root"))
            .await;

        assert_invalid_config(
            self.errors.get("ovf_sched").expect("ovf_sched"),
            "schedule with_deadline_ms(u64::MAX)",
        );
        self.env
            .assert_nothing_stored(self.strings.get("ovf_sched").expect("ovf_sched root"))
            .await;
    }

    async fn when_submitting_invalid_root_id_for_execute_and_schedule(&mut self) {
        let (action, runs) = CountingAction::succeeding("op", "1.0.0", PromisePayload::empty());
        let exec_err = self
            .env
            .client
            .create(action, PromisePayload::empty())
            .with_root_id("bad.root")
            .execute()
            .await
            .expect_err("execute with bad.root must fail");
        self.errors.insert("bad_root_exec".to_owned(), exec_err);
        self.run_counts.insert("bad_root_exec".to_owned(), runs);

        let sched_err = self
            .env
            .client
            .create_remote("op", "1.0.0", PromisePayload::empty())
            .with_root_id("bad.root")
            .schedule()
            .await
            .expect_err("schedule with bad.root must fail");
        self.errors.insert("bad_root_sched".to_owned(), sched_err);
    }

    async fn then_invalid_root_id_fails_for_execute_and_schedule_without_store_writes(&self) {
        let exec_err = self.errors.get("bad_root_exec").expect("bad_root_exec");
        assert!(
            matches!(
                exec_err.current_context(),
                ClientError::Store(PromiseStoreError::InvalidSegment)
            ),
            "expected InvalidSegment, got {:?}",
            exec_err.current_context()
        );
        assert_eq!(
            self.run_counts
                .get("bad_root_exec")
                .expect("bad_root_exec runs")
                .load(Ordering::SeqCst),
            0
        );
        self.env.assert_nothing_stored("bad.root").await;

        let sched_err = self.errors.get("bad_root_sched").expect("bad_root_sched");
        assert!(
            matches!(
                sched_err.current_context(),
                ClientError::Store(PromiseStoreError::InvalidSegment)
            ),
            "expected InvalidSegment, got {:?}",
            sched_err.current_context()
        );
        self.env.assert_nothing_stored("bad.root").await;
    }

    async fn then_stored_promise_contains_attached_metadata_and_validated_document(&self) {
        let handle = self.handles.get("meta_doc").expect("meta_doc");
        let bytes = br#"{"invoice":99}"#;
        let expected_hash = Blake3Hasher::hash_bytes(bytes);
        let stored = self
            .env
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

    async fn then_client_lookups_by_lowercase_name_and_id_match_initial_promise(&self) {
        let handle = self.handles.get("lookup").expect("lookup");
        let by_name = self
            .env
            .client
            .get_by_name("order-99")
            .await
            .expect("client get_by_name must succeed")
            .expect("promise must be found by lowercase name");
        let by_id = self
            .env
            .client
            .get_by_id(handle.id())
            .await
            .expect("client get_by_id must succeed")
            .expect("promise must be found by id");

        assert_eq!(by_name, *handle.initial_promise());
        assert_eq!(by_id, *handle.initial_promise());
    }
}

/// Async fixture owning one durable task client driver instance.
struct ClientFixture {
    driver: ClientTestDriver,
}

impl AsyncFixture for ClientFixture {
    type ProtocolDriver = ClientTestDriver;

    fn setup() -> impl Future<Output = Self> {
        core::future::ready(Self {
            driver: ClientTestDriver::default(),
        })
    }

    fn protocol_driver(&mut self) -> &mut ClientTestDriver {
        &mut self.driver
    }

    fn shutdown(self) -> impl Future<Output = ()> {
        core::future::ready(())
    }
}

/// Executable specification for Story 3 Feature 01: Durable task client and execution modes.
struct PromiseClientSpec<'a> {
    dsl: PromiseClientDsl<'a>,
}

impl<'a> Deref for PromiseClientSpec<'a> {
    type Target = PromiseClientDsl<'a>;

    fn deref(&self) -> &Self::Target {
        &self.dsl
    }
}

impl DerefMut for PromiseClientSpec<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.dsl
    }
}

#[specification(tests = client_cases, async_fixture)]
impl<'a> PromiseClientSpec<'a> {
    pub(crate) fn new(fixture: &'a mut ClientFixture) -> Self {
        Self {
            dsl: PromiseClientDsl::new(fixture.protocol_driver()),
        }
    }

    // -------------------------------------------------------------------------
    // Rule 1: Local execution via create(action, payload).execute() runs once,
    // settles durably, and returns typed ErrorTrace outcomes (Scenarios 1..=10)
    // -------------------------------------------------------------------------

    #[scenario]
    #[valtron::test]
    pub async fn executing_a_local_action_with_auto_derived_versioned_root_id_runs_once_and_returns_ok_resolved(
        &mut self,
    ) {
        self.given_a_durable_task_client();
        self.when_executing_local_action_with_auto_derived_root_id()
            .await;
        self.then_auto_derived_local_action_ran_once_and_resolved();
    }

    #[scenario]
    #[valtron::test]
    pub async fn auto_derived_root_ids_for_v1_and_v2_of_the_same_action_and_payload_do_not_collide(
        &mut self,
    ) {
        self.given_a_durable_task_client();
        self.when_executing_v1_and_v2_of_same_action_and_payload()
            .await;
        self.then_v1_and_v2_derived_distinct_names_and_both_ran_once();
    }

    #[scenario]
    #[valtron::test]
    pub async fn explicit_root_id_is_strictly_unique_across_versions_and_rejects_version_mismatch(
        &mut self,
    ) {
        self.given_an_executed_explicit_root_v1_promise("order-42")
            .await;
        self.when_executing_v2_with_same_explicit_root("order-42")
            .await;
        self.then_v2_failed_with_parameter_conflict_without_running();
    }

    #[scenario]
    #[valtron::test]
    pub async fn executing_a_local_action_that_returns_err_settles_rejected_failed_and_returns_err_client_error_failed(
        &mut self,
    ) {
        self.given_a_durable_task_client();
        self.when_executing_failing_local_action().await;
        self.then_failing_local_action_settled_rejected_failed();
    }

    #[scenario]
    #[valtron::test]
    pub async fn executing_with_explicit_with_root_id_or_with_intent_key_uses_the_callers_root_name_and_last_call_wins(
        &mut self,
    ) {
        self.given_a_durable_task_client();
        self.when_executing_with_root_id_intent_key_and_metadata_overrides()
            .await;
        self.then_builder_last_call_wins_for_root_intent_and_metadata();
    }

    #[scenario]
    #[valtron::test]
    pub async fn replaying_execute_on_an_already_settled_promise_skips_action_run_and_returns_ok_or_typed_err(
        &mut self,
    ) {
        self.given_a_durable_task_client();
        self.when_executing_and_replaying_settled_ok_and_failed_actions()
            .await;
        self.then_replays_skipped_action_run_and_returned_original_outcomes();
    }

    #[scenario]
    #[valtron::test]
    pub async fn replaying_execute_while_an_existing_taskless_promise_is_still_pending_awaits_wait_settled_without_re_running(
        &mut self,
    ) {
        self.given_a_pre_created_pending_taskless_promise("pending_replay")
            .await;
        self.when_replaying_execute_while_pending_and_settling_externally("pending_replay")
            .await;
        self.then_replayed_execute_woke_with_settled_result_without_running("pending_replay");
    }

    #[scenario]
    #[valtron::test]
    pub async fn cancelling_an_in_flight_local_execute_drops_action_run_immediately_and_returns_err_client_error_cancelled(
        &mut self,
    ) {
        self.given_a_durable_task_client();
        self.when_cancelling_an_in_flight_pending_local_action()
            .await;
        self.then_in_flight_action_was_dropped_and_returned_cancelled();
    }

    #[scenario]
    #[valtron::test]
    pub async fn timing_out_an_in_flight_local_execute_returns_err_client_error_timed_out(
        &mut self,
    ) {
        self.given_a_durable_task_client();
        self.when_executing_slow_local_action_that_exceeds_deadline()
            .await;
        self.then_slow_action_returned_timed_out();
    }

    #[scenario]
    #[valtron::test]
    pub async fn executing_with_a_past_deadline_creates_a_resolved_promise_without_invoking_action_run(
        &mut self,
    ) {
        self.given_client_clock_advanced_by(10_000);
        self.when_executing_local_action_with_past_deadline().await;
        self.then_past_deadline_execute_resolved_without_running();
    }

    // -------------------------------------------------------------------------
    // Rule 2: Remote scheduling via create(...).schedule() and
    // create_remote(...).schedule() returns TaskHandle (Scenarios 11..=15)
    // -------------------------------------------------------------------------

    #[scenario]
    #[valtron::test]
    pub async fn scheduling_via_create_action_payload_schedule_creates_a_task_backed_promise_without_running_locally(
        &mut self,
    ) {
        self.given_a_durable_task_client();
        self.when_scheduling_local_action_remotely().await;
        self.then_scheduled_handle_is_created_pending_without_local_run();
    }

    #[scenario]
    #[valtron::test]
    pub async fn scheduling_via_create_remote_name_version_payload_schedule_works_without_a_local_action_implementation(
        &mut self,
    ) {
        self.given_a_durable_task_client();
        self.when_scheduling_via_create_remote().await;
        self.then_remote_only_handle_is_created_with_expected_metadata();
    }

    #[scenario]
    #[valtron::test]
    pub async fn replaying_schedule_with_matching_parameters_returns_task_handle_marked_existing(
        &mut self,
    ) {
        self.given_a_scheduled_remote_handle("first", "charge_card", "job-1")
            .await;
        self.when_replaying_matching_schedule("charge_card", "job-1")
            .await;
        self.then_replayed_schedule_handle_is_marked_existing_with_same_ids("first");
    }

    #[scenario]
    #[valtron::test]
    pub async fn task_handle_wait_wakes_on_settlement_and_returns_ok_on_resolved_or_typed_err_on_failed_cancelled(
        &mut self,
    ) {
        self.given_a_durable_task_client();
        self.when_waiting_for_fulfilled_task_handle().await;
        self.and_waiting_for_cancelled_task_handle().await;
        self.and_waiting_for_failed_task_handle().await;
        self.then_task_handle_wait_woke_on_fulfilled();
        self.and_task_handle_wait_woke_on_cancelled();
        self.and_task_handle_into_future_woke_on_failed();
    }

    #[scenario]
    #[valtron::test]
    pub async fn task_handle_cancel_and_refresh_sign_and_forward_through_transport(&mut self) {
        self.given_a_durable_task_client();
        self.when_cancelling_and_refreshing_scheduled_handle().await;
        self.then_handle_cancel_and_refresh_both_report_cancelled();
    }

    // -------------------------------------------------------------------------
    // Rule 3: Client validates inputs, deadline bounds, and lookups cleanly
    // (Scenarios 16..=19)
    // -------------------------------------------------------------------------

    #[scenario]
    #[valtron::test]
    pub async fn zero_relative_deadline_or_timestamp_overflow_fails_with_client_error_invalid_config(
        &mut self,
    ) {
        self.given_client_clock_advanced_by(1_000);
        self.when_submitting_zero_and_overflow_deadlines().await;
        self.then_zero_and_overflow_deadlines_fail_with_invalid_config_and_no_writes()
            .await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn invalid_root_id_fails_before_touching_the_store(&mut self) {
        self.given_a_durable_task_client();
        self.when_submitting_invalid_root_id_for_execute_and_schedule()
            .await;
        self.then_invalid_root_id_fails_for_execute_and_schedule_without_store_writes()
            .await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn client_attaches_initial_metadata_and_promise_document_through_builder_methods(
        &mut self,
    ) {
        self.given_a_durable_task_client();
        self.when_scheduling_with_metadata_and_inline_document()
            .await;
        self.then_stored_promise_contains_attached_metadata_and_validated_document()
            .await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn client_get_by_name_and_get_by_id_look_up_existing_promises_cleanly(&mut self) {
        self.given_a_durable_task_client();
        self.when_scheduling_mixed_case_order_for_lookup().await;
        self.then_client_lookups_by_lowercase_name_and_id_match_initial_promise()
            .await;
    }
}

client_cases!(memory, ClientFixture);
