//! Real embedded V8 cross-request isolation and `ModelStreamBox` consumption tests.

use std::sync::{Arc, Barrier};

use foundation_ai::types::{
    Messages, ModelId, ModelOutput, ModelProviders, ModelState, ModelStreamBox, StopReason,
};
use foundation_ai_js_providers::{
    AdapterSource, AuthMode, AuthModeKind, ExecutionRequest, JsProviderRuntime, PermissionProfile,
    ProviderConfig, RuntimeConfig, StreamEventPayload,
};
use foundation_core::valtron::{valtron_test, Stream};

use super::common::{
    wait_for_isolate_reclaimed, wait_for_reclaim, LoopbackHttpServer, TestHttpResponse,
};

#[valtron_test]
async fn real_v8_sequential_and_concurrent_executions_share_zero_globals_or_prototype_mutations() {
    // 1. Sequential isolation on the same provider.
    let runtime = JsProviderRuntime::native(RuntimeConfig::default(), foundation_core::env::host())
        .expect("native runtime");

    let barrier = Arc::new(Barrier::new(2));
    let b_server = Arc::clone(&barrier);
    let barrier_server = LoopbackHttpServer::spawn(move |_req| {
        b_server.wait();
        TestHttpResponse::ok_json(r#"{"synced":true}"#)
    });

    let profile = PermissionProfile::new().with_loopback_http(vec![barrier_server.port()]);
    runtime
        .register_provider(ProviderConfig::new(
            "iso-provider",
            [AuthModeKind::ApiKey],
            profile,
        ))
        .expect("register");

    let mut s1 = runtime
        .start_execution(
            ExecutionRequest::new("iso-provider", b"{}".to_vec())
                .with_auth_mode(AuthMode::api_key("sk-iso-111111"))
                .with_adapter_source(AdapterSource::inline_script(
                    "mutator.js",
                    r#"
(async () => {
  globalThis.__leak = "secret";
  Object.prototype.__polluted = "mutated";
  await __eweProvider.emit({ payload: { type: "text_chunk", text: globalThis.__leak } });
  await __eweProvider.emit({ payload: { type: "completion", stop_reason: "stop" } });
})();
"#,
                )),
        )
        .expect("start seq 1");
    let _ = s1.next_event().await.expect("ev0").expect("ok");
    let _ = s1.next_event().await.expect("ev1").expect("ok");
    let _ = wait_for_reclaim(&s1).await;

    let mut s2 = runtime
        .start_execution(
            ExecutionRequest::new("iso-provider", b"{}".to_vec())
                .with_auth_mode(AuthMode::api_key("sk-iso-222222"))
                .with_adapter_source(AdapterSource::inline_script(
                    "observer.js",
                    r#"
(async () => {
  const report = JSON.stringify({
    leak: typeof globalThis.__leak,
    proto: typeof ({}).__polluted
  });
  await __eweProvider.emit({ payload: { type: "text_chunk", text: report } });
  await __eweProvider.emit({ payload: { type: "completion", stop_reason: "stop" } });
})();
"#,
                )),
        )
        .expect("start seq 2");
    let ev_obs = s2.next_event().await.expect("obs").expect("ok");
    assert_eq!(
        ev_obs.payload,
        StreamEventPayload::TextChunk {
            text: r#"{"leak":"undefined","proto":"undefined"}"#.to_string()
        }
    );
    let _ = s2.next_event().await.expect("comp").expect("ok");
    let _ = wait_for_reclaim(&s2).await;

    // 2. Concurrent isolation on the same provider: both isolates are alive at the TCP barrier.
    let base = barrier_server.base_url();
    let make_concurrent_script = |tag: &str| {
        format!(
            r#"
(async () => {{
  const hadLeakBefore = typeof globalThis.__leak;
  const hadProtoBefore = typeof ({{}}).__polluted;
  globalThis.__leak = "{tag}";
  Object.prototype.__polluted = "{tag}";
  await fetch("{base}/sync");
  const report = JSON.stringify({{
    beforeLeak: hadLeakBefore,
    beforeProto: hadProtoBefore,
    ownLeak: globalThis.__leak,
    ownProto: ({{}}).__polluted
  }});
  await __eweProvider.emit({{ payload: {{ type: "text_chunk", text: report }} }});
  await __eweProvider.emit({{ payload: {{ type: "completion", stop_reason: "stop" }} }});
}})();
"#
        )
    };

    let mut c1 = runtime
        .start_execution(
            ExecutionRequest::new("iso-provider", b"{}".to_vec())
                .with_auth_mode(AuthMode::api_key("sk-conc-111111"))
                .with_adapter_source(AdapterSource::inline_script(
                    "conc1.js",
                    make_concurrent_script("exec-one"),
                )),
        )
        .expect("start c1");
    let mut c2 = runtime
        .start_execution(
            ExecutionRequest::new("iso-provider", b"{}".to_vec())
                .with_auth_mode(AuthMode::api_key("sk-conc-222222"))
                .with_adapter_source(AdapterSource::inline_script(
                    "conc2.js",
                    make_concurrent_script("exec-two"),
                )),
        )
        .expect("start c2");

    let c1_ev = c1.next_event().await.expect("c1 ev").expect("ok");
    let c2_ev = c2.next_event().await.expect("c2 ev").expect("ok");
    assert_eq!(
        c1_ev.payload,
        StreamEventPayload::TextChunk {
            text: r#"{"beforeLeak":"undefined","beforeProto":"undefined","ownLeak":"exec-one","ownProto":"exec-one"}"#.to_string()
        }
    );
    assert_eq!(
        c2_ev.payload,
        StreamEventPayload::TextChunk {
            text: r#"{"beforeLeak":"undefined","beforeProto":"undefined","ownLeak":"exec-two","ownProto":"exec-two"}"#.to_string()
        }
    );
    let _ = c1.next_event().await;
    let _ = c2.next_event().await;
    let _ = wait_for_isolate_reclaimed(&c1).await;
    let snap = wait_for_reclaim(&c2).await;
    assert_eq!(snap.active_executions, 0);
    assert!(snap.isolate_reclaimed);
}

#[valtron_test]
async fn real_v8_execution_consumed_via_model_stream_box() {
    let script = r#"
(async () => {
  await __eweProvider.emit({
    payload: { type: "usage_update", input_tokens: 10, output_tokens: 5, total_tokens: 15 }
  });
  await __eweProvider.emit({
    payload: { type: "text_chunk", text: "Hello from V8" }
  });
  await __eweProvider.emit({
    payload: {
      type: "tool_call",
      id: "tc_v8_1",
      name: "calc",
      arguments: "{\"x\":2,\"y\":3}"
    }
  });
  await __eweProvider.emit({
    payload: { type: "completion", stop_reason: "stop" }
  });
})();
"#;

    let runtime = JsProviderRuntime::native(RuntimeConfig::default(), foundation_core::env::host())
        .expect("native runtime");
    runtime
        .register_provider(
            ProviderConfig::new(
                "model-box",
                [AuthModeKind::ApiKey],
                PermissionProfile::new(),
            )
            .with_default_adapter(AdapterSource::inline_script("model_stream.js", script)),
        )
        .expect("register");

    let exec_stream = runtime
        .start_execution(
            ExecutionRequest::new("model-box", b"{}".to_vec())
                .with_auth_mode(AuthMode::api_key("sk-model-box-1234")),
        )
        .expect("start");
    let channel_ref = exec_stream.channel().clone();

    let mut model_box: ModelStreamBox =
        exec_stream.into_model_stream_box(ModelId::from("v8-test-model"), ModelProviders::OPENAI);

    // Park on Stream::Wait via WakeableStream::wake_send (zero spin, zero sleep).
    let mut items = Vec::new();
    loop {
        let next_item = std::future::poll_fn(|cx| match model_box.next() {
            Some(Stream::Wait) => {
                let waker = cx.waker().clone();
                let _ = model_box.wake_send(Box::new(move || waker.wake()));
                match model_box.next() {
                    Some(Stream::Wait) => std::task::Poll::Pending,
                    other => std::task::Poll::Ready(other),
                }
            }
            other => std::task::Poll::Ready(other),
        })
        .await;
        match next_item {
            Some(item) => items.push(item),
            None => break,
        }
    }

    assert_eq!(items.len(), 4);
    assert!(matches!(
        &items[0],
        Stream::Pending(ModelState::GeneratingTokens(Some(u))) if (u.total_tokens - 15.0).abs() < f64::EPSILON
    ));
    match &items[1] {
        Stream::Next(Messages::Assistant {
            model,
            provider,
            content: ModelOutput::Text(tc),
            stop_reason,
            ..
        }) => {
            assert_eq!(*model, ModelId::from("v8-test-model"));
            assert_eq!(*provider, ModelProviders::OPENAI);
            assert_eq!(tc.content, "Hello from V8");
            assert_eq!(*stop_reason, StopReason::Stop);
        }
        other => panic!("expected text message, got {other:?}"),
    }
    match &items[2] {
        Stream::Next(Messages::Assistant {
            content:
                ModelOutput::ToolCall {
                    id,
                    name,
                    arguments,
                    ..
                },
            stop_reason,
            ..
        }) => {
            assert_eq!(id, "tc_v8_1");
            assert_eq!(name, "calc");
            assert_eq!(*stop_reason, StopReason::ToolUse);
            let args = arguments.as_ref().expect("parsed args");
            assert_eq!(args.get("x").and_then(serde_json::Value::as_i64), Some(2));
            assert_eq!(args.get("y").and_then(serde_json::Value::as_i64), Some(3));
        }
        other => panic!("expected tool call message, got {other:?}"),
    }
    assert!(matches!(&items[3], Stream::Pending(ModelState::Finished)));

    // Confirm zero leaks on the underlying channel.
    let snap = std::future::poll_fn(|cx| {
        let s = channel_ref.resource_snapshot();
        if s.isolate_reclaimed && s.active_executions == 0 {
            std::task::Poll::Ready(s)
        } else {
            channel_ref.register_consumer_waker(cx.waker().clone());
            let s = channel_ref.resource_snapshot();
            if s.isolate_reclaimed && s.active_executions == 0 {
                std::task::Poll::Ready(s)
            } else {
                std::task::Poll::Pending
            }
        }
    })
    .await;
    assert_eq!(snap.active_executions, 0);
    assert!(snap.isolate_reclaimed);
}
