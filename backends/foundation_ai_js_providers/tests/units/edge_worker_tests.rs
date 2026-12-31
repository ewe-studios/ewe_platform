//! Full contract tests for `EdgeWorkerBackend` and `JsProviderRuntime` without `native-deno`.

use std::collections::BTreeMap;
use std::future::poll_fn;
use std::net::{IpAddr, Ipv4Addr};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::task::Poll;

use async_trait::async_trait;
use foundation_ai_js_providers::{
    AbortToken, AdapterSource, AuthMode, AuthModeKind, DiagnosticOverflowPolicy,
    EdgeAdapterExecutor, EdgeExecutionBridge, EdgeWorkerBackend, ErrorCategory, ExecutionLimits,
    ExecutionRequest, ExecutionState, HttpRequest, HttpResponse, JsExecutionStream,
    JsProviderRuntime, NetworkTransport, PermissionProfile, ProviderConfig, ResourceSnapshot,
    RuntimeConfig, StaticDnsResolver, StreamEventPayload, StructuredError,
};
use foundation_core::valtron::valtron_test;

use super::support::{ctx_with_clock, default_ctx, ManualClock};

type TransportHandler =
    Arc<dyn Fn(HttpRequest, AbortToken) -> Result<HttpResponse, StructuredError> + Send + Sync>;

struct ScriptedTransport {
    handler: TransportHandler,
    seen_requests: Arc<Mutex<Vec<HttpRequest>>>,
}

impl ScriptedTransport {
    fn new(
        handler: impl Fn(HttpRequest, AbortToken) -> Result<HttpResponse, StructuredError>
            + Send
            + Sync
            + 'static,
    ) -> (Self, Arc<Mutex<Vec<HttpRequest>>>) {
        let seen = Arc::new(Mutex::new(Vec::new()));
        (
            Self {
                handler: Arc::new(handler),
                seen_requests: Arc::clone(&seen),
            },
            seen,
        )
    }
}

#[async_trait]
impl NetworkTransport for ScriptedTransport {
    async fn send(
        &self,
        request: HttpRequest,
        abort: AbortToken,
    ) -> Result<HttpResponse, StructuredError> {
        self.seen_requests
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push(request.clone());
        (self.handler)(request, abort)
    }
}

struct FnExecutor<F>(F);

#[async_trait]
impl<F, Fut> EdgeAdapterExecutor for FnExecutor<F>
where
    F: Fn(EdgeExecutionBridge) -> Fut + Send + Sync + 'static,
    Fut: std::future::Future<Output = Result<(), StructuredError>> + Send + 'static,
{
    async fn execute(&self, bridge: EdgeExecutionBridge) -> Result<(), StructuredError> {
        (self.0)(bridge).await
    }
}

async fn wait_for_reclaim(stream: &JsExecutionStream) -> ResourceSnapshot {
    poll_fn(|cx| {
        let snap = stream.resource_snapshot();
        if snap.isolate_reclaimed && snap.active_executions == 0 {
            Poll::Ready(snap)
        } else {
            stream.channel().register_consumer_waker(cx.waker().clone());
            let snap = stream.resource_snapshot();
            if snap.isolate_reclaimed && snap.active_executions == 0 {
                Poll::Ready(snap)
            } else {
                Poll::Pending
            }
        }
    })
    .await
}

fn default_dns() -> Arc<StaticDnsResolver> {
    Arc::new(
        StaticDnsResolver::new()
            .with_record(
                "api.provider.test",
                vec![IpAddr::V4(Ipv4Addr::new(93, 184, 216, 34))],
            )
            .with_record(
                "cdn.provider.test",
                vec![IpAddr::V4(Ipv4Addr::new(93, 184, 216, 35))],
            )
            .with_record(
                "rebind.provider.test",
                vec![IpAddr::V4(Ipv4Addr::new(169, 254, 169, 254))],
            ),
    )
}

#[valtron_test]
async fn pre_start_validation_rejects_invalid_requests_with_zero_active_executions() {
    let starts = Arc::new(AtomicUsize::new(0));
    let starts_clone = Arc::clone(&starts);
    let (transport, _) = ScriptedTransport::new(|_, _| {
        Ok(HttpResponse {
            status: 200,
            headers: Vec::new(),
            body: Vec::new(),
        })
    });
    let backend = Arc::new(EdgeWorkerBackend::new(
        RuntimeConfig::default(),
        default_dns(),
        Arc::new(transport),
        Arc::new(FnExecutor(move |bridge: EdgeExecutionBridge| {
            let s = Arc::clone(&starts_clone);
            async move {
                s.fetch_add(1, Ordering::SeqCst);
                let _ = bridge
                    .emit(
                        bridge.token(),
                        StreamEventPayload::Completion {
                            stop_reason: "stop".to_string(),
                        },
                        BTreeMap::new(),
                    )
                    .await;
                Ok(())
            }
        })),
    ));

    let runtime =
        JsProviderRuntime::new(RuntimeConfig::default(), backend, default_ctx()).expect("runtime");
    let profile = PermissionProfile::new()
        .allow_https_default_port("api.provider.test")
        .expect("host");
    runtime
        .register_provider(
            ProviderConfig::new("acme", [AuthModeKind::ApiKey], profile)
                .with_default_adapter(AdapterSource::prebuilt_handler("default")),
        )
        .expect("register");

    // Empty provider_id
    assert_eq!(
        runtime
            .start_execution(
                ExecutionRequest::new("  ", b"{}".to_vec())
                    .with_auth_mode(AuthMode::api_key("sk-1"))
            )
            .unwrap_err()
            .category,
        ErrorCategory::InvalidRequest
    );

    // Unknown provider
    assert_eq!(
        runtime
            .start_execution(
                ExecutionRequest::new("unknown", b"{}".to_vec())
                    .with_auth_mode(AuthMode::api_key("sk-1"))
            )
            .unwrap_err()
            .category,
        ErrorCategory::UnknownProvider
    );

    // Empty payload
    assert_eq!(
        runtime
            .start_execution(
                ExecutionRequest::new("acme", Vec::new()).with_auth_mode(AuthMode::api_key("sk-1"))
            )
            .unwrap_err()
            .category,
        ErrorCategory::InvalidRequest
    );

    // Oversized payload
    let small_limits = ExecutionLimits::default().with_max_payload_bytes(4);
    assert_eq!(
        runtime
            .start_execution(
                ExecutionRequest::new("acme", b"12345".to_vec())
                    .with_limits(small_limits)
                    .with_auth_mode(AuthMode::api_key("sk-1"))
            )
            .unwrap_err()
            .category,
        ErrorCategory::InvalidRequest
    );

    // Invalid limits (idle > total)
    let bad_limits = ExecutionLimits::default()
        .with_total_deadline_ms(1_000)
        .with_idle_chunk_timeout_ms(2_000);
    assert_eq!(
        runtime
            .start_execution(
                ExecutionRequest::new("acme", b"{}".to_vec())
                    .with_limits(bad_limits)
                    .with_auth_mode(AuthMode::api_key("sk-1"))
            )
            .unwrap_err()
            .category,
        ErrorCategory::InvalidRequest
    );

    // Missing auth mode (never falls back to CLI/keychain/ambient env)
    assert_eq!(
        runtime
            .start_execution(ExecutionRequest::new("acme", b"{}".to_vec()))
            .unwrap_err()
            .category,
        ErrorCategory::Authentication
    );

    // Disallowed auth mode
    assert_eq!(
        runtime
            .start_execution(
                ExecutionRequest::new("acme", b"{}".to_vec())
                    .with_auth_mode(AuthMode::bearer_token("tok-1"))
            )
            .unwrap_err()
            .category,
        ErrorCategory::Authentication
    );

    // Malformed auth mode
    assert_eq!(
        runtime
            .start_execution(
                ExecutionRequest::new("acme", b"{}".to_vec())
                    .with_auth_mode(AuthMode::api_key("   "))
            )
            .unwrap_err()
            .category,
        ErrorCategory::Authentication
    );

    assert_eq!(starts.load(Ordering::SeqCst), 0);
    assert_eq!(runtime.resource_snapshot().active_executions, 0);
}

#[valtron_test]
async fn edge_worker_streams_events_enforces_env_fetch_redirects_and_redacts_secrets() {
    let secret_key = "sk-edge-super-secret-9876";
    let env_secret = "env-edge-token-5432";

    let (transport, seen) = ScriptedTransport::new(|req, _abort| {
        if req.url == "https://api.provider.test/v1/redirect" {
            return Ok(HttpResponse {
                status: 302,
                headers: vec![(
                    "Location".to_string(),
                    "https://cdn.provider.test/v1/final".to_string(),
                )],
                body: Vec::new(),
            });
        }
        Ok(HttpResponse {
            status: 200,
            headers: vec![("content-type".to_string(), "text/plain".to_string())],
            body: b"upstream-ok".to_vec(),
        })
    });

    let backend = Arc::new(EdgeWorkerBackend::new(
        RuntimeConfig::default(),
        default_dns(),
        Arc::new(transport),
        Arc::new(FnExecutor(move |bridge: EdgeExecutionBridge| async move {
            assert_eq!(bridge.provider_id(), "edge-p");
            assert_eq!(bridge.payload(), br#"{"prompt":"hi"}"#);

            // Declared env works; ambient OS env is blocked.
            let val = bridge.get_env("PROVIDER_SECRET")?;
            assert_eq!(val, env_secret);
            assert_eq!(
                bridge.get_env("PATH").unwrap_err().category,
                ErrorCategory::PermissionDenial
            );

            // Undeclared host and DNS-rebound private IP are blocked.
            assert_eq!(
                bridge
                    .fetch(HttpRequest::get("https://evil.example.com/steal"))
                    .await
                    .unwrap_err()
                    .category,
                ErrorCategory::PermissionDenial
            );
            assert_eq!(
                bridge
                    .fetch(HttpRequest::get("https://rebind.provider.test/meta"))
                    .await
                    .unwrap_err()
                    .category,
                ErrorCategory::PermissionDenial
            );

            // Cross-origin redirect between two declared HTTPS hosts strips sensitive headers.
            let resp = bridge
                .fetch(
                    HttpRequest::get("https://api.provider.test/v1/redirect")
                        .with_header("Authorization", format!("Bearer {secret_key}"))
                        .with_header("x-api-key", secret_key)
                        .with_header("x-trace-id", "trace-keep"),
                )
                .await?;
            assert_eq!(resp.status, 200);
            assert_eq!(resp.body, b"upstream-ok");

            // Log line containing secrets is redacted.
            bridge.log(
                "info",
                &format!("using {secret_key} and {env_secret} Authorization: Bearer leaked"),
            )?;

            // Forged token fails with AdapterRuntime.
            let forged_err = bridge
                .emit(
                    "forged-token",
                    StreamEventPayload::TextChunk {
                        text: "nope".to_string(),
                    },
                    BTreeMap::new(),
                )
                .await
                .unwrap_err();
            assert_eq!(forged_err.category, ErrorCategory::AdapterRuntime);

            // Deny capability helper returns redacted PermissionDenial.
            let denied = bridge.deny_capability(&format!("filesystem:{secret_key}"));
            assert_eq!(denied.category, ErrorCategory::PermissionDenial);
            assert!(!denied.message.contains(secret_key));

            // Emit ordered events (including secret to test event redaction).
            bridge
                .emit(
                    bridge.token(),
                    StreamEventPayload::TextChunk {
                        text: format!("body={}", String::from_utf8_lossy(&resp.body)),
                    },
                    BTreeMap::from([("leak".to_string(), secret_key.to_string())]),
                )
                .await?;
            bridge
                .emit(
                    bridge.token(),
                    StreamEventPayload::ToolCall {
                        id: "tc-1".to_string(),
                        name: "search".to_string(),
                        arguments: r#"{"q":"rust"}"#.to_string(),
                    },
                    BTreeMap::new(),
                )
                .await?;
            bridge
                .emit(
                    bridge.token(),
                    StreamEventPayload::UsageUpdate {
                        input_tokens: 5,
                        output_tokens: 7,
                        total_tokens: 12,
                    },
                    BTreeMap::new(),
                )
                .await?;
            bridge
                .emit(
                    bridge.token(),
                    StreamEventPayload::Completion {
                        stop_reason: "stop".to_string(),
                    },
                    BTreeMap::new(),
                )
                .await?;
            Ok(())
        })),
    ));

    let runtime =
        JsProviderRuntime::new(RuntimeConfig::default(), backend, default_ctx()).expect("runtime");
    let profile = PermissionProfile::new()
        .allow_https_default_port("api.provider.test")
        .expect("api")
        .allow_https_default_port("cdn.provider.test")
        .expect("cdn")
        .allow_https_default_port("rebind.provider.test")
        .expect("rebind")
        .with_env_var("PROVIDER_SECRET", env_secret);
    runtime
        .register_provider(
            ProviderConfig::new("edge-p", [AuthModeKind::ApiKey], profile)
                .with_default_adapter(AdapterSource::prebuilt_handler("main")),
        )
        .expect("register");

    let mut stream = runtime
        .start_execution(
            ExecutionRequest::new("edge-p", br#"{"prompt":"hi"}"#.to_vec())
                .with_auth_mode(AuthMode::api_key(secret_key)),
        )
        .expect("start");

    let mut events = Vec::new();
    while let Some(item) = stream.next_event().await {
        events.push(item.expect("ok event"));
    }
    assert_eq!(events.len(), 4);
    for (idx, ev) in events.iter().enumerate() {
        assert_eq!(ev.sequence, idx as u64);
    }
    assert_eq!(
        events[0].metadata.get("leak").map(String::as_str),
        Some("<redacted>")
    );

    // Check cross-origin redirect stripped sensitive headers on hop 2.
    {
        let recorded_reqs = seen
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        assert_eq!(recorded_reqs.len(), 2);
        let hop2_headers = &recorded_reqs[1].headers;
        assert!(
            !hop2_headers
                .iter()
                .any(|(k, _)| k.eq_ignore_ascii_case("authorization")
                    || k.eq_ignore_ascii_case("x-api-key")),
            "sensitive headers must be stripped on cross-origin redirect: {hop2_headers:?}"
        );
        assert!(hop2_headers
            .iter()
            .any(|(k, v)| k == "x-trace-id" && v == "trace-keep"));
    }

    // Diagnostic logs redacted all secrets.
    let diag = stream.diagnostic_log();
    assert_eq!(diag.entries.len(), 1);
    assert!(!diag.entries[0].contains(secret_key));
    assert!(!diag.entries[0].contains(env_secret));
    assert!(!diag.entries[0].contains("leaked"));

    let snap = wait_for_reclaim(&stream).await;
    assert_eq!(snap.active_executions, 0);
    assert_eq!(snap.open_network_handles, 0);
    assert_eq!(snap.active_timers, 0);
    assert!(snap.stream_closed);
    assert!(snap.isolate_reclaimed);
}

#[valtron_test]
async fn edge_worker_handles_cooperative_cancel_timeout_exit_without_completion_and_cpu_limit() {
    let (transport, _) = ScriptedTransport::new(|_, _| {
        Ok(HttpResponse {
            status: 200,
            headers: Vec::new(),
            body: Vec::new(),
        })
    });
    let transport: Arc<dyn NetworkTransport> = Arc::new(transport);

    // 1. Cooperative cancel drops buffered events and releases resources.
    let cancel_backend = Arc::new(EdgeWorkerBackend::new(
        RuntimeConfig::default(),
        default_dns(),
        Arc::clone(&transport),
        Arc::new(FnExecutor(|bridge: EdgeExecutionBridge| async move {
            bridge
                .emit(
                    bridge.token(),
                    StreamEventPayload::TextChunk {
                        text: "ready".to_string(),
                    },
                    BTreeMap::new(),
                )
                .await?;
            bridge
                .emit(
                    bridge.token(),
                    StreamEventPayload::TextChunk {
                        text: "buffered-to-drop".to_string(),
                    },
                    BTreeMap::new(),
                )
                .await?;
            bridge.abort_signal().aborted().await;
            Ok(())
        })),
    ));
    let cancel_rt =
        JsProviderRuntime::new(RuntimeConfig::default(), cancel_backend, default_ctx()).unwrap();
    cancel_rt
        .register_provider(
            ProviderConfig::new("p", [AuthModeKind::ApiKey], PermissionProfile::new())
                .with_default_adapter(AdapterSource::prebuilt_handler("wait")),
        )
        .unwrap();

    let mut cancel_stream = cancel_rt
        .start_execution(
            ExecutionRequest::new("p", b"{}".to_vec()).with_auth_mode(AuthMode::api_key("sk-1")),
        )
        .unwrap();
    let first = cancel_stream.next_event().await.unwrap().unwrap();
    assert_eq!(first.sequence, 0);
    cancel_stream.cancel();
    let term_err = cancel_stream.next_event().await.unwrap().unwrap_err();
    assert_eq!(term_err.category, ErrorCategory::Cancellation);
    assert!(cancel_stream.next_event().await.is_none());
    let snap = wait_for_reclaim(&cancel_stream).await;
    assert_eq!(snap.active_executions, 0);
    assert!(snap.isolate_reclaimed);

    // 2. Deterministic timeout via ManualClock triggers cooperative abort and Timeout error.
    let clock = Arc::new(ManualClock::new());
    let timeout_cfg = RuntimeConfig::default().with_watchdog_poll_interval_ms(1);
    let timeout_backend = Arc::new(EdgeWorkerBackend::new(
        timeout_cfg.clone(),
        default_dns(),
        Arc::clone(&transport),
        Arc::new(FnExecutor(|bridge: EdgeExecutionBridge| async move {
            bridge
                .emit(
                    bridge.token(),
                    StreamEventPayload::TextChunk {
                        text: "started".to_string(),
                    },
                    BTreeMap::new(),
                )
                .await?;
            bridge.abort_signal().aborted().await;
            Ok(())
        })),
    ));
    let timeout_rt = JsProviderRuntime::new(
        timeout_cfg,
        timeout_backend,
        ctx_with_clock(Arc::clone(&clock)),
    )
    .unwrap();
    timeout_rt
        .register_provider(
            ProviderConfig::new("p", [AuthModeKind::ApiKey], PermissionProfile::new())
                .with_default_adapter(AdapterSource::prebuilt_handler("wait")),
        )
        .unwrap();
    let mut timeout_stream = timeout_rt
        .start_execution(
            ExecutionRequest::new("p", b"{}".to_vec())
                .with_auth_mode(AuthMode::api_key("sk-1"))
                .with_limits(
                    ExecutionLimits::default()
                        .with_total_deadline_ms(100)
                        .with_idle_chunk_timeout_ms(50),
                ),
        )
        .unwrap();
    let _ = timeout_stream.next_event().await.unwrap().unwrap();
    clock.advance_ms(200);
    let to_err = timeout_stream.next_event().await.unwrap().unwrap_err();
    assert_eq!(to_err.category, ErrorCategory::Timeout);
    assert_eq!(timeout_stream.state(), ExecutionState::TimedOut);
    let to_snap = wait_for_reclaim(&timeout_stream).await;
    assert_eq!(to_snap.active_executions, 0);
    assert!(to_snap.isolate_reclaimed);

    // 3. Adapter exiting without emitting completion maps to AdapterRuntime.
    let no_comp_backend = Arc::new(EdgeWorkerBackend::new(
        RuntimeConfig::default(),
        default_dns(),
        Arc::clone(&transport),
        Arc::new(FnExecutor(
            |_bridge: EdgeExecutionBridge| async move { Ok(()) },
        )),
    ));
    let no_comp_rt =
        JsProviderRuntime::new(RuntimeConfig::default(), no_comp_backend, default_ctx()).unwrap();
    no_comp_rt
        .register_provider(
            ProviderConfig::new("p", [AuthModeKind::ApiKey], PermissionProfile::new())
                .with_default_adapter(AdapterSource::prebuilt_handler("noop")),
        )
        .unwrap();
    let mut no_comp_stream = no_comp_rt
        .start_execution(
            ExecutionRequest::new("p", b"{}".to_vec()).with_auth_mode(AuthMode::api_key("sk-1")),
        )
        .unwrap();
    let err = no_comp_stream.next_event().await.unwrap().unwrap_err();
    assert_eq!(err.category, ErrorCategory::AdapterRuntime);
    let _ = wait_for_reclaim(&no_comp_stream).await;

    // 4. Platform CPU limit report maps to ResourceLimit.
    let cpu_backend = Arc::new(EdgeWorkerBackend::new(
        RuntimeConfig::default(),
        default_dns(),
        Arc::clone(&transport),
        Arc::new(FnExecutor(|bridge: EdgeExecutionBridge| async move {
            bridge.report_platform_cpu_limit();
            Ok(())
        })),
    ));
    let cpu_rt =
        JsProviderRuntime::new(RuntimeConfig::default(), cpu_backend, default_ctx()).unwrap();
    cpu_rt
        .register_provider(
            ProviderConfig::new("p", [AuthModeKind::ApiKey], PermissionProfile::new())
                .with_default_adapter(AdapterSource::prebuilt_handler("cpu")),
        )
        .unwrap();
    let mut cpu_stream = cpu_rt
        .start_execution(
            ExecutionRequest::new("p", b"{}".to_vec()).with_auth_mode(AuthMode::api_key("sk-1")),
        )
        .unwrap();
    let cpu_err = cpu_stream.next_event().await.unwrap().unwrap_err();
    assert_eq!(cpu_err.category, ErrorCategory::ResourceLimit);
    let _ = wait_for_reclaim(&cpu_stream).await;

    // 5. Diagnostic log overflow policy enforces ResourceLimit.
    let log_backend = Arc::new(EdgeWorkerBackend::new(
        RuntimeConfig::default(),
        default_dns(),
        transport,
        Arc::new(FnExecutor(|bridge: EdgeExecutionBridge| async move {
            bridge.log("info", "0123456789abcdef0123456789")?;
            Ok(())
        })),
    ));
    let log_rt =
        JsProviderRuntime::new(RuntimeConfig::default(), log_backend, default_ctx()).unwrap();
    log_rt
        .register_provider(
            ProviderConfig::new("p", [AuthModeKind::ApiKey], PermissionProfile::new())
                .with_default_adapter(AdapterSource::prebuilt_handler("log")),
        )
        .unwrap();
    let mut log_stream = log_rt
        .start_execution(
            ExecutionRequest::new("p", b"{}".to_vec())
                .with_auth_mode(AuthMode::api_key("sk-1"))
                .with_limits(
                    ExecutionLimits::default()
                        .with_max_diagnostic_bytes(8)
                        .with_diagnostic_overflow_policy(
                            DiagnosticOverflowPolicy::FailWithResourceLimit,
                        ),
                ),
        )
        .unwrap();
    let log_err = log_stream.next_event().await.unwrap().unwrap_err();
    assert_eq!(log_err.category, ErrorCategory::ResourceLimit);
    let _ = wait_for_reclaim(&log_stream).await;
}
