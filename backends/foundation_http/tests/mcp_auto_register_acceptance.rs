//! Live acceptance tests for `foundation_http` MCP auto-registration and `/mcp` JSON-RPC 2.0 endpoint.

#![cfg(not(target_family = "wasm"))]
#![allow(clippy::needless_pass_by_value)]

use std::sync::Arc;

use foundation_http::foundation_mcp::{
    BoxFuture, McpResult, McpRouteDispatcher, McpRouteInvoker, McpToolOutput,
};
use foundation_http::shared::app::HttpApp;
use foundation_http::shared::serve::{ConnectionResult, ServeWriter};
use foundation_http::shared::serve_web::WebServe;
use foundation_http::shared::web_conn::{WebConn, WebConnectionResult};
use foundation_http::{
    Connection, Ctx, SendSafeBody, SimpleIncomingRequest, SimpleMethod,
};
use serde_json::{json, Value};

#[foundation_http::get(
    "/users",
    mcp = {
        version = "1.0.0",
        description = "List users filtered by role",
        schema = r#"{"type":"object","properties":{"role":{"type":"string"}},"required":["role"]}"#,
    }
)]
fn list_users(_ctx: Ctx, _req: SimpleIncomingRequest, _conn: Connection) -> ConnectionResult {
    ConnectionResult::Keep
}

#[foundation_http::get("/health")]
fn health(_ctx: Ctx, _req: SimpleIncomingRequest, _conn: Connection) -> ConnectionResult {
    ConnectionResult::Keep
}

struct LiveRouteInvoker;

impl McpRouteInvoker for LiveRouteInvoker {
    fn invoke_route<'a>(
        &'a self,
        _ctx: Ctx,
        method: &'static str,
        path: &'static str,
        args: Value,
    ) -> BoxFuture<'a, McpResult<McpToolOutput>> {
        Box::pin(async move {
            let role = args
                .get("role")
                .and_then(Value::as_str)
                .unwrap_or("unknown");
            let payload = json!({
                "method": method,
                "path": path,
                "users": [format!("{role}-1"), format!("{role}-2")],
            });
            Ok(McpToolOutput::text(payload.to_string()).with_structured(payload))
        })
    }
}

fn post_json_request(path: &str, body: &Value) -> SimpleIncomingRequest {
    let bytes = serde_json::to_vec(body).expect("serialize json body");
    SimpleIncomingRequest::builder()
        .with_method(SimpleMethod::POST)
        .with_parsed_url(path)
        .with_body(SendSafeBody::Bytes(bytes))
        .build()
        .expect("build POST request")
}

fn dispatch_web_post(
    app: &HttpApp<Arc<dyn WebServe>>,
    path: &str,
    body: &Value,
) -> (u16, String, Vec<u8>) {
    let router = app.router();
    let handler = router
        .read()
        .expect("router read")
        .dispatch(&SimpleMethod::POST, path)
        .expect("MCP route registered");
    let req = post_json_request(path, body);
    let mut conn = WebConn::new();
    let res = smol::block_on(handler.serve_web(app.context().clone(), req, &mut conn));
    assert!(
        matches!(res, WebConnectionResult::Ok),
        "expected WebConnectionResult::Ok"
    );
    let content_type = conn
        .headers
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case("content-type"))
        .map_or_else(String::new, |(_, v)| v.clone());
    (conn.status, content_type, conn.body.unwrap_or_default())
}

fn dispatch_writer_post(
    app: &HttpApp<Arc<dyn ServeWriter>>,
    path: &str,
    body: &Value,
) -> (u16, String) {
    let router = app.router();
    let handler = router
        .read()
        .expect("router read")
        .dispatch(&SimpleMethod::POST, path)
        .expect("MCP route registered");
    let req = post_json_request(path, body);
    let mut buf = Vec::new();
    let res = handler.serve_writer(app.context(), req, &mut buf);
    assert!(
        matches!(res, ConnectionResult::Keep),
        "expected ConnectionResult::Keep"
    );
    let raw = String::from_utf8_lossy(&buf).into_owned();
    let status = raw
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .and_then(|code| code.parse::<u16>().ok())
        .unwrap_or(0);
    (status, raw)
}

#[test]
fn http_route_with_mcp_auto_registers_and_responds_on_enable_mcp() {
    let mut native_app = HttpApp::new_serve();
    native_app.mount(list_users).expect("mount list_users");
    native_app.mount(health).expect("mount health");
    native_app.enable_mcp("/mcp").expect("enable mcp");

    // Only the MCP-annotated route auto-registered into the scope.
    let descriptors = native_app.mcp_scope().list_tools();
    assert_eq!(descriptors.len(), 1);
    assert_eq!(descriptors[0].name, "list_users");
    assert_eq!(descriptors[0].description, "List users filtered by role");

    // Share the auto-registered scope into WebServe and ServeWriter apps with a live route dispatcher.
    let mut web_app = HttpApp::new_web();
    web_app
        .ctx
        .store(McpRouteDispatcher::new(Arc::new(LiveRouteInvoker)));
    web_app
        .register_mcp_scope(&native_app.mcp_scope())
        .expect("merge scope");
    web_app.enable_mcp("/mcp").expect("enable web mcp");

    // 1. tools/list returns the auto-registered route tool and its JSON Schema.
    let (status, ct, bytes) = dispatch_web_post(
        &web_app,
        "/mcp",
        &json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "tools/list",
            "params": {}
        }),
    );
    assert_eq!(status, 200);
    assert!(ct.contains("application/json"));
    let list_resp: Value = serde_json::from_slice(&bytes).expect("parse tools/list response");
    let tools = list_resp["result"]["tools"].as_array().expect("tools array");
    assert_eq!(tools.len(), 1);
    assert_eq!(tools[0]["name"], "list_users");
    assert_eq!(tools[0]["inputSchema"]["required"], json!(["role"]));

    // 2. tools/call with valid arguments invokes the route dispatcher live.
    let (status, ct, bytes) = dispatch_web_post(
        &web_app,
        "/mcp",
        &json!({
            "jsonrpc": "2.0",
            "id": 2,
            "method": "tools/call",
            "params": {
                "name": "list_users",
                "arguments": { "role": "admin" }
            }
        }),
    );
    assert_eq!(status, 200);
    assert!(ct.contains("application/json"));
    let call_resp: Value = serde_json::from_slice(&bytes).expect("parse tools/call response");
    assert_eq!(call_resp["result"]["isError"], false);
    assert_eq!(call_resp["result"]["structuredContent"]["method"], "GET");
    assert_eq!(call_resp["result"]["structuredContent"]["path"], "/users");
    assert_eq!(
        call_resp["result"]["structuredContent"]["users"],
        json!(["admin-1", "admin-2"])
    );

    // 3. tools/call with missing required argument fails schema validation (-32602).
    let (status, _, bytes) = dispatch_web_post(
        &web_app,
        "/mcp",
        &json!({
            "jsonrpc": "2.0",
            "id": 3,
            "method": "tools/call",
            "params": {
                "name": "list_users",
                "arguments": {}
            }
        }),
    );
    assert_eq!(status, 200);
    let err_resp: Value = serde_json::from_slice(&bytes).expect("parse validation error");
    assert_eq!(err_resp["error"]["code"], -32602);

    // 4. JSON-RPC notification returns 202 Accepted with empty body.
    let (status, _, bytes) = dispatch_web_post(
        &web_app,
        "/mcp",
        &json!({
            "jsonrpc": "2.0",
            "method": "notifications/initialized"
        }),
    );
    assert_eq!(status, 202);
    assert!(bytes.is_empty());

    // 5. ServeWriter path handles batch JSON-RPC requests.
    let mut writer_app = HttpApp::new_writer();
    writer_app
        .ctx
        .store(McpRouteDispatcher::new(Arc::new(LiveRouteInvoker)));
    writer_app
        .register_mcp_scope(&native_app.mcp_scope())
        .expect("merge scope into writer app");
    writer_app.enable_mcp("/mcp").expect("enable writer mcp");

    let (status, raw) = dispatch_writer_post(
        &writer_app,
        "/mcp",
        &json!([
            { "jsonrpc": "2.0", "id": 10, "method": "ping" },
            { "jsonrpc": "2.0", "id": 11, "method": "tools/list" }
        ]),
    );
    assert_eq!(status, 200);
    assert!(raw.contains("application/json"));
    assert!(raw.contains("\"list_users\""));
}
