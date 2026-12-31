//! Unit and property tests for the pure-Rust Agent Client Protocol (ACP) provider.

use std::sync::Arc;
use std::time::Duration;

use foundation_ai::backends::acp::{
    AcpAuthMode, AcpConfig, AcpError, AcpFramingMode, AcpHarnessKind, AcpProtocolDialect,
    AcpProvider, AcpRedactor, AcpSessionUpdate, FrameEncoder, IncrementalFrameDecoder,
    JsonRpcCodecError, JsonRpcId, JsonRpcMessage, JsonRpcNotification, JsonRpcRequest,
    JsonRpcResponse,
};
use foundation_ai::types::{ModelId, ModelProvider, ProviderRouter, RoutableProvider};
use foundation_context::Ctx;
use foundation_core::valtron::SimulatedClock;
use proptest::prelude::*;
use serde_json::json;

proptest! {
    #[test]
    fn proptest_ndjson_roundtrip_under_arbitrary_chunking(
        text in "[a-zA-Z0-9 _\\-.,!?]{0,200}",
        chunk_size in 1usize..=37,
        id in 1i64..=10_000,
    ) {
        let req = JsonRpcMessage::Request(JsonRpcRequest::new(
            JsonRpcId::Number(id),
            "session/prompt",
            Some(json!({ "text": text })),
        ));
        let framed = FrameEncoder::encode(AcpFramingMode::Ndjson, &req, 8192).expect("encode");
        let mut decoder = IncrementalFrameDecoder::new(AcpFramingMode::Ndjson, 8192);
        let mut out = Vec::new();
        for chunk in framed.chunks(chunk_size) {
            out.extend(decoder.push_bytes(chunk).expect("decode chunk"));
        }
        prop_assert_eq!(out, vec![req]);
        prop_assert_eq!(decoder.buffered_len(), 0);
    }

    #[test]
    fn proptest_content_length_roundtrip_under_arbitrary_chunking(
        text in "[a-zA-Z0-9 _\\-.,!?]{0,200}",
        chunk_size in 1usize..=29,
        id in "[a-z0-9]{1,12}",
    ) {
        let resp = JsonRpcMessage::Response(JsonRpcResponse {
            jsonrpc: String::from("2.0"),
            id: JsonRpcId::String(id),
            result: Some(json!({ "stopReason": "end_turn", "echo": text })),
            error: None,
        });
        let framed = FrameEncoder::encode(AcpFramingMode::ContentLength, &resp, 8192).expect("encode");
        let mut decoder = IncrementalFrameDecoder::new(AcpFramingMode::ContentLength, 8192);
        let mut out = Vec::new();
        for chunk in framed.chunks(chunk_size) {
            out.extend(decoder.push_bytes(chunk).expect("decode chunk"));
        }
        prop_assert_eq!(out, vec![resp]);
        prop_assert_eq!(decoder.buffered_len(), 0);
    }
}

#[test]
fn auth_preflight_forbids_missing_empty_and_cli_credential_scraping() {
    let missing = AcpConfig::new(AcpHarnessKind::GeminiCli);
    assert!(matches!(
        missing.validate(),
        Err(AcpError::InvalidAuth { .. })
    ));

    let empty_key = AcpConfig::new(AcpHarnessKind::ClaudeCode)
        .with_auth_mode(AcpAuthMode::explicit_api_key("ANTHROPIC_API_KEY", "  "));
    assert!(matches!(
        empty_key.validate(),
        Err(AcpError::InvalidAuth { .. })
    ));

    let scraped_claude = AcpConfig::new(AcpHarnessKind::ClaudeCode)
        .with_auth_mode(AcpAuthMode::HarnessManagedSubscription)
        .with_env("TOKEN_PATH", "/Users/dev/.claude/.credentials.json");
    assert!(matches!(
        scraped_claude.validate(),
        Err(AcpError::ForbiddenCredentialRead { .. })
    ));

    let scraped_codex = AcpConfig::new(AcpHarnessKind::Codex)
        .with_auth_mode(AcpAuthMode::HarnessManagedSubscription)
        .with_args(vec![
            String::from("--read"),
            String::from("/Users/dev/.codex/auth.json"),
        ]);
    assert!(matches!(
        scraped_codex.validate(),
        Err(AcpError::ForbiddenCredentialRead { .. })
    ));

    let keychain_mode = AcpAuthMode::explicit_api_key("MACOS_KEYCHAIN_TOKEN", "secret-val");
    assert!(matches!(
        keychain_mode.validate_preflight(),
        Err(AcpError::ForbiddenCredentialRead { .. })
    ));
}

#[test]
fn config_rejects_every_zero_limit_and_redacts_debug() {
    let valid = AcpConfig::new(AcpHarnessKind::Custom {
        name: String::from("demo"),
        command: String::from("demo-cli"),
        default_args: vec![String::from("--acp")],
    })
    .with_auth_mode(AcpAuthMode::explicit_api_key(
        "DEMO_API_KEY",
        "sk-super-secret-value-1234",
    ));
    assert!(valid.validate().is_ok());

    let debug_str = format!("{valid:?}");
    assert!(!debug_str.contains("sk-super-secret-value-1234"));
    assert!(debug_str.contains("<redacted>"));

    assert!(matches!(
        valid.clone().with_initialize_timeout_ms(0).validate(),
        Err(AcpError::InvalidConfig { .. })
    ));
    assert!(matches!(
        valid.clone().with_prompt_timeout_ms(0).validate(),
        Err(AcpError::InvalidConfig { .. })
    ));
    assert!(matches!(
        valid.clone().with_cancel_grace_ms(0).validate(),
        Err(AcpError::InvalidConfig { .. })
    ));
    assert!(matches!(
        valid.clone().with_max_frame_bytes(0).validate(),
        Err(AcpError::InvalidConfig { .. })
    ));
    assert!(matches!(
        valid.clone().with_queue_capacity(0).validate(),
        Err(AcpError::InvalidConfig { .. })
    ));
    assert!(matches!(
        valid.clone().with_max_stderr_bytes(0).validate(),
        Err(AcpError::InvalidConfig { .. })
    ));
    assert!(matches!(
        valid.with_min_redaction_secret_len(0).validate(),
        Err(AcpError::InvalidConfig { .. })
    ));
}

#[test]
fn frame_decoder_rejects_oversized_ndjson_and_content_length_before_buffering() {
    let mut nd = IncrementalFrameDecoder::new(AcpFramingMode::Ndjson, 16);
    let err = nd
        .push_bytes(b"{\"jsonrpc\":\"2.0\",\"method\":\"session/update\"}")
        .unwrap_err();
    assert!(matches!(err, AcpError::FrameTooLarge { limit: 16, .. }));
    assert_eq!(nd.buffered_len(), 0);

    let mut cl = IncrementalFrameDecoder::new(AcpFramingMode::ContentLength, 16);
    let err = cl.push_bytes(b"Content-Length: 9999\r\n\r\n").unwrap_err();
    assert!(matches!(
        err,
        AcpError::FrameTooLarge {
            actual: 9999,
            limit: 16
        }
    ));
}

#[test]
fn redactor_scrubs_raw_encoded_headers_and_query_params() {
    let secret = "sk-live/secret+token=42";
    let mut redactor = AcpRedactor::new(6);
    redactor.add_secret(secret);

    let input = format!(
        "raw={secret} url=sk-live%2Fsecret%2Btoken%3D42 Authorization: Bearer other-secret ?api_key=abc12345"
    );
    let cleaned = redactor.redact(&input);
    assert!(!cleaned.contains(secret));
    assert!(!cleaned.contains("sk-live%2Fsecret%2Btoken%3D42"));
    assert!(!cleaned.contains("other-secret"));
    assert!(!cleaned.contains("abc12345"));
    assert!(cleaned.contains("<redacted>"));
}

#[test]
fn session_update_parses_flat_and_nested_acp_variants() {
    let text_note = JsonRpcNotification::new(
        "session/update",
        Some(json!({
            "sessionId": "s1",
            "update": {
                "sessionUpdate": "agent_message_chunk",
                "content": { "type": "text", "text": "chunk" }
            }
        })),
    );
    assert_eq!(
        AcpSessionUpdate::from_notification(&text_note).unwrap(),
        AcpSessionUpdate::TextDelta {
            session_id: String::from("s1"),
            text: String::from("chunk"),
        }
    );

    let tool_note = JsonRpcNotification::new(
        "session/update",
        Some(json!({
            "sessionId": "s1",
            "kind": "tool_call",
            "id": "call-7",
            "name": "bash",
            "arguments": { "cmd": "ls" }
        })),
    );
    assert_eq!(
        AcpSessionUpdate::from_notification(&tool_note).unwrap(),
        AcpSessionUpdate::ToolCall {
            session_id: String::from("s1"),
            id: String::from("call-7"),
            name: String::from("bash"),
            arguments: Some(json!({ "cmd": "ls" })),
        }
    );
}

#[test]
fn antigravity_harness_defaults_and_router_sub_model_routing() {
    let kind = AcpHarnessKind::Antigravity;
    assert_eq!(kind.name(), "antigravity");
    assert_eq!(kind.default_command(), "agy");
    assert_eq!(kind.default_args(), vec![String::from("acp")]);

    let cfg = AcpConfig::new(kind).with_auth_mode(AcpAuthMode::HarnessManagedSubscription);
    assert!(cfg.inherit_host_runtime_env);
    assert!(
        !cfg.clone()
            .with_inherit_host_runtime_env(false)
            .inherit_host_runtime_env
    );
    assert!(format!("{cfg:?}").contains("inherit_host_runtime_env: true"));

    let clock = Arc::new(SimulatedClock::new(Duration::from_secs(1)));
    let ctx = Ctx::fixed(clock);
    let ag_provider = AcpProvider::new(cfg, ctx.clone())
        .create(None)
        .expect("create");
    assert!(ag_provider.serves(&ModelId::from("acp:antigravity")));
    assert!(ag_provider.serves(&ModelId::from("acp:antigravity/gemini-4-neon-high")));
    assert!(!ag_provider.serves(&ModelId::from("acp:codex")));

    let codex_cfg = AcpConfig::new(AcpHarnessKind::Codex)
        .with_auth_mode(AcpAuthMode::HarnessManagedSubscription);
    let codex_provider = AcpProvider::new(codex_cfg, ctx)
        .create(None)
        .expect("create codex");

    let router = ProviderRouter::builder()
        .add_provider(Box::new(codex_provider))
        .add_provider(Box::new(ag_provider))
        .build();

    assert_eq!(
        router
            .resolve(&ModelId::from("acp:antigravity"))
            .expect("resolve acp:antigravity")
            .name(),
        "acp:antigravity"
    );
    assert_eq!(
        router
            .resolve(&ModelId::from("acp:antigravity/gemini-4-neon-high"))
            .expect("resolve acp:antigravity sub-model")
            .name(),
        "acp:antigravity"
    );
    assert!(router
        .get_model(&ModelId::from("acp:antigravity/gemini-4-neon-high"))
        .is_ok());
    assert_eq!(
        router
            .resolve(&ModelId::from("acp:codex"))
            .expect("resolve acp:codex")
            .name(),
        "acp:codex"
    );
}

#[test]
fn session_update_parses_antigravity_thought_and_usage_variants() {
    let thought_note = JsonRpcNotification::new(
        "session/update",
        Some(json!({
            "sessionId": "ag-1",
            "update": {
                "sessionUpdate": "agent_thought_chunk",
                "content": { "type": "text", "text": "checking context" }
            }
        })),
    );
    assert_eq!(
        AcpSessionUpdate::from_notification(&thought_note).unwrap(),
        AcpSessionUpdate::ThoughtDelta {
            session_id: String::from("ag-1"),
            text: String::from("checking context"),
        }
    );

    let message_note = JsonRpcNotification::new(
        "session/update",
        Some(json!({
            "sessionId": "ag-1",
            "update": {
                "sessionUpdate": "agent_message_chunk",
                "content": { "type": "text", "text": "Hello from Antigravity." }
            }
        })),
    );
    assert_eq!(
        AcpSessionUpdate::from_notification(&message_note).unwrap(),
        AcpSessionUpdate::TextDelta {
            session_id: String::from("ag-1"),
            text: String::from("Hello from Antigravity."),
        }
    );

    let pre_turn_usage = JsonRpcNotification::new(
        "session/update",
        Some(json!({
            "sessionId": "ag-1",
            "update": {
                "sessionUpdate": "usage_update",
                "used": 1200,
                "size": 200_000
            }
        })),
    );
    assert_eq!(
        AcpSessionUpdate::from_notification(&pre_turn_usage).unwrap(),
        AcpSessionUpdate::Usage {
            session_id: String::from("ag-1"),
            input_tokens: 0,
            output_tokens: 0,
            total_tokens: 1200,
        }
    );

    let post_turn_usage = JsonRpcNotification::new(
        "session/update",
        Some(json!({
            "sessionId": "ag-1",
            "update": {
                "sessionUpdate": "usage_update",
                "used": 1500,
                "size": 200_000,
                "_meta": {
                    "antigravity": {
                        "turnUsage": {
                            "inputTokens": 45,
                            "outputTokens": 15,
                            "cachedReadTokens": 10,
                            "cachedWriteTokens": 0,
                            "thoughtTokens": 5,
                            "totalTokens": 60
                        }
                    }
                }
            }
        })),
    );
    assert_eq!(
        AcpSessionUpdate::from_notification(&post_turn_usage).unwrap(),
        AcpSessionUpdate::Usage {
            session_id: String::from("ag-1"),
            input_tokens: 45,
            output_tokens: 15,
            total_tokens: 60,
        }
    );
}

#[test]
fn session_update_parses_metadata_and_rejects_unknown_kind() {
    for meta_kind in [
        "available_commands_update",
        "session_info_update",
        "config_option_update",
        "current_mode_update",
        "plan",
        "user_message_chunk",
    ] {
        let meta_note = JsonRpcNotification::new(
            "session/update",
            Some(json!({
                "sessionId": "ag-1",
                "update": {
                    "sessionUpdate": meta_kind,
                    "items": []
                }
            })),
        );
        match AcpSessionUpdate::from_notification(&meta_note).unwrap() {
            AcpSessionUpdate::Metadata {
                session_id,
                kind,
                payload,
            } => {
                assert_eq!(session_id, "ag-1");
                assert_eq!(kind, meta_kind);
                assert_eq!(
                    payload.get("sessionUpdate").and_then(|v| v.as_str()),
                    Some(meta_kind)
                );
            }
            other => panic!("expected Metadata for {meta_kind}, got {other:?}"),
        }
    }

    let unknown_note = JsonRpcNotification::new(
        "session/update",
        Some(json!({
            "sessionId": "ag-1",
            "update": {
                "sessionUpdate": "unexpected_bogus_event"
            }
        })),
    );
    assert!(matches!(
        AcpSessionUpdate::from_notification(&unknown_note),
        Err(AcpError::ProtocolViolation { .. })
    ));
}

#[test]
fn codex_app_server_harness_defaults_and_router_routing() {
    let kind = AcpHarnessKind::CodexAppServer;
    assert_eq!(kind.name(), "codex-app-server");
    assert_eq!(kind.default_command(), "codex");
    assert_eq!(
        kind.default_args(),
        vec![
            String::from("app-server"),
            String::from("--listen"),
            String::from("stdio://"),
            String::from("--forced-login-method"),
            String::from("chatgpt"),
        ]
    );
    assert_eq!(kind.default_dialect(), AcpProtocolDialect::CodexAppServer);
    assert_eq!(
        AcpHarnessKind::Antigravity.default_dialect(),
        AcpProtocolDialect::Acp
    );
    assert_eq!(
        AcpHarnessKind::Codex.default_dialect(),
        AcpProtocolDialect::Acp
    );

    let cfg = AcpConfig::new(kind).with_auth_mode(AcpAuthMode::HarnessManagedSubscription);
    assert_eq!(cfg.protocol_dialect, AcpProtocolDialect::CodexAppServer);
    assert_eq!(
        cfg.clone()
            .with_protocol_dialect(AcpProtocolDialect::Acp)
            .protocol_dialect,
        AcpProtocolDialect::Acp
    );
    assert!(format!("{cfg:?}").contains("protocol_dialect: CodexAppServer"));

    let clock = Arc::new(SimulatedClock::new(Duration::from_secs(1)));
    let ctx = Ctx::fixed(clock);
    let codex_provider = AcpProvider::new(cfg, ctx.clone())
        .create(None)
        .expect("create codex app-server provider");
    assert_eq!(codex_provider.name(), "acp:codex-app-server");
    assert!(codex_provider.serves(&ModelId::from("acp:codex-app-server")));
    assert!(codex_provider.serves(&ModelId::from("acp:codex-app-server/gpt-6.3-astra")));
    assert!(!codex_provider.serves(&ModelId::from("acp:antigravity")));

    let ag_provider = AcpProvider::new(
        AcpConfig::new(AcpHarnessKind::Antigravity)
            .with_auth_mode(AcpAuthMode::HarnessManagedSubscription),
        ctx,
    )
    .create(None)
    .expect("create antigravity provider");

    let router = ProviderRouter::builder()
        .add_provider(Box::new(ag_provider))
        .add_provider(Box::new(codex_provider))
        .build();

    assert_eq!(
        router
            .resolve(&ModelId::from("acp:codex-app-server"))
            .expect("resolve acp:codex-app-server")
            .name(),
        "acp:codex-app-server"
    );
    assert_eq!(
        router
            .resolve(&ModelId::from("acp:codex-app-server/gpt-6.3-astra"))
            .expect("resolve acp:codex-app-server sub-model")
            .name(),
        "acp:codex-app-server"
    );
    assert!(router
        .get_model(&ModelId::from("acp:codex-app-server/gpt-6.3-astra"))
        .is_ok());
    assert_eq!(
        router
            .resolve(&ModelId::from("acp:antigravity/gemini-4-neon-high"))
            .expect("resolve antigravity alongside codex app-server")
            .name(),
        "acp:antigravity"
    );
}

#[test]
fn codex_app_server_dialect_accepts_omitted_jsonrpc_and_rejects_invalid_version() {
    let raw_response = br#"{"id":1,"result":{"userAgent":"codex/0.180.0"}}"#;
    let raw_delta =
        br#"{"method":"item/agentMessage/delta","params":{"delta":"Hello from Codex."}}"#;

    // Strict ACP dialect rejects messages that omit "jsonrpc".
    assert!(matches!(
        JsonRpcMessage::from_json_slice(raw_response),
        Err(JsonRpcCodecError::ProtocolViolation { .. })
    ));
    assert!(matches!(
        JsonRpcMessage::from_json_slice(raw_delta),
        Err(JsonRpcCodecError::ProtocolViolation { .. })
    ));

    // CodexAppServer dialect accepts omitted "jsonrpc" and normalizes it to "2.0".
    let decoded_resp = JsonRpcMessage::from_json_slice_with_dialect(
        raw_response,
        AcpProtocolDialect::CodexAppServer.into(),
    )
    .expect("codex app-server response without jsonrpc");
    assert_eq!(
        decoded_resp,
        JsonRpcMessage::Response(JsonRpcResponse {
            jsonrpc: String::from("2.0"),
            id: JsonRpcId::Number(1),
            result: Some(json!({ "userAgent": "codex/0.180.0" })),
            error: None,
        })
    );

    let decoded_note = JsonRpcMessage::from_json_slice_with_dialect(
        raw_delta,
        AcpProtocolDialect::CodexAppServer.into(),
    )
    .expect("codex app-server notification without jsonrpc");
    assert_eq!(
        decoded_note,
        JsonRpcMessage::Notification(JsonRpcNotification::new(
            "item/agentMessage/delta",
            Some(json!({ "delta": "Hello from Codex." })),
        ))
    );

    // Invalid explicit "jsonrpc" versions are still rejected in CodexAppServer dialect.
    assert!(matches!(
        JsonRpcMessage::from_json_slice_with_dialect(
            br#"{"jsonrpc":"1.0","id":1,"result":{}}"#,
            AcpProtocolDialect::CodexAppServer.into(),
        ),
        Err(JsonRpcCodecError::ProtocolViolation { .. })
    ));
    assert!(matches!(
        JsonRpcMessage::from_json_slice_with_dialect(
            br#"{"jsonrpc":2,"method":"turn/completed"}"#,
            AcpProtocolDialect::CodexAppServer.into(),
        ),
        Err(JsonRpcCodecError::ProtocolViolation { .. })
    ));

    // IncrementalFrameDecoder respects the configured dialect across chunked NDJSON streams.
    let stream_bytes = [raw_response.as_slice(), b"\n", raw_delta.as_slice(), b"\n"].concat();
    let mut strict_decoder = IncrementalFrameDecoder::new(AcpFramingMode::Ndjson, 4096);
    assert!(matches!(
        strict_decoder.push_bytes(&stream_bytes),
        Err(AcpError::ProtocolViolation { .. })
    ));

    let mut codex_decoder = IncrementalFrameDecoder::new_with_dialect(
        AcpFramingMode::Ndjson,
        4096,
        AcpProtocolDialect::CodexAppServer,
    );
    let mut out = Vec::new();
    for chunk in stream_bytes.chunks(11) {
        out.extend(codex_decoder.push_bytes(chunk).expect("decode codex chunk"));
    }
    assert_eq!(out, vec![decoded_resp, decoded_note]);
    assert_eq!(codex_decoder.buffered_len(), 0);
}
