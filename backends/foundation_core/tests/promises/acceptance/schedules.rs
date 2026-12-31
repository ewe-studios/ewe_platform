//! Executable specification for Story 8 Feature 01: Delayed promises and recurring cron schedules.
//!
//! Structure:
//! - [`PromiseScheduleProtocol`] defines the typed domain boundary with no business assertions.
//! - [`MemoryScheduleDriver`] adapts [`MemoryPromiseStore`] and [`DurableTaskClient`] via [`PromiseFixture`].
//! - [`PromiseScheduleDsl`] owns aliases, role defaults, step ordering, and all assertions.
//! - [`PromiseScheduleSpec`] runs all 10 feature scenarios matching `01-delayed-promises-and-schedules.md`.

use super::valtron;
use crate::infra::fixtures::promise_fixture::PromiseFixture;
use crate::infra::helpers::promise_signer::TestActorSigner;
use core::future::Future;
use core::ops::{Deref, DerefMut};
use core::pin::Pin;
use ewe_specs::{scenario, specification, AliasGenerator, AsyncFixture, CachedAlias};
use foundation_compact::crypto::ActorSigner;
use foundation_compact::rng::SysRng;
use foundation_core::durable::promises::shared::{
    AuditEventPage, AuditEventQuery, AuditEventType, CanonicalSigningPayload, ClientConfig,
    CreateOutcome, CreateScheduleOutcome, CreateScheduleRequest, CreateTaskRequest,
    DeleteScheduleRequest, DurableTaskClient, LocalStoreTransport, LockTaskRequest,
    MemoryPromiseStore, MisfirePolicy, OverlapPolicy, PauseScheduleRequest, Promise, PromiseConfig,
    PromiseDocument, PromisePayload, PromiseStatus, PromiseStore, PromiseStoreError,
    ResumeScheduleRequest, Schedule, ScheduleId, ScheduleListQuery, SchedulePage, ScheduleStatus,
    SignedRequest, TickSchedulesReport,
};
use serde_json::json;
use std::collections::BTreeMap;
use std::sync::Arc;

static ALIAS_GENERATOR: AliasGenerator<SysRng> = AliasGenerator::with_rng(SysRng);

const ONE_SECOND_MS: u64 = 1_000;
const ONE_MINUTE_MS: u64 = 60_000;
const ONE_DAY_MS: u64 = 86_400_000;
const DEFAULT_LEASE_MS: i64 = 10_000;
const DEFAULT_ACTION: &str = "sched_action";
const DEFAULT_VERSION: &str = "1.0.0";

type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;
type ClientRoundtripResult = Result<(Promise, Promise, Schedule, Schedule, Schedule), String>;

/// Named actor roles available in delayed promise and schedule scenarios.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ActorRole {
    Requester,
    OtherRequester,
    WorkerA,
}

/// Protocol boundary for delayed promise and recurring schedule operations.
trait PromiseScheduleProtocol: Send + Sync {
    fn now_ms(&self) -> u64;
    fn advance_ms(&self, delta_ms: u64);
    fn configure(&mut self, config: PromiseConfig);

    fn create_task(
        &self,
        actor: ActorRole,
        req: CreateTaskRequest,
    ) -> BoxFuture<'_, Result<CreateOutcome, PromiseStoreError>>;

    fn get_by_name<'a>(
        &'a self,
        unique_name: &'a str,
    ) -> BoxFuture<'a, Result<Option<Promise>, PromiseStoreError>>;

    fn poll_pending_task(
        &self,
        capabilities: &[(String, String)],
    ) -> BoxFuture<'_, Result<Option<Promise>, PromiseStoreError>>;

    fn lock_task(
        &self,
        actor: ActorRole,
        req: LockTaskRequest,
    ) -> BoxFuture<'_, Result<Promise, PromiseStoreError>>;

    fn list_audit_events(
        &self,
        query: AuditEventQuery,
    ) -> BoxFuture<'_, Result<AuditEventPage, PromiseStoreError>>;

    fn create_schedule(
        &self,
        actor: ActorRole,
        req: CreateScheduleRequest,
    ) -> BoxFuture<'_, Result<CreateScheduleOutcome, PromiseStoreError>>;

    fn get_schedule_by_id(
        &self,
        id: ScheduleId,
    ) -> BoxFuture<'_, Result<Option<Schedule>, PromiseStoreError>>;

    fn get_schedule_by_name<'a>(
        &'a self,
        unique_name: &'a str,
    ) -> BoxFuture<'a, Result<Option<Schedule>, PromiseStoreError>>;

    fn pause_schedule(
        &self,
        actor: ActorRole,
        req: PauseScheduleRequest,
    ) -> BoxFuture<'_, Result<Schedule, PromiseStoreError>>;

    fn resume_schedule(
        &self,
        actor: ActorRole,
        req: ResumeScheduleRequest,
    ) -> BoxFuture<'_, Result<Schedule, PromiseStoreError>>;

    fn delete_schedule(
        &self,
        actor: ActorRole,
        req: DeleteScheduleRequest,
    ) -> BoxFuture<'_, Result<Schedule, PromiseStoreError>>;

    fn list_schedules(
        &self,
        query: ScheduleListQuery,
    ) -> BoxFuture<'_, Result<SchedulePage, PromiseStoreError>>;

    fn tick_schedules(&self) -> BoxFuture<'_, Result<TickSchedulesReport, PromiseStoreError>>;

    fn client_roundtrip_delayed_and_schedule(
        &self,
        delayed_root: String,
        abs_root: String,
        schedule_name: String,
        delay_ms: u64,
        abs_start_at: u64,
    ) -> BoxFuture<'_, ClientRoundtripResult>;
}

/// In-memory driver backed by [`PromiseFixture`].
struct MemoryScheduleDriver {
    fixture: PromiseFixture,
}

impl Default for MemoryScheduleDriver {
    fn default() -> Self {
        Self::new()
    }
}

impl MemoryScheduleDriver {
    fn new() -> Self {
        Self {
            fixture: PromiseFixture::new(),
        }
    }

    fn signer(&self, role: ActorRole) -> &TestActorSigner {
        match role {
            ActorRole::Requester => &self.fixture.requester,
            ActorRole::OtherRequester => &self.fixture.unrelated_caller,
            ActorRole::WorkerA => &self.fixture.worker_a,
        }
    }

    fn sign<P: CanonicalSigningPayload>(&self, role: ActorRole, payload: P) -> SignedRequest<P> {
        SignedRequest::sign(self.signer(role), payload).expect("test signing succeeds")
    }
}

impl PromiseScheduleProtocol for MemoryScheduleDriver {
    fn now_ms(&self) -> u64 {
        self.fixture.now_ms()
    }

    fn advance_ms(&self, delta_ms: u64) {
        self.fixture.advance_ms(delta_ms);
    }

    fn configure(&mut self, config: PromiseConfig) {
        self.fixture = PromiseFixture::with_config(config);
    }

    fn create_task(
        &self,
        actor: ActorRole,
        req: CreateTaskRequest,
    ) -> BoxFuture<'_, Result<CreateOutcome, PromiseStoreError>> {
        let signed = self.sign(actor, req);
        Box::pin(async move { self.fixture.store.create_task(signed).await })
    }

    fn get_by_name<'a>(
        &'a self,
        unique_name: &'a str,
    ) -> BoxFuture<'a, Result<Option<Promise>, PromiseStoreError>> {
        Box::pin(async move { self.fixture.store.get_by_name(unique_name).await })
    }

    fn poll_pending_task(
        &self,
        capabilities: &[(String, String)],
    ) -> BoxFuture<'_, Result<Option<Promise>, PromiseStoreError>> {
        let caps = capabilities.to_vec();
        Box::pin(async move { self.fixture.store.poll_pending_task(&caps).await })
    }

    fn lock_task(
        &self,
        actor: ActorRole,
        req: LockTaskRequest,
    ) -> BoxFuture<'_, Result<Promise, PromiseStoreError>> {
        let signed = self.sign(actor, req);
        Box::pin(async move { self.fixture.store.lock_task(signed).await })
    }

    fn list_audit_events(
        &self,
        query: AuditEventQuery,
    ) -> BoxFuture<'_, Result<AuditEventPage, PromiseStoreError>> {
        Box::pin(async move { self.fixture.store.list_audit_events(query).await })
    }

    fn create_schedule(
        &self,
        actor: ActorRole,
        req: CreateScheduleRequest,
    ) -> BoxFuture<'_, Result<CreateScheduleOutcome, PromiseStoreError>> {
        let signed = self.sign(actor, req);
        Box::pin(async move { self.fixture.store.create_schedule(signed).await })
    }

    fn get_schedule_by_id(
        &self,
        id: ScheduleId,
    ) -> BoxFuture<'_, Result<Option<Schedule>, PromiseStoreError>> {
        Box::pin(async move { self.fixture.store.get_schedule_by_id(id).await })
    }

    fn get_schedule_by_name<'a>(
        &'a self,
        unique_name: &'a str,
    ) -> BoxFuture<'a, Result<Option<Schedule>, PromiseStoreError>> {
        Box::pin(async move { self.fixture.store.get_schedule_by_name(unique_name).await })
    }

    fn pause_schedule(
        &self,
        actor: ActorRole,
        req: PauseScheduleRequest,
    ) -> BoxFuture<'_, Result<Schedule, PromiseStoreError>> {
        let signed = self.sign(actor, req);
        Box::pin(async move { self.fixture.store.pause_schedule(signed).await })
    }

    fn resume_schedule(
        &self,
        actor: ActorRole,
        req: ResumeScheduleRequest,
    ) -> BoxFuture<'_, Result<Schedule, PromiseStoreError>> {
        let signed = self.sign(actor, req);
        Box::pin(async move { self.fixture.store.resume_schedule(signed).await })
    }

    fn delete_schedule(
        &self,
        actor: ActorRole,
        req: DeleteScheduleRequest,
    ) -> BoxFuture<'_, Result<Schedule, PromiseStoreError>> {
        let signed = self.sign(actor, req);
        Box::pin(async move { self.fixture.store.delete_schedule(signed).await })
    }

    fn list_schedules(
        &self,
        query: ScheduleListQuery,
    ) -> BoxFuture<'_, Result<SchedulePage, PromiseStoreError>> {
        Box::pin(async move { self.fixture.store.list_schedules(query).await })
    }

    fn tick_schedules(&self) -> BoxFuture<'_, Result<TickSchedulesReport, PromiseStoreError>> {
        Box::pin(async move { self.fixture.store.tick_schedules().await })
    }

    fn client_roundtrip_delayed_and_schedule(
        &self,
        delayed_root: String,
        abs_root: String,
        schedule_name: String,
        delay_ms: u64,
        abs_start_at: u64,
    ) -> BoxFuture<'_, ClientRoundtripResult> {
        let store = Arc::new(MemoryPromiseStore::new(
            &self.fixture.ctx,
            self.fixture.verifier.clone(),
            PromiseConfig::default(),
        ));
        let transport = Arc::new(LocalStoreTransport::new(store));
        let signer: Arc<dyn ActorSigner> = Arc::new(self.fixture.requester.clone());
        let client = DurableTaskClient::new(
            transport,
            signer,
            self.fixture.ctx.fork(),
            ClientConfig::default(),
        );
        Box::pin(async move {
            let delayed = client
                .create_remote(
                    DEFAULT_ACTION,
                    DEFAULT_VERSION,
                    PromisePayload::json(json!({"kind": "delay"})),
                )
                .with_root_id(delayed_root)
                .with_delay_ms(delay_ms)
                .schedule()
                .await
                .map_err(|err| format!("schedule with_delay_ms failed: {err}"))?
                .initial_promise()
                .clone();

            let absolute = client
                .create_remote(
                    DEFAULT_ACTION,
                    DEFAULT_VERSION,
                    PromisePayload::json(json!({"kind": "abs"})),
                )
                .with_root_id(abs_root)
                .with_start_at(abs_start_at)
                .schedule()
                .await
                .map_err(|err| format!("schedule with_start_at failed: {err}"))?
                .initial_promise()
                .clone();

            let created = client
                .create_schedule(CreateScheduleRequest {
                    unique_name: schedule_name.clone(),
                    cron: String::from("* * * * *"),
                    timezone: String::from("UTC"),
                    action_name: String::from(DEFAULT_ACTION),
                    version: String::from(DEFAULT_VERSION),
                    data: PromisePayload::json(json!({"via": "client"})),
                    metadata: BTreeMap::new(),
                    promise_timeout_ms: ONE_MINUTE_MS,
                    overlap_policy: OverlapPolicy::Skip,
                    misfire_policy: MisfirePolicy::FireOnce,
                    retry_policy: None,
                    quarantine_policy: None,
                    ancestry_group_id: None,
                    calendar: None,
                    holiday_policy: foundation_core::durable::promises::shared::HolidayPolicy::Skip,
                })
                .await
                .map_err(|err| format!("create_schedule failed: {err}"))?
                .into_schedule();

            let paused = client
                .pause_schedule(created.id)
                .await
                .map_err(|err| format!("pause_schedule failed: {err}"))?;

            let resumed = client
                .resume_schedule(created.id)
                .await
                .map_err(|err| format!("resume_schedule failed: {err}"))?;

            Ok((delayed, absolute, created, paused, resumed))
        })
    }
}

/// Converts a UTC `(year, month, day, hour, minute, second)` tuple to unix milliseconds.
fn utc_ms(year: i64, month: i64, day: i64, hour: i64, min: i64, sec: i64) -> u64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let m = month;
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    let total_secs = days * 86_400 + hour * 3_600 + min * 60 + sec;
    u64::try_from(total_secs * 1_000).expect("positive unix timestamp")
}

/// Reusable Domain-Specific Language (DSL) owning aliases, defaults, and assertions.
struct PromiseScheduleDsl<'a, D: PromiseScheduleProtocol> {
    driver: &'a mut D,
    aliases: CachedAlias<SysRng>,
    promises: BTreeMap<String, Promise>,
    schedules: BTreeMap<String, Schedule>,
    last_create_outcomes: Vec<Result<CreateOutcome, PromiseStoreError>>,
    last_poll_before: Option<Promise>,
    last_poll_after: Option<Promise>,
    last_lock_before: Option<Result<Promise, PromiseStoreError>>,
    last_lock_after: Option<Result<Promise, PromiseStoreError>>,
    audit_count_before_early_lock: usize,
    audit_count_after_early_lock: usize,
    tick_reports: Vec<TickSchedulesReport>,
    schedule_errors: Vec<PromiseStoreError>,
    schedule_pages: Vec<SchedulePage>,
    lookup_by_mixed_case: Option<Schedule>,
    client_roundtrip: Option<(Promise, Promise, Schedule, Schedule, Schedule)>,
}

impl<'a, D: PromiseScheduleProtocol> PromiseScheduleDsl<'a, D> {
    fn new(driver: &'a mut D) -> Self {
        Self {
            driver,
            aliases: CachedAlias::with_generator(ALIAS_GENERATOR.clone()),
            promises: BTreeMap::new(),
            schedules: BTreeMap::new(),
            last_create_outcomes: Vec::new(),
            last_poll_before: None,
            last_poll_after: None,
            last_lock_before: None,
            last_lock_after: None,
            audit_count_before_early_lock: 0,
            audit_count_after_early_lock: 0,
            tick_reports: Vec::new(),
            schedule_errors: Vec::new(),
            schedule_pages: Vec::new(),
            lookup_by_mixed_case: None,
            client_roundtrip: None,
        }
    }

    fn resolve(&self, alias: &str) -> String {
        self.aliases
            .identity(alias)
            .name()
            .replace(['.', ':', ' '], "_")
            .to_ascii_lowercase()
    }

    fn make_schedule_req(
        unique_name: String,
        cron: &str,
        timezone: &str,
        overlap_policy: OverlapPolicy,
        misfire_policy: MisfirePolicy,
    ) -> CreateScheduleRequest {
        CreateScheduleRequest {
            unique_name,
            cron: cron.to_owned(),
            timezone: timezone.to_owned(),
            action_name: String::from(DEFAULT_ACTION),
            version: String::from(DEFAULT_VERSION),
            data: PromisePayload::json(json!({"source": "schedule"})),
            metadata: BTreeMap::new(),
            promise_timeout_ms: 5 * ONE_MINUTE_MS,
            overlap_policy,
            misfire_policy,
            retry_policy: None,
            quarantine_policy: None,
            ancestry_group_id: None,
            calendar: None,
            holiday_policy: foundation_core::durable::promises::shared::HolidayPolicy::Skip,
        }
    }

    fn given_default_store(&mut self) {
        self.driver.configure(PromiseConfig::default());
    }

    fn given_store_with_config(&mut self, config: PromiseConfig) {
        self.driver.configure(config);
    }

    fn given_clock_at_utc(
        &mut self,
        year: i64,
        month: i64,
        day: i64,
        hour: i64,
        min: i64,
        sec: i64,
    ) {
        let target = utc_ms(year, month, day, hour, min, sec);
        let now = self.driver.now_ms();
        assert!(target >= now, "simulated clock only advances forward");
        self.driver.advance_ms(target - now);
    }

    async fn given_delayed_task(&mut self, alias: &str, start_offset_ms: u64, window_ms: u64) {
        let name = self.resolve(alias);
        let now = self.driver.now_ms();
        let start_at = now + start_offset_ms;
        let req = CreateTaskRequest {
            unique_name: name.clone(),
            root_scope: name,
            parent: None,
            parent_fence: None,
            detached: false,
            action_name: String::from(DEFAULT_ACTION),
            version: String::from(DEFAULT_VERSION),
            data: PromisePayload::json(json!({"delayed": alias})),
            metadata: BTreeMap::new(),
            start_at: Some(start_at),
            deadline: Some(start_at + window_ms),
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
            .expect("delayed task creation succeeds");
        self.promises
            .insert(alias.to_owned(), outcome.into_promise());
    }

    async fn given_active_schedule(
        &mut self,
        alias: &str,
        cron: &str,
        timezone: &str,
        overlap_policy: OverlapPolicy,
        misfire_policy: MisfirePolicy,
    ) {
        let name = self.resolve(alias);
        let req = Self::make_schedule_req(name, cron, timezone, overlap_policy, misfire_policy);
        let outcome = self
            .driver
            .create_schedule(ActorRole::Requester, req)
            .await
            .expect("schedule creation succeeds");
        assert!(outcome.is_created());
        self.schedules
            .insert(alias.to_owned(), outcome.into_schedule());
    }

    async fn given_named_schedules_for_pagination(&mut self) {
        for raw_name in ["sched-alpha", "sched-beta", "sched-gamma", "sched-delta"] {
            let req = Self::make_schedule_req(
                raw_name.to_owned(),
                "* * * * *",
                "UTC",
                OverlapPolicy::Skip,
                MisfirePolicy::FireOnce,
            );
            let outcome = self
                .driver
                .create_schedule(ActorRole::Requester, req)
                .await
                .expect("pagination schedule creation succeeds");
            self.schedules
                .insert(raw_name.to_owned(), outcome.into_schedule());
        }
    }

    async fn when_creating_delayed_tasks_around_effective_start_ceiling(&mut self) {
        let now = self.driver.now_ms();
        let start_at = now + 2 * ONE_DAY_MS;

        let ok_name = self.resolve("delayed_ok");
        let ok_res = self
            .driver
            .create_task(
                ActorRole::Requester,
                CreateTaskRequest {
                    unique_name: ok_name.clone(),
                    root_scope: ok_name,
                    parent: None,
                    parent_fence: None,
                    detached: false,
                    action_name: String::from(DEFAULT_ACTION),
                    version: String::from(DEFAULT_VERSION),
                    data: PromisePayload::empty(),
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
            .await;

        let too_long_name = self.resolve("delayed_too_long");
        let too_long_res = self
            .driver
            .create_task(
                ActorRole::Requester,
                CreateTaskRequest {
                    unique_name: too_long_name.clone(),
                    root_scope: too_long_name,
                    parent: None,
                    parent_fence: None,
                    detached: false,
                    action_name: String::from(DEFAULT_ACTION),
                    version: String::from(DEFAULT_VERSION),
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
            .await;

        let bad_window_name = self.resolve("delayed_bad_window");
        let bad_window_res = self
            .driver
            .create_task(
                ActorRole::Requester,
                CreateTaskRequest {
                    unique_name: bad_window_name.clone(),
                    root_scope: bad_window_name,
                    parent: None,
                    parent_fence: None,
                    detached: false,
                    action_name: String::from(DEFAULT_ACTION),
                    version: String::from(DEFAULT_VERSION),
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
            .await;

        self.last_create_outcomes = vec![ok_res, too_long_res, bad_window_res];
    }

    fn then_effective_start_ceiling_allows_24h_from_start_at_and_rejects_violations(&self) {
        assert_eq!(self.last_create_outcomes.len(), 3);
        let ok_outcome = self.last_create_outcomes[0]
            .as_ref()
            .expect("start_at + 24h must succeed");
        assert!(ok_outcome.is_created());
        assert!(ok_outcome.promise().start_at.is_some());
        assert_eq!(
            self.last_create_outcomes[1],
            Err(PromiseStoreError::InvalidDeadline)
        );
        assert_eq!(
            self.last_create_outcomes[2],
            Err(PromiseStoreError::InvalidDeadline)
        );
    }

    async fn when_worker_polls_and_locks_before_and_at_start_at(&mut self, alias: &str) {
        let promise = self
            .promises
            .get(alias)
            .expect("delayed task alias exists")
            .clone();
        let caps = vec![(String::from(DEFAULT_ACTION), String::from(DEFAULT_VERSION))];

        self.last_poll_before = self
            .driver
            .poll_pending_task(&caps)
            .await
            .expect("poll before start_at succeeds");
        self.audit_count_before_early_lock = self
            .driver
            .list_audit_events(AuditEventQuery::default().for_promise(promise.id))
            .await
            .expect("audit query succeeds")
            .events
            .len();
        self.last_lock_before = Some(
            self.driver
                .lock_task(
                    ActorRole::WorkerA,
                    LockTaskRequest {
                        promise_id: promise.id,
                        lease_duration_ms: DEFAULT_LEASE_MS,
                    },
                )
                .await,
        );
        self.audit_count_after_early_lock = self
            .driver
            .list_audit_events(AuditEventQuery::default().for_promise(promise.id))
            .await
            .expect("audit query succeeds")
            .events
            .len();

        let start_at = promise.start_at.expect("delayed task has start_at");
        let now = self.driver.now_ms();
        self.driver.advance_ms(start_at.saturating_sub(now));

        self.last_poll_after = self
            .driver
            .poll_pending_task(&caps)
            .await
            .expect("poll at start_at succeeds");
        self.last_lock_after = Some(
            self.driver
                .lock_task(
                    ActorRole::WorkerA,
                    LockTaskRequest {
                        promise_id: promise.id,
                        lease_duration_ms: DEFAULT_LEASE_MS,
                    },
                )
                .await,
        );
    }

    fn then_task_was_gated_with_not_ready_yet_then_became_claimable(&self, alias: &str) {
        let promise = self.promises.get(alias).expect("delayed task alias exists");
        let expected_start_at = promise.start_at.expect("start_at present");

        assert!(self.last_poll_before.is_none());
        assert_eq!(
            self.last_lock_before,
            Some(Err(PromiseStoreError::NotReadyYet {
                start_at: expected_start_at,
            }))
        );
        assert_eq!(
            self.audit_count_before_early_lock,
            self.audit_count_after_early_lock
        );
        assert_eq!(
            self.last_poll_after.as_ref().map(|p| p.id),
            Some(promise.id)
        );
        assert!(self.last_lock_after.as_ref().is_some_and(Result::is_ok));
    }

    async fn when_replaying_delayed_task_with_same_and_different_start_at(&mut self, alias: &str) {
        let original = self
            .promises
            .get(alias)
            .expect("delayed task exists")
            .clone();
        let same_start = original.start_at.expect("start_at present");

        let replay_same = self
            .driver
            .create_task(
                ActorRole::Requester,
                CreateTaskRequest {
                    unique_name: original.unique_name.clone(),
                    root_scope: original.root_scope.clone(),
                    parent: None,
                    parent_fence: None,
                    detached: false,
                    action_name: original.action_name.clone(),
                    version: original.version.clone(),
                    data: original.data.clone(),
                    metadata: original.metadata.clone(),
                    start_at: Some(same_start),
                    deadline: Some(original.deadline),
                    document: PromiseDocument::None,
                    retry_policy: None,
                    quarantine_policy: None,
                    ancestry_group_id: None,
                    awaiting_trigger: false,
                    scope: None,
                },
            )
            .await;

        let replay_diff = self
            .driver
            .create_task(
                ActorRole::Requester,
                CreateTaskRequest {
                    unique_name: original.unique_name.clone(),
                    root_scope: original.root_scope.clone(),
                    parent: None,
                    parent_fence: None,
                    detached: false,
                    action_name: original.action_name.clone(),
                    version: original.version.clone(),
                    data: original.data.clone(),
                    metadata: original.metadata.clone(),
                    start_at: Some(same_start + ONE_SECOND_MS),
                    deadline: Some(original.deadline),
                    document: PromiseDocument::None,
                    retry_policy: None,
                    quarantine_policy: None,
                    ancestry_group_id: None,
                    awaiting_trigger: false,
                    scope: None,
                },
            )
            .await;

        self.last_create_outcomes = vec![replay_same, replay_diff];
    }

    fn then_matching_start_at_returns_existing_and_mismatch_returns_parameter_conflict(&self) {
        assert_eq!(self.last_create_outcomes.len(), 2);
        assert!(self.last_create_outcomes[0]
            .as_ref()
            .is_ok_and(CreateOutcome::is_existing));
        assert_eq!(
            self.last_create_outcomes[1],
            Err(PromiseStoreError::ParameterConflict)
        );
    }

    async fn when_clock_reaches_first_slot_and_ticks_twice(&mut self, alias: &str) {
        let sched = self.schedules.get(alias).expect("schedule exists").clone();
        let next_run = sched.next_run_at.expect("active schedule has next_run_at");
        let now = self.driver.now_ms();
        self.driver.advance_ms(next_run.saturating_sub(now));

        let tick1 = self
            .driver
            .tick_schedules()
            .await
            .expect("first tick succeeds");
        let tick2 = self
            .driver
            .tick_schedules()
            .await
            .expect("second tick succeeds");
        self.tick_reports = vec![tick1, tick2];
    }

    async fn then_deterministic_task_fired_once_with_exact_next_wake(&mut self, alias: &str) {
        let sched = self.schedules.get(alias).expect("schedule exists").clone();
        let fire_ts = sched.next_run_at.expect("initial next_run_at");
        let expected_name = format!("sched-{}-{fire_ts}", sched.unique_name);

        assert_eq!(self.tick_reports[0].fired_promise_ids.len(), 1);
        assert_eq!(self.tick_reports[1].fired_promise_ids.len(), 0);

        let promise = self
            .driver
            .get_by_name(&expected_name)
            .await
            .expect("lookup succeeds")
            .expect("deterministic sched- task exists");
        assert_eq!(promise.id, self.tick_reports[0].fired_promise_ids[0]);
        assert_eq!(
            self.tick_reports[0].next_wake_at,
            Some(fire_ts + ONE_MINUTE_MS)
        );
    }

    async fn when_overlap_schedules_fire_twice_while_previous_stays_pending(&mut self) {
        // First fire slot at +1m spawns 3 tasks (one per overlap schedule).
        self.driver.advance_ms(ONE_MINUTE_MS);
        let tick1 = self
            .driver
            .tick_schedules()
            .await
            .expect("first overlap tick succeeds");

        // Second fire slot at +2m exercises Skip, Allow, and CancelPrevious.
        self.driver.advance_ms(ONE_MINUTE_MS);
        let tick2 = self
            .driver
            .tick_schedules()
            .await
            .expect("second overlap tick succeeds");

        self.tick_reports = vec![tick1, tick2];
    }

    async fn then_overlap_policies_enforced_skip_allow_and_cancel_previous(&mut self) {
        let tick1 = &self.tick_reports[0];
        let tick2 = &self.tick_reports[1];
        assert_eq!(tick1.fired_promise_ids.len(), 3);

        let skip_sched = self.schedules.get("ov_skip").expect("ov_skip").clone();
        let cancel_sched = self.schedules.get("ov_cancel").expect("ov_cancel").clone();
        let first_fire_ts = cancel_sched.next_run_at.expect("first fire_ts");

        // Skip recorded in skipped_schedule_ids; Allow + CancelPrevious spawned 2 new tasks.
        assert_eq!(tick2.skipped_schedule_ids, vec![skip_sched.id]);
        assert_eq!(tick2.fired_promise_ids.len(), 2);
        assert_eq!(tick2.cancelled_promise_ids.len(), 1);

        let first_cancel_name = format!("sched-{}-{first_fire_ts}", cancel_sched.unique_name);
        let first_cancel_promise = self
            .driver
            .get_by_name(&first_cancel_name)
            .await
            .expect("lookup succeeds")
            .expect("previous cancel promise exists");
        assert_eq!(
            first_cancel_promise.status,
            PromiseStatus::RejectedCancelled
        );

        let audit = self
            .driver
            .list_audit_events(AuditEventQuery::default().for_promise(first_cancel_promise.id))
            .await
            .expect("audit query succeeds");
        let cancel_event = audit
            .events
            .iter()
            .find(|ev| ev.event_type == AuditEventType::Cancelled)
            .expect("cancelled audit event exists");
        assert_eq!(
            cancel_event.details.get("reason"),
            Some(&json!("overlap_cancel_previous"))
        );
    }

    async fn when_clock_jumps_five_minutes_and_ticks(&mut self) {
        self.driver.advance_ms(5 * ONE_MINUTE_MS);
        let report = self
            .driver
            .tick_schedules()
            .await
            .expect("misfire tick succeeds");
        self.tick_reports = vec![report];
    }

    async fn then_misfire_policies_fired_once_skipped_and_clamped_catch_up(&mut self) {
        // FireOnce -> 1 run, SkipMissed -> 0 runs, CatchUp(10) clamped by config(3) -> 3 runs.
        assert_eq!(self.tick_reports[0].fired_promise_ids.len(), 4);

        let once_sched = self
            .driver
            .get_schedule_by_id(self.schedules["mf_once"].id)
            .await
            .expect("lookup")
            .expect("mf_once exists");
        let skip_sched = self
            .driver
            .get_schedule_by_id(self.schedules["mf_skip"].id)
            .await
            .expect("lookup")
            .expect("mf_skip exists");
        let catchup_sched = self
            .driver
            .get_schedule_by_id(self.schedules["mf_catchup"].id)
            .await
            .expect("lookup")
            .expect("mf_catchup exists");

        assert!(once_sched.last_promise_id.is_some());
        assert!(skip_sched.last_promise_id.is_none());
        assert!(catchup_sched.last_promise_id.is_some());
        assert_eq!(once_sched.next_run_at, Some(6 * ONE_MINUTE_MS));
        assert_eq!(skip_sched.next_run_at, Some(6 * ONE_MINUTE_MS));
        assert_eq!(catchup_sched.next_run_at, Some(6 * ONE_MINUTE_MS));
    }

    async fn when_non_owner_and_owner_exercise_pause_resume_and_delete(&mut self, alias: &str) {
        let sched_id = self.schedules[alias].id;
        let mut errors = Vec::new();

        errors.push(
            self.driver
                .pause_schedule(
                    ActorRole::OtherRequester,
                    PauseScheduleRequest {
                        schedule_id: sched_id,
                    },
                )
                .await
                .expect_err("non-owner pause fails"),
        );
        errors.push(
            self.driver
                .delete_schedule(
                    ActorRole::OtherRequester,
                    DeleteScheduleRequest {
                        schedule_id: sched_id,
                    },
                )
                .await
                .expect_err("non-owner delete fails"),
        );

        let paused = self
            .driver
            .pause_schedule(
                ActorRole::Requester,
                PauseScheduleRequest {
                    schedule_id: sched_id,
                },
            )
            .await
            .expect("owner pause succeeds");
        assert_eq!(paused.status, ScheduleStatus::Paused);
        assert_eq!(paused.next_run_at, None);

        self.driver.advance_ms(3 * ONE_MINUTE_MS);

        let resumed = self
            .driver
            .resume_schedule(
                ActorRole::Requester,
                ResumeScheduleRequest {
                    schedule_id: sched_id,
                },
            )
            .await
            .expect("owner resume succeeds");
        assert_eq!(resumed.status, ScheduleStatus::Active);
        assert_eq!(resumed.next_run_at, Some(4 * ONE_MINUTE_MS));

        let deleted = self
            .driver
            .delete_schedule(
                ActorRole::Requester,
                DeleteScheduleRequest {
                    schedule_id: sched_id,
                },
            )
            .await
            .expect("owner delete succeeds");
        assert_eq!(deleted.status, ScheduleStatus::Deleted);
        assert_eq!(deleted.next_run_at, None);

        errors.push(
            self.driver
                .resume_schedule(
                    ActorRole::Requester,
                    ResumeScheduleRequest {
                        schedule_id: sched_id,
                    },
                )
                .await
                .expect_err("resuming deleted schedule fails"),
        );

        self.schedule_errors = errors;
        self.schedules.insert(alias.to_owned(), deleted);
    }

    fn then_owner_authorization_and_soft_delete_rules_held(&self, alias: &str) {
        assert_eq!(
            self.schedule_errors[0],
            PromiseStoreError::UnauthorizedScheduleAction
        );
        assert_eq!(
            self.schedule_errors[1],
            PromiseStoreError::UnauthorizedScheduleAction
        );
        assert!(matches!(
            self.schedule_errors[2],
            PromiseStoreError::InvalidSchedule { .. }
        ));
        let deleted = &self.schedules[alias];
        assert_eq!(deleted.status, ScheduleStatus::Deleted);
        assert_eq!(deleted.next_run_at, None);
    }

    async fn when_paginating_schedules_and_looking_up_mixed_case_name(&mut self) {
        let zero_page = self
            .driver
            .list_schedules(ScheduleListQuery::default().with_limit(0))
            .await
            .expect("limit 0 page succeeds");
        let page1 = self
            .driver
            .list_schedules(ScheduleListQuery::default().with_limit(5))
            .await
            .expect("page 1 succeeds");
        let cursor = page1
            .next_after_name
            .clone()
            .expect("page 1 has next cursor");
        let page2 = self
            .driver
            .list_schedules(
                ScheduleListQuery::default()
                    .after_name(cursor)
                    .with_limit(5),
            )
            .await
            .expect("page 2 succeeds");

        self.lookup_by_mixed_case = self
            .driver
            .get_schedule_by_name("SCHED-BETA")
            .await
            .expect("mixed case lookup succeeds");
        self.schedule_pages = vec![zero_page, page1, page2];
    }

    fn then_pagination_and_case_insensitive_lookup_succeeded(&self) {
        assert_eq!(self.schedule_pages[0].schedules.len(), 0);
        assert_eq!(self.schedule_pages[0].next_after_name, None);

        // Config caps max_schedule_page_size at 2, so 4 schedules split into 2 + 2.
        let p1_names: Vec<&str> = self.schedule_pages[1]
            .schedules
            .iter()
            .map(|s| s.unique_name.as_str())
            .collect();
        let p2_names: Vec<&str> = self.schedule_pages[2]
            .schedules
            .iter()
            .map(|s| s.unique_name.as_str())
            .collect();
        assert_eq!(p1_names, vec!["sched-alpha", "sched-beta"]);
        assert_eq!(p2_names, vec!["sched-delta", "sched-gamma"]);
        assert_eq!(self.schedule_pages[2].next_after_name, None);

        let found = self
            .lookup_by_mixed_case
            .as_ref()
            .expect("case-insensitive schedule lookup found record");
        assert_eq!(found.unique_name, "sched-beta");
    }

    async fn when_six_field_and_iana_ny_schedules_advance_and_tick(&mut self) {
        // Advance 10 seconds to trigger the 6-field schedule ("*/10 * * * * *").
        self.driver.advance_ms(10 * ONE_SECOND_MS);
        let tick_sec = self
            .driver
            .tick_schedules()
            .await
            .expect("6-field tick succeeds");

        // Advance to 2026-03-09 06:30:00Z (02:30 EDT in America/New_York after spring-forward skip).
        let target_ny = utc_ms(2026, 3, 9, 6, 30, 0);
        let now = self.driver.now_ms();
        self.driver.advance_ms(target_ny - now);
        let tick_ny = self
            .driver
            .tick_schedules()
            .await
            .expect("IANA NY tick succeeds");

        self.tick_reports = vec![tick_sec, tick_ny];
    }

    async fn then_six_field_and_iana_ny_schedules_fired_at_exact_slots(&mut self) {
        assert_eq!(self.tick_reports[0].fired_promise_ids.len(), 1);
        let ny_sched = self
            .driver
            .get_schedule_by_id(self.schedules["ny_dst"].id)
            .await
            .expect("lookup")
            .expect("ny_dst exists");
        assert_eq!(ny_sched.last_run_at, Some(utc_ms(2026, 3, 9, 6, 30, 0)));
        assert_eq!(ny_sched.next_run_at, Some(utc_ms(2026, 3, 10, 6, 30, 0)));
    }

    async fn when_durable_task_client_exercises_delayed_builders_and_schedule_crud(&mut self) {
        let now = self.driver.now_ms();
        let delayed_root = self.resolve("client_delay");
        let abs_root = self.resolve("client_abs");
        let sched_name = self.resolve("client_sched");
        let result = self
            .driver
            .client_roundtrip_delayed_and_schedule(
                delayed_root,
                abs_root,
                sched_name,
                30_000,
                now + 45_000,
            )
            .await
            .expect("client roundtrip succeeds");
        self.client_roundtrip = Some(result);
    }

    fn then_client_delayed_builders_and_schedule_crud_roundtripped(&self) {
        let (delayed, absolute, created, paused, resumed) = self
            .client_roundtrip
            .as_ref()
            .expect("client roundtrip recorded");
        assert_eq!(delayed.start_at, Some(30_000));
        assert_eq!(absolute.start_at, Some(45_000));
        assert_eq!(created.status, ScheduleStatus::Active);
        assert_eq!(paused.status, ScheduleStatus::Paused);
        assert_eq!(paused.next_run_at, None);
        assert_eq!(resumed.status, ScheduleStatus::Active);
        assert!(resumed.next_run_at.is_some());
    }
}

struct ScheduleFixture<D: PromiseScheduleProtocol> {
    driver: D,
}

impl<D: Default + PromiseScheduleProtocol> AsyncFixture for ScheduleFixture<D> {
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

struct PromiseScheduleSpec<'a, D: PromiseScheduleProtocol> {
    dsl: PromiseScheduleDsl<'a, D>,
}

impl<'a, D: PromiseScheduleProtocol> Deref for PromiseScheduleSpec<'a, D> {
    type Target = PromiseScheduleDsl<'a, D>;

    fn deref(&self) -> &Self::Target {
        &self.dsl
    }
}

impl<D: PromiseScheduleProtocol> DerefMut for PromiseScheduleSpec<'_, D> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.dsl
    }
}

#[specification(tests = schedule_cases, async_fixture)]
impl<'a, D> PromiseScheduleSpec<'a, D>
where
    D: PromiseScheduleProtocol,
{
    pub(crate) fn new(fixture: &'a mut ScheduleFixture<D>) -> Self {
        Self {
            dsl: PromiseScheduleDsl::new(&mut fixture.driver),
        }
    }

    #[scenario]
    #[valtron::test]
    pub async fn delayed_task_computes_deadline_ceiling_from_effective_start(&mut self) {
        self.given_default_store();
        self.when_creating_delayed_tasks_around_effective_start_ceiling()
            .await;
        self.then_effective_start_ceiling_allows_24h_from_start_at_and_rejects_violations();
    }

    #[scenario]
    #[valtron::test]
    pub async fn delayed_task_is_gated_before_start_at_and_claimable_at_start_at(&mut self) {
        self.given_default_store();
        self.given_delayed_task("delayed_gate", ONE_MINUTE_MS, ONE_MINUTE_MS)
            .await;
        self.when_worker_polls_and_locks_before_and_at_start_at("delayed_gate")
            .await;
        self.then_task_was_gated_with_not_ready_yet_then_became_claimable("delayed_gate");
    }

    #[scenario]
    #[valtron::test]
    pub async fn idempotency_checks_start_at_and_rejects_mismatch(&mut self) {
        self.given_default_store();
        self.given_delayed_task("delayed_idem", ONE_MINUTE_MS, ONE_MINUTE_MS)
            .await;
        self.when_replaying_delayed_task_with_same_and_different_start_at("delayed_idem")
            .await;
        self.then_matching_start_at_returns_existing_and_mismatch_returns_parameter_conflict();
    }

    #[scenario]
    #[valtron::test]
    pub async fn create_schedule_and_tick_fires_deterministic_task_with_zero_duplicates(&mut self) {
        self.given_default_store();
        self.given_active_schedule(
            "race_sched",
            "* * * * *",
            "UTC",
            OverlapPolicy::Skip,
            MisfirePolicy::FireOnce,
        )
        .await;
        self.when_clock_reaches_first_slot_and_ticks_twice("race_sched")
            .await;
        self.then_deterministic_task_fired_once_with_exact_next_wake("race_sched")
            .await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn overlap_policies_skip_allow_and_cancel_previous(&mut self) {
        self.given_default_store();
        self.given_active_schedule(
            "ov_skip",
            "* * * * *",
            "UTC",
            OverlapPolicy::Skip,
            MisfirePolicy::FireOnce,
        )
        .await;
        self.given_active_schedule(
            "ov_allow",
            "* * * * *",
            "UTC",
            OverlapPolicy::Allow,
            MisfirePolicy::FireOnce,
        )
        .await;
        self.given_active_schedule(
            "ov_cancel",
            "* * * * *",
            "UTC",
            OverlapPolicy::CancelPrevious,
            MisfirePolicy::FireOnce,
        )
        .await;
        self.when_overlap_schedules_fire_twice_while_previous_stays_pending()
            .await;
        self.then_overlap_policies_enforced_skip_allow_and_cancel_previous()
            .await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn misfire_policies_fire_once_skip_missed_and_clamped_catch_up(&mut self) {
        self.given_store_with_config(PromiseConfig::default().with_max_schedule_catch_up_runs(3));
        self.given_active_schedule(
            "mf_once",
            "* * * * *",
            "UTC",
            OverlapPolicy::Allow,
            MisfirePolicy::FireOnce,
        )
        .await;
        self.given_active_schedule(
            "mf_skip",
            "* * * * *",
            "UTC",
            OverlapPolicy::Allow,
            MisfirePolicy::SkipMissed,
        )
        .await;
        self.given_active_schedule(
            "mf_catchup",
            "* * * * *",
            "UTC",
            OverlapPolicy::Allow,
            MisfirePolicy::CatchUp { max_runs: 10 },
        )
        .await;
        self.when_clock_jumps_five_minutes_and_ticks().await;
        self.then_misfire_policies_fired_once_skipped_and_clamped_catch_up()
            .await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn pause_resume_and_delete_enforce_owner_authorization(&mut self) {
        self.given_default_store();
        self.given_active_schedule(
            "auth_sched",
            "* * * * *",
            "UTC",
            OverlapPolicy::Skip,
            MisfirePolicy::FireOnce,
        )
        .await;
        self.when_non_owner_and_owner_exercise_pause_resume_and_delete("auth_sched")
            .await;
        self.then_owner_authorization_and_soft_delete_rules_held("auth_sched");
    }

    #[scenario]
    #[valtron::test]
    pub async fn list_schedules_cursor_pagination_and_case_insensitive_lookup(&mut self) {
        self.given_store_with_config(PromiseConfig::default().with_max_schedule_page_size(2));
        self.given_named_schedules_for_pagination().await;
        self.when_paginating_schedules_and_looking_up_mixed_case_name()
            .await;
        self.then_pagination_and_case_insensitive_lookup_succeeded();
    }

    #[scenario]
    #[valtron::test]
    pub async fn six_field_seconds_and_iana_new_york_dst_schedules_fire_deterministically(
        &mut self,
    ) {
        self.given_default_store();
        self.given_clock_at_utc(2026, 3, 8, 6, 0, 0);
        self.given_active_schedule(
            "sec_ten",
            "*/10 * * * * *",
            "UTC",
            OverlapPolicy::Allow,
            MisfirePolicy::FireOnce,
        )
        .await;
        self.given_active_schedule(
            "ny_dst",
            "30 2 * * *",
            "America/New_York",
            OverlapPolicy::Skip,
            MisfirePolicy::FireOnce,
        )
        .await;
        self.when_six_field_and_iana_ny_schedules_advance_and_tick()
            .await;
        self.then_six_field_and_iana_ny_schedules_fired_at_exact_slots()
            .await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn durable_task_client_exercises_delayed_builders_and_schedule_crud(&mut self) {
        self.given_default_store();
        self.when_durable_task_client_exercises_delayed_builders_and_schedule_crud()
            .await;
        self.then_client_delayed_builders_and_schedule_crud_roundtripped();
    }
}

type MemoryScheduleFixture = ScheduleFixture<MemoryScheduleDriver>;
schedule_cases!(memory, MemoryScheduleFixture);
