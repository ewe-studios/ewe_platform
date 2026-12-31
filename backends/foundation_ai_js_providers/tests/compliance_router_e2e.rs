//! Real three-layer end-to-end proof wiring official JavaScript (JS) Software Development Kits (SDKs),
//! a real `python3` Agent Client Protocol (ACP) `stdio` harness, and a real local loopback
//! Hypertext Transfer Protocol (HTTP) and Server-Sent Events (SSE) `Agent2Agent` (A2A) server
//! into ONE `foundation_ai::ProviderRouter` via `MultiLayerRouterBuilder` (`JsRouterPreset::FullThreeLayer`).

#[cfg(all(feature = "native-deno", not(target_arch = "wasm32")))]
mod three_layer_e2e {
    use std::io::{BufRead, BufReader, Read, Write};
    use std::net::{SocketAddr, TcpListener, TcpStream};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;
    use std::time::Duration;

    use foundation_ai::backends::a2a::{
        parse_a2a_sse_data, A2aAuthMode, A2aConfig, A2aError, A2aMessage, A2aProtocolPreference,
        A2aProvider, A2aTask, A2aTaskStream, A2aTransport, AgentCard,
    };
    use foundation_ai::backends::acp::{
        AcpAuthMode, AcpConfig, AcpHarnessKind, AcpProvider, SendWakeRegistry,
    };
    use foundation_ai::backends::compliance::{ComplianceError, CompliancePolicy, ProviderLayer};
    use foundation_ai::types::{
        Args, Messages, ModelId, ModelInteraction, ModelOutput, ModelState, Tool, ToolDeclarations,
        ToolDefinition,
    };
    use foundation_ai_js_providers::{
        AnthropicJsConfig, AnthropicJsProvider, JsProviderRuntime, JsRouterPreset,
        MultiLayerRouterBuilder, OpenAiJsConfig, OpenAiJsProvider, RuntimeConfig,
    };
    use foundation_context::Ctx;
    use foundation_core::valtron::{valtron_test, EventQueue, Stream};
    use serde_json::{json, Value};

    /// Real loopback TCP HTTP/1.1 + SSE `A2aTransport` talking directly to `LoopbackA2aServer`.
    struct LoopbackTcpA2aTransport {
        addr: SocketAddr,
    }

    impl LoopbackTcpA2aTransport {
        fn auth_header(config: &A2aConfig) -> Option<String> {
            match &config.auth_mode {
                Some(A2aAuthMode::BearerToken { token }) => {
                    Some(format!("Authorization: Bearer {}\r\n", token.expose()))
                }
                Some(A2aAuthMode::ApiKeyHeader { header, key }) => {
                    Some(format!("{header}: {}\r\n", key.expose()))
                }
                Some(A2aAuthMode::None) | None => None,
            }
        }
    }

    #[async_trait::async_trait]
    impl A2aTransport for LoopbackTcpA2aTransport {
        async fn fetch_agent_card(&self, config: &A2aConfig) -> Result<AgentCard, A2aError> {
            config.validate_for_discovery()?;
            let mut stream = TcpStream::connect(self.addr).map_err(|err| A2aError::Transport {
                message: err.to_string(),
            })?;
            let auth = Self::auth_header(config).unwrap_or_default();
            let req = format!(
                "GET {} HTTP/1.1\r\nHost: {}\r\n{auth}Connection: close\r\n\r\n",
                config.discovery_path, self.addr
            );
            stream
                .write_all(req.as_bytes())
                .map_err(|err| A2aError::Transport {
                    message: err.to_string(),
                })?;
            let mut raw = Vec::new();
            stream
                .read_to_end(&mut raw)
                .map_err(|err| A2aError::Transport {
                    message: err.to_string(),
                })?;
            let body_pos = raw
                .windows(4)
                .position(|w| w == b"\r\n\r\n")
                .ok_or_else(|| A2aError::ProtocolViolation {
                    message: String::from("malformed HTTP response"),
                })?;
            serde_json::from_slice::<AgentCard>(&raw[body_pos + 4..]).map_err(|err| {
                A2aError::InvalidAgentCard {
                    message: err.to_string(),
                }
            })
        }

        async fn send_task(
            &self,
            _config: &A2aConfig,
            _task_id: &str,
            _message: &A2aMessage,
        ) -> Result<A2aTask, A2aError> {
            Err(A2aError::ProtocolViolation {
                message: String::from("use stream_task in three-layer e2e test"),
            })
        }

        async fn stream_task(
            &self,
            config: &A2aConfig,
            task_id: &str,
            message: &A2aMessage,
        ) -> Result<A2aTaskStream, A2aError> {
            self.open_task_stream(config, task_id, message)
        }

        fn open_task_stream(
            &self,
            config: &A2aConfig,
            task_id: &str,
            message: &A2aMessage,
        ) -> Result<A2aTaskStream, A2aError> {
            config.validate_for_execution()?;
            let addr = self.addr;
            let rpc_path = config.rpc_path.clone();
            let auth = Self::auth_header(config).unwrap_or_default();
            let payload = serde_json::to_string(&json!({
                "jsonrpc": "2.0",
                "id": task_id,
                "method": "tasks/sendSubscribe",
                "params": {
                    "id": task_id,
                    "message": message,
                }
            }))
            .map_err(|err| A2aError::ProtocolViolation {
                message: err.to_string(),
            })?;

            let queue = EventQueue::bounded(config.queue_capacity);
            let producer_queue = queue.clone();
            let wake_registry = Arc::new(SendWakeRegistry::new());
            let producer_wake = Arc::clone(&wake_registry);

            let _ = std::thread::spawn(move || {
                let Ok(mut stream) = TcpStream::connect(addr) else {
                    let _ = producer_queue.push(Err(A2aError::Transport {
                        message: String::from("failed to connect to loopback A2A server"),
                    }));
                    let _ = producer_queue.close();
                    producer_wake.fire();
                    return;
                };
                let req = format!(
                    "POST {rpc_path} HTTP/1.1\r\nHost: {addr}\r\nContent-Type: application/json\r\nAccept: text/event-stream\r\n{auth}Content-Length: {}\r\nConnection: close\r\n\r\n{payload}",
                    payload.len()
                );
                if stream.write_all(req.as_bytes()).is_err() {
                    let _ = producer_queue.close();
                    producer_wake.fire();
                    return;
                }
                let mut reader = BufReader::new(stream);
                let mut line = String::new();
                loop {
                    line.clear();
                    let Ok(n) = reader.read_line(&mut line) else {
                        break;
                    };
                    if n == 0 || line == "\r\n" || line == "\n" {
                        break;
                    }
                }
                loop {
                    line.clear();
                    let Ok(n) = reader.read_line(&mut line) else {
                        break;
                    };
                    if n == 0 {
                        break;
                    }
                    if let Some(data) = line.trim().strip_prefix("data:") {
                        let parsed = parse_a2a_sse_data(data.trim());
                        let _ = producer_queue.push(parsed);
                        producer_wake.fire();
                    }
                }
                let _ = producer_queue.close();
                producer_wake.fire();
            });

            Ok(A2aTaskStream::from_queue(queue, wake_registry, config))
        }

        async fn get_task(&self, _config: &A2aConfig, _task_id: &str) -> Result<A2aTask, A2aError> {
            Err(A2aError::ProtocolViolation {
                message: String::from("unused in three-layer e2e test"),
            })
        }

        async fn cancel_task(
            &self,
            _config: &A2aConfig,
            _task_id: &str,
        ) -> Result<A2aTask, A2aError> {
            Err(A2aError::ProtocolViolation {
                message: String::from("unused in three-layer e2e test"),
            })
        }
    }

    const MOCK_ACP_PYTHON_HARNESS: &str = r#"
import json, os, sys

def send(obj):
    sys.stdout.write(json.dumps(obj) + "\n")
    sys.stdout.flush()

for raw in sys.stdin:
    raw = raw.strip()
    if not raw:
        continue
    msg = json.loads(raw)
    method = msg.get("method")
    req_id = msg.get("id")
    if method == "initialize":
        send({"jsonrpc": "2.0", "id": req_id, "result": {"protocolVersion": 1, "serverInfo": {"name": "py-three-layer-acp"}}})
    elif method == "session/new":
        send({"jsonrpc": "2.0", "id": req_id, "result": {"sessionId": "e2e-acp-session"}})
    elif method == "session/prompt":
        send({"jsonrpc": "2.0", "method": "session/update", "params": {"sessionId": "e2e-acp-session", "kind": "text_delta", "text": "Hello "}})
        send({"jsonrpc": "2.0", "method": "session/update", "params": {"sessionId": "e2e-acp-session", "kind": "text_delta", "text": "from real ACP harness!"}})
        send({"jsonrpc": "2.0", "method": "session/update", "params": {"sessionId": "e2e-acp-session", "kind": "tool_call", "id": "acp-call-1", "name": "inspect_repo", "arguments": {"path": "Cargo.toml"}}})
        send({"jsonrpc": "2.0", "method": "session/update", "params": {"sessionId": "e2e-acp-session", "kind": "usage", "input_tokens": 15, "output_tokens": 9, "total_tokens": 24}})
        send({"jsonrpc": "2.0", "id": req_id, "result": {"stopReason": "end_turn"}})
    elif method == "session/cancel":
        sys.exit(0)
"#;

    struct LoopbackJsSdkServer {
        addr: SocketAddr,
        stop: Arc<AtomicBool>,
        handle: Option<std::thread::JoinHandle<()>>,
    }

    impl LoopbackJsSdkServer {
        fn start() -> Self {
            let listener = TcpListener::bind("127.0.0.1:0").expect("bind js loopback");
            let addr = listener.local_addr().expect("js local addr");
            let stop = Arc::new(AtomicBool::new(false));
            let stop_flag = Arc::clone(&stop);

            let handle = std::thread::spawn(move || {
                for incoming in listener.incoming() {
                    if stop_flag.load(Ordering::SeqCst) {
                        break;
                    }
                    if let Ok(stream) = incoming {
                        let _ = std::thread::spawn(move || handle_js_connection(stream));
                    }
                }
            });

            Self {
                addr,
                stop,
                handle: Some(handle),
            }
        }

        fn base_url(&self) -> String {
            format!("http://127.0.0.1:{}", self.addr.port())
        }
    }

    impl Drop for LoopbackJsSdkServer {
        fn drop(&mut self) {
            self.stop.store(true, Ordering::SeqCst);
            let _ = TcpStream::connect(self.addr);
            if let Some(handle) = self.handle.take() {
                let _ = handle.join();
            }
        }
    }

    struct LoopbackA2aServer {
        addr: SocketAddr,
        base_url: String,
        stop: Arc<AtomicBool>,
        handle: Option<std::thread::JoinHandle<()>>,
    }

    impl LoopbackA2aServer {
        fn start(expected_bearer: &'static str) -> Self {
            let listener = TcpListener::bind("127.0.0.1:0").expect("bind a2a loopback");
            let addr = listener.local_addr().expect("a2a local addr");
            let base_url = format!("http://{addr}");
            let stop = Arc::new(AtomicBool::new(false));
            let stop_flag = Arc::clone(&stop);
            let card_url = base_url.clone();

            let handle = std::thread::spawn(move || {
                for incoming in listener.incoming() {
                    if stop_flag.load(Ordering::SeqCst) {
                        break;
                    }
                    if let Ok(stream) = incoming {
                        let url_copy = card_url.clone();
                        let _ = std::thread::spawn(move || {
                            handle_a2a_connection(stream, &url_copy, expected_bearer);
                        });
                    }
                }
            });

            Self {
                addr,
                base_url,
                stop,
                handle: Some(handle),
            }
        }
    }

    impl Drop for LoopbackA2aServer {
        fn drop(&mut self) {
            self.stop.store(true, Ordering::SeqCst);
            let _ = TcpStream::connect(self.addr);
            if let Some(handle) = self.handle.take() {
                let _ = handle.join();
            }
        }
    }

    type HttpReq = (String, String, Vec<(String, String)>, Vec<u8>);

    fn read_http_request(stream: &mut TcpStream) -> Option<HttpReq> {
        let _ = stream.set_nonblocking(false);
        let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
        let mut buf = Vec::new();
        let mut tmp = [0u8; 4096];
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

    fn write_json(stream: &mut TcpStream, status: u16, body: &str) {
        let resp = format!(
            "HTTP/1.1 {status} Status\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        let _ = stream.write_all(resp.as_bytes());
        let _ = stream.flush();
        let _ = stream.shutdown(std::net::Shutdown::Write);
    }

    fn write_chunked_sse(stream: &mut TcpStream, frames: &[String]) {
        let head = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n";
        let _ = stream.write_all(head.as_bytes());
        for frame in frames {
            let chunk = format!("{:x}\r\n{frame}\r\n", frame.len());
            let _ = stream.write_all(chunk.as_bytes());
            let _ = stream.flush();
        }
        let _ = stream.write_all(b"0\r\n\r\n");
        let _ = stream.flush();
        let _ = stream.shutdown(std::net::Shutdown::Write);
    }

    fn handle_js_connection(mut stream: TcpStream) {
        let Some((_method, path, headers, _body)) = read_http_request(&mut stream) else {
            return;
        };
        let all_headers_lower: String = headers
            .iter()
            .map(|(k, v)| format!("{}: {}", k.to_ascii_lowercase(), v.to_ascii_lowercase()))
            .collect::<Vec<_>>()
            .join("\n");

        if path.starts_with("/v1/messages") {
            if all_headers_lower.contains("sk-ant-e2e-bad-secret") {
                write_json(
                    &mut stream,
                    401,
                    r#"{"type":"error","error":{"type":"authentication_error","message":"denied sk-ant-e2e-bad-secret"}}"#,
                );
                return;
            }
            let frames = vec![
                "event: message_start\ndata: {\"type\":\"message_start\",\"message\":{\"id\":\"msg_3layer\",\"type\":\"message\",\"role\":\"assistant\",\"model\":\"claude-sonnet-4-6\",\"content\":[],\"stop_reason\":null,\"stop_sequence\":null,\"usage\":{\"input_tokens\":14,\"output_tokens\":1}}}\n\n".to_string(),
                "event: content_block_start\ndata: {\"type\":\"content_block_start\",\"index\":0,\"content_block\":{\"type\":\"text\",\"text\":\"\"}}\n\n".to_string(),
                "event: content_block_delta\ndata: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"text_delta\",\"text\":\"Layer 1 \"}}\n\n".to_string(),
                "event: content_block_delta\ndata: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"text_delta\",\"text\":\"Anthropic OK\"}}\n\n".to_string(),
                "event: content_block_stop\ndata: {\"type\":\"content_block_stop\",\"index\":0}\n\n".to_string(),
                "event: content_block_start\ndata: {\"type\":\"content_block_start\",\"index\":1,\"content_block\":{\"type\":\"tool_use\",\"id\":\"toolu_3layer\",\"name\":\"lookup_weather\",\"input\":{}}}\n\n".to_string(),
                "event: content_block_delta\ndata: {\"type\":\"content_block_delta\",\"index\":1,\"delta\":{\"type\":\"input_json_delta\",\"partial_json\":\"{\\\"city\\\":\\\"Abuja\\\"}\"}}\n\n".to_string(),
                "event: content_block_stop\ndata: {\"type\":\"content_block_stop\",\"index\":1}\n\n".to_string(),
                "event: message_delta\ndata: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"tool_use\",\"stop_sequence\":null},\"usage\":{\"output_tokens\":8}}\n\n".to_string(),
                "event: message_stop\ndata: {\"type\":\"message_stop\"}\n\n".to_string(),
            ];
            write_chunked_sse(&mut stream, &frames);
            return;
        }

        if path.starts_with("/v1/chat/completions") {
            let frames = vec![
                "data: {\"id\":\"chatcmpl_3layer\",\"object\":\"chat.completion.chunk\",\"created\":1700000000,\"model\":\"gpt-4.1\",\"choices\":[{\"index\":0,\"delta\":{\"role\":\"assistant\",\"content\":\"Layer 1 \"},\"finish_reason\":null}]}\n\n".to_string(),
                "data: {\"id\":\"chatcmpl_3layer\",\"object\":\"chat.completion.chunk\",\"created\":1700000000,\"model\":\"gpt-4.1\",\"choices\":[{\"index\":0,\"delta\":{\"content\":\"OpenAI OK\"},\"finish_reason\":null}]}\n\n".to_string(),
                "data: {\"id\":\"chatcmpl_3layer\",\"object\":\"chat.completion.chunk\",\"created\":1700000000,\"model\":\"gpt-4.1\",\"choices\":[{\"index\":0,\"delta\":{\"tool_calls\":[{\"index\":0,\"id\":\"call_3layer_oa\",\"type\":\"function\",\"function\":{\"name\":\"lookup_weather\",\"arguments\":\"{\\\"city\\\":\\\"Kigali\\\"}\"}}]},\"finish_reason\":\"tool_calls\"}]}\n\n".to_string(),
                "data: {\"id\":\"chatcmpl_3layer\",\"object\":\"chat.completion.chunk\",\"created\":1700000000,\"model\":\"gpt-4.1\",\"choices\":[],\"usage\":{\"prompt_tokens\":18,\"completion_tokens\":7,\"total_tokens\":25}}\n\n".to_string(),
                "data: [DONE]\n\n".to_string(),
            ];
            write_chunked_sse(&mut stream, &frames);
            return;
        }

        write_json(&mut stream, 404, r#"{"error":"not found"}"#);
    }

    fn handle_a2a_connection(mut stream: TcpStream, card_url: &str, expected_bearer: &str) {
        let Some((method, path, headers, body)) = read_http_request(&mut stream) else {
            return;
        };
        if method == "GET" && path == "/.well-known/agent.json" {
            let card = json!({
                "name": "three-layer-agent",
                "description": "Real loopback A2A remote agent for Story 05",
                "url": card_url,
                "version": "1.0.0",
                "capabilities": {
                    "streaming": true,
                    "pushNotifications": false,
                    "stateTransitionHistory": true
                },
                "skills": [
                    {
                        "id": "architecture-audit",
                        "name": "Architecture Audit",
                        "description": "Audits multi-layer setups",
                        "tags": ["compliance"],
                        "examples": []
                    }
                ]
            });
            write_json(&mut stream, 200, &card.to_string());
            return;
        }

        let auth_ok = headers
            .iter()
            .any(|(k, v)| k.eq_ignore_ascii_case("authorization") && v == expected_bearer);
        if !auth_ok {
            let received = headers
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case("authorization"))
                .map_or("none", |(_, v)| v.as_str());
            write_json(
                &mut stream,
                401,
                &format!(r#"{{"error":"unauthorized {received}"}}"#),
            );
            return;
        }

        let rpc: Value = serde_json::from_slice(&body).unwrap_or_default();
        let rpc_method = rpc.get("method").and_then(Value::as_str).unwrap_or("");
        let rpc_id = rpc.get("id").cloned().unwrap_or_else(|| json!("1"));
        let task_id = rpc
            .pointer("/params/id")
            .and_then(Value::as_str)
            .unwrap_or("task-3layer");

        if rpc_method == "tasks/sendSubscribe" {
            write_a2a_sse_events(&mut stream, &rpc_id, task_id);
            return;
        }

        write_json(&mut stream, 404, r#"{"error":"unsupported method"}"#);
    }

    fn write_a2a_sse_events(stream: &mut TcpStream, rpc_id: &Value, task_id: &str) {
        let head = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-cache\r\nConnection: close\r\n\r\n";
        let _ = stream.write_all(head.as_bytes());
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
                        "parts": [{ "type": "text", "text": "Layer 3 " }],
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
                        "parts": [{ "type": "text", "text": "A2A Remote OK" }],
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
            std::thread::yield_now();
        }
        let _ = stream.shutdown(std::net::Shutdown::Write);
    }

    fn weather_interaction() -> ModelInteraction {
        let tool = Tool::SingleCommand(Box::new(ToolDefinition {
            name: "lookup_weather".to_string(),
            category: "weather".to_string(),
            description: "Look up city weather".to_string(),
            arguments: Args::from_value(json!({
                "type": "object",
                "properties": { "city": { "type": "string" } },
                "required": ["city"]
            })),
            returns: None,
        }));
        ModelInteraction {
            system_prompt: Some("Be concise.".to_string()),
            soul: None,
            tools_shed: ToolDeclarations {
                shed: None,
                tools: vec![tool],
            },
            messages: vec![Messages::user("Report status across all three layers.")],
            chat_template: None,
            tool_choice: None,
        }
    }

    async fn drain_model_stream(
        mut stream: foundation_ai::types::ModelStreamBox,
    ) -> (String, Vec<(String, String)>, Option<f64>, bool) {
        let mut text = String::new();
        let mut tool_calls = Vec::new();
        let mut total_tokens = None;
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
                    ModelOutput::ToolCall {
                        name, arguments, ..
                    } => {
                        let detail = arguments
                            .and_then(|m| {
                                m.get("city")
                                    .or_else(|| m.get("path"))
                                    .and_then(|v| v.as_str().map(str::to_string))
                            })
                            .unwrap_or_default();
                        tool_calls.push((name, detail));
                    }
                    _ => {}
                },
                Some(Stream::Pending(ModelState::GeneratingTokens(Some(usage)))) => {
                    total_tokens = Some(usage.total_tokens);
                }
                Some(Stream::Pending(ModelState::Finished)) => {
                    finished = true;
                    break;
                }
                Some(Stream::Pending(ModelState::Error(err))) => {
                    panic!("unexpected model stream error: {err}");
                }
                Some(_) => {}
                None => break,
            }
        }
        (text, tool_calls, total_tokens, finished)
    }

    #[valtron_test]
    async fn real_three_layer_full_preset_routes_and_streams_through_one_provider_router() {
        let js_server = LoopbackJsSdkServer::start();
        let js_base = js_server.base_url();
        let a2a_secret = "tok-a2a-three-layer-e2e-778899";
        let a2a_server = LoopbackA2aServer::start("Bearer tok-a2a-three-layer-e2e-778899");

        let ctx = Ctx::host();
        let runtime = Arc::new(
            JsProviderRuntime::native(RuntimeConfig::default(), ctx.clone())
                .expect("native deno runtime"),
        );

        // Layer 1: Real official JS SDK providers (Anthropic + OpenAI) on embedded V8.
        let anth_secret = "sk-ant-three-layer-e2e-112233";
        let openai_secret = "sk-openai-three-layer-e2e-445566";
        let anth = AnthropicJsProvider::new(
            Arc::clone(&runtime),
            ctx.clone(),
            AnthropicJsConfig::api_key(anth_secret).with_loopback_base_url(&js_base),
        )
        .expect("anthropic js provider");
        let openai = OpenAiJsProvider::new(
            Arc::clone(&runtime),
            ctx.clone(),
            OpenAiJsConfig::api_key(openai_secret).with_loopback_base_url(format!("{js_base}/v1")),
        )
        .expect("openai js provider");

        // Layer 2: Real python3 child-process ACP JSON-RPC 2.0 stdio harness.
        let acp_secret = "sk-acp-three-layer-e2e-665544";
        let acp_cfg = AcpConfig::new(AcpHarnessKind::Custom {
            name: String::from("py-three-layer"),
            command: String::from("python3"),
            default_args: vec![
                String::from("-u"),
                String::from("-c"),
                MOCK_ACP_PYTHON_HARNESS.to_string(),
            ],
        })
        .with_auth_mode(AcpAuthMode::explicit_api_key("ACP_E2E_KEY", acp_secret));
        let acp = AcpProvider::new(acp_cfg, ctx.clone());

        // Layer 3: Real loopback HTTP/SSE A2A remote agent with live Agent Card discovery.
        let a2a_cfg = A2aConfig::new(&a2a_server.base_url)
            .with_auth_mode(A2aAuthMode::bearer_token(a2a_secret))
            .with_protocol(A2aProtocolPreference::HttpJsonRpcSse);
        let a2a_transport = Arc::new(LoopbackTcpA2aTransport {
            addr: a2a_server.addr,
        });
        let a2a = A2aProvider::with_transport(a2a_cfg, a2a_transport, ctx.clone());
        let discovered_card = a2a
            .discover_agent_card()
            .await
            .expect("live A2A Agent Card discovery");
        assert_eq!(discovered_card.name, "three-layer-agent");
        assert!(discovered_card.capabilities.streaming);

        // Wire ALL THREE REAL LAYERS into ONE ProviderRouter via MultiLayerRouterBuilder.
        let policy = CompliancePolicy::default().with_min_credential_length(8);
        let built = MultiLayerRouterBuilder::new(JsRouterPreset::FullThreeLayer)
            .with_policy(policy)
            .with_anthropic_js(anth)
            .with_openai_js(openai)
            .with_acp_provider(acp)
            .with_a2a_provider(a2a)
            .with_primary_model("claude-sonnet-4-6")
            .with_memory_model("gpt-4.1")
            .with_fallback_model("a2a:three-layer-agent")
            .build()
            .expect("FullThreeLayer compliance build must succeed");

        assert!(built.audit.is_approved());
        assert!(built.audit.zero_cli_token_extraction_verified);
        assert_eq!(built.audit.provider_count(), 4);
        assert_eq!(
            built.audit.layers_covered(),
            vec![
                ProviderLayer::JsSdk,
                ProviderLayer::AcpHarness,
                ProviderLayer::A2aRemoteAgent,
            ]
        );
        let audit_debug = format!("{:?}", built.audit);
        for secret in [anth_secret, openai_secret, acp_secret, a2a_secret] {
            assert!(
                !audit_debug.contains(secret),
                "secret leaked in ComplianceAuditReport debug output"
            );
        }

        let router = built.router;

        // Route 1a: Layer 1 Anthropic JS SDK through unified ProviderRouter.
        let claude = router
            .get_model(&ModelId::from("claude-sonnet-4-6"))
            .expect("route claude-sonnet-4-6");
        let stream = claude
            .stream(weather_interaction(), None)
            .expect("claude stream");
        let (text, calls, tokens, finished) = drain_model_stream(stream).await;
        assert_eq!(text, "Layer 1 Anthropic OK");
        assert_eq!(
            calls,
            vec![("lookup_weather".to_string(), "Abuja".to_string())]
        );
        assert_eq!(tokens, Some(22.0));
        assert!(finished);

        // Route 1b: Layer 1 OpenAI JS SDK through unified ProviderRouter.
        let gpt = router
            .get_model(&ModelId::from("gpt-4.1"))
            .expect("route gpt-4.1");
        let stream = gpt.stream(weather_interaction(), None).expect("gpt stream");
        let (text, calls, tokens, finished) = drain_model_stream(stream).await;
        assert_eq!(text, "Layer 1 OpenAI OK");
        assert_eq!(
            calls,
            vec![("lookup_weather".to_string(), "Kigali".to_string())]
        );
        assert_eq!(tokens, Some(25.0));
        assert!(finished);

        // Route 2: Layer 2 real python3 ACP stdio harness through unified ProviderRouter.
        let acp_model = router
            .get_model(&ModelId::from("acp:py-three-layer"))
            .expect("route acp:py-three-layer");
        let stream = acp_model
            .stream(weather_interaction(), None)
            .expect("acp stream");
        let (text, calls, tokens, finished) = drain_model_stream(stream).await;
        assert_eq!(text, "Hello from real ACP harness!");
        assert_eq!(
            calls,
            vec![("inspect_repo".to_string(), "Cargo.toml".to_string())]
        );
        assert_eq!(tokens, Some(24.0));
        assert!(finished);

        // Route 3: Layer 3 real loopback HTTP/SSE A2A remote agent through unified ProviderRouter.
        let a2a_model = router
            .get_model(&ModelId::from("a2a:three-layer-agent"))
            .expect("route a2a:three-layer-agent");
        let stream = a2a_model
            .stream(weather_interaction(), None)
            .expect("a2a stream");
        let (text, _calls, _tokens, finished) = drain_model_stream(stream).await;
        assert_eq!(text, "Layer 3 A2A Remote OK");
        assert!(finished);

        // Verify fail-closed rejection and zero secret leakage on bad JS credential path.
        let forbidden_secret = "sk-ant-forbidden-leak-check-1234";
        let bad_cfg =
            AnthropicJsConfig::api_key(format!("~/.claude/.credentials.json:{forbidden_secret}"))
                .with_provider_id("anthropic-forbidden-e2e")
                .with_loopback_base_url(&js_base);
        let err = MultiLayerRouterBuilder::official_cloud_sdks()
            .with_anthropic_js_config(Arc::clone(&runtime), ctx, bad_cfg)
            .build()
            .err()
            .expect("forbidden CLI path must fail closed");
        assert!(matches!(
            err,
            ComplianceError::ForbiddenCredentialOrigin {
                layer: ProviderLayer::JsSdk,
                ..
            }
        ));
        let err_display = err.to_string();
        let err_debug = format!("{err:?}");
        assert!(!err_display.contains(forbidden_secret));
        assert!(!err_debug.contains(forbidden_secret));
    }
}
