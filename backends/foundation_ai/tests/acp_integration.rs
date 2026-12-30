//! Integration tests spawning a real Python ACP JSON-RPC 2.0 `stdio` child process.

#![cfg(not(target_family = "wasm"))]

use std::sync::Arc;
use std::time::Duration;

use foundation_ai::backends::acp::{
    AcpAuthMode, AcpConfig, AcpFramingMode, AcpHarnessKind, AcpProvider,
};
use foundation_ai::types::{
    Messages, Model, ModelId, ModelInteraction, ModelOutput, ModelProvider, ModelState,
    ProviderRouter, ToolDeclarations,
};
use foundation_context::Ctx;
use foundation_core::valtron::{SimulatedClock, Stream, WakeableStream};

const MOCK_ACP_SERVER_NDJSON: &str = r#"
import json, os, sys

def send(obj):
    sys.stdout.write(json.dumps(obj) + "\n")
    sys.stdout.flush()

mode = os.environ.get("ACP_TEST_MODE", "normal")

for raw in sys.stdin:
    raw = raw.strip()
    if not raw:
        continue
    msg = json.loads(raw)
    method = msg.get("method")
    req_id = msg.get("id")
    if method == "initialize":
        send({"jsonrpc": "2.0", "id": req_id, "result": {"protocolVersion": 1, "serverInfo": {"name": "mock-acp"}}})
    elif method == "session/new":
        send({"jsonrpc": "2.0", "id": req_id, "result": {"sessionId": "real-sess-1"}})
    elif method == "session/prompt":
        if mode == "crash":
            secret = os.environ.get("TEST_ACP_KEY", "")
            sys.stderr.write(f"fatal crash with Authorization: Bearer {secret}\n")
            sys.stderr.flush()
            sys.exit(2)
        if mode == "stall":
            send({"jsonrpc": "2.0", "method": "session/update", "params": {"sessionId": "real-sess-1", "kind": "text_delta", "text": "partial"}})
            continue
        if mode == "env_echo":
            leaked = "AMBIENT_LEAK_TOKEN" in os.environ
            explicit = os.environ.get("ALLOWED_VAR", "")
            send({"jsonrpc": "2.0", "method": "session/update", "params": {"sessionId": "real-sess-1", "kind": "text_delta", "text": f"leaked={leaked};allowed={explicit}"}})
            send({"jsonrpc": "2.0", "id": req_id, "result": {"stopReason": "end_turn"}})
            continue
        send({"jsonrpc": "2.0", "method": "session/update", "params": {"sessionId": "real-sess-1", "kind": "text_delta", "text": "Hello "}})
        send({"jsonrpc": "2.0", "method": "session/update", "params": {"sessionId": "real-sess-1", "kind": "text_delta", "text": "from real stdio ACP!"}})
        send({"jsonrpc": "2.0", "method": "session/update", "params": {"sessionId": "real-sess-1", "kind": "tool_call", "id": "call-1", "name": "read_file", "arguments": {"path": "README.md"}}})
        send({"jsonrpc": "2.0", "method": "session/update", "params": {"sessionId": "real-sess-1", "kind": "usage", "input_tokens": 12, "output_tokens": 8, "total_tokens": 20}})
        send({"jsonrpc": "2.0", "id": req_id, "result": {"stopReason": "end_turn"}})
    elif method == "session/cancel":
        sys.exit(0)
"#;

const MOCK_ACP_SERVER_CONTENT_LENGTH: &str = r#"
import json, sys

def send(obj):
    body = json.dumps(obj).encode("utf-8")
    sys.stdout.buffer.write(f"Content-Length: {len(body)}\r\n\r\n".encode("ascii") + body)
    sys.stdout.buffer.flush()

def read_msg():
    headers = b""
    while b"\r\n\r\n" not in headers:
        b = sys.stdin.buffer.read(1)
        if not b:
            return None
        headers += b
    length = 0
    for line in headers.decode("ascii").split("\r\n"):
        if line.lower().startswith("content-length:"):
            length = int(line.split(":", 1)[1].strip())
    body = sys.stdin.buffer.read(length)
    return json.loads(body.decode("utf-8"))

while True:
    msg = read_msg()
    if msg is None:
        break
    method = msg.get("method")
    req_id = msg.get("id")
    if method == "initialize":
        send({"jsonrpc": "2.0", "id": req_id, "result": {"protocolVersion": 1}})
    elif method == "session/new":
        send({"jsonrpc": "2.0", "id": req_id, "result": {"sessionId": "cl-sess-1"}})
    elif method == "session/prompt":
        send({"jsonrpc": "2.0", "method": "session/update", "params": {"sessionId": "cl-sess-1", "kind": "text_delta", "text": "framed-ok"}})
        send({"jsonrpc": "2.0", "id": req_id, "result": {"stopReason": "end_turn"}})
"#;

fn test_ctx() -> Ctx {
    let clock = Arc::new(SimulatedClock::new(Duration::from_secs(500)));
    let ctx = Ctx::fixed(clock);
    let _ = foundation_core::env::install(&ctx, |c| foundation_core::env::simulated(c, 9));
    ctx
}

fn sample_interaction(prompt: &str) -> ModelInteraction {
    ModelInteraction {
        system_prompt: Some(String::from("You are a test harness.")),
        soul: None,
        tools_shed: ToolDeclarations::default(),
        messages: vec![Messages::user(prompt)],
        chat_template: None,
        tool_choice: None,
    }
}

async fn drain_model_stream(
    stream: &mut foundation_ai::types::ModelStreamBox,
) -> (String, Vec<String>, Option<String>, bool) {
    let mut text = String::new();
    let mut tools = Vec::new();
    let mut error = None;
    let mut finished = false;
    loop {
        let item = std::future::poll_fn(|cx| match stream.next() {
            Some(Stream::Wait) => {
                let waker = cx.waker().clone();
                let _ = stream.wake_send(Box::new(move || waker.wake()));
                match stream.next() {
                    Some(Stream::Wait) => std::task::Poll::Pending,
                    other => std::task::Poll::Ready(other),
                }
            }
            other => std::task::Poll::Ready(other),
        })
        .await;

        match item {
            Some(Stream::Next(Messages::Assistant { content, .. })) => match content {
                ModelOutput::Text(t) => text.push_str(&t.content),
                ModelOutput::ToolCall { name, .. } => tools.push(name),
                _ => {}
            },
            Some(Stream::Pending(ModelState::Finished)) => {
                finished = true;
                break;
            }
            Some(Stream::Pending(ModelState::Error(err))) => {
                error = Some(err);
                break;
            }
            None => break,
            _ => {}
        }
    }
    (text, tools, error, finished)
}

#[test]
fn real_stdio_acp_streaming_and_provider_router_end_to_end() {
    let ctx = test_ctx();
    let config = AcpConfig::new(AcpHarnessKind::Custom {
        name: String::from("py-acp"),
        command: String::from("python3"),
        default_args: vec![
            String::from("-u"),
            String::from("-c"),
            MOCK_ACP_SERVER_NDJSON.to_string(),
        ],
    })
    .with_auth_mode(AcpAuthMode::HarnessManagedSubscription);

    let provider = AcpProvider::new(config, ctx).create(None).expect("create");
    let router = ProviderRouter::builder()
        .add_provider(Box::new(provider))
        .build();

    let model = router
        .get_model(&ModelId::from("acp:py-acp"))
        .expect("router resolves acp:py-acp");
    let mut stream = model
        .stream(sample_interaction("hello real stdio"), None)
        .expect("open stream");

    let (text, tools, err, finished) =
        futures_lite::future::block_on(drain_model_stream(&mut stream));
    assert!(err.is_none(), "unexpected error: {err:?}");
    assert!(finished);
    assert_eq!(text, "Hello from real stdio ACP!");
    assert_eq!(tools, vec![String::from("read_file")]);

    let usage = model.costing().expect("usage");
    assert!((usage.total_tokens - 20.0).abs() < f64::EPSILON);
}

#[test]
fn real_stdio_acp_content_length_framing_roundtrip() {
    let ctx = test_ctx();
    let config = AcpConfig::new(AcpHarnessKind::Custom {
        name: String::from("py-cl"),
        command: String::from("python3"),
        default_args: vec![
            String::from("-u"),
            String::from("-c"),
            MOCK_ACP_SERVER_CONTENT_LENGTH.to_string(),
        ],
    })
    .with_framing(AcpFramingMode::ContentLength)
    .with_auth_mode(AcpAuthMode::HarnessManagedSubscription);

    let provider = AcpProvider::new(config, ctx).create(None).expect("create");
    let model = provider
        .get_model(ModelId::from("acp:py-cl"))
        .expect("model");
    let messages =
        futures_lite::future::block_on(model.generate_async(sample_interaction("hi"), None))
            .expect("generate_async");

    let combined: String = messages
        .into_iter()
        .filter_map(|m| match m {
            Messages::Assistant {
                content: ModelOutput::Text(t),
                ..
            } => Some(t.content),
            _ => None,
        })
        .collect();
    assert_eq!(combined, "framed-ok");
}

#[test]
fn real_stdio_acp_isolates_environment_variables() {
    // Ambient env variables must never leak into the spawned ACP child process.
    let ctx = test_ctx();
    let config = AcpConfig::new(AcpHarnessKind::Custom {
        name: String::from("py-env"),
        command: String::from("python3"),
        default_args: vec![
            String::from("-u"),
            String::from("-c"),
            MOCK_ACP_SERVER_NDJSON.to_string(),
        ],
    })
    .with_auth_mode(AcpAuthMode::HarnessManagedSubscription)
    .with_env("ACP_TEST_MODE", "env_echo")
    .with_env("ALLOWED_VAR", "explicit-ok");

    let provider = AcpProvider::new(config, ctx).create(None).expect("create");
    let model = provider
        .get_model(ModelId::from("acp:py-env"))
        .expect("model");
    let messages =
        futures_lite::future::block_on(model.generate_async(sample_interaction("env"), None))
            .expect("generate_async");
    let combined: String = messages
        .into_iter()
        .filter_map(|m| match m {
            Messages::Assistant {
                content: ModelOutput::Text(t),
                ..
            } => Some(t.content),
            _ => None,
        })
        .collect();
    assert_eq!(combined, "leaked=False;allowed=explicit-ok");
}

#[test]
fn real_stdio_acp_cancel_and_timeout_leave_zero_zombie_processes() {
    // 1. Explicit cancellation cleans up the stalled child process.
    let ctx = test_ctx();
    let cancel_cfg = AcpConfig::new(AcpHarnessKind::Custom {
        name: String::from("py-stall-cancel"),
        command: String::from("python3"),
        default_args: vec![
            String::from("-u"),
            String::from("-c"),
            MOCK_ACP_SERVER_NDJSON.to_string(),
        ],
    })
    .with_auth_mode(AcpAuthMode::HarnessManagedSubscription)
    .with_env("ACP_TEST_MODE", "stall")
    .with_cancel_grace_ms(200);

    let cancel_provider = AcpProvider::new(cancel_cfg, ctx.clone())
        .create(None)
        .expect("create");
    let cancel_model = cancel_provider
        .get_model(ModelId::from("acp:py-stall-cancel"))
        .expect("model");
    let mut stream = cancel_model
        .open_stream(&sample_interaction("wait"), None)
        .expect("open");

    // Wait for first partial chunk via WakeableStream waker before cancelling.
    let got_partial =
        futures_lite::future::block_on(std::future::poll_fn(|cx| match stream.next() {
            Some(Stream::Next(_)) => std::task::Poll::Ready(true),
            Some(Stream::Wait) => {
                let waker = cx.waker().clone();
                let _ = stream.wake_send(Box::new(move || waker.wake()));
                match stream.next() {
                    Some(Stream::Next(_)) => std::task::Poll::Ready(true),
                    Some(Stream::Wait) => std::task::Poll::Pending,
                    _ => std::task::Poll::Ready(false),
                }
            }
            _ => std::task::Poll::Ready(false),
        }));
    assert!(got_partial, "expected partial chunk from stalled child");
    stream.cancel();
    drop(stream);

    let real_clock = Ctx::host().clock();
    let reap_deadline = real_clock.now() + Duration::from_secs(5);
    while cancel_provider.active_process_count() > 0 && real_clock.now() < reap_deadline {
        std::thread::yield_now();
    }
    assert_eq!(
        cancel_provider.active_process_count(),
        0,
        "cancelled child process must be reaped with zero zombies"
    );

    // 2. Timeout kills and reaps the stalled child process cleanly.
    let timeout_cfg = AcpConfig::new(AcpHarnessKind::Custom {
        name: String::from("py-stall-timeout"),
        command: String::from("python3"),
        default_args: vec![
            String::from("-u"),
            String::from("-c"),
            MOCK_ACP_SERVER_NDJSON.to_string(),
        ],
    })
    .with_auth_mode(AcpAuthMode::HarnessManagedSubscription)
    .with_env("ACP_TEST_MODE", "stall")
    .with_initialize_timeout_ms(250)
    .with_prompt_timeout_ms(250)
    .with_cancel_grace_ms(100);

    let timeout_provider = AcpProvider::new(timeout_cfg, ctx)
        .create(None)
        .expect("create");
    let timeout_model = timeout_provider
        .get_model(ModelId::from("acp:py-stall-timeout"))
        .expect("model");
    let mut timeout_stream = timeout_model
        .stream(sample_interaction("timeout"), None)
        .expect("stream");
    let (_text, _tools, err, finished) =
        futures_lite::future::block_on(drain_model_stream(&mut timeout_stream));
    assert!(!finished);
    let err_msg = err.expect("expected timeout error");
    assert!(
        err_msg.contains("timed out"),
        "expected timeout error, got: {err_msg}"
    );
    let timeout_reap_deadline = real_clock.now() + Duration::from_secs(5);
    while timeout_provider.active_process_count() > 0 && real_clock.now() < timeout_reap_deadline {
        std::thread::yield_now();
    }
    assert_eq!(timeout_provider.active_process_count(), 0);
}

#[test]
fn real_stdio_acp_crash_stderr_redacts_explicit_api_key() {
    let secret = "sk-real-child-secret-991122";
    let ctx = test_ctx();
    let cfg = AcpConfig::new(AcpHarnessKind::Custom {
        name: String::from("py-crash"),
        command: String::from("python3"),
        default_args: vec![
            String::from("-u"),
            String::from("-c"),
            MOCK_ACP_SERVER_NDJSON.to_string(),
        ],
    })
    .with_auth_mode(AcpAuthMode::explicit_api_key("TEST_ACP_KEY", secret))
    .with_env("ACP_TEST_MODE", "crash");

    let provider = AcpProvider::new(cfg, ctx).create(None).expect("create");
    let model = provider
        .get_model(ModelId::from("acp:py-crash"))
        .expect("model");
    let err =
        futures_lite::future::block_on(model.generate_async(sample_interaction("boom"), None))
            .expect_err("expected crash error")
            .to_string();

    assert!(
        !err.contains(secret),
        "secret leaked in stderr error: {err}"
    );
    assert!(
        err.contains("<redacted>"),
        "expected redaction marker in: {err}"
    );
}
