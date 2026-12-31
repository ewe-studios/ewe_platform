//! Acceptance scenarios for delayed tasks (`start_at`), recurring cron schedules,
//! `tick_schedules`, and `WorkerNotifier` push wakeups across `ConnectRPC` and plain HTTP/JSON.

use super::valtron;
use crate::infra::{
    ActorRole, InProcessDriver, NativeServerDriver, PlainHttpJsonDriver, PromiseTransportDriver,
};
use core::future::Future;
use core::ops::{Deref, DerefMut};
use ewe_specs::{scenario, specification, AsyncFixture};
use foundation_core::durable::promises::shared::{
    CreateScheduleRequest, CreateTaskRequest, DeleteScheduleRequest, LockTaskRequest,
    MisfirePolicy, OverlapPolicy, PauseScheduleRequest, Promise, PromiseConfig, PromiseDocument,
    PromiseId, PromisePayload, PromiseStoreError, ResumeScheduleRequest, Schedule, ScheduleId,
    ScheduleListQuery, SchedulePage, ScheduleStatus, TaskStatus, TickSchedulesReport,
};
use foundation_durables::promises::{HttpJsonResponse, PromiseServerConfig, RegisterWorkerPayload};
use std::collections::BTreeMap;

/// Domain-specific language (DSL) fixture for delayed task and schedule scenarios over `ConnectRPC`.
pub struct SchedulesDsl<D: PromiseTransportDriver> {
    driver: D,
    delayed_start_at: u64,
    delayed_promise: Option<Promise>,
    notifications_after_delayed_create: Vec<(String, PromiseId)>,
    early_lock_result: Option<Result<Promise, PromiseStoreError>>,
    delayed_tick_report: Option<TickSchedulesReport>,
    ready_lock_result: Option<Result<Promise, PromiseStoreError>>,
    notifications_after_delayed_tick: Vec<(String, PromiseId)>,
    created_schedule: Option<Schedule>,
    fetched_by_id: Option<Schedule>,
    fetched_by_name: Option<Schedule>,
    listed_page: Option<SchedulePage>,
    schedule_tick_report: Option<TickSchedulesReport>,
    notifications_after_schedule_tick: Vec<(String, PromiseId)>,
    paused_schedule: Option<Schedule>,
    resumed_schedule: Option<Schedule>,
    deleted_schedule: Option<Schedule>,
    missing_schedule_err: Option<PromiseStoreError>,
    unauthorized_pause_err: Option<PromiseStoreError>,
}

impl<D: PromiseTransportDriver> SchedulesDsl<D> {
    fn new(driver: D) -> Self {
        Self {
            driver,
            delayed_start_at: 0,
            delayed_promise: None,
            notifications_after_delayed_create: Vec::new(),
            early_lock_result: None,
            delayed_tick_report: None,
            ready_lock_result: None,
            notifications_after_delayed_tick: Vec::new(),
            created_schedule: None,
            fetched_by_id: None,
            fetched_by_name: None,
            listed_page: None,
            schedule_tick_report: None,
            notifications_after_schedule_tick: Vec::new(),
            paused_schedule: None,
            resumed_schedule: None,
            deleted_schedule: None,
            missing_schedule_err: None,
            unauthorized_pause_err: None,
        }
    }

    async fn given_server_with_registered_push_worker(&mut self) {
        self.driver.reconfigure(
            PromiseConfig::default(),
            PromiseServerConfig::default().with_worker_capability_ttl_ms(3_600_000),
        );
        let reg = self.driver.harness().sign(
            ActorRole::WorkerA,
            RegisterWorkerPayload {
                worker_id: String::from("push-worker-1"),
                capabilities: vec![
                    (String::from("delayed_job"), String::from("1.0.0")),
                    (String::from("cron_job"), String::from("1.0.0")),
                ],
                ttl_ms: Some(3_600_000),
            },
        );
        let _ = self
            .driver
            .register_worker_with_endpoint(reg, Some(String::from("test://push-worker-1")))
            .await
            .expect("register push worker");
    }

    async fn when_client_creates_delayed_task_and_attempts_early_lock(&mut self) {
        let now = self.driver.harness().now_ms();
        let start_at = now + 30_000;
        self.delayed_start_at = start_at;

        let create = self.driver.harness().sign(
            ActorRole::Requester,
            CreateTaskRequest {
                unique_name: String::from("delayed_remote_task"),
                root_scope: String::from("delayed_remote_task"),
                parent: None,
                parent_fence: None,
                detached: false,
                action_name: String::from("delayed_job"),
                version: String::from("1.0.0"),
                data: PromisePayload::text("run-later"),
                metadata: BTreeMap::new(),
                start_at: Some(start_at),
                deadline: Some(start_at + 60_000),
                document: PromiseDocument::None,
                retry_policy: None,
                quarantine_policy: None,
                ancestry_group_id: None,
                awaiting_trigger: false,
                scope: None,
            },
        );
        let outcome = self
            .driver
            .create_task(create)
            .await
            .expect("create delayed task");
        assert!(outcome.is_created());
        let promise = outcome.into_promise();
        self.notifications_after_delayed_create = self.driver.harness().notifier.snapshot();

        let lock = self.driver.harness().sign(
            ActorRole::WorkerA,
            LockTaskRequest {
                promise_id: promise.id,
                lease_duration_ms: 10_000,
            },
        );
        self.early_lock_result = Some(self.driver.lock_task(lock).await);
        self.delayed_promise = Some(promise);
    }

    fn then_delayed_task_preserves_start_at_skips_early_push_and_rejects_early_lock(&self) {
        let promise = self.delayed_promise.as_ref().expect("delayed promise");
        assert_eq!(promise.start_at, Some(self.delayed_start_at));
        assert!(
            self.notifications_after_delayed_create.is_empty(),
            "delayed task must not push WorkerNotifier before start_at"
        );
        assert_eq!(
            self.early_lock_result,
            Some(Err(PromiseStoreError::NotReadyYet {
                start_at: self.delayed_start_at,
            }))
        );
    }

    async fn when_clock_reaches_start_at_and_tick_and_lock_run(&mut self) {
        let promise_id = self.delayed_promise.as_ref().expect("delayed promise").id;
        self.driver.harness().advance_ms(30_000);
        self.delayed_tick_report = Some(
            self.driver
                .tick_schedules()
                .await
                .expect("tick delayed task"),
        );
        self.notifications_after_delayed_tick = self.driver.harness().notifier.snapshot();

        let lock = self.driver.harness().sign(
            ActorRole::WorkerA,
            LockTaskRequest {
                promise_id,
                lease_duration_ms: 10_000,
            },
        );
        self.ready_lock_result = Some(self.driver.lock_task(lock).await);
    }

    fn then_delayed_task_notifies_worker_and_locks_cleanly(&self) {
        let promise_id = self.delayed_promise.as_ref().expect("delayed promise").id;
        let report = self
            .delayed_tick_report
            .as_ref()
            .expect("delayed tick report");
        assert!(report.ready_delayed_promises.contains(&promise_id));
        assert!(
            self.notifications_after_delayed_tick
                .iter()
                .any(|(ep, id)| ep == "test://push-worker-1" && *id == promise_id),
            "tick_schedules must notify registered worker for ready delayed task"
        );
        let locked = self
            .ready_lock_result
            .as_ref()
            .expect("ready lock result")
            .as_ref()
            .expect("lock after start_at must succeed");
        assert_eq!(locked.start_at, Some(self.delayed_start_at));
        assert_eq!(
            locked.task.as_ref().map(|task| task.status),
            Some(TaskStatus::Locked)
        );
    }

    async fn when_client_exercises_schedule_crud_and_tick(&mut self) {
        let create = self.driver.harness().sign(
            ActorRole::Requester,
            CreateScheduleRequest {
                unique_name: String::from("daily_digest"),
                cron: String::from("*/1 * * * *"),
                timezone: String::from("UTC"),
                action_name: String::from("cron_job"),
                version: String::from("1.0.0"),
                data: PromisePayload::text("digest"),
                metadata: BTreeMap::new(),
                promise_timeout_ms: 60_000,
                overlap_policy: OverlapPolicy::Skip,
                misfire_policy: MisfirePolicy::FireOnce,
                retry_policy: None,
                quarantine_policy: None,
                ancestry_group_id: None,
                calendar: None,
                holiday_policy: foundation_core::durable::promises::shared::HolidayPolicy::Skip,
            },
        );
        let outcome = self
            .driver
            .create_schedule(create)
            .await
            .expect("create_schedule");
        assert!(outcome.is_created());
        let schedule = outcome.into_schedule();
        let schedule_id = schedule.id;

        self.fetched_by_id = self
            .driver
            .get_schedule_by_id(schedule_id)
            .await
            .expect("get_schedule_by_id");
        self.fetched_by_name = self
            .driver
            .get_schedule_by_name("DAILY_DIGEST")
            .await
            .expect("get_schedule_by_name");
        self.listed_page = Some(
            self.driver
                .list_schedules(ScheduleListQuery::default().with_status(ScheduleStatus::Active))
                .await
                .expect("list_schedules"),
        );

        let unauth_pause = self
            .driver
            .harness()
            .sign(ActorRole::WorkerA, PauseScheduleRequest { schedule_id });
        self.unauthorized_pause_err = self.driver.pause_schedule(unauth_pause).await.err();

        let missing_id = ScheduleId::from_unique_name("missing_schedule_name");
        let missing_pause = self.driver.harness().sign(
            ActorRole::Requester,
            PauseScheduleRequest {
                schedule_id: missing_id,
            },
        );
        self.missing_schedule_err = self.driver.pause_schedule(missing_pause).await.err();

        let now = self.driver.harness().now_ms();
        let next_run_at = schedule.next_run_at.expect("active schedule next_run_at");
        let delta = next_run_at.saturating_sub(now).saturating_add(1_000);
        self.driver.harness().advance_ms(delta);

        let report = self.driver.tick_schedules().await.expect("tick_schedules");
        self.notifications_after_schedule_tick = self.driver.harness().notifier.snapshot();
        self.schedule_tick_report = Some(report);

        let pause = self
            .driver
            .harness()
            .sign(ActorRole::Requester, PauseScheduleRequest { schedule_id });
        self.paused_schedule = Some(
            self.driver
                .pause_schedule(pause)
                .await
                .expect("pause_schedule"),
        );

        let resume = self
            .driver
            .harness()
            .sign(ActorRole::Requester, ResumeScheduleRequest { schedule_id });
        self.resumed_schedule = Some(
            self.driver
                .resume_schedule(resume)
                .await
                .expect("resume_schedule"),
        );

        let delete = self
            .driver
            .harness()
            .sign(ActorRole::Requester, DeleteScheduleRequest { schedule_id });
        self.deleted_schedule = Some(
            self.driver
                .delete_schedule(delete)
                .await
                .expect("delete_schedule"),
        );
        self.created_schedule = Some(schedule);
    }

    fn then_schedule_crud_and_tick_round_trip_and_trigger_worker_notifier(&self) {
        let created = self.created_schedule.as_ref().expect("created schedule");
        assert_eq!(self.fetched_by_id.as_ref(), Some(created));
        assert_eq!(self.fetched_by_name.as_ref(), Some(created));

        let page = self.listed_page.as_ref().expect("listed page");
        assert_eq!(page.schedules.len(), 1);
        assert_eq!(page.schedules[0].id, created.id);

        assert_eq!(
            self.unauthorized_pause_err,
            Some(PromiseStoreError::UnauthorizedScheduleAction)
        );
        let missing_id = ScheduleId::from_unique_name("missing_schedule_name");
        assert_eq!(
            self.missing_schedule_err,
            Some(PromiseStoreError::ScheduleNotFound(missing_id))
        );

        let report = self
            .schedule_tick_report
            .as_ref()
            .expect("schedule tick report");
        assert_eq!(report.fired_promise_ids.len(), 1);
        let fired_id = report.fired_promise_ids[0];
        assert!(
            self.notifications_after_schedule_tick
                .iter()
                .any(|(ep, id)| ep == "test://push-worker-1" && *id == fired_id),
            "tick_schedules must push WorkerNotifier for fired schedule task"
        );

        assert_eq!(
            self.paused_schedule.as_ref().map(|s| s.status),
            Some(ScheduleStatus::Paused)
        );
        assert_eq!(
            self.resumed_schedule.as_ref().map(|s| s.status),
            Some(ScheduleStatus::Active)
        );
        assert!(self
            .resumed_schedule
            .as_ref()
            .and_then(|s| s.next_run_at)
            .is_some());
        assert_eq!(
            self.deleted_schedule.as_ref().map(|s| s.status),
            Some(ScheduleStatus::Deleted)
        );
    }
}

/// Async fixture for in-process `ConnectRPC` schedule scenarios.
pub struct InProcessSchedulesFixture {
    dsl: SchedulesDsl<InProcessDriver>,
}

impl AsyncFixture for InProcessSchedulesFixture {
    type ProtocolDriver = SchedulesDsl<InProcessDriver>;

    fn setup() -> impl Future<Output = Self> {
        core::future::ready(Self {
            dsl: SchedulesDsl::new(InProcessDriver::default()),
        })
    }

    fn protocol_driver(&mut self) -> &mut Self::ProtocolDriver {
        &mut self.dsl
    }

    fn shutdown(self) -> impl Future<Output = ()> {
        core::future::ready(())
    }
}

/// Async fixture for live HTTP/1.1 `ConnectRPC` schedule scenarios.
pub struct Http1SchedulesFixture {
    dsl: SchedulesDsl<NativeServerDriver>,
}

impl AsyncFixture for Http1SchedulesFixture {
    type ProtocolDriver = SchedulesDsl<NativeServerDriver>;

    fn setup() -> impl Future<Output = Self> {
        core::future::ready(Self {
            dsl: SchedulesDsl::new(NativeServerDriver::http1()),
        })
    }

    fn protocol_driver(&mut self) -> &mut Self::ProtocolDriver {
        &mut self.dsl
    }

    fn shutdown(self) -> impl Future<Output = ()> {
        core::future::ready(())
    }
}

/// Executable specification for delayed tasks and recurring schedules over `ConnectRPC`.
pub struct SchedulesSpec<'a, D: PromiseTransportDriver> {
    dsl: &'a mut SchedulesDsl<D>,
}

impl<D: PromiseTransportDriver> Deref for SchedulesSpec<'_, D> {
    type Target = SchedulesDsl<D>;

    fn deref(&self) -> &Self::Target {
        self.dsl
    }
}

impl<D: PromiseTransportDriver> DerefMut for SchedulesSpec<'_, D> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.dsl
    }
}

#[specification(tests = schedules_cases, async_fixture)]
impl<'a, D: PromiseTransportDriver> SchedulesSpec<'a, D> {
    pub(crate) fn new<F>(fixture: &'a mut F) -> Self
    where
        F: AsyncFixture<ProtocolDriver = SchedulesDsl<D>>,
    {
        Self {
            dsl: fixture.protocol_driver(),
        }
    }

    #[scenario]
    #[valtron::test]
    pub async fn delayed_task_round_trips_and_returns_not_ready_yet_until_start_at(&mut self) {
        self.given_server_with_registered_push_worker().await;
        self.when_client_creates_delayed_task_and_attempts_early_lock()
            .await;
        self.then_delayed_task_preserves_start_at_skips_early_push_and_rejects_early_lock();
        self.when_clock_reaches_start_at_and_tick_and_lock_run()
            .await;
        self.then_delayed_task_notifies_worker_and_locks_cleanly();
    }

    #[scenario]
    #[valtron::test]
    pub async fn schedule_crud_and_tick_round_trip_and_notify_workers(&mut self) {
        self.given_server_with_registered_push_worker().await;
        self.when_client_exercises_schedule_crud_and_tick().await;
        self.then_schedule_crud_and_tick_round_trip_and_trigger_worker_notifier();
    }
}

schedules_cases!(in_process, InProcessSchedulesFixture);
schedules_cases!(http1, Http1SchedulesFixture);

/// DSL fixture driving plain HTTP/JSON schedule CRUD and tick scenarios.
#[derive(Default)]
pub struct HttpJsonSchedulesDsl {
    driver: PlainHttpJsonDriver,
    create_resp: Option<HttpJsonResponse>,
    list_resp: Option<HttpJsonResponse>,
    get_by_id_resp: Option<HttpJsonResponse>,
    get_by_name_resp: Option<HttpJsonResponse>,
    tick_resp: Option<HttpJsonResponse>,
    pause_resp: Option<HttpJsonResponse>,
    resume_resp: Option<HttpJsonResponse>,
    delete_resp: Option<HttpJsonResponse>,
    fired_promise_id: Option<PromiseId>,
    delayed_promise_id: Option<PromiseId>,
    notifications: Vec<(String, PromiseId)>,
}

/// Async fixture wrapper for plain HTTP/JSON schedule scenarios.
pub struct PlainHttpJsonSchedulesFixture {
    dsl: HttpJsonSchedulesDsl,
}

impl AsyncFixture for PlainHttpJsonSchedulesFixture {
    type ProtocolDriver = HttpJsonSchedulesDsl;

    fn setup() -> impl Future<Output = Self> {
        core::future::ready(Self {
            dsl: HttpJsonSchedulesDsl::default(),
        })
    }

    fn protocol_driver(&mut self) -> &mut Self::ProtocolDriver {
        &mut self.dsl
    }

    fn shutdown(self) -> impl Future<Output = ()> {
        core::future::ready(())
    }
}

/// Executable specification for plain HTTP/JSON schedule routes.
pub struct HttpJsonSchedulesSpec<'a> {
    dsl: &'a mut HttpJsonSchedulesDsl,
}

impl Deref for HttpJsonSchedulesSpec<'_> {
    type Target = HttpJsonSchedulesDsl;

    fn deref(&self) -> &Self::Target {
        self.dsl
    }
}

impl DerefMut for HttpJsonSchedulesSpec<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.dsl
    }
}

impl HttpJsonSchedulesDsl {
    async fn given_plain_http_json_router_with_push_worker(&mut self) {
        self.driver.reconfigure(
            PromiseConfig::default(),
            PromiseServerConfig::default().with_worker_capability_ttl_ms(3_600_000),
        );
        let reg = self.driver.harness().sign(
            ActorRole::WorkerA,
            RegisterWorkerPayload {
                worker_id: String::from("http-push-worker"),
                capabilities: vec![
                    (String::from("http_cron"), String::from("1.0.0")),
                    (String::from("http_delayed"), String::from("1.0.0")),
                ],
                ttl_ms: Some(3_600_000),
            },
        );
        let _ = self
            .driver
            .harness()
            .server
            .register_worker_with_endpoint(reg, Some(String::from("test://http-push-worker")))
            .await
            .expect("register http push worker");
    }

    #[allow(clippy::too_many_lines)]
    async fn when_client_exercises_rest_json_schedule_crud_and_tick(&mut self) {
        let now = self.driver.harness().now_ms();
        let delayed_start_at = now + 10_000;
        let create_delayed = self.driver.harness().sign(
            ActorRole::Requester,
            CreateTaskRequest {
                unique_name: String::from("http_delayed_task"),
                root_scope: String::from("http_delayed_task"),
                parent: None,
                parent_fence: None,
                detached: false,
                action_name: String::from("http_delayed"),
                version: String::from("1.0.0"),
                data: PromisePayload::text("delayed"),
                metadata: BTreeMap::new(),
                start_at: Some(delayed_start_at),
                deadline: Some(delayed_start_at + 60_000),
                document: PromiseDocument::None,
                retry_policy: None,
                quarantine_policy: None,
                ancestry_group_id: None,
                awaiting_trigger: false,
                scope: None,
            },
        );
        let delayed_body =
            serde_json::to_vec(&create_delayed).expect("serialize create delayed task");
        let delayed_resp = self
            .driver
            .request("POST", "/v1/tasks", None, &delayed_body)
            .await;
        assert_eq!(delayed_resp.status, 200);
        let delayed_json: serde_json::Value =
            serde_json::from_slice(&delayed_resp.body).expect("parse delayed task JSON");
        let delayed_id_str = delayed_json["promise"]["id"]
            .as_str()
            .expect("delayed promise id");
        self.delayed_promise_id = Some(
            delayed_id_str
                .parse::<foundation_compact::uuid::UuidV8>()
                .map(PromiseId::from_uuid)
                .expect("parse delayed promise id"),
        );

        let create_schedule = self.driver.harness().sign(
            ActorRole::Requester,
            CreateScheduleRequest {
                unique_name: String::from("http_schedule"),
                cron: String::from("*/1 * * * *"),
                timezone: String::from("UTC"),
                action_name: String::from("http_cron"),
                version: String::from("1.0.0"),
                data: PromisePayload::text("cron"),
                metadata: BTreeMap::new(),
                promise_timeout_ms: 60_000,
                overlap_policy: OverlapPolicy::Skip,
                misfire_policy: MisfirePolicy::FireOnce,
                retry_policy: None,
                quarantine_policy: None,
                ancestry_group_id: None,
                calendar: None,
                holiday_policy: foundation_core::durable::promises::shared::HolidayPolicy::Skip,
            },
        );
        let create_body = serde_json::to_vec(&create_schedule).expect("serialize create_schedule");
        let create_resp = self
            .driver
            .request("POST", "/v1/schedules", None, &create_body)
            .await;
        let created_json: serde_json::Value =
            serde_json::from_slice(&create_resp.body).expect("parse create_schedule JSON");
        let schedule_id_str = created_json["schedule"]["id"]
            .as_str()
            .expect("schedule id in JSON")
            .to_owned();
        let schedule_id = schedule_id_str
            .parse::<foundation_compact::uuid::UuidV8>()
            .map(ScheduleId::from_uuid)
            .expect("parse schedule id");
        let next_run_at = created_json["schedule"]["next_run_at"]
            .as_u64()
            .expect("next_run_at in JSON");
        self.create_resp = Some(create_resp);

        self.list_resp = Some(
            self.driver
                .request("GET", "/v1/schedules", Some("status=active&limit=10"), b"")
                .await,
        );
        self.get_by_id_resp = Some(
            self.driver
                .request(
                    "GET",
                    &format!("/v1/schedules/{schedule_id_str}"),
                    None,
                    b"",
                )
                .await,
        );
        self.get_by_name_resp = Some(
            self.driver
                .request("GET", "/v1/schedules/by-name/http_schedule", None, b"")
                .await,
        );

        let advance_to = next_run_at.max(delayed_start_at);
        let delta = advance_to.saturating_sub(now).saturating_add(1_000);
        self.driver.harness().advance_ms(delta);

        let tick_resp = self
            .driver
            .request("POST", "/v1/schedules/tick", None, b"")
            .await;
        let tick_json: serde_json::Value =
            serde_json::from_slice(&tick_resp.body).expect("parse tick_schedules JSON");
        if let Some(id_str) = tick_json["fired_promise_ids"][0].as_str() {
            self.fired_promise_id = Some(
                id_str
                    .parse::<foundation_compact::uuid::UuidV8>()
                    .map(PromiseId::from_uuid)
                    .expect("parse fired promise id"),
            );
        }
        self.notifications = self.driver.harness().notifier.snapshot();
        self.tick_resp = Some(tick_resp);

        let pause_req = self
            .driver
            .harness()
            .sign(ActorRole::Requester, PauseScheduleRequest { schedule_id });
        let pause_body = serde_json::to_vec(&pause_req).expect("serialize pause_schedule");
        self.pause_resp = Some(
            self.driver
                .request(
                    "POST",
                    &format!("/v1/schedules/{schedule_id_str}/pause"),
                    None,
                    &pause_body,
                )
                .await,
        );

        let resume_req = self
            .driver
            .harness()
            .sign(ActorRole::Requester, ResumeScheduleRequest { schedule_id });
        let resume_body = serde_json::to_vec(&resume_req).expect("serialize resume_schedule");
        self.resume_resp = Some(
            self.driver
                .request(
                    "POST",
                    &format!("/v1/schedules/{schedule_id_str}/resume"),
                    None,
                    &resume_body,
                )
                .await,
        );

        let delete_req = self
            .driver
            .harness()
            .sign(ActorRole::Requester, DeleteScheduleRequest { schedule_id });
        let delete_body = serde_json::to_vec(&delete_req).expect("serialize delete_schedule");
        self.delete_resp = Some(
            self.driver
                .request(
                    "POST",
                    &format!("/v1/schedules/{schedule_id_str}/delete"),
                    None,
                    &delete_body,
                )
                .await,
        );
    }

    fn then_all_rest_json_schedule_routes_succeed_and_notify_workers(&self) {
        assert_eq!(self.create_resp.as_ref().map(|r| r.status), Some(200));
        assert_eq!(self.list_resp.as_ref().map(|r| r.status), Some(200));
        assert_eq!(self.get_by_id_resp.as_ref().map(|r| r.status), Some(200));
        assert_eq!(self.get_by_name_resp.as_ref().map(|r| r.status), Some(200));
        assert_eq!(self.tick_resp.as_ref().map(|r| r.status), Some(200));
        assert_eq!(self.pause_resp.as_ref().map(|r| r.status), Some(200));
        assert_eq!(self.resume_resp.as_ref().map(|r| r.status), Some(200));
        assert_eq!(self.delete_resp.as_ref().map(|r| r.status), Some(200));

        let fired_id = self.fired_promise_id.expect("fired promise id");
        let delayed_id = self.delayed_promise_id.expect("delayed promise id");
        assert!(
            self.notifications
                .iter()
                .any(|(ep, id)| ep == "test://http-push-worker" && *id == fired_id),
            "HTTP/JSON tick must notify worker for fired cron task"
        );
        assert!(
            self.notifications
                .iter()
                .any(|(ep, id)| ep == "test://http-push-worker" && *id == delayed_id),
            "HTTP/JSON tick must notify worker for newly ready delayed task"
        );
    }
}

#[specification(tests = http_json_schedules_cases, async_fixture)]
impl<'a> HttpJsonSchedulesSpec<'a> {
    pub(crate) fn new(fixture: &'a mut PlainHttpJsonSchedulesFixture) -> Self {
        Self {
            dsl: &mut fixture.dsl,
        }
    }

    #[scenario]
    #[valtron::test]
    pub async fn rest_json_schedule_crud_and_tick_round_trip_and_notify_workers(&mut self) {
        self.given_plain_http_json_router_with_push_worker().await;
        self.when_client_exercises_rest_json_schedule_crud_and_tick()
            .await;
        self.then_all_rest_json_schedule_routes_succeed_and_notify_workers();
    }
}

http_json_schedules_cases!(plain_http_json, PlainHttpJsonSchedulesFixture);
