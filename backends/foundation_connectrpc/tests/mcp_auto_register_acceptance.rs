//! Live acceptance tests for `#[foundation_connectrpc::service]` `#[mcp_tool(...)]` auto-registration.

use std::sync::Arc;

use foundation_connectrpc::foundation_mcp::{ConstProperty, ConstSchema, Ctx, Validatable};
use foundation_connectrpc::{ConnectResult, Request, Response, Router, RpcCtx};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EchoRequest {
    pub message: String,
}

static ECHO_MSG_SCHEMA: ConstSchema = ConstSchema::string().with_min_length(1);
static ECHO_PROPS: &[ConstProperty] = &[ConstProperty::new("message", &ECHO_MSG_SCHEMA)];
static ECHO_REQUIRED: &[&str] = &["message"];

impl Validatable for EchoRequest {
    const SCHEMA: ConstSchema = ConstSchema::object()
        .with_properties(ECHO_PROPS)
        .with_required(ECHO_REQUIRED);
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EchoResponse {
    pub echoed: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PingRequest {
    pub nonce: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PingResponse {
    pub pong: String,
}

#[foundation_connectrpc::service(package = "demo.v1", codecs(json))]
pub trait DemoService {
    #[mcp_tool(version = "1.0.0", description = "Echo a greeting message")]
    async fn echo(
        &self,
        _ctx: RpcCtx,
        _req: Request<EchoRequest>,
    ) -> ConnectResult<Response<EchoResponse>>;

    #[mcp_tool(
        name = "custom_ping",
        version = "1.0.0",
        description = "Ping with an explicit JSON Schema",
        schema = r#"{"type":"object","properties":{"nonce":{"type":"string"}},"required":["nonce"]}"#
    )]
    async fn ping(
        &self,
        _ctx: RpcCtx,
        _req: Request<PingRequest>,
    ) -> ConnectResult<Response<PingResponse>>;

    async fn internal_only(
        &self,
        _ctx: RpcCtx,
        _req: Request<PingRequest>,
    ) -> ConnectResult<Response<PingResponse>>;
}

struct DemoServiceImpl;

impl DemoService for DemoServiceImpl {
    async fn echo(
        &self,
        _ctx: RpcCtx,
        req: Request<EchoRequest>,
    ) -> ConnectResult<Response<EchoResponse>> {
        Ok(Response::new(EchoResponse {
            echoed: format!("echo: {}", req.msg.message),
        }))
    }

    async fn ping(
        &self,
        _ctx: RpcCtx,
        req: Request<PingRequest>,
    ) -> ConnectResult<Response<PingResponse>> {
        Ok(Response::new(PingResponse {
            pong: format!("pong: {}", req.msg.nonce),
        }))
    }

    async fn internal_only(
        &self,
        _ctx: RpcCtx,
        req: Request<PingRequest>,
    ) -> ConnectResult<Response<PingResponse>> {
        Ok(Response::new(PingResponse {
            pong: req.msg.nonce,
        }))
    }
}

#[test]
fn connectrpc_service_mcp_tool_methods_auto_register_and_execute_live() {
    let mut router = Router::new();
    register_demo_service(&mut router, Arc::new(DemoServiceImpl));

    // Only the two #[mcp_tool]-annotated methods are registered on the router's MCP scope.
    let tools = router.mcp_scope().list_tools();
    let names: Vec<&str> = tools.iter().map(|t| t.name.as_str()).collect();
    assert_eq!(names, vec!["custom_ping", "echo"]);

    let scope = router.into_mcp_scope();

    // 1. Call `echo` (schema derived automatically from `EchoRequest: Validatable`).
    let call_payload = serde_json::to_vec(&json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "tools/call",
        "params": {
            "name": "echo",
            "arguments": { "message": "hello mcp" }
        }
    }))
    .expect("encode request");

    let raw = futures_lite::future::block_on(scope.handle_json_bytes(Ctx::host(), &call_payload))
        .expect("handle_json_bytes")
        .expect("response bytes");
    let resp: Value = serde_json::from_slice(&raw).expect("decode response");
    assert_eq!(resp["result"]["isError"], false);
    assert_eq!(
        resp["result"]["structuredContent"]["echoed"],
        "echo: hello mcp"
    );

    // 2. Reject invalid `echo` arguments (empty string violates min_len(1) on Validatable::SCHEMA).
    let bad_payload = serde_json::to_vec(&json!({
        "jsonrpc": "2.0",
        "id": 2,
        "method": "tools/call",
        "params": {
            "name": "echo",
            "arguments": { "message": "" }
        }
    }))
    .expect("encode bad request");

    let raw = futures_lite::future::block_on(scope.handle_json_bytes(Ctx::host(), &bad_payload))
        .expect("handle_json_bytes")
        .expect("response bytes");
    let err_resp: Value = serde_json::from_slice(&raw).expect("decode error response");
    assert_eq!(err_resp["error"]["code"], -32602);

    // 3. Call `custom_ping` (explicit name + explicit schema).
    let ping_payload = serde_json::to_vec(&json!({
        "jsonrpc": "2.0",
        "id": 3,
        "method": "tools/call",
        "params": {
            "name": "custom_ping",
            "arguments": { "nonce": "abc-123" }
        }
    }))
    .expect("encode ping request");

    let raw = futures_lite::future::block_on(scope.handle_json_bytes(Ctx::host(), &ping_payload))
        .expect("handle_json_bytes")
        .expect("response bytes");
    let ping_resp: Value = serde_json::from_slice(&raw).expect("decode ping response");
    assert_eq!(ping_resp["result"]["isError"], false);
    assert_eq!(
        ping_resp["result"]["structuredContent"]["pong"],
        "pong: abc-123"
    );
}
