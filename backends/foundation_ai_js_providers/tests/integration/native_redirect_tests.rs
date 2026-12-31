//! Real embedded V8 HTTP 302 redirect tests across two local loopback TCP servers.

use std::sync::{Arc, Mutex};

use foundation_ai_js_providers::{
    AdapterSource, AuthMode, AuthModeKind, ErrorCategory, ExecutionRequest, JsProviderRuntime,
    PermissionProfile, ProviderConfig, RuntimeConfig, StreamEventPayload,
};
use foundation_core::valtron::valtron_test;

use super::common::{wait_for_reclaim, LoopbackHttpServer, TestHttpResponse};

#[valtron_test]
async fn real_v8_cross_origin_redirect_strips_sensitive_headers_and_preserves_safe_headers() {
    let observed_b_headers: Arc<Mutex<Vec<(String, String)>>> = Arc::new(Mutex::new(Vec::new()));
    let observed_clone = Arc::clone(&observed_b_headers);

    let server_b = LoopbackHttpServer::spawn(move |req| {
        *observed_clone
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = req.headers;
        TestHttpResponse::ok_json(r#"{"reached":"server_b"}"#)
    });

    let target_url = format!("{}/final", server_b.base_url());
    let server_a =
        LoopbackHttpServer::spawn(move |_req| TestHttpResponse::redirect_302(target_url.clone()));

    let start_url = format!("{}/start", server_a.base_url());
    let script = format!(
        r#"
(async () => {{
  const res = await fetch("{start_url}", {{
    headers: {{
      "Authorization": "Bearer super-secret-bearer-token",
      "x-api-key": "sk-secret-header-value",
      "x-trace-id": "trace-safe-123"
    }}
  }});
  const data = await res.json();
  await __eweProvider.emit({{
    payload: {{ type: "text_chunk", text: data.reached }}
  }});
  await __eweProvider.emit({{
    payload: {{ type: "completion", stop_reason: "stop" }}
  }});
}})();
"#
    );

    let runtime = JsProviderRuntime::native(RuntimeConfig::default(), foundation_core::env::host())
        .expect("native runtime");
    let profile =
        PermissionProfile::new().with_loopback_http(vec![server_a.port(), server_b.port()]);
    runtime
        .register_provider(
            ProviderConfig::new("redir-ok", [AuthModeKind::ApiKey], profile)
                .with_default_adapter(AdapterSource::inline_script("redirect_ok.js", script)),
        )
        .expect("register");

    let mut stream = runtime
        .start_execution(
            ExecutionRequest::new("redir-ok", b"{}".to_vec())
                .with_auth_mode(AuthMode::api_key("sk-secret-header-value")),
        )
        .expect("start");

    let ev0 = stream.next_event().await.expect("ev0").expect("ok");
    assert_eq!(
        ev0.payload,
        StreamEventPayload::TextChunk {
            text: "server_b".to_string()
        }
    );
    let ev1 = stream.next_event().await.expect("ev1").expect("ok");
    assert!(matches!(ev1.payload, StreamEventPayload::Completion { .. }));
    assert!(stream.next_event().await.is_none());

    {
        let headers_b = observed_b_headers
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        assert!(
            !headers_b.iter().any(|(k, _)| {
                k.eq_ignore_ascii_case("authorization") || k.eq_ignore_ascii_case("x-api-key")
            }),
            "sensitive headers must be stripped cross-origin: {headers_b:?}"
        );
        assert!(
            headers_b
                .iter()
                .any(|(k, v)| k.eq_ignore_ascii_case("x-trace-id") && v == "trace-safe-123"),
            "safe header must survive redirect: {headers_b:?}"
        );
    }

    let snap = wait_for_reclaim(&stream).await;
    assert_eq!(snap.active_executions, 0);
    assert!(snap.isolate_reclaimed);
}

#[valtron_test]
async fn real_v8_redirect_to_disallowed_target_fails_with_permission_denial() {
    let server_b = LoopbackHttpServer::spawn(|_req| TestHttpResponse::ok_json(r#"{"bad":true}"#));
    let target_url = format!("{}/forbidden", server_b.base_url());
    let server_a =
        LoopbackHttpServer::spawn(move |_req| TestHttpResponse::redirect_302(target_url.clone()));

    let start_url = format!("{}/start", server_a.base_url());
    let script = format!(
        r#"
(async () => {{
  await fetch("{start_url}");
  await __eweProvider.emit({{ payload: {{ type: "completion", stop_reason: "stop" }} }});
}})();
"#
    );

    let runtime = JsProviderRuntime::native(RuntimeConfig::default(), foundation_core::env::host())
        .expect("native runtime");
    // Only allow server_a port; server_b port is NOT permitted.
    let profile = PermissionProfile::new().with_loopback_http(vec![server_a.port()]);
    runtime
        .register_provider(
            ProviderConfig::new("redir-deny", [AuthModeKind::ApiKey], profile)
                .with_default_adapter(AdapterSource::inline_script("redirect_deny.js", script)),
        )
        .expect("register");

    let mut stream = runtime
        .start_execution(
            ExecutionRequest::new("redir-deny", b"{}".to_vec())
                .with_auth_mode(AuthMode::api_key("sk-key-123456")),
        )
        .expect("start");

    let err = stream.next_event().await.expect("err").unwrap_err();
    assert_eq!(err.category, ErrorCategory::PermissionDenial);
    assert!(stream.next_event().await.is_none());
    assert_eq!(
        server_b.hits(),
        0,
        "disallowed target must never be contacted"
    );

    let snap = wait_for_reclaim(&stream).await;
    assert_eq!(snap.active_executions, 0);
    assert!(snap.isolate_reclaimed);
}

#[valtron_test]
async fn real_v8_redirect_loop_exceeding_hop_limit_fails_with_network_transport() {
    let server_a = LoopbackHttpServer::spawn(|_req| TestHttpResponse::redirect_302("/loop"));
    let start_url = format!("{}/loop", server_a.base_url());
    let script = format!(
        r#"
(async () => {{
  await fetch("{start_url}");
  await __eweProvider.emit({{ payload: {{ type: "completion", stop_reason: "stop" }} }});
}})();
"#
    );

    let runtime = JsProviderRuntime::native(RuntimeConfig::default(), foundation_core::env::host())
        .expect("native runtime");
    let profile = PermissionProfile::new()
        .with_loopback_http(vec![server_a.port()])
        .with_max_redirect_hops(3);
    runtime
        .register_provider(
            ProviderConfig::new("redir-loop", [AuthModeKind::ApiKey], profile)
                .with_default_adapter(AdapterSource::inline_script("redirect_loop.js", script)),
        )
        .expect("register");

    let mut stream = runtime
        .start_execution(
            ExecutionRequest::new("redir-loop", b"{}".to_vec())
                .with_auth_mode(AuthMode::api_key("sk-key-123456")),
        )
        .expect("start");

    let err = stream.next_event().await.expect("err").unwrap_err();
    assert_eq!(err.category, ErrorCategory::NetworkTransport);
    assert!(stream.next_event().await.is_none());

    let snap = wait_for_reclaim(&stream).await;
    assert_eq!(snap.active_executions, 0);
    assert!(snap.isolate_reclaimed);
}
