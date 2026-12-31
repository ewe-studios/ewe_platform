//! End-to-end integration tests for `AnthropicJsProvider`, `OpenAiJsProvider`,
//! and `GeminiJsProvider` via `foundation_ai::Model::stream` (`ModelStreamBox`)
//! and `foundation_ai::ProviderRouter`.
//!
//! On native targets with `native-deno`, these tests execute the REAL bundled
//! `@anthropic-ai/sdk`, `openai`, and `@google/genai/web` libraries inside
//! embedded V8 against a live local loopback HTTP/1.1 Server-Sent Events (SSE)
//! server.

#[cfg(all(feature = "native-deno", not(target_arch = "wasm32")))]
mod native_sdk_e2e {
    use std::io::{Read, Write};
    use std::net::{SocketAddr, TcpListener, TcpStream};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    use foundation_ai::types::{
        Args, Messages, Model, ModelId, ModelInteraction, ModelOutput, ModelProvider, ModelState,
        ProviderRouter, Tool, ToolDeclarations, ToolDefinition,
    };
    use foundation_ai_js_providers::{
        AnthropicJsConfig, AnthropicJsProvider, ErrorCategory, GeminiJsConfig, GeminiJsProvider,
        JsProviderRouterExt, JsProviderRuntime, NativeHttpTransport, NetworkTransport,
        OpenAiJsConfig, OpenAiJsProvider, RuntimeConfig,
    };
    use foundation_context::Ctx;
    use foundation_core::valtron::{valtron_test, Stream};

    struct LoopbackVendorServer {
        addr: SocketAddr,
        stop: Arc<AtomicBool>,
        interaction_environments: Arc<Mutex<Vec<serde_json::Value>>>,
        handle: Option<std::thread::JoinHandle<()>>,
    }

    impl LoopbackVendorServer {
        fn start() -> Self {
            let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback");
            let addr = listener.local_addr().expect("local addr");
            let stop = Arc::new(AtomicBool::new(false));
            let stop_flag = Arc::clone(&stop);
            let interaction_environments = Arc::new(Mutex::new(Vec::new()));
            let envs_ref = Arc::clone(&interaction_environments);

            let handle = std::thread::spawn(move || {
                for incoming in listener.incoming() {
                    if stop_flag.load(Ordering::SeqCst) {
                        break;
                    }
                    if let Ok(stream) = incoming {
                        let envs = Arc::clone(&envs_ref);
                        let _ = std::thread::spawn(move || handle_connection(stream, &envs));
                    }
                }
            });

            Self {
                addr,
                stop,
                interaction_environments,
                handle: Some(handle),
            }
        }

        fn base_url(&self) -> String {
            format!("http://127.0.0.1:{}", self.addr.port())
        }

        fn recorded_interaction_environments(&self) -> Vec<serde_json::Value> {
            self.interaction_environments
                .lock()
                .expect("lock interaction environments")
                .clone()
        }
    }

    impl Drop for LoopbackVendorServer {
        fn drop(&mut self) {
            self.stop.store(true, Ordering::SeqCst);
            let _ = TcpStream::connect(self.addr);
            if let Some(handle) = self.handle.take() {
                let _ = handle.join();
            }
        }
    }

    fn read_http_request(stream: &mut TcpStream) -> Option<(String, String, String)> {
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
        let head = String::from_utf8_lossy(&buf[..header_end]).into_owned();
        let mut lines = head.split("\r\n");
        let req_line = lines.next()?.to_string();
        let path = req_line.split_whitespace().nth(1)?.to_string();
        let mut content_length: usize = 0;
        let mut headers_lower = String::new();
        for line in lines {
            let lower = line.to_ascii_lowercase();
            if let Some(val) = lower.strip_prefix("content-length:") {
                content_length = val.trim().parse().unwrap_or(0);
            }
            headers_lower.push_str(&lower);
            headers_lower.push('\n');
        }
        let mut body = buf[header_end + 4..].to_vec();
        while body.len() < content_length {
            let n = stream.read(&mut tmp).ok()?;
            if n == 0 {
                break;
            }
            body.extend_from_slice(&tmp[..n]);
        }
        let body_str =
            String::from_utf8_lossy(&body[..body.len().min(content_length)]).into_owned();
        Some((path, headers_lower, body_str))
    }

    fn write_json(stream: &mut TcpStream, status: u16, extra_headers: &str, body: &str) {
        let resp = format!(
            "HTTP/1.1 {status} Status\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n{extra_headers}\r\n{body}",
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

    fn handle_connection(
        mut stream: TcpStream,
        interaction_environments: &Mutex<Vec<serde_json::Value>>,
    ) {
        let Some((path, headers, body)) = read_http_request(&mut stream) else {
            return;
        };

        if path == "/chunked-probe" {
            let frames = vec!["part-one-".to_string(), "part-two".to_string()];
            write_chunked_sse(&mut stream, &frames);
            return;
        }

        if path.starts_with("/v1/messages") {
            if headers.contains("sk-ant-invalid-secret") {
                write_json(
                    &mut stream,
                    401,
                    "",
                    r#"{"type":"error","error":{"type":"authentication_error","message":"rejected key sk-ant-invalid-secret"}}"#,
                );
                return;
            }
            if headers.contains("sk-ant-ratelimit-secret") {
                write_json(
                    &mut stream,
                    429,
                    "Retry-After: 6\r\n",
                    r#"{"type":"error","error":{"type":"rate_limit_error","message":"slow down"}}"#,
                );
                return;
            }
            let frames = vec![
                "event: message_start\ndata: {\"type\":\"message_start\",\"message\":{\"id\":\"msg_e2e_1\",\"type\":\"message\",\"role\":\"assistant\",\"model\":\"claude-sonnet-4-6\",\"content\":[],\"stop_reason\":null,\"stop_sequence\":null,\"usage\":{\"input_tokens\":16,\"output_tokens\":1}}}\n\n".to_string(),
                "event: content_block_start\ndata: {\"type\":\"content_block_start\",\"index\":0,\"content_block\":{\"type\":\"text\",\"text\":\"\"}}\n\n".to_string(),
                "event: content_block_delta\ndata: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"text_delta\",\"text\":\"Hello \"}}\n\n".to_string(),
                "event: content_block_delta\ndata: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"text_delta\",\"text\":\"from Claude\"}}\n\n".to_string(),
                "event: content_block_stop\ndata: {\"type\":\"content_block_stop\",\"index\":0}\n\n".to_string(),
                "event: content_block_start\ndata: {\"type\":\"content_block_start\",\"index\":1,\"content_block\":{\"type\":\"tool_use\",\"id\":\"toolu_e2e_1\",\"name\":\"lookup_weather\",\"input\":{}}}\n\n".to_string(),
                "event: content_block_delta\ndata: {\"type\":\"content_block_delta\",\"index\":1,\"delta\":{\"type\":\"input_json_delta\",\"partial_json\":\"{\\\"city\\\":\\\"Lagos\\\"}\"}}\n\n".to_string(),
                "event: content_block_stop\ndata: {\"type\":\"content_block_stop\",\"index\":1}\n\n".to_string(),
                "event: message_delta\ndata: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"tool_use\",\"stop_sequence\":null},\"usage\":{\"output_tokens\":10}}\n\n".to_string(),
                "event: message_stop\ndata: {\"type\":\"message_stop\"}\n\n".to_string(),
            ];
            write_chunked_sse(&mut stream, &frames);
            return;
        }

        if path.starts_with("/v1/chat/completions") {
            if headers.contains("sk-openai-invalid-secret") {
                write_json(
                    &mut stream,
                    401,
                    "",
                    r#"{"error":{"message":"bad key sk-openai-invalid-secret","type":"invalid_request_error"}}"#,
                );
                return;
            }
            if headers.contains("sk-openai-ratelimit-secret") {
                write_json(
                    &mut stream,
                    429,
                    "Retry-After: 4\r\n",
                    r#"{"error":{"message":"rate limited","type":"rate_limit_error"}}"#,
                );
                return;
            }
            let frames = vec![
                "data: {\"id\":\"chatcmpl_1\",\"object\":\"chat.completion.chunk\",\"created\":1700000000,\"model\":\"gpt-4.1\",\"choices\":[{\"index\":0,\"delta\":{\"role\":\"assistant\",\"content\":\"Hello \"},\"finish_reason\":null}]}\n\n".to_string(),
                "data: {\"id\":\"chatcmpl_1\",\"object\":\"chat.completion.chunk\",\"created\":1700000000,\"model\":\"gpt-4.1\",\"choices\":[{\"index\":0,\"delta\":{\"content\":\"from GPT\"},\"finish_reason\":null}]}\n\n".to_string(),
                "data: {\"id\":\"chatcmpl_1\",\"object\":\"chat.completion.chunk\",\"created\":1700000000,\"model\":\"gpt-4.1\",\"choices\":[{\"index\":0,\"delta\":{\"tool_calls\":[{\"index\":0,\"id\":\"call_oa_e2e\",\"type\":\"function\",\"function\":{\"name\":\"lookup_weather\",\"arguments\":\"{\\\"city\\\":\\\"Nairobi\\\"}\"}}]},\"finish_reason\":\"tool_calls\"}]}\n\n".to_string(),
                "data: {\"id\":\"chatcmpl_1\",\"object\":\"chat.completion.chunk\",\"created\":1700000000,\"model\":\"gpt-4.1\",\"choices\":[],\"usage\":{\"prompt_tokens\":19,\"completion_tokens\":9,\"total_tokens\":28}}\n\n".to_string(),
                "data: [DONE]\n\n".to_string(),
            ];
            write_chunked_sse(&mut stream, &frames);
            return;
        }

        if path.contains(":streamGenerateContent") {
            write_gemini_generate_sse(&mut stream, &path, &headers);
            return;
        }

        if path == "/v1beta/interactions" {
            write_antigravity_interaction_sse(&mut stream, &body, interaction_environments);
            return;
        }

        write_json(&mut stream, 404, "", r#"{"error":"not found"}"#);
    }

    fn write_gemini_generate_sse(stream: &mut TcpStream, path: &str, headers: &str) {
        if headers.contains("gem-invalid-secret") || path.contains("gem-invalid-secret") {
            write_json(
                stream,
                401,
                "",
                r#"{"error":{"code":401,"message":"invalid gem-invalid-secret","status":"UNAUTHENTICATED"}}"#,
            );
            return;
        }
        if headers.contains("gem-ratelimit-secret") || path.contains("gem-ratelimit-secret") {
            write_json(
                stream,
                429,
                "Retry-After: 8\r\n",
                r#"{"error":{"code":429,"message":"quota reached","status":"RESOURCE_EXHAUSTED"}}"#,
            );
            return;
        }
        let frames = vec![
            "data: {\"candidates\":[{\"content\":{\"role\":\"model\",\"parts\":[{\"text\":\"Hello \"}]}}]}\n\n".to_string(),
            "data: {\"candidates\":[{\"content\":{\"role\":\"model\",\"parts\":[{\"text\":\"from Gemini\"},{\"functionCall\":{\"id\":\"gem_e2e_1\",\"name\":\"lookup_weather\",\"args\":{\"city\":\"Accra\"}}}]},\"finishReason\":\"STOP\"}],\"usageMetadata\":{\"promptTokenCount\":14,\"candidatesTokenCount\":8,\"totalTokenCount\":22}}\n\n".to_string(),
        ];
        write_chunked_sse(stream, &frames);
    }

    fn write_antigravity_interaction_sse(
        stream: &mut TcpStream,
        body: &str,
        interaction_environments: &Mutex<Vec<serde_json::Value>>,
    ) {
        let parsed: serde_json::Value =
            serde_json::from_str(body).unwrap_or(serde_json::Value::Null);
        let Some(env_val) = parsed.get("environment").cloned() else {
            write_json(
                stream,
                400,
                "",
                r#"{"error":{"code":400,"message":"Missing required field 'environment'","status":"INVALID_ARGUMENT"}}"#,
            );
            return;
        };
        if env_val.is_null() {
            write_json(
                stream,
                400,
                "",
                r#"{"error":{"code":400,"message":"Missing required field 'environment'","status":"INVALID_ARGUMENT"}}"#,
            );
            return;
        }
        interaction_environments
            .lock()
            .expect("lock interaction environments")
            .push(env_val);
        let frames = vec![
            "data: {\"event_type\":\"interaction.created\",\"interaction\":{\"id\":\"inter_v8_1\",\"agent\":\"antigravity-preview-09-2026\",\"status\":\"in_progress\"}}\n\n".to_string(),
            "data: {\"event_type\":\"step.start\",\"index\":0,\"step\":{\"type\":\"model_output\",\"content\":[]}}\n\n".to_string(),
            "data: {\"event_type\":\"step.delta\",\"index\":0,\"delta\":{\"type\":\"text\",\"text\":\"Hello \"}}\n\n".to_string(),
            "data: {\"event_type\":\"step.delta\",\"index\":0,\"delta\":{\"type\":\"text\",\"text\":\"from Antigravity\"}}\n\n".to_string(),
            "data: {\"event_type\":\"step.stop\",\"index\":0}\n\n".to_string(),
            "data: {\"event_type\":\"step.start\",\"index\":1,\"step\":{\"type\":\"function_call\",\"id\":\"ag_v8_1\",\"name\":\"lookup_weather\",\"arguments\":{}}}\n\n".to_string(),
            "data: {\"event_type\":\"step.delta\",\"index\":1,\"delta\":{\"type\":\"arguments_delta\",\"arguments\":\"{\\\"city\\\":\\\"Kigali\\\"}\"}}\n\n".to_string(),
            "data: {\"event_type\":\"step.stop\",\"index\":1}\n\n".to_string(),
            "data: {\"event_type\":\"interaction.completed\",\"interaction\":{\"id\":\"inter_v8_1\",\"agent\":\"antigravity-preview-09-2026\",\"status\":\"completed\",\"usage\":{\"total_input_tokens\":20,\"total_output_tokens\":13,\"total_tokens\":33}}}\n\n".to_string(),
            "data: [DONE]\n\n".to_string(),
        ];
        write_chunked_sse(stream, &frames);
    }

    fn weather_interaction() -> ModelInteraction {
        let tool = Tool::SingleCommand(Box::new(ToolDefinition {
            name: "lookup_weather".to_string(),
            category: "weather".to_string(),
            description: "Look up city weather".to_string(),
            arguments: Args::from_value(serde_json::json!({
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
            messages: vec![Messages::user("What is the weather?")],
            chat_template: None,
            tool_choice: None,
        }
    }

    async fn drain_model_stream(
        mut stream: foundation_ai::types::ModelStreamBox,
    ) -> (String, Vec<(String, String)>, bool, Option<f64>) {
        let mut text = String::new();
        let mut calls = Vec::new();
        let mut finished = false;
        let mut total_tokens = None;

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
                        let city = arguments
                            .and_then(|m| {
                                m.get("city").and_then(|v| v.as_str().map(str::to_string))
                            })
                            .unwrap_or_default();
                        calls.push((name, city));
                    }
                    _ => {}
                },
                Some(Stream::Pending(ModelState::GeneratingTokens(Some(usage)))) => {
                    total_tokens = Some(usage.total_tokens);
                }
                Some(Stream::Pending(ModelState::Finished)) => {
                    finished = true;
                }
                Some(Stream::Pending(ModelState::Error(err))) => {
                    panic!("unexpected model stream error: {err}");
                }
                Some(_) => {}
                None => break,
            }
        }
        (text, calls, finished, total_tokens)
    }

    #[valtron_test]
    async fn all_three_official_providers_stream_through_provider_router_in_v8() {
        let server = LoopbackVendorServer::start();
        let base = server.base_url();
        let ctx = Ctx::host();
        let runtime = Arc::new(
            JsProviderRuntime::native(RuntimeConfig::default(), ctx.clone())
                .expect("native runtime"),
        );

        let anth = AnthropicJsProvider::new(
            Arc::clone(&runtime),
            ctx.clone(),
            AnthropicJsConfig::api_key("sk-ant-valid-e2e-key").with_loopback_base_url(&base),
        )
        .expect("anthropic provider");
        let openai = OpenAiJsProvider::new(
            Arc::clone(&runtime),
            ctx.clone(),
            OpenAiJsConfig::api_key("sk-openai-valid-e2e-key")
                .with_loopback_base_url(format!("{base}/v1")),
        )
        .expect("openai provider");
        let gemini = GeminiJsProvider::new(
            Arc::clone(&runtime),
            ctx.clone(),
            GeminiJsConfig::api_key("gem-valid-e2e-key").with_loopback_base_url(&base),
        )
        .expect("gemini provider");

        let router = ProviderRouter::builder()
            .with_js_provider(anth)
            .with_js_provider(openai)
            .with_js_provider(gemini)
            .build();

        // 1. Anthropic Model::stream via ProviderRouter
        let claude = router
            .get_model(&ModelId::from("claude-sonnet-4-6"))
            .expect("claude model");
        let stream = claude
            .stream(weather_interaction(), None)
            .expect("claude stream");
        let (text, calls, finished, tokens) = drain_model_stream(stream).await;
        assert_eq!(text, "Hello from Claude");
        assert_eq!(
            calls,
            vec![("lookup_weather".to_string(), "Lagos".to_string())]
        );
        assert!(finished);
        assert_eq!(tokens, Some(26.0));

        // 2. OpenAI Model::stream via ProviderRouter
        let gpt = router
            .get_model(&ModelId::from("gpt-4.1"))
            .expect("gpt model");
        let stream = gpt.stream(weather_interaction(), None).expect("gpt stream");
        let (text, calls, finished, tokens) = drain_model_stream(stream).await;
        assert_eq!(text, "Hello from GPT");
        assert_eq!(
            calls,
            vec![("lookup_weather".to_string(), "Nairobi".to_string())]
        );
        assert!(finished);
        assert_eq!(tokens, Some(28.0));

        // 3. Gemini Model::stream via ProviderRouter
        let gem = router
            .get_model(&ModelId::from("gemini-2.5-flash"))
            .expect("gemini model");
        let stream = gem
            .stream(weather_interaction(), None)
            .expect("gemini stream");
        let (text, calls, finished, tokens) = drain_model_stream(stream).await;
        assert_eq!(text, "Hello from Gemini");
        assert_eq!(
            calls,
            vec![("lookup_weather".to_string(), "Accra".to_string())]
        );
        assert!(finished);
        assert_eq!(tokens, Some(22.0));

        // 4. Antigravity Interactions API via GeminiJsProvider and ProviderRouter
        let ag = router
            .get_model(&ModelId::from("antigravity-preview-09-2026"))
            .expect("antigravity model");
        let stream = ag
            .stream(weather_interaction(), None)
            .expect("antigravity stream");
        let (text, calls, finished, tokens) = drain_model_stream(stream).await;
        assert_eq!(text, "Hello from Antigravity");
        assert_eq!(
            calls,
            vec![("lookup_weather".to_string(), "Kigali".to_string())]
        );
        assert!(finished);
        assert_eq!(tokens, Some(33.0));
        assert_eq!(
            server.recorded_interaction_environments(),
            vec![serde_json::json!({ "type": "remote" })]
        );

        // 5. Antigravity Interactions API with explicit interaction_environment override
        let custom_ag_provider = GeminiJsProvider::new(
            Arc::clone(&runtime),
            ctx,
            GeminiJsConfig::api_key("gem-valid-e2e-key")
                .with_provider_id("gemini-custom-env")
                .with_loopback_base_url(&base)
                .with_interaction_environment("env-custom-01"),
        )
        .expect("custom gemini provider");
        let custom_ag = custom_ag_provider
            .get_model(ModelId::from("antigravity-preview-09-2026"))
            .expect("custom antigravity model");
        let custom_stream = custom_ag
            .stream(weather_interaction(), None)
            .expect("custom antigravity stream");
        let (text, calls, finished, tokens) = drain_model_stream(custom_stream).await;
        assert_eq!(text, "Hello from Antigravity");
        assert_eq!(
            calls,
            vec![("lookup_weather".to_string(), "Kigali".to_string())]
        );
        assert!(finished);
        assert_eq!(tokens, Some(33.0));
        assert_eq!(
            server.recorded_interaction_environments(),
            vec![
                serde_json::json!({ "type": "remote" }),
                serde_json::json!("env-custom-01"),
            ]
        );
    }

    #[valtron_test]
    async fn official_providers_generate_async_and_map_401_429_with_redaction() {
        let server = LoopbackVendorServer::start();
        let base = server.base_url();
        let ctx = Ctx::host();
        let runtime = Arc::new(
            JsProviderRuntime::native(RuntimeConfig::default(), ctx.clone())
                .expect("native runtime"),
        );

        // Happy generate_async across OpenAI
        let openai = OpenAiJsProvider::new(
            Arc::clone(&runtime),
            ctx.clone(),
            OpenAiJsConfig::api_key("sk-openai-gen-valid")
                .with_loopback_base_url(format!("{base}/v1")),
        )
        .expect("openai");
        let model = openai
            .get_model(ModelId::from("gpt-4.1"))
            .expect("gpt model");
        let messages = model
            .generate_async(weather_interaction(), None)
            .await
            .expect("generate_async must succeed");
        assert!(messages.len() >= 2);
        assert_eq!(model.costing().expect("costing").total_tokens, 28.0);

        // 401 auth error redacts secret
        let anth_bad = AnthropicJsProvider::new(
            Arc::clone(&runtime),
            ctx.clone(),
            AnthropicJsConfig::api_key("sk-ant-invalid-secret")
                .with_provider_id("anthropic-bad")
                .with_loopback_base_url(&base),
        )
        .expect("anthropic bad");
        let bad_model = anth_bad
            .get_model(ModelId::from("claude-sonnet-4-6"))
            .expect("model");
        let mut exec_stream = bad_model
            .stream_events(&weather_interaction(), None)
            .expect("start stream");
        let err = exec_stream
            .next_event()
            .await
            .expect("error item")
            .unwrap_err();
        assert_eq!(err.category, ErrorCategory::Authentication);
        assert!(!err.message.contains("sk-ant-invalid-secret"));

        // 429 rate limit preserves Retry-After
        let gem_rl = GeminiJsProvider::new(
            runtime,
            ctx,
            GeminiJsConfig::api_key("gem-ratelimit-secret")
                .with_provider_id("gemini-rl")
                .with_loopback_base_url(&base),
        )
        .expect("gemini rl");
        let rl_model = gem_rl
            .get_model(ModelId::from("gemini-2.5-flash"))
            .expect("model");
        let mut rl_stream = rl_model
            .stream_events(&weather_interaction(), None)
            .expect("start stream");
        let rl_err = rl_stream
            .next_event()
            .await
            .expect("rate limit item")
            .unwrap_err();
        assert_eq!(rl_err.category, ErrorCategory::RateLimit);
        assert_eq!(rl_err.retry_after_ms, Some(8_000));
    }

    #[valtron_test]
    async fn native_http_transport_decodes_chunked_transfer_encoding() {
        let server = LoopbackVendorServer::start();
        let transport = NativeHttpTransport::default();
        let mut req = foundation_ai_js_providers::HttpRequest::get(format!(
            "{}/chunked-probe",
            server.base_url()
        ));
        req.resolved_ips = vec![server.addr.ip()];
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_io()
            .enable_time()
            .build()
            .expect("tokio current_thread runtime");
        let resp = rt
            .block_on(transport.send(req, foundation_ai_js_providers::AbortToken::new()))
            .expect("chunked probe must succeed");
        assert_eq!(resp.status, 200);
        assert_eq!(String::from_utf8_lossy(&resp.body), "part-one-part-two");
    }
}
