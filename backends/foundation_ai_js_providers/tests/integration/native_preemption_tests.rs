//! Real embedded V8 synchronous infinite loop preemption tests (timeout and cancel).

use foundation_ai_js_providers::{
    AdapterSource, AuthMode, AuthModeKind, ErrorCategory, ExecutionLimits, ExecutionRequest,
    ExecutionState, JsProviderRuntime, PermissionProfile, ProviderConfig, RuntimeConfig,
    StreamEventPayload,
};
use foundation_core::valtron::valtron_test;

use super::common::wait_for_reclaim;

#[valtron_test]
async fn real_v8_infinite_loop_preempted_on_total_timeout_with_zero_leaks() {
    let runtime = JsProviderRuntime::native(
        RuntimeConfig::default().with_watchdog_poll_interval_ms(5),
        foundation_core::env::host(),
    )
    .expect("native runtime");
    runtime
        .register_provider(
            ProviderConfig::new(
                "spin-timeout",
                [AuthModeKind::ApiKey],
                PermissionProfile::new(),
            )
            .with_default_adapter(AdapterSource::inline_script(
                "spin_timeout.js",
                "while (true) {}",
            )),
        )
        .expect("register");

    let mut stream = runtime
        .start_execution(
            ExecutionRequest::new("spin-timeout", b"{}".to_vec())
                .with_auth_mode(AuthMode::api_key("sk-timeout-1234"))
                .with_limits(
                    ExecutionLimits::default()
                        .with_total_deadline_ms(120)
                        .with_idle_chunk_timeout_ms(120),
                ),
        )
        .expect("start");

    let err = stream.next_event().await.expect("timeout err").unwrap_err();
    assert_eq!(err.category, ErrorCategory::Timeout);
    assert_eq!(stream.state(), ExecutionState::TimedOut);
    assert!(stream.next_event().await.is_none());

    let snap = wait_for_reclaim(&stream).await;
    assert_eq!(snap.active_executions, 0);
    assert_eq!(snap.open_network_handles, 0);
    assert_eq!(snap.active_timers, 0);
    assert!(snap.stream_closed);
    assert!(snap.isolate_reclaimed);
}

#[valtron_test]
async fn real_v8_infinite_loop_preempted_on_caller_cancel_with_zero_leaks() {
    let script = r#"
(async () => {
  await __eweProvider.emit({ payload: { type: "text_chunk", text: "entered_loop" } });
  while (true) {}
})();
"#;

    let runtime = JsProviderRuntime::native(
        RuntimeConfig::default().with_watchdog_poll_interval_ms(5),
        foundation_core::env::host(),
    )
    .expect("native runtime");
    runtime
        .register_provider(
            ProviderConfig::new(
                "spin-cancel",
                [AuthModeKind::ApiKey],
                PermissionProfile::new(),
            )
            .with_default_adapter(AdapterSource::inline_script("spin_cancel.js", script)),
        )
        .expect("register");

    let mut stream = runtime
        .start_execution(
            ExecutionRequest::new("spin-cancel", b"{}".to_vec())
                .with_auth_mode(AuthMode::api_key("sk-cancel-1234")),
        )
        .expect("start");

    // Confirm V8 ran JavaScript and entered the synchronous loop.
    let ev0 = stream.next_event().await.expect("ev0").expect("ok");
    assert_eq!(ev0.sequence, 0);
    assert_eq!(
        ev0.payload,
        StreamEventPayload::TextChunk {
            text: "entered_loop".to_string()
        }
    );

    // Preempt synchronous V8 loop via caller cancellation.
    stream.cancel();

    let err = stream.next_event().await.expect("cancel err").unwrap_err();
    assert_eq!(err.category, ErrorCategory::Cancellation);
    assert_eq!(stream.state(), ExecutionState::Cancelled);
    assert!(stream.next_event().await.is_none());

    let snap = wait_for_reclaim(&stream).await;
    assert_eq!(snap.active_executions, 0);
    assert_eq!(snap.open_network_handles, 0);
    assert_eq!(snap.active_timers, 0);
    assert!(snap.stream_closed);
    assert!(snap.isolate_reclaimed);
}
