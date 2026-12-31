//! Acceptance scenarios for the plain HTTP/JSON router (`/healthz`, `/v1/promises`,
//! `/v1/promises/:id`, `/v1/promises/by-name/:unique_name`, `/v1/tasks`, `/v1/workers`, `/v1/audit`).

use super::valtron;
use crate::infra::{ActorRole, PlainHttpJsonDriver};
use core::future::Future;
use core::ops::{Deref, DerefMut};
use ewe_specs::{scenario, specification, AsyncFixture};
use foundation_core::durable::promises::shared::{
    CreatePromiseRequest, CreateTaskRequest, PromiseConfig, PromiseDocument, PromisePayload,
};
use foundation_durables::promises::{HttpJsonResponse, PromiseServerConfig, RegisterWorkerPayload};
use std::collections::BTreeMap;

/// DSL fixture driving plain HTTP/JSON route and body-limit scenarios.
#[derive(Default)]
pub struct HttpJsonDsl {
    driver: PlainHttpJsonDriver,
    healthz_resp: Option<HttpJsonResponse>,
    create_promise_resp: Option<HttpJsonResponse>,
    get_by_id_resp: Option<HttpJsonResponse>,
    get_by_name_resp: Option<HttpJsonResponse>,
    create_task_resp: Option<HttpJsonResponse>,
    workers_resp: Option<HttpJsonResponse>,
    audit_resp: Option<HttpJsonResponse>,
    oversized_resp: Option<HttpJsonResponse>,
}

/// Async fixture wrapper for `ewe_specs`.
pub struct PlainHttpJsonFixture {
    dsl: HttpJsonDsl,
}

impl AsyncFixture for PlainHttpJsonFixture {
    type ProtocolDriver = HttpJsonDsl;

    fn setup() -> impl Future<Output = Self> {
        core::future::ready(Self {
            dsl: HttpJsonDsl::default(),
        })
    }

    fn protocol_driver(&mut self) -> &mut Self::ProtocolDriver {
        &mut self.dsl
    }

    fn shutdown(self) -> impl Future<Output = ()> {
        core::future::ready(())
    }
}

/// Executable specification for plain HTTP/JSON routes.
pub struct HttpJsonSpec<'a> {
    dsl: &'a mut HttpJsonDsl,
}

impl Deref for HttpJsonSpec<'_> {
    type Target = HttpJsonDsl;

    fn deref(&self) -> &Self::Target {
        self.dsl
    }
}

impl DerefMut for HttpJsonSpec<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.dsl
    }
}

impl HttpJsonDsl {
    fn given_plain_http_json_router(&mut self) {
        self.driver
            .reconfigure(PromiseConfig::default(), PromiseServerConfig::default());
    }

    fn given_plain_http_json_router_with_small_body_limit(&mut self) {
        self.driver.reconfigure(
            PromiseConfig::default(),
            PromiseServerConfig::default().with_max_json_body_bytes(64),
        );
    }

    async fn when_client_exercises_rest_json_routes(&mut self) {
        let now = self.driver.harness().now_ms();

        self.healthz_resp = Some(self.driver.request("GET", "/healthz", None, b"").await);

        let create_promise = self.driver.harness().sign(
            ActorRole::Requester,
            CreatePromiseRequest {
                unique_name: String::from("http_promise"),
                root_scope: String::from("http_promise"),
                parent: None,
                parent_fence: None,
                detached: false,
                action_name: String::from("notify"),
                version: Some(String::from("1.0.0")),
                data: PromisePayload::text("rest"),
                metadata: BTreeMap::new(),
                start_at: None,
                deadline: Some(now + 60_000),
                document: PromiseDocument::None,
                quarantine_policy: None,
                ancestry_group_id: None,
                awaiting_trigger: false,
                scope: None,
            },
        );
        let create_promise_body =
            serde_json::to_vec(&create_promise).expect("serialize create_promise");
        let resp = self
            .driver
            .request("POST", "/v1/promises", None, &create_promise_body)
            .await;
        let created_json: serde_json::Value =
            serde_json::from_slice(&resp.body).expect("parse create_promise response");
        let promise_id = created_json["promise"]["id"]
            .as_str()
            .expect("promise id in JSON response")
            .to_owned();
        self.create_promise_resp = Some(resp);

        self.get_by_id_resp = Some(
            self.driver
                .request("GET", &format!("/v1/promises/{promise_id}"), None, b"")
                .await,
        );
        self.get_by_name_resp = Some(
            self.driver
                .request("GET", "/v1/promises/by-name/http_promise", None, b"")
                .await,
        );

        let create_task = self.driver.harness().sign(
            ActorRole::Requester,
            CreateTaskRequest {
                unique_name: String::from("http_task"),
                root_scope: String::from("http_task"),
                parent: None,
                parent_fence: None,
                detached: false,
                action_name: String::from("work"),
                version: String::from("1.0.0"),
                data: PromisePayload::empty(),
                metadata: BTreeMap::new(),
                start_at: None,
                deadline: Some(now + 60_000),
                document: PromiseDocument::None,
                retry_policy: None,
                quarantine_policy: None,
                ancestry_group_id: None,
                awaiting_trigger: false,
                scope: None,
            },
        );
        let task_body = serde_json::to_vec(&create_task).expect("serialize create_task");
        self.create_task_resp = Some(
            self.driver
                .request("POST", "/v1/tasks", None, &task_body)
                .await,
        );

        let reg = self.driver.harness().sign(
            ActorRole::WorkerA,
            RegisterWorkerPayload {
                worker_id: String::from("http-worker"),
                capabilities: vec![(String::from("work"), String::from("1.0.0"))],
                ttl_ms: Some(30_000),
            },
        );
        let reg_body = serde_json::to_vec(&reg).expect("serialize register_worker");
        let _ = self
            .driver
            .request("POST", "/v1/workers/register", None, &reg_body)
            .await;
        self.workers_resp = Some(self.driver.request("GET", "/v1/workers", None, b"").await);

        self.audit_resp = Some(
            self.driver
                .request("GET", "/v1/audit", Some("limit=20"), b"")
                .await,
        );
    }

    fn then_all_rest_json_routes_return_200_ok(&self) {
        assert_eq!(self.healthz_resp.as_ref().map(|r| r.status), Some(200));
        assert_eq!(
            self.create_promise_resp.as_ref().map(|r| r.status),
            Some(200)
        );
        assert_eq!(self.get_by_id_resp.as_ref().map(|r| r.status), Some(200));
        assert_eq!(self.get_by_name_resp.as_ref().map(|r| r.status), Some(200));
        assert_eq!(self.create_task_resp.as_ref().map(|r| r.status), Some(200));
        assert_eq!(self.workers_resp.as_ref().map(|r| r.status), Some(200));
        assert_eq!(self.audit_resp.as_ref().map(|r| r.status), Some(200));
    }

    async fn when_client_sends_oversized_json_body(&mut self) {
        let payload = vec![b'x'; 256];
        self.oversized_resp = Some(
            self.driver
                .request("POST", "/v1/promises", None, &payload)
                .await,
        );
    }

    fn then_router_returns_413_payload_too_large(&self) {
        assert_eq!(self.oversized_resp.as_ref().map(|r| r.status), Some(413));
    }
}

#[specification(tests = http_json_cases, async_fixture)]
impl<'a> HttpJsonSpec<'a> {
    pub(crate) fn new(fixture: &'a mut PlainHttpJsonFixture) -> Self {
        Self {
            dsl: &mut fixture.dsl,
        }
    }

    #[scenario]
    #[valtron::test]
    pub async fn rest_json_endpoints_serve_promises_tasks_workers_audit_and_health(&mut self) {
        self.given_plain_http_json_router();
        self.when_client_exercises_rest_json_routes().await;
        self.then_all_rest_json_routes_return_200_ok();
    }

    #[scenario]
    #[valtron::test]
    pub async fn rest_json_endpoint_rejects_oversized_body_with_413(&mut self) {
        self.given_plain_http_json_router_with_small_body_limit();
        self.when_client_sends_oversized_json_body().await;
        self.then_router_returns_413_payload_too_large();
    }
}

http_json_cases!(plain_http_json, PlainHttpJsonFixture);
