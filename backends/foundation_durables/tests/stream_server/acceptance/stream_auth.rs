//! Executable acceptance specifications for Story 16 Step 3 Durable Streams authorization
//! and fail-closed mutation audit gating.

use super::valtron;
use crate::infra::AdapterHarness;
use core::future::Future;
use core::ops::{Deref, DerefMut};
use core::time::Duration;
use ewe_specs::{scenario, specification, AsyncFixture};
use foundation_auth::{ActionKind, AuthDecision, CapabilityRule, ScopeAuthorizer};
use foundation_context::{Clock, Ctx};
use foundation_core::durable::promises::shared::{GuardAuditEntry, GuardAuditStatus};
use foundation_core::valtron::SimulatedClock;
use foundation_durables::streams::client::StreamClientBuilder;
use foundation_durables::streams::core::{
    DurableService, DurableStream, InMemoryStreamGuardAuditRecorder, MemoryVfs, StreamAuditFuture,
    StreamGuardAuditRecorder, StreamHttpAdapter, StreamHttpRequest, StreamName, StreamServerConfig,
    DEFAULT_STREAM_ROUTE_PREFIX,
};
use foundation_durables::streams::native::NativeStreamServer;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

/// Fault-injecting [`StreamGuardAuditRecorder`] that fails `record` on demand.
struct FaultInjectingStreamAuditRecorder {
    inner: InMemoryStreamGuardAuditRecorder,
    fail_record: AtomicBool,
}

impl FaultInjectingStreamAuditRecorder {
    fn new() -> Self {
        Self {
            inner: InMemoryStreamGuardAuditRecorder::new(),
            fail_record: AtomicBool::new(false),
        }
    }

    fn set_fail_record(&self, fail: bool) {
        self.fail_record.store(fail, Ordering::Release);
    }

    fn snapshot(&self) -> Vec<GuardAuditEntry> {
        self.inner.snapshot()
    }
}

impl StreamGuardAuditRecorder for FaultInjectingStreamAuditRecorder {
    fn record(&self, entry: GuardAuditEntry) -> StreamAuditFuture<'_, GuardAuditEntry> {
        if self.fail_record.load(Ordering::Acquire) {
            return Box::pin(async { Err(String::from("injected stream audit failure")) });
        }
        self.inner.record(entry)
    }

    fn update_outcome<'a>(
        &'a self,
        audit_id: &'a str,
        status: GuardAuditStatus,
        reason: Option<String>,
        updated_at_ms: u64,
    ) -> StreamAuditFuture<'a, GuardAuditEntry> {
        self.inner
            .update_outcome(audit_id, status, reason, updated_at_ms)
    }

    fn list(&self) -> StreamAuditFuture<'_, Vec<GuardAuditEntry>> {
        self.inner.list()
    }
}

/// DSL fixture for Durable Streams authorization acceptance scenarios.
#[derive(Default)]
pub struct StreamAuthDsl {
    verified: usize,
}

/// Async fixture wrapper for [`StreamAuthDsl`].
pub struct StreamAuthFixture {
    dsl: StreamAuthDsl,
}

impl AsyncFixture for StreamAuthFixture {
    type ProtocolDriver = StreamAuthDsl;

    fn setup() -> impl Future<Output = Self> {
        core::future::ready(Self {
            dsl: StreamAuthDsl::default(),
        })
    }

    fn protocol_driver(&mut self) -> &mut Self::ProtocolDriver {
        &mut self.dsl
    }

    fn shutdown(self) -> impl Future<Output = ()> {
        core::future::ready(())
    }
}

/// Executable specification for Durable Streams authorization.
pub struct StreamAuthSpec<'a> {
    dsl: &'a mut StreamAuthDsl,
}

impl Deref for StreamAuthSpec<'_> {
    type Target = StreamAuthDsl;

    fn deref(&self) -> &Self::Target {
        self.dsl
    }
}

impl DerefMut for StreamAuthSpec<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.dsl
    }
}

impl StreamAuthDsl {
    async fn when_stream_server_has_no_authorizer_attached(&mut self) {
        let harness = AdapterHarness::with_route_prefix(DEFAULT_STREAM_ROUTE_PREFIX);
        let put = harness
            .request(
                "PUT",
                "/v1/streams/open-stream",
                None,
                vec![("content-type", "text/plain")],
                b"hello".to_vec(),
            )
            .await;
        assert_eq!(put.status, 201);
        let get = harness
            .request(
                "GET",
                "/v1/streams/open-stream",
                None,
                Vec::new(),
                Vec::new(),
            )
            .await;
        assert_eq!(get.status, 200);
        assert_eq!(get.body, b"hello");
        self.verified += 1;
    }

    #[allow(clippy::too_many_lines)]
    async fn when_stream_server_has_scope_authorizer_and_audit_door(&mut self) {
        let clock = Arc::new(SimulatedClock::new(Duration::from_secs(1_700_000_000)));
        let clock_dyn: Arc<dyn Clock> = clock.clone();
        let ctx = Ctx::fixed(clock_dyn);
        let service = Arc::new(DurableService::new(DurableStream::with_ctx(
            Arc::new(MemoryVfs::new()),
            &ctx,
        )));

        let authorizer = Arc::new(
            ScopeAuthorizer::default().with_rule(
                CapabilityRule::new(
                    "streams.",
                    vec![ActionKind::Read, ActionKind::Write, ActionKind::Destructive],
                    AuthDecision::Allow,
                )
                .with_scope_prefix("org.eu"),
            ),
        );
        let recorder = Arc::new(FaultInjectingStreamAuditRecorder::new());
        let adapter = StreamHttpAdapter::new(
            Arc::clone(&service),
            ctx.fork(),
            StreamServerConfig::default(),
        )
        .with_authorizer(authorizer.clone())
        .with_guard_audit_recorder(recorder.clone());

        // 1. Authorized PUT succeeds and transitions pending -> succeeded.
        let put_ok = adapter
            .handle_request(StreamHttpRequest {
                method: String::from("PUT"),
                path: String::from("/v1/streams/orders-eu"),
                query: None,
                headers: vec![
                    (String::from("content-type"), String::from("text/plain")),
                    (String::from("x-principal-kind"), String::from("agent")),
                    (
                        String::from("x-principal-subject"),
                        String::from("agent-eu"),
                    ),
                    (
                        String::from("x-action-scope"),
                        String::from("org.eu.orders"),
                    ),
                ],
                body: b"chunk-1".to_vec(),
            })
            .await;
        assert_eq!(put_ok.status, 201);

        // 2. Unauthorized GET receives identical opaque 403 for existing and missing streams!
        let deny_existing = adapter
            .handle_request(StreamHttpRequest {
                method: String::from("GET"),
                path: String::from("/v1/streams/orders-eu"),
                query: None,
                headers: vec![
                    (String::from("x-principal-kind"), String::from("agent")),
                    (
                        String::from("x-principal-subject"),
                        String::from("agent-us"),
                    ),
                    (
                        String::from("x-action-scope"),
                        String::from("org.us.orders"),
                    ),
                ],
                body: Vec::new(),
            })
            .await;
        let deny_missing = adapter
            .handle_request(StreamHttpRequest {
                method: String::from("GET"),
                path: String::from("/v1/streams/nonexistent-stream"),
                query: None,
                headers: vec![
                    (String::from("x-principal-kind"), String::from("agent")),
                    (
                        String::from("x-principal-subject"),
                        String::from("agent-us"),
                    ),
                    (
                        String::from("x-action-scope"),
                        String::from("org.us.orders"),
                    ),
                ],
                body: Vec::new(),
            })
            .await;
        assert_eq!(deny_existing.status, 403);
        assert_eq!(deny_existing, deny_missing);

        // 3. Authorized Read succeeds without recording a mutation audit entry.
        let read_ok = adapter
            .handle_request(StreamHttpRequest {
                method: String::from("GET"),
                path: String::from("/v1/streams/orders-eu"),
                query: None,
                headers: vec![
                    (String::from("x-principal-kind"), String::from("agent")),
                    (
                        String::from("x-principal-subject"),
                        String::from("agent-eu"),
                    ),
                    (
                        String::from("x-action-scope"),
                        String::from("org.eu.orders"),
                    ),
                ],
                body: Vec::new(),
            })
            .await;
        assert_eq!(read_ok.status, 200);
        assert_eq!(read_ok.body, b"chunk-1");

        // 4. Failing pending audit aborts Write (POST) without mutating stream!
        recorder.set_fail_record(true);
        let aborted_post = adapter
            .handle_request(StreamHttpRequest {
                method: String::from("POST"),
                path: String::from("/v1/streams/orders-eu"),
                query: None,
                headers: vec![
                    (String::from("content-type"), String::from("text/plain")),
                    (String::from("x-principal-kind"), String::from("agent")),
                    (
                        String::from("x-principal-subject"),
                        String::from("agent-eu"),
                    ),
                    (
                        String::from("x-action-scope"),
                        String::from("org.eu.orders"),
                    ),
                ],
                body: b"chunk-2-aborted".to_vec(),
            })
            .await;
        assert_eq!(aborted_post.status, 500);
        assert_eq!(aborted_post.header("x-error-kind"), Some("audit_failure"));
        recorder.set_fail_record(false);

        let after_abort = adapter
            .handle_request(StreamHttpRequest {
                method: String::from("GET"),
                path: String::from("/v1/streams/orders-eu"),
                query: None,
                headers: vec![
                    (String::from("x-principal-kind"), String::from("agent")),
                    (
                        String::from("x-principal-subject"),
                        String::from("agent-eu"),
                    ),
                    (
                        String::from("x-action-scope"),
                        String::from("org.eu.orders"),
                    ),
                ],
                body: Vec::new(),
            })
            .await;
        assert_eq!(after_abort.status, 200);
        assert_eq!(after_abort.body, b"chunk-1");

        // Verify recorded audit entries: 1 Succeeded mutation + 2 AuthorizationDenied.
        let entries = recorder.snapshot();
        assert_eq!(entries.len(), 3);
        assert_eq!(entries[0].event_type, "mutation_audit");
        assert_eq!(entries[0].status, GuardAuditStatus::Succeeded);
        assert_eq!(entries[1].event_type, "authorization_denied");
        assert_eq!(entries[2].event_type, "authorization_denied");

        // 5. NativeStreamServerBuilder::with_authorizer enforces authz over live HTTP/1.1.
        let handle = NativeStreamServer::builder()
            .with_authorizer(authorizer)
            .start()
            .expect("start authorized native stream server");
        let stream_client = StreamClientBuilder::new(handle.streams_url()).build();
        let stream_name = StreamName::parse("live-authz").expect("valid stream name");
        let live_err = stream_client
            .stream(&stream_name)
            .read()
            .send()
            .await
            .expect_err("unauthenticated read must be denied by authorized stream server");
        assert!(
            live_err.to_string().contains("403") || live_err.to_string().contains("permission"),
            "unexpected live error: {live_err}"
        );
        drop(stream_client);
        handle.shutdown();

        self.verified += 1;
    }

    fn then_all_stream_auth_checks_succeeded(&self) {
        assert!(self.verified > 0);
    }
}

#[specification(tests = stream_auth_cases, async_fixture)]
impl<'a> StreamAuthSpec<'a> {
    pub(crate) fn new(fixture: &'a mut StreamAuthFixture) -> Self {
        Self {
            dsl: &mut fixture.dsl,
        }
    }

    #[scenario]
    #[valtron::test]
    pub async fn stream_server_without_authorizer_allows_requests(&mut self) {
        self.when_stream_server_has_no_authorizer_attached().await;
        self.then_all_stream_auth_checks_succeeded();
    }

    #[scenario]
    #[valtron::test]
    pub async fn stream_server_with_authorizer_enforces_opaque_deny_and_audit_door(&mut self) {
        self.when_stream_server_has_scope_authorizer_and_audit_door()
            .await;
        self.then_all_stream_auth_checks_succeeded();
    }
}

stream_auth_cases!(stream_server_authz, StreamAuthFixture);
