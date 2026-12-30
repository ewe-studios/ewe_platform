//! Integration tests driving a real local loopback TCP HTTP/SSE A2A agent server.

#![cfg(all(feature = "multi", not(target_family = "wasm")))]

use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use foundation_ai::backends::a2a::{
    A2aAuthMode, A2aConfig, A2aError, A2aMessage, A2aProtocolPreference, A2aProvider,
    A2aStreamEvent, A2aTaskState, FoundationNetioA2aTransport,
};
use foundation_ai::types::{
    Messages, ModelId, ModelInteraction, ModelOutput, ModelProvider, ModelState, ProviderRouter,
    ToolDeclarations,
};
use foundation_context::Ctx;
use foundation_core::valtron::{SimulatedClock, Stream};
use foundation_netio::HttpClientBuilder;
use serde_json::{json, Value};

fn test_ctx() -> Ctx {
    let clock = Arc::new(SimulatedClock::new(Duration::from_secs(1234)));
    let ctx = Ctx::fixed(clock);
    let _ = foundation_core::env::install(&ctx, |c| foundation_core::env::simulated(c, 55));
    ctx
}

fn sample_interaction(text: &str) -> ModelInteraction {
    ModelInteraction {
        system_prompt: None,
        soul: None,
        tools_shed: ToolDeclarations::default(),
        messages: vec![Messages::user(text)],
        chat_template: None,
        tool_choice: None,
    }
}

struct MockA2aServer {
    base_url: String,
    stop: Arc<AtomicBool>,
    handle: Option<std::thread::JoinHandle<()>>,
}

impl Drop for MockA2aServer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        let _ = std::net::TcpStream::connect(self.base_url.trim_start_matches("http://"));
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

impl MockA2aServer {
    #[allow(clippy::too_many_lines)]
    fn start(use_fallback_card: bool, expected_auth: &'static str) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback");
        let addr = listener.local_addr().expect("local addr");
        let base_url = format!("http://{addr}");
        let stop = Arc::new(AtomicBool::new(false));
        let stop_bg = Arc::clone(&stop);
        let base_for_card = base_url.clone();

        let handle = std::thread::spawn(move || {
            for incoming in listener.incoming() {
                if stop_bg.load(Ordering::SeqCst) {
                    break;
                }
                let Ok(mut stream) = incoming else {
                    continue;
                };
                let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
                let Some((method, path, headers, body)) = read_http_request(&mut stream) else {
                    continue;
                };

                if method == "GET" && path == "/.well-known/agent.json" {
                    if use_fallback_card {
                        write_http_response(
                            &mut stream,
                            404,
                            "application/json",
                            r#"{"error":"not found"}"#,
                        );
                    } else {
                        let card = json!({
                            "name": "loopback-agent",
                            "description": "Local loopback A2A test agent",
                            "url": base_for_card,
                            "version": "1.0.0",
                            "capabilities": {
                                "streaming": true,
                                "pushNotifications": false,
                                "stateTransitionHistory": true
                            },
                            "skills": [
                                {
                                    "id": "code-review",
                                    "name": "Code Review",
                                    "description": "Reviews code changes",
                                    "tags": ["rust"],
                                    "examples": []
                                }
                            ]
                        });
                        write_http_response(
                            &mut stream,
                            200,
                            "application/json",
                            &card.to_string(),
                        );
                    }
                    continue;
                }

                if method == "GET" && path == "/.well-known/agent-card.json" {
                    let card = json!({
                        "name": "fallback-loopback-agent",
                        "description": "Served from fallback path",
                        "url": base_for_card,
                        "version": "1.0.0",
                        "capabilities": { "streaming": true },
                        "skills": []
                    });
                    write_http_response(&mut stream, 200, "application/json", &card.to_string());
                    continue;
                }

                if method == "GET" && path == "/.well-known/huge-card.json" {
                    let huge = format!(
                        "{{\"name\":\"{}\",\"url\":\"{base_for_card}\"}}",
                        "a".repeat(2048)
                    );
                    write_http_response(&mut stream, 200, "application/json", &huge);
                    continue;
                }

                // Require matching auth header on POST RPC routes.
                let auth_ok = headers
                    .iter()
                    .any(|(k, v)| k.eq_ignore_ascii_case("authorization") && v == expected_auth);
                if !auth_ok {
                    let received = headers
                        .iter()
                        .find(|(k, _)| k.eq_ignore_ascii_case("authorization"))
                        .map_or("none", |(_, v)| v.as_str());
                    write_http_response(
                        &mut stream,
                        401,
                        "application/json",
                        &format!(
                            r#"{{"error":"unauthorized sent {received} expected {expected_auth}"}}"#
                        ),
                    );
                    continue;
                }

                let rpc: Value = serde_json::from_slice(&body).unwrap_or_default();
                let rpc_method = rpc.get("method").and_then(Value::as_str).unwrap_or("");
                let rpc_id = rpc.get("id").cloned().unwrap_or_else(|| json!("1"));
                let task_id = rpc
                    .pointer("/params/id")
                    .and_then(Value::as_str)
                    .unwrap_or("task-1");

                match rpc_method {
                    "tasks/send" => {
                        let resp = json!({
                            "jsonrpc": "2.0",
                            "id": rpc_id,
                            "result": {
                                "id": task_id,
                                "status": {
                                    "state": "completed",
                                    "message": {
                                        "role": "agent",
                                        "parts": [{ "type": "text", "text": "Loopback unary reply" }]
                                    }
                                },
                                "artifacts": []
                            }
                        });
                        write_http_response(
                            &mut stream,
                            200,
                            "application/json",
                            &resp.to_string(),
                        );
                    }
                    "tasks/sendSubscribe" => {
                        let header = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-cache\r\nConnection: close\r\n\r\n";
                        let _ = stream.write_all(header.as_bytes());
                        let _ = stream.flush();

                        let events = [
                            json!({
                                "jsonrpc": "2.0",
                                "id": rpc_id,
                                "result": {
                                    "id": task_id,
                                    "status": { "state": "working" },
                                    "final": false
                                }
                            }),
                            json!({
                                "jsonrpc": "2.0",
                                "id": rpc_id,
                                "result": {
                                    "id": task_id,
                                    "artifact": {
                                        "index": 0,
                                        "parts": [{ "type": "text", "text": "Hello " }],
                                        "append": false,
                                        "lastChunk": false
                                    }
                                }
                            }),
                            json!({
                                "jsonrpc": "2.0",
                                "id": rpc_id,
                                "result": {
                                    "id": task_id,
                                    "artifact": {
                                        "index": 0,
                                        "parts": [{ "type": "text", "text": "loopback SSE!" }],
                                        "append": true,
                                        "lastChunk": true
                                    }
                                }
                            }),
                            json!({
                                "jsonrpc": "2.0",
                                "id": rpc_id,
                                "result": {
                                    "id": task_id,
                                    "status": { "state": "completed" },
                                    "final": true
                                }
                            }),
                        ];
                        for ev in events {
                            let frame = format!("data: {ev}\n\n");
                            let _ = stream.write_all(frame.as_bytes());
                            let _ = stream.flush();
                            std::thread::sleep(Duration::from_millis(5));
                        }
                    }
                    "tasks/get" => {
                        let resp = json!({
                            "jsonrpc": "2.0",
                            "id": rpc_id,
                            "result": {
                                "id": task_id,
                                "status": { "state": "working" },
                                "artifacts": []
                            }
                        });
                        write_http_response(
                            &mut stream,
                            200,
                            "application/json",
                            &resp.to_string(),
                        );
                    }
                    "tasks/cancel" => {
                        let resp = json!({
                            "jsonrpc": "2.0",
                            "id": rpc_id,
                            "result": {
                                "id": task_id,
                                "status": { "state": "canceled" },
                                "artifacts": []
                            }
                        });
                        write_http_response(
                            &mut stream,
                            200,
                            "application/json",
                            &resp.to_string(),
                        );
                    }
                    _ => {
                        write_http_response(
                            &mut stream,
                            404,
                            "application/json",
                            r#"{"error":"unknown method"}"#,
                        );
                    }
                }
            }
        });

        Self {
            base_url,
            stop,
            handle: Some(handle),
        }
    }
}

type ParsedHttpRequest = (String, String, Vec<(String, String)>, Vec<u8>);

fn read_http_request(stream: &mut std::net::TcpStream) -> Option<ParsedHttpRequest> {
    let mut buf = Vec::new();
    let mut tmp = [0u8; 1024];
    let header_end = loop {
        let n = stream.read(&mut tmp).ok()?;
        if n == 0 {
            return None;
        }
        buf.extend_from_slice(&tmp[..n]);
        if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            break pos;
        }
    };
    let head = std::str::from_utf8(&buf[..header_end]).ok()?;
    let mut lines = head.split("\r\n");
    let req_line = lines.next()?;
    let mut parts = req_line.split_whitespace();
    let method = parts.next()?.to_string();
    let path = parts.next()?.to_string();
    let mut headers = Vec::new();
    let mut content_length = 0usize;
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            let key = k.trim().to_string();
            let val = v.trim().to_string();
            if key.eq_ignore_ascii_case("content-length") {
                content_length = val.parse().unwrap_or(0);
            }
            headers.push((key, val));
        }
    }
    let mut body = buf[header_end + 4..].to_vec();
    while body.len() < content_length {
        let n = stream.read(&mut tmp).ok()?;
        if n == 0 {
            break;
        }
        body.extend_from_slice(&tmp[..n]);
    }
    body.truncate(content_length);
    Some((method, path, headers, body))
}

fn write_http_response(
    stream: &mut std::net::TcpStream,
    status: u16,
    content_type: &str,
    body: &str,
) {
    let reason = match status {
        200 => "OK",
        401 => "Unauthorized",
        404 => "Not Found",
        _ => "Error",
    };
    let resp = format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let _ = stream.write_all(resp.as_bytes());
    let _ = stream.flush();
}

#[foundation_core::valtron::valtron_test]
async fn real_loopback_a2a_discovery_tasks_sse_and_router() {
    let token = "tok-loopback-secret-424242";
    let server = MockA2aServer::start(false, "Bearer tok-loopback-secret-424242");
    let ctx = test_ctx();

    let config = A2aConfig::new(&server.base_url)
        .with_auth_mode(A2aAuthMode::bearer_token(token))
        .with_protocol(A2aProtocolPreference::ConnectRpc);

    let net_client = HttpClientBuilder::new()
        .connect_timeout(Duration::from_secs(5))
        .read_timeout(Duration::from_secs(10))
        .build();
    let transport = Arc::new(FoundationNetioA2aTransport::new(Arc::clone(&net_client)));

    // Verify ConnectRPC H1Transport and JsonCodec ClientOptions interop build cleanly.
    let _connect_transport = transport.connect_h1_transport();
    let _connect_opts = transport.connect_client_options(&config);

    let provider = A2aProvider::with_transport(config, transport, ctx)
        .create(None)
        .expect("create provider");

    // 1. Real Agent Card discovery on /.well-known/agent.json
    let card = provider.discover_agent_card().await.expect("discover card");
    assert_eq!(card.name, "loopback-agent");
    assert!(card.capabilities.streaming);
    assert_eq!(card.skills.len(), 1);
    assert_eq!(card.skills[0].id, "code-review");

    // 2. Real unary tasks/send
    let unary = provider
        .send_task("task-unary-1", A2aMessage::user_text("review this"))
        .await
        .expect("send_task");
    assert_eq!(unary.status.state, A2aTaskState::Completed);
    assert_eq!(unary.extract_text(), "Loopback unary reply");

    // 3. Real async streaming tasks/sendSubscribe via send_sse_async
    let mut sse_stream = provider
        .stream_task("task-sse-1", A2aMessage::user_text("stream this"))
        .await
        .expect("stream_task");
    let mut streamed_text = String::new();
    let mut saw_completed = false;
    while let Some(ev) = sse_stream.next_event().await {
        match ev.expect("valid SSE event") {
            A2aStreamEvent::ArtifactUpdate { artifact, .. } => {
                streamed_text.push_str(&artifact.extract_text());
            }
            A2aStreamEvent::StatusUpdate { status, .. } => {
                if status.state == A2aTaskState::Completed {
                    saw_completed = true;
                }
            }
        }
    }
    assert_eq!(streamed_text, "Hello loopback SSE!");
    assert!(saw_completed);

    // 4. Real tasks/get and tasks/cancel
    let fetched = provider.get_task("task-sse-1").await.expect("get_task");
    assert_eq!(fetched.status.state, A2aTaskState::Working);
    let canceled = provider
        .cancel_task("task-sse-1")
        .await
        .expect("cancel_task");
    assert_eq!(canceled.status.state, A2aTaskState::Canceled);

    // 5. ProviderRouter + Model::stream (ModelStreamBox) end-to-end
    let router = ProviderRouter::builder()
        .add_provider(Box::new(provider))
        .build();
    let model = router
        .get_model(&ModelId::from("a2a:loopback-agent"))
        .expect("router resolves a2a:loopback-agent");
    let mut model_stream = model
        .stream(sample_interaction("stream via model"), None)
        .expect("model.stream");

    let mut model_text = String::new();
    let mut model_finished = false;
    loop {
        let item = std::future::poll_fn(|cx| match model_stream.next() {
            Some(Stream::Wait) => {
                let waker = cx.waker().clone();
                let _ = model_stream.wake_send(Box::new(move || waker.wake()));
                match model_stream.next() {
                    Some(Stream::Wait) => std::task::Poll::Pending,
                    other => std::task::Poll::Ready(other),
                }
            }
            other => std::task::Poll::Ready(other),
        })
        .await;
        match item {
            Some(Stream::Next(Messages::Assistant {
                content: ModelOutput::Text(t),
                ..
            })) => model_text.push_str(&t.content),
            Some(Stream::Pending(ModelState::Finished)) => {
                model_finished = true;
                break;
            }
            Some(Stream::Pending(ModelState::Error(err))) => {
                panic!("unexpected model stream error: {err}");
            }
            None => break,
            _ => {}
        }
    }
    assert_eq!(model_text, "Hello loopback SSE!");
    assert!(model_finished);
}

#[foundation_core::valtron::valtron_test]
async fn real_loopback_a2a_fallback_card_and_size_and_redaction_checks() {
    let server = MockA2aServer::start(true, "Bearer expected-secret-777777");
    let ctx = test_ctx();

    // 1. Primary 404 -> fallback /.well-known/agent-card.json with explicit public discovery opt-in
    let fallback_cfg = A2aConfig::new(&server.base_url)
        .with_auth_mode(A2aAuthMode::None)
        .with_allow_unauthenticated_discovery(true);
    let fallback_provider = A2aProvider::new(fallback_cfg, ctx.clone());
    let card = fallback_provider
        .discover_agent_card()
        .await
        .expect("fallback discovery");
    assert_eq!(card.name, "fallback-loopback-agent");

    // 2. Oversized card rejected cleanly
    let tiny_cfg = A2aConfig::new(&server.base_url)
        .with_discovery_path("/.well-known/huge-card.json")
        .with_auth_mode(A2aAuthMode::None)
        .with_allow_unauthenticated_discovery(true)
        .with_max_card_bytes(128);
    let tiny_provider = A2aProvider::new(tiny_cfg, ctx.clone());
    let oversize = tiny_provider.discover_agent_card().await.unwrap_err();
    assert!(matches!(oversize, A2aError::CardTooLarge { limit: 128 }));

    // 3. Unauthorized 401 error redacts secret from returned error body
    let bad_token = "wrong-secret-token-888888";
    let unauth_cfg =
        A2aConfig::new(&server.base_url).with_auth_mode(A2aAuthMode::bearer_token(bad_token));
    let unauth_provider = A2aProvider::new(unauth_cfg, ctx);
    let err = unauth_provider
        .send_task("t-unauth", A2aMessage::user_text("nope"))
        .await
        .unwrap_err()
        .to_string();
    assert!(
        !err.contains(bad_token),
        "secret leaked in HTTP error: {err}"
    );
    assert!(
        !err.contains("expected-secret-777777"),
        "server echo leaked: {err}"
    );
}
