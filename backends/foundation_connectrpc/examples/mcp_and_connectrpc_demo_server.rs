//! Combined HTTP, ConnectRPC, Model Context Protocol (MCP), and Scalar Docs demo server.
//!
//! Run in self-test mode (binds port 0, verifies all endpoints live, exits 0):
//! ```text
//! cargo run -p foundation_connectrpc --example mcp_and_connectrpc_demo_server -- --self-test
//! ```
//!
//! Run in live server mode (default port 18765, override with `DEMO_PORT`):
//! ```text
//! DEMO_PORT=18765 cargo run -p foundation_connectrpc --example mcp_and_connectrpc_demo_server
//! ```

#![allow(clippy::needless_pass_by_value)]

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

use foundation_connectrpc::shared::context::Spec;
use foundation_connectrpc::{
    CallLifecycleHooks, ConnectError, ConnectResult, ConnectRpcServe, HooksInterceptor, Request,
    Response, Router, RpcCtx,
};
use foundation_core::valtron::initialize_pool;
use foundation_http::foundation_mcp::{
    BoxFuture, McpResult, McpRouteDispatcher, McpRouteInvoker, McpToolOutput,
};
use foundation_http::native::server::{HttpServer, KeepAliveConfig, ServerConfig};
use foundation_http::native::writer::send_json;
use foundation_http::shared::app::HttpApp;
use foundation_http::shared::middleware::{CorsConfig, CorsMiddleware, LoggerMiddleware};
use foundation_http::shared::openapi_docs::{DocsUi, OpenApiConfig};
use foundation_http::shared::router::RouteParams;
use foundation_http::{
    Connection, ConnectionResult, Ctx, Serve, ShutdownSignal, SimpleIncomingRequest,
};
use foundation_macros::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

const COMPUTE_QUOTE_PROC: &str = "/demo.v1.WorkspaceService/ComputeQuote";
const DESCRIBE_SERVICE_PROC: &str = "/demo.v1.WorkspaceService/DescribeService";

const OPENAPI_SPEC: &str = r#"{
  "openapi": "3.1.0",
  "info": {
    "title": "Combined HTTP + ConnectRPC + MCP Demo API",
    "version": "1.0.0"
  },
  "paths": {
    "/api/users/{id}": {
      "get": {
        "summary": "Look up a user profile by ID",
        "parameters": [
          {
            "name": "id",
            "in": "path",
            "required": true,
            "schema": { "type": "string" }
          }
        ],
        "responses": {
          "200": { "description": "User profile JSON" }
        }
      }
    },
    "/demo.v1.WorkspaceService/ComputeQuote": {
      "post": {
        "summary": "Compute workspace seat pricing quote via ConnectRPC",
        "responses": {
          "200": { "description": "Quote calculation response" }
        }
      }
    },
    "/demo.v1.WorkspaceService/DescribeService": {
      "post": {
        "summary": "Describe workspace service metadata via ConnectRPC",
        "responses": {
          "200": { "description": "Service description response" }
        }
      }
    }
  }
}"#;

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ComputeQuoteRequest {
    pub workspace_name: String,
    pub seat_count: u32,
    pub annual_billing: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ComputeQuoteResponse {
    pub workspace_name: String,
    pub seat_count: u32,
    pub unit_price_usd: u32,
    pub monthly_total_usd: u32,
    pub annual_discount_applied: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct DescribeServiceRequest {
    pub include_endpoints: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct DescribeServiceResponse {
    pub service_name: String,
    pub version: String,
    pub endpoints: Vec<String>,
}

#[foundation_connectrpc::service(package = "demo.v1", codecs(json))]
pub trait WorkspaceService {
    #[mcp_tool(
        version = "1.0.0",
        description = "Compute a workspace subscription quote from seat count and billing mode"
    )]
    async fn compute_quote(
        &self,
        _ctx: RpcCtx,
        _req: Request<ComputeQuoteRequest>,
    ) -> ConnectResult<Response<ComputeQuoteResponse>>;

    #[mcp_tool(
        version = "1.0.0",
        description = "Describe the demo WorkspaceService capabilities and active endpoints"
    )]
    async fn describe_service(
        &self,
        _ctx: RpcCtx,
        _req: Request<DescribeServiceRequest>,
    ) -> ConnectResult<Response<DescribeServiceResponse>>;
}

struct WorkspaceServiceImpl;

impl WorkspaceService for WorkspaceServiceImpl {
    async fn compute_quote(
        &self,
        _ctx: RpcCtx,
        req: Request<ComputeQuoteRequest>,
    ) -> ConnectResult<Response<ComputeQuoteResponse>> {
        let input = req.msg;
        let unit_price_usd = if input.annual_billing { 24 } else { 30 };
        let monthly_total_usd = input.seat_count.saturating_mul(unit_price_usd);
        Ok(Response::new(ComputeQuoteResponse {
            workspace_name: input.workspace_name,
            seat_count: input.seat_count,
            unit_price_usd,
            monthly_total_usd,
            annual_discount_applied: input.annual_billing,
        }))
    }

    async fn describe_service(
        &self,
        _ctx: RpcCtx,
        req: Request<DescribeServiceRequest>,
    ) -> ConnectResult<Response<DescribeServiceResponse>> {
        let endpoints = if req.msg.include_endpoints {
            vec![
                "GET /api/users/:id".to_string(),
                format!("POST {COMPUTE_QUOTE_PROC}"),
                format!("POST {DESCRIBE_SERVICE_PROC}"),
                "POST /mcp".to_string(),
                "GET /openapi.json".to_string(),
                "GET /docs".to_string(),
            ]
        } else {
            Vec::new()
        };
        Ok(Response::new(DescribeServiceResponse {
            service_name: "demo.v1.WorkspaceService".to_string(),
            version: "1.0.0".to_string(),
            endpoints,
        }))
    }
}

#[derive(Default)]
struct DemoRpcHooks {
    started: AtomicUsize,
    succeeded: AtomicUsize,
    finished: AtomicUsize,
}

impl CallLifecycleHooks for DemoRpcHooks {
    fn on_start(&self, _ctx: &RpcCtx, spec: &Spec) {
        self.started.fetch_add(1, Ordering::SeqCst);
        tracing::info!(procedure = spec.procedure, "ConnectRPC call started");
    }

    fn on_success(&self, _ctx: &RpcCtx, spec: &Spec, duration: Duration) {
        self.succeeded.fetch_add(1, Ordering::SeqCst);
        tracing::info!(
            procedure = spec.procedure,
            elapsed_ms = duration.as_millis(),
            "ConnectRPC call succeeded"
        );
    }

    fn on_error(&self, _ctx: &RpcCtx, spec: &Spec, err: &ConnectError, duration: Duration) {
        tracing::warn!(
            procedure = spec.procedure,
            elapsed_ms = duration.as_millis(),
            error = %err,
            "ConnectRPC call failed"
        );
    }

    fn on_finish(&self, _ctx: &RpcCtx, _spec: &Spec, _duration: Duration) {
        self.finished.fetch_add(1, Ordering::SeqCst);
    }
}

fn lookup_user_profile(id: &str) -> Value {
    match id {
        "u-100" => json!({
            "id": "u-100",
            "name": "Ada Lovelace",
            "role": "principal_engineer",
            "workspace": "analytical-engine"
        }),
        "u-200" => json!({
            "id": "u-200",
            "name": "Grace Hopper",
            "role": "compiler_architect",
            "workspace": "cobol-systems"
        }),
        other => json!({
            "id": other,
            "name": format!("Member {other}"),
            "role": "member",
            "workspace": "default"
        }),
    }
}

#[foundation_http::get(
    "/api/users/:id",
    mcp = {
        name = "lookup_user",
        version = "1.0.0",
        description = "Look up a user profile by ID",
        schema = r#"{"type":"object","properties":{"id":{"type":"string","minLength":1}},"required":["id"]}"#,
    }
)]
fn get_user_by_id(ctx: Ctx, req: SimpleIncomingRequest, conn: Connection) -> ConnectionResult {
    let id = req
        .extensions
        .as_ref()
        .and_then(|ext| ext.get::<RouteParams>())
        .and_then(|params| params.get("id"))
        .unwrap_or("unknown");
    let profile = lookup_user_profile(id);
    send_json(conn, 200, &profile, &ctx)
}

struct DemoHttpRouteInvoker;

impl McpRouteInvoker for DemoHttpRouteInvoker {
    fn invoke_route<'a>(
        &'a self,
        _ctx: Ctx,
        method: &'static str,
        path: &'static str,
        args: Value,
    ) -> BoxFuture<'a, McpResult<McpToolOutput>> {
        Box::pin(async move {
            let id = args.get("id").and_then(Value::as_str).unwrap_or("unknown");
            let mut profile = lookup_user_profile(id);
            if let Some(obj) = profile.as_object_mut() {
                obj.insert("source_route".to_string(), json!(format!("{method} {path}")));
            }
            Ok(McpToolOutput::text(profile.to_string()).with_structured(profile))
        })
    }
}

fn build_demo_app() -> (HttpApp<Arc<dyn Serve>>, Arc<DemoRpcHooks>) {
    let rpc_hooks = Arc::new(DemoRpcHooks::default());
    let mut connect_router = Router::new().with_global_interceptors(vec![Arc::new(
        HooksInterceptor::new(rpc_hooks.clone()),
    )]);
    register_workspace_service(&mut connect_router, Arc::new(WorkspaceServiceImpl));

    let mut app = HttpApp::new_serve();
    app.ctx
        .store(McpRouteDispatcher::new(Arc::new(DemoHttpRouteInvoker)));
    app.middleware(LoggerMiddleware::info());
    app.middleware(CorsMiddleware::new(CorsConfig::permissive()));

    // Mount HTTP route (auto-registers `lookup_user` MCP tool).
    app.mount(get_user_by_id).expect("mount get_user_by_id");

    // Merge ConnectRPC MCP tools (`compute_quote`, `describe_service`) into the HTTP app MCP scope.
    app.register_mcp_scope(connect_router.mcp_scope())
        .expect("merge ConnectRPC MCP scope");

    // Mount ConnectRPC procedure endpoints onto the same HTTP server.
    let rpc_serve: Arc<dyn Serve> = Arc::new(ConnectRpcServe::new(connect_router.into_handler()));
    app.router.add_route_any(COMPUTE_QUOTE_PROC, &rpc_serve);
    app.router.add_route_any(DESCRIBE_SERVICE_PROC, &rpc_serve);

    // Mount OpenAPI JSON + Scalar UI and MCP Streamable HTTP endpoint.
    app.enable_openapi(
        OPENAPI_SPEC,
        OpenApiConfig::new("Combined HTTP + ConnectRPC + MCP Demo API", "1.0.0")
            .with_ui(DocsUi::Scalar),
    )
    .expect("enable openapi");
    app.enable_mcp("/mcp").expect("enable mcp");

    (app, rpc_hooks)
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
    let mut stream = TcpStream::connect(addr).expect("connect to demo server");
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

fn run_self_test() {
    let (app, rpc_hooks) = build_demo_app();
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback listener");
    let addr = listener.local_addr().expect("local addr");
    let shutdown = Arc::new(ShutdownSignal::new());
    let server_shutdown = Arc::clone(&shutdown);

    let config = ServerConfig::defaults()
        .with_keep_alive(KeepAliveConfig::defaults().with_idle_timeout(Duration::from_secs(5)));
    let bind_addr = addr.to_string();
    let server = HttpServer::with_config(app, &bind_addr, config);
    let server_thread = std::thread::spawn(move || {
        server.serve_with_listener(&listener, &server_shutdown);
    });

    println!("Self-test server listening on http://{addr}");

    // 1. Real HTTP GET /api/users/u-100.
    let user_resp = send_http1_request(addr, "GET", "/api/users/u-100", &[], &[]);
    assert_eq!(user_resp.status, 200);
    let user_json: Value = serde_json::from_slice(&user_resp.body).expect("parse user json");
    assert_eq!(user_json["name"], "Ada Lovelace");
    println!("[OK] GET /api/users/u-100 -> 200 name={}", user_json["name"]);

    // 2. Real ConnectRPC unary call to /demo.v1.WorkspaceService/ComputeQuote.
    let rpc_body = serde_json::to_vec(&json!({
        "workspace_name": "acme-core",
        "seat_count": 10,
        "annual_billing": true
    }))
    .expect("encode rpc request");
    let rpc_resp = send_http1_request(
        addr,
        "POST",
        COMPUTE_QUOTE_PROC,
        &[
            ("Content-Type", "application/json"),
            ("Connect-Protocol-Version", "1"),
        ],
        &rpc_body,
    );
    assert_eq!(rpc_resp.status, 200);
    let rpc_json: Value = serde_json::from_slice(&rpc_resp.body).expect("parse rpc json");
    assert_eq!(rpc_json["monthly_total_usd"], 240);
    assert_eq!(rpc_hooks.started.load(Ordering::SeqCst), 1);
    assert_eq!(rpc_hooks.succeeded.load(Ordering::SeqCst), 1);
    assert_eq!(rpc_hooks.finished.load(Ordering::SeqCst), 1);
    println!(
        "[OK] POST {COMPUTE_QUOTE_PROC} -> 200 monthly_total_usd={} (hooks started={}, finished={})",
        rpc_json["monthly_total_usd"],
        rpc_hooks.started.load(Ordering::SeqCst),
        rpc_hooks.finished.load(Ordering::SeqCst)
    );

    // 3. Real OpenAPI + Scalar Docs endpoints.
    let openapi_resp = send_http1_request(addr, "GET", "/openapi.json", &[], &[]);
    assert_eq!(openapi_resp.status, 200);
    let openapi_json: Value = serde_json::from_slice(&openapi_resp.body).expect("parse openapi");
    assert_eq!(openapi_json["openapi"], "3.1.0");
    println!("[OK] GET /openapi.json -> 200 OpenAPI {}", openapi_json["openapi"]);

    let docs_resp = send_http1_request(addr, "GET", "/docs", &[], &[]);
    assert_eq!(docs_resp.status, 200);
    assert!(String::from_utf8_lossy(&docs_resp.body).contains("@scalar/api-reference"));
    println!("[OK] GET /docs -> 200 Scalar UI verified");

    // 4. Real MCP Streamable HTTP flow covering BOTH HTTP and ConnectRPC tools.
    let mcp_headers = [
        ("Content-Type", "application/json"),
        ("Accept", "application/json, text/event-stream"),
        ("Mcp-Session-Id", "self-test-session"),
    ];

    let init_body = serde_json::to_vec(&json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "initialize",
        "params": {
            "protocolVersion": "2025-03-26",
            "capabilities": {},
            "clientInfo": { "name": "demo_self_test", "version": "1.0.0" }
        }
    }))
    .expect("encode initialize");
    let init_resp = send_http1_request(addr, "POST", "/mcp", &mcp_headers, &init_body);
    assert_eq!(init_resp.status, 200);
    assert!(init_resp
        .header("Content-Type")
        .is_some_and(|v| v.contains("application/json")));
    println!("[OK] POST /mcp initialize -> 200");

    let notif_body = serde_json::to_vec(&json!({
        "jsonrpc": "2.0",
        "method": "notifications/initialized"
    }))
    .expect("encode notification");
    let notif_resp = send_http1_request(addr, "POST", "/mcp", &mcp_headers, &notif_body);
    assert_eq!(notif_resp.status, 202);
    assert!(notif_resp.body.is_empty());
    println!("[OK] POST /mcp notifications/initialized -> 202");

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
    let tool_names: Vec<&str> = list_json["result"]["tools"]
        .as_array()
        .expect("tools array")
        .iter()
        .filter_map(|t| t["name"].as_str())
        .collect();
    assert_eq!(
        tool_names,
        vec!["compute_quote", "describe_service", "lookup_user"]
    );
    println!("[OK] POST /mcp tools/list -> 200 tools={tool_names:?}");

    // Call HTTP-backed MCP tool (`lookup_user`).
    let http_tool_body = serde_json::to_vec(&json!({
        "jsonrpc": "2.0",
        "id": 3,
        "method": "tools/call",
        "params": {
            "name": "lookup_user",
            "arguments": { "id": "u-200" }
        }
    }))
    .expect("encode lookup_user call");
    let http_tool_resp = send_http1_request(addr, "POST", "/mcp", &mcp_headers, &http_tool_body);
    assert_eq!(http_tool_resp.status, 200);
    let http_tool_json: Value =
        serde_json::from_slice(&http_tool_resp.body).expect("parse lookup_user response");
    assert_eq!(http_tool_json["result"]["isError"], false);
    assert_eq!(
        http_tool_json["result"]["structuredContent"]["name"],
        "Grace Hopper"
    );
    println!(
        "[OK] POST /mcp tools/call lookup_user -> 200 name={}",
        http_tool_json["result"]["structuredContent"]["name"]
    );

    // Call ConnectRPC-backed MCP tool (`compute_quote`).
    let rpc_tool_body = serde_json::to_vec(&json!({
        "jsonrpc": "2.0",
        "id": 4,
        "method": "tools/call",
        "params": {
            "name": "compute_quote",
            "arguments": {
                "workspace_name": "platform-team",
                "seat_count": 5,
                "annual_billing": false
            }
        }
    }))
    .expect("encode compute_quote call");
    let rpc_tool_resp = send_http1_request(addr, "POST", "/mcp", &mcp_headers, &rpc_tool_body);
    assert_eq!(rpc_tool_resp.status, 200);
    let rpc_tool_json: Value =
        serde_json::from_slice(&rpc_tool_resp.body).expect("parse compute_quote response");
    assert_eq!(rpc_tool_json["result"]["isError"], false);
    assert_eq!(
        rpc_tool_json["result"]["structuredContent"]["monthly_total_usd"],
        150
    );
    println!(
        "[OK] POST /mcp tools/call compute_quote -> 200 monthly_total_usd={}",
        rpc_tool_json["result"]["structuredContent"]["monthly_total_usd"]
    );

    shutdown.turn_on();
    let _ = TcpStream::connect(addr);
    let _ = server_thread.join();
    println!("All mcp_and_connectrpc_demo_server self-tests passed.");
}

fn run_live_server() {
    let port: u16 = std::env::var("DEMO_PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(18765);
    let bind_addr = format!("127.0.0.1:{port}");
    let listener = TcpListener::bind(&bind_addr).expect("bind live demo listener");
    let addr = listener.local_addr().expect("local addr");

    let (app, _rpc_hooks) = build_demo_app();
    let shutdown = Arc::new(ShutdownSignal::new());

    let config = ServerConfig::defaults()
        .with_keep_alive(KeepAliveConfig::defaults().with_idle_timeout(Duration::from_secs(30)));
    let server = HttpServer::with_config(app, &addr.to_string(), config);

    println!("READY http://{addr}/mcp");
    let _ = std::io::stdout().flush();

    server.serve_with_listener(&listener, &shutdown);
}

fn main() {
    let _pool_guard = initialize_pool(42, Some(4));

    if std::env::args().any(|arg| arg == "--self-test") {
        run_self_test();
    } else {
        run_live_server();
    }
}
