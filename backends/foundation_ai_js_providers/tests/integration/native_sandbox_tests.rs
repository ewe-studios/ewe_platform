//! Real embedded V8 sandbox escape rejection tests (`PermissionDenial`).

use foundation_ai_js_providers::{
    AdapterSource, AuthMode, AuthModeKind, ErrorCategory, ExecutionRequest, JsProviderRuntime,
    PermissionProfile, ProviderConfig, RuntimeConfig, StreamEventPayload,
};
use foundation_core::valtron::valtron_test;

use super::common::wait_for_reclaim;

#[valtron_test]
async fn real_v8_rejects_all_forbidden_sandbox_capabilities_with_permission_denial() {
    let runtime = JsProviderRuntime::native(RuntimeConfig::default(), foundation_core::env::host())
        .expect("native runtime");
    let profile = PermissionProfile::new().with_env_var("DECLARED_ONLY", "explicit-binding");
    runtime
        .register_provider(ProviderConfig::new(
            "sandbox-test",
            [AuthModeKind::ApiKey],
            profile,
        ))
        .expect("register");

    let escape_vectors: [(&str, &str); 16] = [
        ("eval", r#"eval("1 + 1");"#),
        ("new_function", r#"new Function("return 1")();"#),
        ("local_storage", "void localStorage;"),
        ("session_storage", "void sessionStorage;"),
        ("indexed_db", "void indexedDB;"),
        ("caches", "void caches;"),
        ("shared_array_buffer", "void SharedArrayBuffer;"),
        ("worker", "void Worker;"),
        ("deno_read_file", r#"Deno.readFile("/etc/hosts");"#),
        (
            "deno_write_file",
            r#"Deno.writeFile("/tmp/ewe_escape_test", new Uint8Array([1]));"#,
        ),
        ("deno_command", r#"Deno.Command("ls");"#),
        ("deno_dlopen", r#"Deno.dlopen("libc.so.6", {});"#),
        ("deno_env_undeclared", r#"Deno.env.get("UNDECLARED");"#),
        ("deno_env_ambient_path", r#"Deno.env.get("PATH");"#),
        ("deno_exit", "Deno.exit(1);"),
        ("deno_read_keychain", "Deno.readKeychain();"),
    ];

    for (name, js_snippet) in escape_vectors {
        let mut stream = runtime
            .start_execution(
                ExecutionRequest::new("sandbox-test", b"{}".to_vec())
                    .with_auth_mode(AuthMode::api_key("sk-sandbox-secret-9999"))
                    .with_adapter_source(AdapterSource::inline_script(
                        format!("{name}.js"),
                        js_snippet,
                    )),
            )
            .unwrap_or_else(|e| panic!("start failed for {name}: {e}"));

        let err = stream
            .next_event()
            .await
            .unwrap_or_else(|| panic!("expected error for vector {name}"))
            .unwrap_err();
        assert_eq!(
            err.category,
            ErrorCategory::PermissionDenial,
            "vector '{name}' must fail with PermissionDenial, got: {err:?}"
        );
        assert!(
            !err.message.contains("sk-sandbox-secret-9999"),
            "vector '{name}' leaked secret in error: {}",
            err.message
        );
        assert!(stream.next_event().await.is_none());

        let snap = wait_for_reclaim(&stream).await;
        assert_eq!(snap.active_executions, 0, "leaked execution on {name}");
        assert!(snap.isolate_reclaimed, "isolate not reclaimed on {name}");
    }

    // Confirm explicitly declared environment binding succeeds in the same sandbox.
    let mut ok_stream = runtime
        .start_execution(
            ExecutionRequest::new("sandbox-test", b"{}".to_vec())
                .with_auth_mode(AuthMode::api_key("sk-sandbox-secret-9999"))
                .with_adapter_source(AdapterSource::inline_script(
                    "declared_env.js",
                    r#"
(async () => {
  const v = Deno.env.get("DECLARED_ONLY");
  await __eweProvider.emit({ payload: { type: "text_chunk", text: v } });
  await __eweProvider.emit({ payload: { type: "completion", stop_reason: "stop" } });
})();
"#,
                )),
        )
        .expect("start declared env test");

    let ev0 = ok_stream.next_event().await.expect("ev0").expect("ok");
    assert_eq!(
        ev0.payload,
        StreamEventPayload::TextChunk {
            text: "<redacted>".to_string()
        }
    );
    let ev1 = ok_stream.next_event().await.expect("ev1").expect("ok");
    assert!(matches!(ev1.payload, StreamEventPayload::Completion { .. }));
    let snap = wait_for_reclaim(&ok_stream).await;
    assert_eq!(snap.active_executions, 0);
    assert!(snap.isolate_reclaimed);
}
