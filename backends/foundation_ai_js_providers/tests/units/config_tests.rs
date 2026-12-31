//! Unit and property tests for execution limits and runtime configuration (`config.rs`).

use foundation_ai_js_providers::{
    AdapterSource, AuthMode, DiagnosticOverflowPolicy, ErrorCategory, ExecutionLimits,
    ExecutionRequest, RedactionConfig, RuntimeConfig,
};
use proptest::prelude::*;

#[test]
fn documented_defaults_match_specification_and_validate() {
    let limits = ExecutionLimits::default();
    assert_eq!(limits.total_deadline_ms, 120_000);
    assert_eq!(limits.idle_chunk_timeout_ms, 30_000);
    assert_eq!(limits.max_total_deadline_ms, 600_000);
    assert_eq!(limits.max_idle_chunk_timeout_ms, 120_000);
    assert_eq!(limits.queue_capacity, 64);
    assert_eq!(limits.max_queue_capacity, 1_024);
    assert_eq!(limits.max_payload_bytes, 4_194_304);
    assert_eq!(limits.max_event_bytes, 1_048_576);
    assert_eq!(limits.max_diagnostic_bytes, 65_536);
    assert_eq!(limits.max_redirect_hops, 5);
    assert_eq!(limits.min_redaction_secret_len, 6);
    assert_eq!(
        limits.diagnostic_overflow_policy,
        DiagnosticOverflowPolicy::FailWithResourceLimit
    );
    assert!(limits.validate().is_ok());

    let runtime_cfg = RuntimeConfig::default();
    assert_eq!(runtime_cfg.max_v8_heap_bytes, 64 * 1024 * 1024);
    assert_eq!(runtime_cfg.max_concurrent_executions, 64);
    assert_eq!(runtime_cfg.watchdog_poll_interval_ms, 5);
    assert_eq!(runtime_cfg.backpressure_poll_interval_ms, 2);
    assert!(runtime_cfg.validate().is_ok());
}

#[test]
fn builder_overrides_apply_cleanly() {
    let limits = ExecutionLimits::builder()
        .with_max_total_deadline_ms(10_000)
        .with_max_idle_chunk_timeout_ms(5_000)
        .with_total_deadline_ms(8_000)
        .with_idle_chunk_timeout_ms(4_000)
        .with_max_queue_capacity(32)
        .with_queue_capacity(16)
        .with_max_payload_bytes(8_192)
        .with_max_event_bytes(4_096)
        .with_max_diagnostic_bytes(2_048)
        .with_max_redirect_hops(3)
        .with_min_redaction_secret_len(8)
        .with_diagnostic_overflow_policy(DiagnosticOverflowPolicy::Truncate);
    assert!(limits.validate().is_ok());
    assert_eq!(limits.total_deadline_ms, 8_000);
    assert_eq!(limits.idle_chunk_timeout_ms, 4_000);
    assert_eq!(limits.queue_capacity, 16);
    assert_eq!(limits.max_redirect_hops, 3);
    assert_eq!(
        limits.diagnostic_overflow_policy,
        DiagnosticOverflowPolicy::Truncate
    );

    let redaction = RedactionConfig::default()
        .with_min_secret_len(7)
        .with_sensitive_header("X-Custom-Secret")
        .with_sensitive_header("x-custom-secret")
        .with_sensitive_query_param("ApiToken")
        .with_replacement("[MASKED]");
    assert_eq!(redaction.min_secret_len, 7);
    assert_eq!(
        redaction
            .sensitive_headers
            .iter()
            .filter(|h| h.as_str() == "x-custom-secret")
            .count(),
        1
    );
    assert!(redaction
        .sensitive_query_params
        .contains(&"apitoken".to_string()));
    assert_eq!(redaction.replacement, "[MASKED]");

    let runtime_cfg = RuntimeConfig::default()
        .with_default_limits(limits.clone())
        .with_redaction(redaction)
        .with_max_v8_heap_bytes(32 * 1024 * 1024)
        .with_max_concurrent_executions(12)
        .with_watchdog_poll_interval_ms(10)
        .with_backpressure_poll_interval_ms(4);
    assert!(runtime_cfg.validate().is_ok());

    let req = ExecutionRequest::new("openai", b"{}".to_vec())
        .with_auth_mode(AuthMode::api_key("sk-test-123"))
        .with_limits(limits)
        .with_adapter_source(AdapterSource::prebuilt_handler("echo"));
    assert_eq!(req.provider_id, "openai");
    assert!(req.auth_mode.is_some());
    assert!(req.limits.is_some());
    assert!(req.adapter_source.is_some());
}

#[test]
fn invalid_execution_limits_and_runtime_configs_reject_with_invalid_request() {
    let invalid_cases = vec![
        ExecutionLimits::default().with_total_deadline_ms(0),
        ExecutionLimits::default().with_signed_total_deadline_ms(0),
        ExecutionLimits::default().with_signed_total_deadline_ms(-500),
        ExecutionLimits::default().with_total_deadline_ms(600_001),
        ExecutionLimits::default().with_idle_chunk_timeout_ms(0),
        ExecutionLimits::default().with_signed_idle_chunk_timeout_ms(0),
        ExecutionLimits::default().with_signed_idle_chunk_timeout_ms(-1),
        ExecutionLimits::default().with_idle_chunk_timeout_ms(120_001),
        ExecutionLimits::default()
            .with_total_deadline_ms(5_000)
            .with_idle_chunk_timeout_ms(5_001),
        ExecutionLimits::default().with_max_total_deadline_ms(0),
        ExecutionLimits::default().with_max_idle_chunk_timeout_ms(0),
        ExecutionLimits::default().with_queue_capacity(0),
        ExecutionLimits::default().with_queue_capacity(1_025),
        ExecutionLimits::default().with_max_queue_capacity(0),
        ExecutionLimits::default().with_max_payload_bytes(0),
        ExecutionLimits::default().with_max_event_bytes(0),
        ExecutionLimits::default().with_max_diagnostic_bytes(0),
        ExecutionLimits::default().with_min_redaction_secret_len(0),
    ];

    for case in invalid_cases {
        let err = case.validate().unwrap_err();
        assert_eq!(err.category, ErrorCategory::InvalidRequest);
    }

    let invalid_runtime_cases = vec![
        RuntimeConfig::default().with_max_v8_heap_bytes(0),
        RuntimeConfig::default().with_max_concurrent_executions(0),
        RuntimeConfig::default().with_watchdog_poll_interval_ms(0),
        RuntimeConfig::default().with_backpressure_poll_interval_ms(0),
        RuntimeConfig::default().with_redaction(RedactionConfig::default().with_min_secret_len(0)),
    ];
    for cfg in invalid_runtime_cases {
        let err = cfg.validate().unwrap_err();
        assert_eq!(err.category, ErrorCategory::InvalidRequest);
    }
}

proptest! {
    #[test]
    fn prop_valid_bounded_limits_always_pass(
        max_total in 10u64..=600_000,
        max_idle in 10u64..=120_000,
        max_queue in 1usize..=2_048,
        payload_bytes in 1usize..=8_388_608,
        event_bytes in 1usize..=2_097_152,
        diag_bytes in 1usize..=262_144,
        min_secret in 1usize..=32,
        total_ratio in 1u64..=100,
        idle_ratio in 1u64..=100,
        queue_ratio in 1usize..=100,
    ) {
        let total = ((max_total * total_ratio) / 100).max(1);
        let idle_cap = max_idle.min(total);
        let idle = ((idle_cap * idle_ratio) / 100).max(1);
        let queue = ((max_queue * queue_ratio) / 100).max(1);

        let limits = ExecutionLimits::default()
            .with_max_total_deadline_ms(max_total)
            .with_max_idle_chunk_timeout_ms(max_idle)
            .with_total_deadline_ms(total)
            .with_idle_chunk_timeout_ms(idle)
            .with_max_queue_capacity(max_queue)
            .with_queue_capacity(queue)
            .with_max_payload_bytes(payload_bytes)
            .with_max_event_bytes(event_bytes)
            .with_max_diagnostic_bytes(diag_bytes)
            .with_min_redaction_secret_len(min_secret);

        prop_assert!(limits.validate().is_ok());
    }

    #[test]
    fn prop_idle_exceeding_total_always_fails(
        total in 1u64..=100_000,
        delta in 1u64..=20_000,
    ) {
        let limits = ExecutionLimits::default()
            .with_total_deadline_ms(total)
            .with_idle_chunk_timeout_ms(total + delta);
        let err = limits.validate().unwrap_err();
        prop_assert_eq!(err.category, ErrorCategory::InvalidRequest);
    }

    #[test]
    fn prop_non_positive_signed_deadlines_always_fail(
        bad_total in i64::MIN..=0,
        bad_idle in i64::MIN..=0,
    ) {
        let err_total = ExecutionLimits::default()
            .with_signed_total_deadline_ms(bad_total)
            .validate()
            .unwrap_err();
        prop_assert_eq!(err_total.category, ErrorCategory::InvalidRequest);

        let err_idle = ExecutionLimits::default()
            .with_signed_idle_chunk_timeout_ms(bad_idle)
            .validate()
            .unwrap_err();
        prop_assert_eq!(err_idle.category, ErrorCategory::InvalidRequest);
    }
}
