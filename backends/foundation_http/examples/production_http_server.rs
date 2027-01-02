//! Production HTTP/1.1 server example for `foundation_http`.
//!
//! This example boots a real loopback server on port 0 with zero mocks.
//! It wires CORS, compression, request logging, CSRF protection, typed route
//! parameters, OpenAPI Scalar documentation, and a Model Context Protocol (MCP)
//! Streamable HTTP endpoint.
//!
//! Run with:
//! ```text
//! cargo run -p foundation_http --example production_http_server
//! ```

#![allow(clippy::needless_pass_by_value)]

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::Arc;
use std::time::Duration;

use flate2::read::GzDecoder;
use foundation_core::valtron::initialize_pool;
use foundation_http::foundation_mcp::{
    BoxFuture, McpResult, McpRouteDispatcher, McpRouteInvoker, McpToolOutput,
};
use foundation_http::native::server::{HttpServer, KeepAliveConfig, ServerConfig};
use foundation_http::native::writer::send_json;
use foundation_http::shared::app::HttpApp;
use foundation_http::shared::middleware::{
    CompressionConfig, CompressionMiddleware, CorsConfig, CorsMiddleware, CsrfConfig,
    CsrfMiddleware, LoggerMiddleware,
};
use foundation_http::shared::openapi_docs::{DocsUi, OpenApiConfig};
use foundation_http::shared::router::RouteParams;
use foundation_http::{Connection, ConnectionResult, Ctx, ShutdownSignal, SimpleIncomingRequest};
use serde_json::{json, Value};

const TRUSTED_ORIGIN: &str = "https://app.example.com";

const OPENAPI_SPEC: &str = r#"{
  "openapi": "3.1.0",
  "info": {
    "title": "Production HTTP Platform API",
    "version": "1.0.0"
  },
  "paths": {
    "/api/status/{service}": {
      "get": {
        "summary": "Check service status",
        "parameters": [
          {
            "name": "service",
            "in": "path",
            "required": true,
            "schema": { "type": "string" }
          }
        ],
        "responses": {
          "200": {
            "description": "Service health report"
          }
        }
      }
    }
  }
}"#;

fn build_service_status(service: &str) -> Value {
    let (state, region, summary) = match service {
        "payments" => (
            "healthy",
            "us-east-1",
            "Payment ledger and settlement workers process all queues within target latency.",
        ),
        "search" => (
            "healthy",
            "eu-west-1",
            "Search index shards are balanced and query latency stays below 25 milliseconds.",
        ),
        _ => (
            "degraded",
            "global",
            "Service is registered with fallback telemetry and awaits regional health probes.",
        ),
    };
    json!({
        "service": service,
        "status": state,
        "region": region,
        "summary": summary,
        "checks": [
            "database_primary:ok",
            "cache_cluster:ok",
            "worker_pool:ok"
        ]
    })
}

#[foundation_http::get(
    "/api/status/:service",
    mcp = {
        version = "1.0.0",
        description = "Check service status",
        schema = r#"{"type":"object","properties":{"service":{"type":"string","minLength":1}},"required":["service"]}"#,
    }
)]
fn service_status(ctx: Ctx, req: SimpleIncomingRequest, conn: Connection) -> ConnectionResult {
    let service = req
        .extensions
        .as_ref()
        .and_then(|ext| ext.get::<RouteParams>())
        .and_then(|params| params.get("service"))
        .unwrap_or("unknown");
    let payload = build_service_status(service);
    send_json(conn, 200, &payload, &ctx)
}

struct ProductionRouteInvoker;

impl McpRouteInvoker for ProductionRouteInvoker {
    fn invoke_route<'a>(
        &'a self,
        _ctx: Ctx,
        method: &'static str,
        path: &'static str,
        args: Value,
    ) -> BoxFuture<'a, McpResult<McpToolOutput>> {
        Box::pin(async move {
            let service = args
                .get("service")
                .and_then(Value::as_str)
                .unwrap_or("unknown");
            let mut payload = build_service_status(service);
            if let Some(obj) = payload.as_object_mut() {
                obj.insert("route_method".to_string(), json!(method));
                obj.insert("route_path".to_string(), json!(path));
            }
            Ok(McpToolOutput::text(payload.to_string()).with_structured(payload))
        })
    }
}

struct RawHttpResponse {
    status: u16,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}

impl RawHttpResponse {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }
}

fn send_http1_request(
    addr: SocketAddr,
    method: &str,
    path: &str,
    headers: &[(&str, &str)],
    body: &[u8],
) -> RawHttpResponse {
    let mut stream = TcpStream::connect(addr).expect("connect to loopback server");
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .expect("set read timeout");
    stream
        .set_write_timeout(Some(Duration::from_secs(5)))
        .expect("set write timeout");

    let mut request = format!("{method} {path} HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n");
    for (name, value) in headers {
        request.push_str(name);
        request.push_str(": ");
        request.push_str(value);
        request.push_str("\r\n");
    }
    if !body.is_empty() {
        request.push_str(&format!("Content-Length: {}\r\n", body.len()));
    }
    request.push_str("\r\n");

    stream
        .write_all(request.as_bytes())
        .expect("write request head");
    if !body.is_empty() {
        stream.write_all(body).expect("write request body");
    }
    stream.flush().expect("flush request");

    let mut raw = Vec::new();
    stream.read_to_end(&mut raw).expect("read response");

    let split = raw
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .expect("HTTP response header delimiter");
    let head = String::from_utf8_lossy(&raw[..split]);
    let mut lines = head.split("\r\n");
    let status_line = lines.next().expect("status line");
    let status = status_line
        .split_whitespace()
        .nth(1)
        .and_then(|code| code.parse::<u16>().ok())
        .expect("parse status code");

    let mut parsed_headers = Vec::new();
    for line in lines {
        if let Some((name, value)) = line.split_once(':') {
            parsed_headers.push((name.trim().to_string(), value.trim().to_string()));
        }
    }

    let raw_body = &raw[split + 4..];
    let is_chunked = parsed_headers.iter().any(|(k, v)| {
        k.eq_ignore_ascii_case("transfer-encoding") && v.to_ascii_lowercase().contains("chunked")
    });
    let body = if is_chunked {
        decode_chunked_body(raw_body)
    } else {
        raw_body.to_vec()
    };

    RawHttpResponse {
        status,
        headers: parsed_headers,
        body,
    }
}

fn decode_chunked_body(mut input: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    loop {
        let Some(pos) = input.windows(2).position(|w| w == b"\r\n") else {
            break;
        };
        let size_hex = String::from_utf8_lossy(&input[..pos]);
        let size = usize::from_str_radix(size_hex.trim(), 16).unwrap_or(0);
        input = &input[pos + 2..];
        if size == 0 {
            break;
        }
        let end = size.min(input.len());
        out.extend_from_slice(&input[..end]);
        input = &input[(end + 2).min(input.len())..];
    }
    out
}

fn main() {
    let _ = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .with_target(false)
        .try_init();

    let _pool_guard = initialize_pool(42, Some(4));

    let mut app = HttpApp::new_serve();
    app.ctx
        .store(McpRouteDispatcher::new(Arc::new(ProductionRouteInvoker)));

    let cors = CorsConfig::restrictive()
        .with_origin(TRUSTED_ORIGIN)
        .with_method("GET")
        .with_method("POST")
        .with_method("OPTIONS")
        .with_header("Content-Type")
        .with_header("Accept")
        .with_header("Mcp-Session-Id")
        .with_credentials();
    let csrf = CsrfConfig::new().with_allowed_origin(TRUSTED_ORIGIN);

    app.middleware(LoggerMiddleware::info());
    app.middleware(CorsMiddleware::new(cors));
    app.middleware(CsrfMiddleware::new(csrf));
    app.middleware(CompressionMiddleware::new(
        CompressionConfig::new().with_min_size(64),
    ));

    app.mount(service_status).expect("mount service_status");
    app.enable_openapi(
        OPENAPI_SPEC,
        OpenApiConfig::new("Production HTTP Platform API", "1.0.0").with_ui(DocsUi::Scalar),
    )
    .expect("enable openapi");
    app.enable_mcp("/mcp").expect("enable mcp");

    let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback listener");
    let addr = listener.local_addr().expect("read local addr");
    let shutdown = Arc::new(ShutdownSignal::new());
    let server_shutdown = Arc::clone(&shutdown);

    let config = ServerConfig::defaults()
        .with_keep_alive(KeepAliveConfig::defaults().with_idle_timeout(Duration::from_secs(5)));
    let bind_addr = addr.to_string();
    let server = HttpServer::with_config(app, &bind_addr, config);
    let server_thread = std::thread::spawn(move || {
        server.serve_with_listener(&listener, &server_shutdown);
    });

    println!("Production HTTP server listening on http://{addr}");

    // 1. Real GET /api/status/payments with CORS origin and gzip compression.
    let status_resp = send_http1_request(
        addr,
        "GET",
        "/api/status/payments",
        &[("Origin", TRUSTED_ORIGIN), ("Accept-Encoding", "gzip")],
        &[],
    );
    assert_eq!(status_resp.status, 200);
    assert_eq!(
        status_resp.header("Access-Control-Allow-Origin"),
        Some(TRUSTED_ORIGIN)
    );
    assert_eq!(status_resp.header("Content-Encoding"), Some("gzip"));
    let mut decoder = GzDecoder::new(&status_resp.body[..]);
    let mut decompressed = String::new();
    decoder
        .read_to_string(&mut decompressed)
        .expect("decompress gzip body");
    let status_json: Value = serde_json::from_str(&decompressed).expect("parse status json");
    assert_eq!(status_json["service"], "payments");
    assert_eq!(status_json["status"], "healthy");
    println!(
        "[OK] GET /api/status/payments -> 200 gzip JSON (service={}, status={})",
        status_json["service"], status_json["status"]
    );

    // 2. Real OPTIONS CORS preflight.
    let preflight_resp = send_http1_request(
        addr,
        "OPTIONS",
        "/api/status/payments",
        &[
            ("Origin", TRUSTED_ORIGIN),
            ("Access-Control-Request-Method", "GET"),
        ],
        &[],
    );
    assert_eq!(preflight_resp.status, 200);
    assert_eq!(
        preflight_resp.header("Access-Control-Allow-Origin"),
        Some(TRUSTED_ORIGIN)
    );
    println!("[OK] OPTIONS /api/status/payments -> 200 CORS preflight verified");

    // 3. Real CSRF block on untrusted cross-site POST.
    let csrf_resp = send_http1_request(
        addr,
        "POST",
        "/mcp",
        &[
            ("Content-Type", "application/json"),
            ("Sec-Fetch-Site", "cross-site"),
            ("Origin", "https://untrusted.example.com"),
        ],
        br#"{"jsonrpc":"2.0","id":0,"method":"ping"}"#,
    );
    assert_eq!(csrf_resp.status, 403);
    println!("[OK] POST /mcp (untrusted cross-site) -> 403 blocked by CsrfMiddleware");

    // 4. Real GET /openapi.json and GET /docs (Scalar UI).
    let openapi_resp = send_http1_request(addr, "GET", "/openapi.json", &[], &[]);
    assert_eq!(openapi_resp.status, 200);
    assert!(openapi_resp
        .header("Content-Type")
        .is_some_and(|v| v.contains("application/json")));
    let openapi_json: Value = serde_json::from_slice(&openapi_resp.body).expect("parse openapi");
    assert_eq!(openapi_json["openapi"], "3.1.0");
    println!("[OK] GET /openapi.json -> 200 OpenAPI {}", openapi_json["openapi"]);

    let docs_resp = send_http1_request(addr, "GET", "/docs", &[], &[]);
    assert_eq!(docs_resp.status, 200);
    assert!(docs_resp
        .header("Content-Type")
        .is_some_and(|v| v.contains("text/html")));
    let docs_html = String::from_utf8_lossy(&docs_resp.body);
    assert!(docs_html.contains("@scalar/api-reference"));
    println!("[OK] GET /docs -> 200 Scalar UI HTML verified");

    // 5. Real MCP Streamable HTTP flow: initialize -> notifications/initialized -> tools/list -> tools/call.
    let mcp_headers = [
        ("Content-Type", "application/json"),
        ("Accept", "application/json, text/event-stream"),
        ("Mcp-Session-Id", "demo-session-01"),
    ];

    let init_body = serde_json::to_vec(&json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "initialize",
        "params": {
            "protocolVersion": "2025-03-26",
            "capabilities": {},
            "clientInfo": { "name": "production_http_server_check", "version": "1.0.0" }
        }
    }))
    .expect("encode initialize");
    let init_resp = send_http1_request(addr, "POST", "/mcp", &mcp_headers, &init_body);
    assert_eq!(init_resp.status, 200);
    assert!(init_resp
        .header("Content-Type")
        .is_some_and(|v| v.contains("application/json")));
    let init_json: Value = serde_json::from_slice(&init_resp.body).expect("parse initialize");
    assert!(init_json["result"]["protocolVersion"].is_string());
    println!(
        "[OK] POST /mcp initialize -> 200 protocolVersion={}",
        init_json["result"]["protocolVersion"]
    );

    let notif_body = serde_json::to_vec(&json!({
        "jsonrpc": "2.0",
        "method": "notifications/initialized"
    }))
    .expect("encode notification");
    let notif_resp = send_http1_request(addr, "POST", "/mcp", &mcp_headers, &notif_body);
    assert_eq!(notif_resp.status, 202);
    assert!(notif_resp.body.is_empty());
    println!("[OK] POST /mcp notifications/initialized -> 202 Accepted");

    let list_body = serde_json::to_vec(&json!({
        "jsonrpc": "2.0",
        "id": 2,
        "method": "tools/list",
        "params": {}
    }))
    .expect("encode tools/list");
    let list_resp = send_http1_request(addr, "POST", "/mcp", &mcp_headers, &list_body);
    assert_eq!(list_resp.status, 200);
    let list_json: Value = serde_json::from_slice(&list_resp.body).expect("parse tools/list");
    let tools = list_json["result"]["tools"].as_array().expect("tools array");
    assert_eq!(tools.len(), 1);
    assert_eq!(tools[0]["name"], "service_status");
    println!(
        "[OK] POST /mcp tools/list -> 200 tools=[{}]",
        tools[0]["name"]
    );

    let call_body = serde_json::to_vec(&json!({
        "jsonrpc": "2.0",
        "id": 3,
        "method": "tools/call",
        "params": {
            "name": "service_status",
            "arguments": { "service": "payments" }
        }
    }))
    .expect("encode tools/call");
    let call_resp = send_http1_request(addr, "POST", "/mcp", &mcp_headers, &call_body);
    assert_eq!(call_resp.status, 200);
    let call_json: Value = serde_json::from_slice(&call_resp.body).expect("parse tools/call");
    assert_eq!(call_json["result"]["isError"], false);
    assert_eq!(call_json["result"]["structuredContent"]["service"], "payments");
    assert_eq!(call_json["result"]["structuredContent"]["status"], "healthy");
    println!(
        "[OK] POST /mcp tools/call service_status -> 200 status={}",
        call_json["result"]["structuredContent"]["status"]
    );

    // 6. Clean shutdown.
    shutdown.turn_on();
    let _ = TcpStream::connect(addr);
    let _ = server_thread.join();
    println!("All production_http_server checks passed and server shut down cleanly.");
}
