//! Production example for `foundation_netio`:
//! - `HttpClientBuilder` wired with `TraceClientInterceptor`, `CookieJarInterceptor`,
//!   and `RetryInterceptor` over a real loopback Hypertext Transfer Protocol (HTTP)/1.1 server
//! - Streaming `MultipartBody` encoding and incremental `MultipartStreamParser`
//!   decoding with explicit `MultipartLimits`
//!
//! Run with:
//! `cargo run -p foundation_netio --example intercepted_client_and_multipart`

#[cfg(target_arch = "wasm32")]
fn main() {
    eprintln!("this example binds a loopback TCP server and runs only on native targets");
}

#[cfg(not(target_arch = "wasm32"))]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use std::io::{BufRead, BufReader, Read, Write};
    use std::net::TcpListener;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;
    use std::time::Duration;

    use foundation_context::Ctx;
    use foundation_logging::{MetricsRegistry, TraceContext};
    use foundation_netio::shared::client::interceptor::{
        CookieJarInterceptor, RetryConfig, RetryInterceptor, TraceClientInterceptor,
    };
    use foundation_netio::shared::http::{SimpleMethod, Status};
    use foundation_netio::shared::multipart::{
        MultipartBody, MultipartEvent, MultipartLimits, MultipartPart, MultipartStreamParser,
    };
    use foundation_netio::{HttpClientBuilder, PreparedRequestBuilder};

    // Initialize the valtron task pool used by NativeHttpClient.
    let _pool = foundation_core::valtron::initialize_pool(42, Some(4));

    // Start a real loopback HTTP/1.1 server to handle session login, retryable status, and upload.
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let addr = listener.local_addr()?;
    let status_attempts = Arc::new(AtomicUsize::new(0));
    let server_attempts = Arc::clone(&status_attempts);

    let server_thread = std::thread::spawn(move || {
        // Expect 4 connections: /v1/session, /v1/status (503), /v1/status (200), /v1/upload.
        for _ in 0..4 {
            let Ok((stream, _)) = listener.accept() else {
                break;
            };
            let mut reader = BufReader::new(stream);
            let mut request_line = String::new();
            if reader.read_line(&mut request_line).is_err() {
                continue;
            }
            let path = request_line
                .split_whitespace()
                .nth(1)
                .unwrap_or("/")
                .to_string();

            let mut content_length: usize = 0;
            let mut is_chunked = false;
            let mut content_type = String::new();
            let mut traceparent = String::new();
            let mut cookie = String::new();

            loop {
                let mut line = String::new();
                if reader.read_line(&mut line).is_err() {
                    break;
                }
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    break;
                }
                if let Some((name, value)) = trimmed.split_once(':') {
                    let val = value.trim();
                    if name.eq_ignore_ascii_case("content-length") {
                        content_length = val.parse().unwrap_or(0);
                    } else if name.eq_ignore_ascii_case("transfer-encoding")
                        && val.to_ascii_lowercase().contains("chunked")
                    {
                        is_chunked = true;
                    } else if name.eq_ignore_ascii_case("content-type") {
                        content_type = val.to_string();
                    } else if name.eq_ignore_ascii_case("traceparent") {
                        traceparent = val.to_string();
                    } else if name.eq_ignore_ascii_case("cookie") {
                        cookie = val.to_string();
                    }
                }
            }

            let mut body_bytes = Vec::new();
            if is_chunked {
                loop {
                    let mut size_line = String::new();
                    if reader.read_line(&mut size_line).is_err() {
                        break;
                    }
                    let size_hex = size_line.split(';').next().unwrap_or("").trim();
                    let Ok(chunk_len) = usize::from_str_radix(size_hex, 16) else {
                        break;
                    };
                    if chunk_len == 0 {
                        let mut trailer = String::new();
                        let _ = reader.read_line(&mut trailer);
                        break;
                    }
                    let mut chunk = vec![0u8; chunk_len];
                    if reader.read_exact(&mut chunk).is_err() {
                        break;
                    }
                    body_bytes.extend_from_slice(&chunk);
                    let mut crlf = [0u8; 2];
                    if reader.read_exact(&mut crlf).is_err() {
                        break;
                    }
                }
            } else if content_length > 0 {
                body_bytes.resize(content_length, 0);
                if reader.read_exact(&mut body_bytes).is_err() {
                    continue;
                }
            }

            let mut stream = reader.into_inner();
            let response = match path.as_str() {
                "/v1/session" => {
                    let payload = serde_json::json!({
                        "session": "established",
                        "traceparent": traceparent,
                    })
                    .to_string();
                    format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nSet-Cookie: sid=prod-42; Path=/; HttpOnly\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                        payload.len(),
                        payload
                    )
                }
                "/v1/status" => {
                    let attempt = server_attempts.fetch_add(1, Ordering::SeqCst);
                    if attempt == 0 {
                        let payload = r#"{"status":"warming_up"}"#;
                        format!(
                            "HTTP/1.1 503 Service Unavailable\r\nRetry-After: 0\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                            payload.len(),
                            payload
                        )
                    } else {
                        let payload = serde_json::json!({
                            "status": "ready",
                            "cookie": cookie,
                            "traceparent": traceparent,
                        })
                        .to_string();
                        format!(
                            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                            payload.len(),
                            payload
                        )
                    }
                }
                "/v1/upload" => {
                    let limits = MultipartLimits::default()
                        .with_max_parts(8)
                        .with_max_field_bytes(64 * 1024);
                    let mut parser = MultipartStreamParser::from_content_type(&content_type, limits)
                        .expect("valid multipart content-type");
                    let mut parsed_parts: Vec<serde_json::Value> = Vec::new();
                    let mut current: Option<(String, Option<String>, Option<String>, usize)> = None;

                    for chunk in body_bytes.chunks(19) {
                        for event in parser.push_chunk(chunk).expect("valid multipart chunk") {
                            match event {
                                MultipartEvent::PartStart(hdr) => {
                                    current = Some((hdr.name, hdr.filename, hdr.content_type, 0));
                                }
                                MultipartEvent::PartChunk(bytes) => {
                                    if let Some((_, _, _, ref mut len)) = current {
                                        *len += bytes.len();
                                    }
                                }
                                MultipartEvent::PartEnd => {
                                    if let Some((name, filename, ct, len)) = current.take() {
                                        parsed_parts.push(serde_json::json!({
                                            "name": name,
                                            "filename": filename,
                                            "content_type": ct,
                                            "bytes": len,
                                        }));
                                    }
                                }
                            }
                        }
                    }
                    parser.finish().expect("closing multipart boundary");

                    let payload = serde_json::json!({
                        "cookie": cookie,
                        "parts": parsed_parts,
                    })
                    .to_string();
                    format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                        payload.len(),
                        payload
                    )
                }
                _ => "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                    .to_string(),
            };
            let _ = stream.write_all(response.as_bytes());
            let _ = stream.flush();
        }
    });

    // Build real host Ctx with W3C TraceContext and MetricsRegistry.
    let ctx = Ctx::host();
    let root_trace = TraceContext::new_root(&ctx)
        .with_tracestate("ewe=netio")
        .with_baggage("service=uploader");
    root_trace.store_in_ctx(&ctx);
    let metrics = MetricsRegistry::get_or_install(&ctx);

    let retry = RetryInterceptor::new(
        RetryConfig::default()
            .with_max_retries(2)
            .with_base_backoff(Duration::from_millis(10))
            .with_max_backoff(Duration::from_millis(100)),
    );

    let client = HttpClientBuilder::new()
        .with_ctx(ctx.clone())
        .with_interceptor(Arc::new(TraceClientInterceptor::new()))
        .with_interceptor(Arc::new(CookieJarInterceptor::new(ctx.clone())))
        .with_retry_interceptor(retry)
        .connect_timeout(Duration::from_secs(5))
        .read_timeout(Duration::from_secs(5))
        .build();

    let base_url = format!("http://{addr}");

    futures_lite::future::block_on(async {
        // 1. Acquire session cookie; TraceClientInterceptor injects child traceparent.
        let session_url = format!("{base_url}/v1/session");
        let session_req = PreparedRequestBuilder::new(SimpleMethod::GET, &session_url)?.build();
        let session_resp = client.send_async(session_req).await?.ensure_success()?;
        let session_json: serde_json::Value = session_resp.into_json_bounded(8192).await?;
        println!("GET /v1/session -> {session_json}");

        // 2. Call /v1/status: first attempt returns 503, RetryInterceptor retries and succeeds.
        let status_url = format!("{base_url}/v1/status");
        let status_req = PreparedRequestBuilder::new(SimpleMethod::GET, &status_url)?.build();
        let status_resp = client.send_async(status_req).await?;
        assert_eq!(status_resp.get_status(), Status::OK);
        let status_json: serde_json::Value = status_resp.into_json_bounded(8192).await?;
        println!(
            "GET /v1/status (attempts={}) -> {status_json}",
            status_attempts.load(Ordering::SeqCst)
        );

        // 3. Stream a multipart payload with populate() and stream-parse it on the server.
        let multipart = MultipartBody::new()
            .with_boundary("ewe-upload-boundary-01")
            .with_part(
                MultipartPart::new(
                    "manifest",
                    br#"{"service":"edge-worker","version":"1.2.0"}"#.to_vec(),
                )
                .with_content_type("application/json"),
            )
            .with_part(
                MultipartPart::new("bundle", b"export default { fetch() { return new Response('ok'); } };".to_vec())
                    .with_filename("worker.mjs")
                    .with_content_type("application/javascript"),
            );

        let upload_url = format!("{base_url}/v1/upload");
        let upload_req = multipart
            .populate(PreparedRequestBuilder::new(SimpleMethod::POST, &upload_url)?)?
            .build();
        let upload_resp = client.send_async(upload_req).await?.ensure_success()?;
        let upload_json: serde_json::Value = upload_resp.into_json_bounded(8192).await?;
        println!("POST /v1/upload -> {upload_json}");

        // Inspect Ctx-scoped metrics recorded by TraceClientInterceptor.
        let snapshot = metrics.snapshot();
        println!(
            "MetricsRegistry counters recorded: {}",
            snapshot.counters.len()
        );
        for sample in &snapshot.counters {
            println!("  - {} {:?} = {}", sample.key.name, sample.key.labels, sample.value);
        }

        Ok::<(), Box<dyn std::error::Error>>(())
    })?;

    let _ = server_thread.join();
    Ok(())
}
