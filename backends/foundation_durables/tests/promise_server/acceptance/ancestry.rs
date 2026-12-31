//! Acceptance scenarios for flat `ancestry_group_id` and `AncestrySnapshot`
//! over `ConnectRPC` and plain Hypertext Transfer Protocol (HTTP) JavaScript Object Notation (JSON).

use super::valtron;
use crate::infra::{
    ActorRole, InProcessDriver, NativeServerDriver, PlainHttpJsonDriver, PromiseTransportDriver,
};
use core::future::Future;
use core::ops::{Deref, DerefMut};
use ewe_specs::{scenario, specification, AsyncFixture};
use foundation_compact::uuid::UuidV8;
use foundation_core::durable::promises::shared::{
    AncestrySnapshot, CreateOutcome, CreatePromiseRequest, CreateTaskRequest, LockTaskRequest,
    PromiseConfig, PromiseDocument, PromiseId, PromisePayload, PromiseStatus, PromiseStoreError,
    SettlePromiseRequest, SettleTaskRequest, TaskStatus,
};
use foundation_durables::promises::{HttpJsonResponse, PromiseServerConfig};
use std::collections::BTreeMap;

/// Domain-Specific Language (DSL) fixture for ancestry scenarios over `ConnectRPC`.
pub struct AncestryDsl<D: PromiseTransportDriver> {
    driver: D,
    first_outcome: Option<CreateOutcome>,
    second_outcome: Option<CreateOutcome>,
    third_outcome: Option<CreateOutcome>,
    head_first_id: Option<PromiseId>,
    head_second_id: Option<PromiseId>,
    snapshot_all: Option<AncestrySnapshot>,
    snapshot_excluding_latest: Option<AncestrySnapshot>,
    invalid_create_err: Option<PromiseStoreError>,
    invalid_query_err: Option<PromiseStoreError>,
}

impl<D: PromiseTransportDriver> AncestryDsl<D> {
    fn new(driver: D) -> Self {
        Self {
            driver,
            first_outcome: None,
            second_outcome: None,
            third_outcome: None,
            head_first_id: None,
            head_second_id: None,
            snapshot_all: None,
            snapshot_excluding_latest: None,
            invalid_create_err: None,
            invalid_query_err: None,
        }
    }

    fn given_server_with_default_config(&mut self) {
        self.driver
            .reconfigure(PromiseConfig::default(), PromiseServerConfig::default());
    }

    #[allow(clippy::too_many_lines)]
    async fn when_client_creates_and_settles_grouped_promises_and_tasks(&mut self) {
        let now = self.driver.harness().now_ms();

        // 1. Create a taskless promise with an unnormalized ancestry_group_id.
        let first_req = self.driver.harness().sign(
            ActorRole::Requester,
            CreatePromiseRequest {
                unique_name: String::from("ancestry_offset_1"),
                root_scope: String::from("ancestry_offset_1"),
                parent: None,
                parent_fence: None,
                detached: false,
                action_name: String::from("checkpoint"),
                version: Some(String::from("1.0.0")),
                data: PromisePayload::text("offset-1"),
                metadata: BTreeMap::new(),
                start_at: None,
                deadline: Some(now + 60_000),
                document: PromiseDocument::None,
                quarantine_policy: None,
                ancestry_group_id: Some(String::from("  Orders-P0  ")),
                awaiting_trigger: false,
                scope: None,
            },
        );
        let first = self
            .driver
            .create_promise(first_req)
            .await
            .expect("create first grouped promise");
        let first_id = first.id();
        self.first_outcome = Some(first);

        let _ = self
            .driver
            .settle_promise(self.driver.harness().sign(
                ActorRole::Requester,
                SettlePromiseRequest {
                    promise_id: first_id,
                    version: String::from("1.0.0"),
                    status: PromiseStatus::Resolved,
                    result: Some(PromisePayload::text("checkpoint-100")),
                },
            ))
            .await
            .expect("resolve first grouped promise");

        self.driver.harness().advance_ms(1_000);
        let now2 = self.driver.harness().now_ms();

        // 2. Create a task with a differently cased unnormalized ancestry_group_id, then fail it.
        let second_req = self.driver.harness().sign(
            ActorRole::Requester,
            CreateTaskRequest {
                unique_name: String::from("ancestry_offset_2"),
                root_scope: String::from("ancestry_offset_2"),
                parent: None,
                parent_fence: None,
                detached: false,
                action_name: String::from("checkpoint"),
                version: String::from("1.0.0"),
                data: PromisePayload::text("offset-2"),
                metadata: BTreeMap::new(),
                start_at: None,
                deadline: Some(now2 + 60_000),
                document: PromiseDocument::None,
                retry_policy: None,
                quarantine_policy: None,
                ancestry_group_id: Some(String::from("  ORDERS-p0 ")),
                awaiting_trigger: false,
                scope: None,
            },
        );
        let second = self
            .driver
            .create_task(second_req)
            .await
            .expect("create second grouped task");
        let second_id = second.id();
        self.second_outcome = Some(second);

        let locked = self
            .driver
            .lock_task(self.driver.harness().sign(
                ActorRole::WorkerA,
                LockTaskRequest {
                    promise_id: second_id,
                    lease_duration_ms: 10_000,
                },
            ))
            .await
            .expect("lock second grouped task");
        let fence = locked.task.as_ref().expect("locked task").fence;
        let _ = self
            .driver
            .settle_task(self.driver.harness().sign(
                ActorRole::WorkerA,
                SettleTaskRequest {
                    promise_id: second_id,
                    fence,
                    version: String::from("1.0.0"),
                    status: TaskStatus::Failed,
                    result: Some(PromisePayload::text("transient failure")),
                    retryable: false,
                },
            ))
            .await
            .expect("fail second grouped task");

        self.driver.harness().advance_ms(1_000);
        let now3 = self.driver.harness().now_ms();

        // 3. Create a third task; its snapshot must point latest -> second and latest_resolved -> first.
        let third_req = self.driver.harness().sign(
            ActorRole::Requester,
            CreateTaskRequest {
                unique_name: String::from("ancestry_offset_3"),
                root_scope: String::from("ancestry_offset_3"),
                parent: None,
                parent_fence: None,
                detached: false,
                action_name: String::from("checkpoint"),
                version: String::from("1.0.0"),
                data: PromisePayload::text("offset-3"),
                metadata: BTreeMap::new(),
                start_at: None,
                deadline: Some(now3 + 60_000),
                document: PromiseDocument::None,
                retry_policy: None,
                quarantine_policy: None,
                ancestry_group_id: Some(String::from("orders-p0")),
                awaiting_trigger: false,
                scope: None,
            },
        );
        let third = self
            .driver
            .create_task(third_req)
            .await
            .expect("create third grouped task");
        self.third_outcome = Some(third);
    }

    fn then_create_time_ancestry_progression_matches_expected_state(&self) {
        let first = self.first_outcome.as_ref().expect("first outcome");
        assert!(first.is_created());
        assert_eq!(
            first.promise().ancestry_group_id.as_deref(),
            Some("orders-p0")
        );
        assert_eq!(
            first.ancestry(),
            Some(&AncestrySnapshot {
                latest: None,
                latest_resolved: None,
            })
        );

        let second = self.second_outcome.as_ref().expect("second outcome");
        assert!(second.is_created());
        assert_eq!(
            second.promise().ancestry_group_id.as_deref(),
            Some("orders-p0")
        );
        let second_snap = second.ancestry().expect("second ancestry snapshot");
        assert_eq!(second_snap.latest.as_ref().map(|p| p.id), Some(first.id()));
        assert_eq!(
            second_snap.latest_resolved.as_ref().map(|p| p.id),
            Some(first.id())
        );

        let third = self.third_outcome.as_ref().expect("third outcome");
        assert!(third.is_created());
        assert_eq!(
            third.promise().ancestry_group_id.as_deref(),
            Some("orders-p0")
        );
        let third_snap = third.ancestry().expect("third ancestry snapshot");
        assert_eq!(third_snap.latest.as_ref().map(|p| p.id), Some(second.id()));
        assert_eq!(
            third_snap.latest_resolved.as_ref().map(|p| p.id),
            Some(first.id())
        );
        assert_ne!(third_snap.latest.as_ref().map(|p| p.id), Some(third.id()));
    }

    async fn when_client_queries_get_ancestry_latest_with_and_without_exclusion(&mut self) {
        let now = self.driver.harness().now_ms();
        let first = self
            .driver
            .create_promise(self.driver.harness().sign(
                ActorRole::Requester,
                CreatePromiseRequest {
                    unique_name: String::from("ledger_sync_1"),
                    root_scope: String::from("ledger_sync_1"),
                    parent: None,
                    parent_fence: None,
                    detached: false,
                    action_name: String::from("sync"),
                    version: Some(String::from("1.0.0")),
                    data: PromisePayload::text("batch-1"),
                    metadata: BTreeMap::new(),
                    start_at: None,
                    deadline: Some(now + 60_000),
                    document: PromiseDocument::None,
                    quarantine_policy: None,
                    ancestry_group_id: Some(String::from("  Ledger-Sync  ")),
                    awaiting_trigger: false,
                    scope: None,
                },
            ))
            .await
            .expect("create first sync promise")
            .into_promise();
        let _ = self
            .driver
            .settle_promise(self.driver.harness().sign(
                ActorRole::Requester,
                SettlePromiseRequest {
                    promise_id: first.id,
                    version: String::from("1.0.0"),
                    status: PromiseStatus::Resolved,
                    result: Some(PromisePayload::text("ok-1")),
                },
            ))
            .await
            .expect("resolve first sync promise");

        self.driver.harness().advance_ms(1_000);
        let now2 = self.driver.harness().now_ms();
        let second = self
            .driver
            .create_task(self.driver.harness().sign(
                ActorRole::Requester,
                CreateTaskRequest {
                    unique_name: String::from("ledger_sync_2"),
                    root_scope: String::from("ledger_sync_2"),
                    parent: None,
                    parent_fence: None,
                    detached: false,
                    action_name: String::from("sync"),
                    version: String::from("1.0.0"),
                    data: PromisePayload::text("batch-2"),
                    metadata: BTreeMap::new(),
                    start_at: None,
                    deadline: Some(now2 + 60_000),
                    document: PromiseDocument::None,
                    retry_policy: None,
                    quarantine_policy: None,
                    ancestry_group_id: Some(String::from("ledger-sync")),
                    awaiting_trigger: false,
                    scope: None,
                },
            ))
            .await
            .expect("create second sync task")
            .into_promise();

        self.head_first_id = Some(first.id);
        self.head_second_id = Some(second.id);
        self.snapshot_all = Some(
            self.driver
                .get_ancestry_latest("  LEDGER-SYNC  ", None)
                .await
                .expect("get_ancestry_latest without exclusion"),
        );
        self.snapshot_excluding_latest = Some(
            self.driver
                .get_ancestry_latest("ledger-sync", Some(second.id))
                .await
                .expect("get_ancestry_latest excluding second"),
        );
    }

    fn then_get_ancestry_latest_returns_accurate_snapshots(&self) {
        let first_id = self.head_first_id.expect("first id");
        let second_id = self.head_second_id.expect("second id");

        let all = self
            .snapshot_all
            .as_ref()
            .expect("snapshot without exclusion");
        assert_eq!(all.latest.as_ref().map(|p| p.id), Some(second_id));
        assert_eq!(all.latest_resolved.as_ref().map(|p| p.id), Some(first_id));

        let excluded = self
            .snapshot_excluding_latest
            .as_ref()
            .expect("snapshot excluding latest");
        assert_eq!(excluded.latest.as_ref().map(|p| p.id), Some(first_id));
        assert_eq!(
            excluded.latest_resolved.as_ref().map(|p| p.id),
            Some(first_id)
        );
    }

    async fn when_client_sends_invalid_ancestry_group_id_on_create_and_query(&mut self) {
        let now = self.driver.harness().now_ms();
        let bad_req = self.driver.harness().sign(
            ActorRole::Requester,
            CreatePromiseRequest {
                unique_name: String::from("invalid_ancestry_rpc"),
                root_scope: String::from("invalid_ancestry_rpc"),
                parent: None,
                parent_fence: None,
                detached: false,
                action_name: String::from("checkpoint"),
                version: Some(String::from("1.0.0")),
                data: PromisePayload::text("bad"),
                metadata: BTreeMap::new(),
                start_at: None,
                deadline: Some(now + 60_000),
                document: PromiseDocument::None,
                quarantine_policy: None,
                ancestry_group_id: Some(String::from("nested/group")),
                awaiting_trigger: false,
                scope: None,
            },
        );
        self.invalid_create_err = self.driver.create_promise(bad_req).await.err();
        self.invalid_query_err = self
            .driver
            .get_ancestry_latest("nested/group", None)
            .await
            .err();
    }

    fn then_invalid_ancestry_group_id_errors_round_trip_losslessly(&self) {
        assert!(
            matches!(
                self.invalid_create_err,
                Some(PromiseStoreError::InvalidAncestryGroupId { .. })
            ),
            "expected InvalidAncestryGroupId on create_promise, got {:?}",
            self.invalid_create_err
        );
        assert!(
            matches!(
                self.invalid_query_err,
                Some(PromiseStoreError::InvalidAncestryGroupId { .. })
            ),
            "expected InvalidAncestryGroupId on get_ancestry_latest, got {:?}",
            self.invalid_query_err
        );
    }
}

/// Async fixture for in-process `ConnectRPC` ancestry scenarios.
pub struct InProcessAncestryFixture {
    dsl: AncestryDsl<InProcessDriver>,
}

impl AsyncFixture for InProcessAncestryFixture {
    type ProtocolDriver = AncestryDsl<InProcessDriver>;

    fn setup() -> impl Future<Output = Self> {
        core::future::ready(Self {
            dsl: AncestryDsl::new(InProcessDriver::default()),
        })
    }

    fn protocol_driver(&mut self) -> &mut Self::ProtocolDriver {
        &mut self.dsl
    }

    fn shutdown(self) -> impl Future<Output = ()> {
        core::future::ready(())
    }
}

/// Async fixture for live HTTP/1.1 `ConnectRPC` ancestry scenarios.
pub struct Http1AncestryFixture {
    dsl: AncestryDsl<NativeServerDriver>,
}

impl AsyncFixture for Http1AncestryFixture {
    type ProtocolDriver = AncestryDsl<NativeServerDriver>;

    fn setup() -> impl Future<Output = Self> {
        core::future::ready(Self {
            dsl: AncestryDsl::new(NativeServerDriver::http1()),
        })
    }

    fn protocol_driver(&mut self) -> &mut Self::ProtocolDriver {
        &mut self.dsl
    }

    fn shutdown(self) -> impl Future<Output = ()> {
        core::future::ready(())
    }
}

/// Executable specification for flat ancestry groups over `ConnectRPC`.
pub struct AncestrySpec<'a, D: PromiseTransportDriver> {
    dsl: &'a mut AncestryDsl<D>,
}

impl<D: PromiseTransportDriver> Deref for AncestrySpec<'_, D> {
    type Target = AncestryDsl<D>;

    fn deref(&self) -> &Self::Target {
        self.dsl
    }
}

impl<D: PromiseTransportDriver> DerefMut for AncestrySpec<'_, D> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.dsl
    }
}

#[specification(tests = ancestry_cases, async_fixture)]
impl<'a, D: PromiseTransportDriver> AncestrySpec<'a, D> {
    pub(crate) fn new<F>(fixture: &'a mut F) -> Self
    where
        F: AsyncFixture<ProtocolDriver = AncestryDsl<D>>,
    {
        Self {
            dsl: fixture.protocol_driver(),
        }
    }

    #[scenario]
    #[valtron::test]
    pub async fn create_promise_and_task_verify_unnormalized_group_and_progress_ancestry_snapshot(
        &mut self,
    ) {
        self.given_server_with_default_config();
        self.when_client_creates_and_settles_grouped_promises_and_tasks()
            .await;
        self.then_create_time_ancestry_progression_matches_expected_state();
    }

    #[scenario]
    #[valtron::test]
    pub async fn get_ancestry_latest_returns_current_head_with_and_without_exclusion(&mut self) {
        self.given_server_with_default_config();
        self.when_client_queries_get_ancestry_latest_with_and_without_exclusion()
            .await;
        self.then_get_ancestry_latest_returns_accurate_snapshots();
    }

    #[scenario]
    #[valtron::test]
    pub async fn invalid_ancestry_group_id_returns_lossless_error(&mut self) {
        self.given_server_with_default_config();
        self.when_client_sends_invalid_ancestry_group_id_on_create_and_query()
            .await;
        self.then_invalid_ancestry_group_id_errors_round_trip_losslessly();
    }
}

ancestry_cases!(in_process, InProcessAncestryFixture);
ancestry_cases!(http1, Http1AncestryFixture);

/// DSL fixture driving plain HTTP/JSON ancestry scenarios.
#[derive(Default)]
pub struct HttpJsonAncestryDsl {
    driver: PlainHttpJsonDriver,
    first_id: String,
    second_id: String,
    third_id: String,
    create_promise_resp: Option<HttpJsonResponse>,
    create_second_task_resp: Option<HttpJsonResponse>,
    create_third_task_resp: Option<HttpJsonResponse>,
    get_ancestry_all_resp: Option<HttpJsonResponse>,
    get_ancestry_excluded_resp: Option<HttpJsonResponse>,
    invalid_create_resp: Option<HttpJsonResponse>,
    invalid_get_resp: Option<HttpJsonResponse>,
}

/// Async fixture wrapper for plain HTTP/JSON ancestry scenarios.
pub struct PlainHttpJsonAncestryFixture {
    dsl: HttpJsonAncestryDsl,
}

impl AsyncFixture for PlainHttpJsonAncestryFixture {
    type ProtocolDriver = HttpJsonAncestryDsl;

    fn setup() -> impl Future<Output = Self> {
        core::future::ready(Self {
            dsl: HttpJsonAncestryDsl::default(),
        })
    }

    fn protocol_driver(&mut self) -> &mut Self::ProtocolDriver {
        &mut self.dsl
    }

    fn shutdown(self) -> impl Future<Output = ()> {
        core::future::ready(())
    }
}

/// Executable specification for plain HTTP/JSON ancestry routes.
pub struct HttpJsonAncestrySpec<'a> {
    dsl: &'a mut HttpJsonAncestryDsl,
}

impl Deref for HttpJsonAncestrySpec<'_> {
    type Target = HttpJsonAncestryDsl;

    fn deref(&self) -> &Self::Target {
        self.dsl
    }
}

impl DerefMut for HttpJsonAncestrySpec<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.dsl
    }
}

impl HttpJsonAncestryDsl {
    fn given_plain_http_json_router(&mut self) {
        self.driver
            .reconfigure(PromiseConfig::default(), PromiseServerConfig::default());
    }

    #[allow(clippy::too_many_lines)]
    async fn when_client_exercises_http_json_ancestry_routes(&mut self) {
        let now = self.driver.harness().now_ms();

        // 1. POST /v1/promises with unnormalized ancestry_group_id.
        let p1_body = serde_json::to_vec(&self.driver.harness().sign(
            ActorRole::Requester,
            CreatePromiseRequest {
                unique_name: String::from("http_ancestry_1"),
                root_scope: String::from("http_ancestry_1"),
                parent: None,
                parent_fence: None,
                detached: false,
                action_name: String::from("checkpoint"),
                version: Some(String::from("1.0.0")),
                data: PromisePayload::text("p1"),
                metadata: BTreeMap::new(),
                start_at: None,
                deadline: Some(now + 60_000),
                document: PromiseDocument::None,
                quarantine_policy: None,
                ancestry_group_id: Some(String::from("  Orders-P0  ")),
                awaiting_trigger: false,
                scope: None,
            },
        ))
        .expect("serialize p1");
        let p1_resp = self
            .driver
            .request("POST", "/v1/promises", None, &p1_body)
            .await;
        let p1_json: serde_json::Value =
            serde_json::from_slice(&p1_resp.body).expect("parse p1 response");
        let p1_id_str = p1_json["promise"]["id"].as_str().expect("p1 id").to_owned();
        let p1_id = PromiseId::from_uuid(p1_id_str.parse::<UuidV8>().expect("parse p1 uuid"));
        self.first_id.clone_from(&p1_id_str);
        self.create_promise_resp = Some(p1_resp);

        // Settle p1 as Resolved.
        let settle_p1_body = serde_json::to_vec(&self.driver.harness().sign(
            ActorRole::Requester,
            SettlePromiseRequest {
                promise_id: p1_id,
                version: String::from("1.0.0"),
                status: PromiseStatus::Resolved,
                result: Some(PromisePayload::text("checkpoint-1")),
            },
        ))
        .expect("serialize p1 settle");
        let settle_p1_resp = self
            .driver
            .request(
                "POST",
                &format!("/v1/promises/{p1_id_str}/settle"),
                None,
                &settle_p1_body,
            )
            .await;
        assert_eq!(settle_p1_resp.status, 200);

        self.driver.harness().advance_ms(1_000);
        let now2 = self.driver.harness().now_ms();

        // 2. POST /v1/tasks with differently cased group id, then lock and fail it.
        let t2_body = serde_json::to_vec(&self.driver.harness().sign(
            ActorRole::Requester,
            CreateTaskRequest {
                unique_name: String::from("http_ancestry_2"),
                root_scope: String::from("http_ancestry_2"),
                parent: None,
                parent_fence: None,
                detached: false,
                action_name: String::from("checkpoint"),
                version: String::from("1.0.0"),
                data: PromisePayload::text("t2"),
                metadata: BTreeMap::new(),
                start_at: None,
                deadline: Some(now2 + 60_000),
                document: PromiseDocument::None,
                retry_policy: None,
                quarantine_policy: None,
                ancestry_group_id: Some(String::from("  ORDERS-p0 ")),
                awaiting_trigger: false,
                scope: None,
            },
        ))
        .expect("serialize t2");
        let t2_resp = self
            .driver
            .request("POST", "/v1/tasks", None, &t2_body)
            .await;
        let t2_json: serde_json::Value =
            serde_json::from_slice(&t2_resp.body).expect("parse t2 response");
        let t2_id_str = t2_json["promise"]["id"].as_str().expect("t2 id").to_owned();
        let t2_id = PromiseId::from_uuid(t2_id_str.parse::<UuidV8>().expect("parse t2 uuid"));
        self.second_id.clone_from(&t2_id_str);
        self.create_second_task_resp = Some(t2_resp);

        let lock_t2_body = serde_json::to_vec(&self.driver.harness().sign(
            ActorRole::WorkerA,
            LockTaskRequest {
                promise_id: t2_id,
                lease_duration_ms: 10_000,
            },
        ))
        .expect("serialize t2 lock");
        let lock_t2_resp = self
            .driver
            .request(
                "POST",
                &format!("/v1/tasks/{t2_id_str}/lock"),
                None,
                &lock_t2_body,
            )
            .await;
        assert_eq!(lock_t2_resp.status, 200);
        let lock_t2_json: serde_json::Value =
            serde_json::from_slice(&lock_t2_resp.body).expect("parse t2 lock");
        let t2_fence = lock_t2_json["promise"]["task"]["fence"]
            .as_u64()
            .expect("t2 fence");

        let settle_t2_body = serde_json::to_vec(&self.driver.harness().sign(
            ActorRole::WorkerA,
            SettleTaskRequest {
                promise_id: t2_id,
                fence: t2_fence,
                version: String::from("1.0.0"),
                status: TaskStatus::Failed,
                result: Some(PromisePayload::text("failed")),
                retryable: false,
            },
        ))
        .expect("serialize t2 settle");
        let settle_t2_resp = self
            .driver
            .request(
                "POST",
                &format!("/v1/tasks/{t2_id_str}/settle"),
                None,
                &settle_t2_body,
            )
            .await;
        assert_eq!(settle_t2_resp.status, 200);

        self.driver.harness().advance_ms(1_000);
        let now3 = self.driver.harness().now_ms();

        // 3. POST /v1/tasks for t3; ancestry must show latest=t2 and latest_resolved=p1.
        let t3_body = serde_json::to_vec(&self.driver.harness().sign(
            ActorRole::Requester,
            CreateTaskRequest {
                unique_name: String::from("http_ancestry_3"),
                root_scope: String::from("http_ancestry_3"),
                parent: None,
                parent_fence: None,
                detached: false,
                action_name: String::from("checkpoint"),
                version: String::from("1.0.0"),
                data: PromisePayload::text("t3"),
                metadata: BTreeMap::new(),
                start_at: None,
                deadline: Some(now3 + 60_000),
                document: PromiseDocument::None,
                retry_policy: None,
                quarantine_policy: None,
                ancestry_group_id: Some(String::from("orders-p0")),
                awaiting_trigger: false,
                scope: None,
            },
        ))
        .expect("serialize t3");
        let t3_resp = self
            .driver
            .request("POST", "/v1/tasks", None, &t3_body)
            .await;
        let t3_json: serde_json::Value =
            serde_json::from_slice(&t3_resp.body).expect("parse t3 response");
        let t3_id_str = t3_json["promise"]["id"].as_str().expect("t3 id").to_owned();
        self.third_id.clone_from(&t3_id_str);
        self.create_third_task_resp = Some(t3_resp);

        // 4. GET /v1/ancestry/:group_id with and without ?exclude_promise_id=...
        self.get_ancestry_all_resp = Some(
            self.driver
                .request("GET", "/v1/ancestry/ORDERS-p0", None, b"")
                .await,
        );
        self.get_ancestry_excluded_resp = Some(
            self.driver
                .request(
                    "GET",
                    "/v1/ancestry/orders-p0",
                    Some(&format!("exclude_promise_id={t3_id_str}")),
                    b"",
                )
                .await,
        );

        // 5. Invalid ancestry_group_id on create and GET returns 400 invalid_argument.
        let bad_body = serde_json::to_vec(&self.driver.harness().sign(
            ActorRole::Requester,
            CreatePromiseRequest {
                unique_name: String::from("http_ancestry_invalid"),
                root_scope: String::from("http_ancestry_invalid"),
                parent: None,
                parent_fence: None,
                detached: false,
                action_name: String::from("checkpoint"),
                version: Some(String::from("1.0.0")),
                data: PromisePayload::text("bad"),
                metadata: BTreeMap::new(),
                start_at: None,
                deadline: Some(now3 + 60_000),
                document: PromiseDocument::None,
                quarantine_policy: None,
                ancestry_group_id: Some(String::from("bad/group")),
                awaiting_trigger: false,
                scope: None,
            },
        ))
        .expect("serialize bad create");
        self.invalid_create_resp = Some(
            self.driver
                .request("POST", "/v1/promises", None, &bad_body)
                .await,
        );
        self.invalid_get_resp = Some(
            self.driver
                .request("GET", "/v1/ancestry/bad:group", None, b"")
                .await,
        );
    }

    fn then_http_json_ancestry_routes_work_end_to_end(&self) {
        let p1_resp = self
            .create_promise_resp
            .as_ref()
            .expect("create promise resp");
        assert_eq!(p1_resp.status, 200);
        let p1_json: serde_json::Value =
            serde_json::from_slice(&p1_resp.body).expect("parse p1 json");
        assert_eq!(p1_json["created"], true);
        assert_eq!(p1_json["promise"]["ancestry_group_id"], "orders-p0");
        assert!(p1_json["ancestry"]["latest"].is_null());
        assert!(p1_json["ancestry"]["latest_resolved"].is_null());

        let t2_resp = self
            .create_second_task_resp
            .as_ref()
            .expect("create t2 resp");
        assert_eq!(t2_resp.status, 200);
        let t2_json: serde_json::Value =
            serde_json::from_slice(&t2_resp.body).expect("parse t2 json");
        assert_eq!(t2_json["promise"]["ancestry_group_id"], "orders-p0");
        assert_eq!(t2_json["ancestry"]["latest"]["id"], self.first_id);
        assert_eq!(t2_json["ancestry"]["latest_resolved"]["id"], self.first_id);

        let t3_resp = self
            .create_third_task_resp
            .as_ref()
            .expect("create t3 resp");
        assert_eq!(t3_resp.status, 200);
        let t3_json: serde_json::Value =
            serde_json::from_slice(&t3_resp.body).expect("parse t3 json");
        assert_eq!(t3_json["ancestry"]["latest"]["id"], self.second_id);
        assert_eq!(t3_json["ancestry"]["latest_resolved"]["id"], self.first_id);

        let all_resp = self
            .get_ancestry_all_resp
            .as_ref()
            .expect("get ancestry all resp");
        assert_eq!(all_resp.status, 200);
        let all_json: serde_json::Value =
            serde_json::from_slice(&all_resp.body).expect("parse all json");
        assert_eq!(all_json["latest"]["id"], self.third_id);
        assert_eq!(all_json["latest_resolved"]["id"], self.first_id);

        let excl_resp = self
            .get_ancestry_excluded_resp
            .as_ref()
            .expect("get ancestry excluded resp");
        assert_eq!(excl_resp.status, 200);
        let excl_json: serde_json::Value =
            serde_json::from_slice(&excl_resp.body).expect("parse excl json");
        assert_eq!(excl_json["latest"]["id"], self.second_id);
        assert_eq!(excl_json["latest_resolved"]["id"], self.first_id);

        let bad_create = self
            .invalid_create_resp
            .as_ref()
            .expect("invalid create resp");
        assert_eq!(bad_create.status, 400);
        let bad_create_json: serde_json::Value =
            serde_json::from_slice(&bad_create.body).expect("parse bad create json");
        assert_eq!(bad_create_json["code"], "invalid_argument");

        let bad_get = self.invalid_get_resp.as_ref().expect("invalid get resp");
        assert_eq!(bad_get.status, 400);
        let bad_get_json: serde_json::Value =
            serde_json::from_slice(&bad_get.body).expect("parse bad get json");
        assert_eq!(bad_get_json["code"], "invalid_argument");
    }
}

#[specification(tests = http_json_ancestry_cases, async_fixture)]
impl<'a> HttpJsonAncestrySpec<'a> {
    pub(crate) fn new(fixture: &'a mut PlainHttpJsonAncestryFixture) -> Self {
        Self {
            dsl: &mut fixture.dsl,
        }
    }

    #[scenario]
    #[valtron::test]
    pub async fn rest_json_ancestry_create_query_and_invalid_group_work_end_to_end(&mut self) {
        self.given_plain_http_json_router();
        self.when_client_exercises_http_json_ancestry_routes().await;
        self.then_http_json_ancestry_routes_work_end_to_end();
    }
}

http_json_ancestry_cases!(plain_http_json, PlainHttpJsonAncestryFixture);
