//! Real embedded V8 streaming integration tests over a local loopback TCP HTTP server.

use std::sync::{mpsc, Mutex};

use foundation_ai_js_providers::{
    AdapterSource, AuthMode, AuthModeKind, ExecutionRequest, ExecutionState, JsProviderRuntime,
    PermissionProfile, ProviderConfig, RuntimeConfig, StreamEventPayload,
};
use foundation_core::valtron::valtron_test;

use super::common::{wait_for_reclaim, LoopbackHttpServer, TestHttpResponse};

#[valtron_test]
async fn real_v8_streams_text_tool_usage_and_completion_incrementally_over_loopback_tcp() {
    let (gate_step2_tx, gate_step2_rx) = mpsc::channel::<()>();
    let (gate_step3_tx, gate_step3_rx) = mpsc::channel::<()>();
    let gate_step2_rx = Mutex::new(gate_step2_rx);
    let gate_step3_rx = Mutex::new(gate_step3_rx);

    let server = LoopbackHttpServer::spawn(move |req| match req.path.as_str() {
        "/step1" => TestHttpResponse::ok_json(r#"{"text":"hello incrementally"}"#),
        "/step2" => {
            // Block until the Rust consumer proves it already received TextChunk seq 0.
            let _ = gate_step2_rx
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .recv();
            TestHttpResponse::ok_json(
                r#"{"id":"call_42","name":"lookup_docs","arguments":"{\"topic\":\"valtron\"}"}"#,
            )
        }
        "/step3" => {
            // Block until the Rust consumer proves it already received ToolCall seq 1.
            let _ = gate_step3_rx
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .recv();
            TestHttpResponse::ok_json(
                r#"{"input_tokens":14,"output_tokens":9,"total_tokens":23,"stop_reason":"stop"}"#,
            )
        }
        _ => TestHttpResponse::ok_json(r#"{"error":"not found"}"#),
    });

    let base = server.base_url();
    let script = format!(
        r#"
(async () => {{
  const r1 = await fetch("{base}/step1");
  const d1 = await r1.json();
  await __eweProvider.emit({{
    payload: {{ type: "text_chunk", text: d1.text }},
    metadata: {{ stage: "one" }}
  }});

  const r2 = await fetch("{base}/step2");
  const d2 = await r2.json();
  await __eweProvider.emit({{
    payload: {{
      type: "tool_call",
      id: d2.id,
      name: d2.name,
      arguments: d2.arguments
    }}
  }});

  const r3 = await fetch("{base}/step3");
  const d3 = await r3.json();
  await __eweProvider.emit({{
    payload: {{
      type: "usage_update",
      input_tokens: d3.input_tokens,
      output_tokens: d3.output_tokens,
      total_tokens: d3.total_tokens
    }}
  }});
  await __eweProvider.emit({{
    payload: {{ type: "completion", stop_reason: d3.stop_reason }}
  }});
}})();
"#
    );

    let runtime = JsProviderRuntime::native(RuntimeConfig::default(), foundation_core::env::host())
        .expect("native runtime");
    let profile = PermissionProfile::new().with_loopback_http(vec![server.port()]);
    runtime
        .register_provider(
            ProviderConfig::new("loopback-openai", [AuthModeKind::ApiKey], profile)
                .with_default_adapter(AdapterSource::inline_script("stream.js", script)),
        )
        .expect("register provider");

    let mut stream = runtime
        .start_execution(
            ExecutionRequest::new("loopback-openai", br#"{"prompt":"hi"}"#.to_vec())
                .with_auth_mode(AuthMode::api_key("sk-loopback-secret-001")),
        )
        .expect("start execution");

    // Step 1 arrives incrementally BEFORE step 2 and step 3 have been served.
    let ev0 = stream.next_event().await.expect("ev0").expect("ok ev0");
    assert_eq!(ev0.sequence, 0);
    assert_eq!(
        ev0.payload,
        StreamEventPayload::TextChunk {
            text: "hello incrementally".to_string()
        }
    );
    assert_eq!(stream.state(), ExecutionState::Streaming);

    // Unblock step 2 on the server only AFTER receiving seq 0.
    gate_step2_tx.send(()).expect("unblock step 2");

    let ev1 = stream.next_event().await.expect("ev1").expect("ok ev1");
    assert_eq!(ev1.sequence, 1);
    assert_eq!(
        ev1.payload,
        StreamEventPayload::ToolCall {
            id: "call_42".to_string(),
            name: "lookup_docs".to_string(),
            arguments: r#"{"topic":"valtron"}"#.to_string(),
        }
    );

    // Unblock step 3 on the server only AFTER receiving seq 1.
    gate_step3_tx.send(()).expect("unblock step 3");

    let ev2 = stream.next_event().await.expect("ev2").expect("ok ev2");
    assert_eq!(ev2.sequence, 2);
    assert_eq!(
        ev2.payload,
        StreamEventPayload::UsageUpdate {
            input_tokens: 14,
            output_tokens: 9,
            total_tokens: 23,
        }
    );

    let ev3 = stream.next_event().await.expect("ev3").expect("ok ev3");
    assert_eq!(ev3.sequence, 3);
    assert_eq!(
        ev3.payload,
        StreamEventPayload::Completion {
            stop_reason: "stop".to_string()
        }
    );

    assert!(stream.next_event().await.is_none());
    assert_eq!(stream.state(), ExecutionState::Completed);

    let snap = wait_for_reclaim(&stream).await;
    assert_eq!(snap.active_executions, 0);
    assert_eq!(snap.open_network_handles, 0);
    assert_eq!(snap.active_timers, 0);
    assert!(snap.stream_closed);
    assert!(snap.isolate_reclaimed);
}
