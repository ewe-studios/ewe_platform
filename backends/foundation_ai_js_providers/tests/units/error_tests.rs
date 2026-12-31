//! Unit and property tests for structured error categories and retry parsing (`error.rs`).

use foundation_ai_js_providers::{
    parse_retry_after_header_ms, parse_retry_after_ms_i64, parse_retry_after_ms_str, ErrorCategory,
    StructuredError,
};
use proptest::prelude::*;

#[test]
fn all_eleven_error_categories_have_exact_codes_and_retryable_flags() {
    let cases = [
        (ErrorCategory::InvalidRequest, "invalid_request", false),
        (ErrorCategory::UnknownProvider, "unknown_provider", false),
        (ErrorCategory::Authentication, "authentication", false),
        (ErrorCategory::PermissionDenial, "permission_denial", false),
        (ErrorCategory::RateLimit, "rate_limit", true),
        (ErrorCategory::NetworkTransport, "network_transport", true),
        (ErrorCategory::UpstreamProvider, "upstream_provider", true),
        (ErrorCategory::AdapterRuntime, "adapter_runtime", false),
        (ErrorCategory::ResourceLimit, "resource_limit", false),
        (ErrorCategory::Timeout, "timeout", true),
        (ErrorCategory::Cancellation, "cancellation", false),
    ];

    assert_eq!(cases.len(), 11);
    for (category, expected_code, expected_retryable) in cases {
        assert_eq!(category.as_code(), expected_code);
        assert_eq!(category.to_string(), expected_code);
        assert_eq!(category.is_retryable(), expected_retryable);
        assert_eq!(ErrorCategory::from_code(expected_code), category);
        assert_eq!(
            ErrorCategory::from_code(&format!("  {}  ", expected_code.to_ascii_uppercase())),
            category
        );

        let err = StructuredError::new(category, "sample failure");
        assert_eq!(err.category, category);
        assert_eq!(err.retryable, expected_retryable);
        assert_eq!(err.retry_after_ms, None);
        assert_eq!(err.to_string(), format!("{expected_code}: sample failure"));
    }

    assert_eq!(
        ErrorCategory::from_code("unknown_category_xyz"),
        ErrorCategory::AdapterRuntime
    );
}

#[test]
fn structured_error_constructors_and_http_status_mapping() {
    assert_eq!(
        StructuredError::invalid_request("bad").category,
        ErrorCategory::InvalidRequest
    );
    assert_eq!(
        StructuredError::unknown_provider("missing").category,
        ErrorCategory::UnknownProvider
    );
    assert_eq!(
        StructuredError::authentication("denied").category,
        ErrorCategory::Authentication
    );
    assert_eq!(
        StructuredError::permission_denial("blocked").category,
        ErrorCategory::PermissionDenial
    );
    assert_eq!(
        StructuredError::network_transport("reset").category,
        ErrorCategory::NetworkTransport
    );
    assert_eq!(
        StructuredError::upstream_provider("503").category,
        ErrorCategory::UpstreamProvider
    );
    assert_eq!(
        StructuredError::adapter_runtime("bad json").category,
        ErrorCategory::AdapterRuntime
    );
    assert_eq!(
        StructuredError::resource_limit("oom").category,
        ErrorCategory::ResourceLimit
    );
    assert_eq!(
        StructuredError::timeout("expired").category,
        ErrorCategory::Timeout
    );
    assert_eq!(
        StructuredError::cancellation("aborted").category,
        ErrorCategory::Cancellation
    );

    let rl_pos = StructuredError::rate_limit("slow down", Some(2_500));
    assert_eq!(rl_pos.category, ErrorCategory::RateLimit);
    assert!(rl_pos.retryable);
    assert_eq!(rl_pos.retry_after_ms, Some(2_500));

    let rl_zero = StructuredError::rate_limit("slow down", Some(0));
    assert_eq!(rl_zero.retry_after_ms, None);

    let rl_none = StructuredError::rate_limit("slow down", None);
    assert_eq!(rl_none.retry_after_ms, None);

    let e401 = StructuredError::from_http_status(401, None, "unauthorized");
    assert_eq!(e401.category, ErrorCategory::Authentication);

    let e403 = StructuredError::from_http_status(403, None, "forbidden");
    assert_eq!(e403.category, ErrorCategory::Authentication);

    let e429_secs = StructuredError::from_http_status(429, Some("3"), "throttled");
    assert_eq!(e429_secs.category, ErrorCategory::RateLimit);
    assert_eq!(e429_secs.retry_after_ms, Some(3_000));

    let e429_ms = StructuredError::from_http_status(429, Some("750ms"), "throttled");
    assert_eq!(e429_ms.retry_after_ms, Some(750));

    let e429_bad = StructuredError::from_http_status(429, Some("-5"), "throttled");
    assert_eq!(e429_bad.retry_after_ms, None);

    let e502 = StructuredError::from_http_status(502, None, "bad gateway");
    assert_eq!(e502.category, ErrorCategory::UpstreamProvider);
}

#[test]
fn retry_after_parsers_accept_positive_whole_ms_and_reject_invalid_values() {
    assert_eq!(parse_retry_after_ms_i64(1), Some(1));
    assert_eq!(parse_retry_after_ms_i64(0), None);
    assert_eq!(parse_retry_after_ms_i64(-1), None);
    assert_eq!(parse_retry_after_ms_i64(i64::MIN), None);

    assert_eq!(parse_retry_after_header_ms("5"), Some(5_000));
    assert_eq!(parse_retry_after_header_ms(" 12s "), Some(12_000));
    assert_eq!(parse_retry_after_header_ms(" 450ms "), Some(450));

    for bad in [
        "",
        "   ",
        "0",
        "0s",
        "0ms",
        "-1",
        "-10s",
        "-250ms",
        "1.5",
        "1.5s",
        "NaN",
        "Infinity",
        "Wed, 21 Oct 2026 07:28:00 GMT",
        "9999999999999999999",
    ] {
        assert_eq!(parse_retry_after_header_ms(bad), None, "input: {bad}");
        assert_eq!(parse_retry_after_ms_str(bad), None, "input: {bad}");
    }

    assert_eq!(parse_retry_after_ms_str("1250"), Some(1_250));
    assert_eq!(parse_retry_after_ms_str(" 42 "), Some(42));
}

proptest! {
    #[test]
    fn prop_retry_after_i64_and_str_roundtrip(value in any::<i64>()) {
        let expected = if value > 0 { Some(value.unsigned_abs()) } else { None };
        prop_assert_eq!(parse_retry_after_ms_i64(value), expected);
        prop_assert_eq!(parse_retry_after_ms_str(&value.to_string()), expected);
    }

    #[test]
    fn prop_retry_after_header_seconds_scales_to_whole_ms(secs in 1u64..=1_000_000) {
        prop_assert_eq!(parse_retry_after_header_ms(&secs.to_string()), Some(secs * 1_000));
        prop_assert_eq!(parse_retry_after_header_ms(&format!("{secs}s")), Some(secs * 1_000));
        prop_assert_eq!(parse_retry_after_header_ms(&format!("{secs}ms")), Some(secs));
    }

    #[test]
    fn prop_retry_after_header_rejects_non_positive(val in -1_000_000i64..=0) {
        prop_assert_eq!(parse_retry_after_header_ms(&val.to_string()), None);
        prop_assert_eq!(parse_retry_after_header_ms(&format!("{val}ms")), None);
        prop_assert_eq!(parse_retry_after_header_ms(&format!("{val}s")), None);
    }
}
