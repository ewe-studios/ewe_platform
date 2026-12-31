//! Unit and property tests for multi-encoding secret redaction (`redaction.rs`).

use std::collections::BTreeMap;

use base64::Engine as _;
use foundation_ai_js_providers::{
    AuthMode, DiagnosticLog, DiagnosticOverflowPolicy, RedactionConfig, SecretRedactor,
    StreamEvent, StreamEventPayload, StructuredError,
};
use proptest::prelude::*;

fn percent_encode(input: &str, uppercase: bool) -> String {
    let mut encoded = String::with_capacity(input.len() * 3);
    for byte in input.as_bytes() {
        let is_unreserved =
            byte.is_ascii_alphanumeric() || matches!(*byte, b'-' | b'_' | b'.' | b'~');
        if is_unreserved {
            encoded.push(char::from(*byte));
        } else {
            let hi = byte >> 4;
            let lo = byte & 0x0f;
            let nibble = |n: u8| match n {
                0..=9 => char::from(b'0' + n),
                10..=15 => {
                    if uppercase {
                        char::from(b'A' + (n - 10))
                    } else {
                        char::from(b'a' + (n - 10))
                    }
                }
                _ => '0',
            };
            encoded.push('%');
            encoded.push(nibble(hi));
            encoded.push(nibble(lo));
        }
    }
    encoded
}

fn json_inner_escaped(secret: &str) -> String {
    let quoted = serde_json::to_string(secret).expect("json serialize string");
    quoted
        .strip_prefix('"')
        .and_then(|s| s.strip_suffix('"'))
        .expect("quoted json string")
        .to_string()
}

#[test]
fn sensitive_headers_and_query_params_are_scrubbed_case_insensitively() {
    let redactor = SecretRedactor::new(RedactionConfig::default(), None, &BTreeMap::new());

    let raw_headers_text = "\
Authorization: Bearer secret-header-123\n\
Proxy-Authorization: Basic dXNlcjpwYXNz\n\
Cookie: session=top-secret-cookie\n\
X-API-Key: api-header-secret\n\
api-key: alt-api-secret\n\
X-Safe-Header: keep-me";

    let scrubbed = redactor.redact_str(raw_headers_text);
    assert!(!scrubbed.contains("secret-header-123"));
    assert!(!scrubbed.contains("dXNlcjpwYXNz"));
    assert!(!scrubbed.contains("top-secret-cookie"));
    assert!(!scrubbed.contains("api-header-secret"));
    assert!(!scrubbed.contains("alt-api-secret"));
    assert!(scrubbed.contains("X-Safe-Header: keep-me"));

    let json_headers =
        r#"{"Authorization": "Bearer json-secret-999", "x-api-key": "k-888", "model": "gpt-4"}"#;
    let scrubbed_json = redactor.redact_str(json_headers);
    assert!(!scrubbed_json.contains("json-secret-999"));
    assert!(!scrubbed_json.contains("k-888"));
    assert!(scrubbed_json.contains(r#""model": "gpt-4""#));

    let url_text = "GET https://api.example.com/v1?model=claude&api_key=abc12345&TOKEN=tok999&key=k1&apikey=k2&access_token=at3&secret=s4&auth=a5&password=p6&keep=yes";
    let scrubbed_url = redactor.redact_str(url_text);
    for leaked in [
        "abc12345", "tok999", "=k1", "=k2", "at3", "=s4", "=a5", "=p6",
    ] {
        assert!(
            !scrubbed_url.contains(leaked),
            "leaked {leaked} in {scrubbed_url}"
        );
    }
    assert!(scrubbed_url.contains("model=claude"));
    assert!(scrubbed_url.contains("keep=yes"));

    let header_pairs = vec![
        ("Authorization".to_string(), "Bearer tok-xyz".to_string()),
        ("x-api-key".to_string(), "sk-123456".to_string()),
        ("Content-Type".to_string(), "application/json".to_string()),
    ];
    let redacted_pairs = redactor.redact_headers(&header_pairs);
    assert_eq!(redacted_pairs[0].1, "<redacted>");
    assert_eq!(redacted_pairs[1].1, "<redacted>");
    assert_eq!(redacted_pairs[2].1, "application/json");
}

#[test]
fn short_secret_below_threshold_does_not_corrupt_unrelated_text() {
    let config = RedactionConfig::default().with_min_secret_len(6);
    let auth = AuthMode::api_key("sk-real-secret-9999");
    let mut env = BTreeMap::new();
    env.insert("SHORT".to_string(), "ok".to_string());
    env.insert("ENV_SECRET".to_string(), "env-secret-value-777".to_string());

    let redactor = SecretRedactor::new(config, Some(&auth), &env);

    let event = StreamEvent {
        sequence: 0,
        payload: StreamEventPayload::TextChunk {
            text: "ok token sk-real-secret-9999 and env-secret-value-777 look ok".to_string(),
        },
        metadata: BTreeMap::from([
            (
                "note".to_string(),
                "ok with sk-real-secret-9999".to_string(),
            ),
            ("Authorization".to_string(), "Bearer raw-hdr".to_string()),
            ("api_key".to_string(), "param-secret".to_string()),
        ]),
    };

    let redacted = redactor.redact_event(event);
    match redacted.payload {
        StreamEventPayload::TextChunk { text } => {
            assert!(!text.contains("sk-real-secret-9999"));
            assert!(!text.contains("env-secret-value-777"));
            assert!(text.starts_with("ok token "));
            assert!(text.ends_with(" look ok"));
        }
        other => panic!("unexpected payload: {other:?}"),
    }
    assert_eq!(
        redacted.metadata.get("note").map(String::as_str),
        Some("ok with <redacted>")
    );
    assert_eq!(
        redacted.metadata.get("Authorization").map(String::as_str),
        Some("<redacted>")
    );
    assert_eq!(
        redacted.metadata.get("api_key").map(String::as_str),
        Some("<redacted>")
    );
}

#[test]
fn redacts_secrets_from_tool_call_and_completion_events() {
    let auth = AuthMode::bearer_token("bearer-secret-token-xyz");
    let redactor = SecretRedactor::new(RedactionConfig::default(), Some(&auth), &BTreeMap::new());

    let tool_event = StreamEvent {
        sequence: 1,
        payload: StreamEventPayload::ToolCall {
            id: "call-bearer-secret-token-xyz".to_string(),
            name: "tool-bearer-secret-token-xyz".to_string(),
            arguments: r#"{"token":"bearer-secret-token-xyz"}"#.to_string(),
        },
        metadata: BTreeMap::new(),
    };
    let clean_tool = redactor.redact_event(tool_event);
    match clean_tool.payload {
        StreamEventPayload::ToolCall {
            id,
            name,
            arguments,
        } => {
            assert!(!id.contains("bearer-secret-token-xyz"));
            assert!(!name.contains("bearer-secret-token-xyz"));
            assert!(!arguments.contains("bearer-secret-token-xyz"));
        }
        other => panic!("unexpected payload: {other:?}"),
    }

    let completion = StreamEvent {
        sequence: 2,
        payload: StreamEventPayload::Completion {
            stop_reason: "stop-bearer-secret-token-xyz".to_string(),
        },
        metadata: BTreeMap::new(),
    };
    let clean_comp = redactor.redact_event(completion);
    match clean_comp.payload {
        StreamEventPayload::Completion { stop_reason } => {
            assert!(!stop_reason.contains("bearer-secret-token-xyz"));
        }
        other => panic!("unexpected payload: {other:?}"),
    }
}

proptest! {
    #[test]
    fn prop_no_raw_url_base64_or_json_escaped_secret_survives_anywhere(
        secret in "[A-Za-z0-9/+=?!$%^&* _\"\\\\-]{6,28}"
            .prop_filter("avoid overlapping replacement placeholder", |s| {
                !s.contains("redacted") && !s.contains('<') && !s.contains('>') && !s.trim().is_empty()
            })
    ) {
        let config = RedactionConfig::default().with_min_secret_len(6);
        let auth = AuthMode::api_key(secret.clone());
        let redactor = SecretRedactor::new(config, Some(&auth), &BTreeMap::new());

        let url_upper = percent_encode(&secret, true);
        let url_lower = percent_encode(&secret, false);
        let b64_std = base64::engine::general_purpose::STANDARD.encode(secret.as_bytes());
        let b64_std_no_pad = base64::engine::general_purpose::STANDARD_NO_PAD.encode(secret.as_bytes());
        let b64_url = base64::engine::general_purpose::URL_SAFE.encode(secret.as_bytes());
        let b64_url_no_pad = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(secret.as_bytes());
        let json_esc = json_inner_escaped(&secret);

        let forms = [
            secret.as_str(),
            url_upper.as_str(),
            url_lower.as_str(),
            b64_std.as_str(),
            b64_std_no_pad.as_str(),
            b64_url.as_str(),
            b64_url_no_pad.as_str(),
            json_esc.as_str(),
        ];

        let composite = format!(
            "raw={secret} | u={url_upper} | l={url_lower} | b1={b64_std} | b2={b64_std_no_pad} | b3={b64_url} | b4={b64_url_no_pad} | j={json_esc}"
        );

        // 1. StructuredError redaction.
        let clean_err = redactor.redact_error(StructuredError::upstream_provider(composite.clone()));
        for form in forms {
            prop_assert!(
                !clean_err.message.contains(form),
                "form {form:?} leaked in error: {}",
                clean_err.message
            );
        }

        // 2. DiagnosticLog redaction.
        let mut log = DiagnosticLog::new(16_384);
        log.append(&composite, &redactor, DiagnosticOverflowPolicy::FailWithResourceLimit)
            .expect("append diagnostic log");
        let log_line = &log.entries[0];
        for form in forms {
            prop_assert!(
                !log_line.contains(form),
                "form {form:?} leaked in diagnostic log: {log_line}"
            );
        }

        // 3. StreamEvent payload and metadata redaction.
        let event = StreamEvent {
            sequence: 0,
            payload: StreamEventPayload::TextChunk {
                text: composite.clone(),
            },
            metadata: BTreeMap::from([("trace".to_string(), composite)]),
        };
        let clean_ev = redactor.redact_event(event);
        if let StreamEventPayload::TextChunk { text } = &clean_ev.payload {
            for form in forms {
                prop_assert!(
                    !text.contains(form),
                    "form {form:?} leaked in stream event text: {text}"
                );
            }
        }
        let clean_meta = clean_ev.metadata.get("trace").expect("trace metadata");
        for form in forms {
            prop_assert!(
                !clean_meta.contains(form),
                "form {form:?} leaked in stream event metadata: {clean_meta}"
            );
        }
    }
}
