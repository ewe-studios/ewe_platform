//! Acceptance scenarios for `foundation_mcp` protocol dispatch, schema validation,
//! batching, standalone tools, and struct tool integration.

use std::sync::Arc;

use foundation_context::Ctx;
use foundation_errstacks::ErrorTrace;
use foundation_jsonschema::{ConstProperty, ConstSchema, Validatable};
use foundation_mcp::{
    BoxFuture, McpContentBlock, McpError, McpResult, McpRouteDispatcher, McpRouteInvoker,
    McpScopeConfig, McpTool, McpToolOutput,
};
use futures_lite::future::block_on;
use serde::Deserialize;
use serde_json::{json, Value};

use crate::infra::McpScopeDriver;

#[foundation_mcp::tool(
    version = "1.0.0",
    description = "Echoes a caller message",
    schema = r#"{"type":"object","properties":{"message":{"type":"string","minLength":1}},"required":["message"]}"#
)]
fn echo_message(_ctx: Ctx, args: Value) -> McpResult<McpToolOutput> {
    let Value::Object(mut obj) = args else {
        return Err(ErrorTrace::new(McpError::InvalidArguments {
            tool: String::from("echo_message"),
            message: String::from("expected JSON object arguments"),
        }));
    };
    let Some(Value::String(msg)) = obj.remove("message") else {
        return Err(ErrorTrace::new(McpError::InvalidArguments {
            tool: String::from("echo_message"),
            message: String::from("missing string 'message' argument"),
        }));
    };
    Ok(McpToolOutput::text(format!("echo: {msg}")).with_structured(json!({ "echoed": msg })))
}

#[derive(Debug, Clone, Copy, Deserialize)]
struct AddArgs {
    left: i64,
    right: i64,
}

static ADD_LEFT_SCHEMA: ConstSchema = ConstSchema::integer();
static ADD_RIGHT_SCHEMA: ConstSchema = ConstSchema::integer();
static ADD_PROPERTIES: [ConstProperty; 2] = [
    ConstProperty::new("left", &ADD_LEFT_SCHEMA),
    ConstProperty::new("right", &ADD_RIGHT_SCHEMA),
];

impl Validatable for AddArgs {
    const SCHEMA: ConstSchema = ConstSchema::object()
        .with_properties(&ADD_PROPERTIES)
        .with_required(&["left", "right"]);
}

#[foundation_mcp::tool(
    name = "math.add",
    version = "2.0.0",
    description = "Adds two integers",
    schema = AddArgs::SCHEMA
)]
fn add_integers(_ctx: Ctx, args: AddArgs) -> McpResult<McpToolOutput> {
    let sum = args.left.checked_add(args.right).ok_or_else(|| {
        ErrorTrace::new(McpError::ToolExecution {
            tool: String::from("math.add"),
            message: String::from("integer overflow"),
        })
    })?;
    Ok(McpToolOutput::text(sum.to_string()).with_structured(json!({ "sum": sum })))
}

#[foundation_mcp::tool(
    version = "1.0.0",
    description = "Always returns a tool execution failure",
    schema = r#"{"type":"object"}"#
)]
fn failing_tool(_ctx: Ctx, _args: Value) -> McpResult<McpToolOutput> {
    Err(ErrorTrace::new(McpError::ToolExecution {
        tool: String::from("failing_tool"),
        message: String::from("simulated downstream outage"),
    }))
}

#[foundation_mcp::tool(
    name = "service_health",
    version = "1.0.0",
    description = "Checks service health via struct tool",
    schema = r#"{"type":"object","properties":{"verbose":{"type":"boolean"}}}"#
)]
struct StructHealthTool;

struct StubRouteInvoker;

impl McpRouteInvoker for StubRouteInvoker {
    fn invoke_route<'a>(
        &'a self,
        _ctx: Ctx,
        method: &'static str,
        path: &'static str,
        args: Value,
    ) -> BoxFuture<'a, McpResult<McpToolOutput>> {
        Box::pin(async move {
            Ok(McpToolOutput::text(format!("{method} {path}"))
                .with_structured(json!({ "method": method, "path": path, "args": args })))
        })
    }
}

#[test]
fn standalone_tool_lifecycle_initialize_list_and_call() {
    block_on(async {
        let mut driver = McpScopeDriver::new(McpScopeConfig::new("ewe-test-server", "0.1.0"));
        driver
            .register_tool(Arc::new(echo_message))
            .expect("register echo_message");
        driver
            .register_tool(Arc::new(add_integers))
            .expect("register add_integers");

        // 1. initialize
        let init_resp = driver
            .send_json(&json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "initialize",
                "params": {
                    "protocolVersion": "2025-03-26",
                    "capabilities": {},
                    "clientInfo": { "name": "test-client", "version": "1.0.0" }
                }
            }))
            .await
            .expect("initialize succeeds")
            .expect("initialize returns response");
        assert_eq!(init_resp["id"], 1);
        assert_eq!(init_resp["result"]["serverInfo"]["name"], "ewe-test-server");
        assert_eq!(init_resp["result"]["serverInfo"]["version"], "0.1.0");
        assert!(init_resp["result"]["capabilities"]["tools"].is_object());

        // 2. notifications/initialized produces no response
        let note_resp = driver
            .send_json(&json!({
                "jsonrpc": "2.0",
                "method": "notifications/initialized"
            }))
            .await
            .expect("notification succeeds");
        assert!(note_resp.is_none());

        // 3. ping
        let ping_resp = driver
            .send_json(&json!({
                "jsonrpc": "2.0",
                "id": "p-1",
                "method": "ping"
            }))
            .await
            .expect("ping succeeds")
            .expect("ping returns response");
        assert_eq!(ping_resp["id"], "p-1");
        assert_eq!(ping_resp["result"], json!({}));

        // 4. tools/list
        let list_resp = driver
            .send_json(&json!({
                "jsonrpc": "2.0",
                "id": 2,
                "method": "tools/list"
            }))
            .await
            .expect("tools/list succeeds")
            .expect("tools/list returns response");
        let tools = list_resp["result"]["tools"]
            .as_array()
            .expect("tools array");
        assert_eq!(tools.len(), 2);
        assert_eq!(tools[0]["name"], "echo_message");
        assert_eq!(tools[1]["name"], "math.add");

        // 5. tools/call valid arguments
        let call_resp = driver
            .send_json(&json!({
                "jsonrpc": "2.0",
                "id": 3,
                "method": "tools/call",
                "params": {
                    "name": "math.add",
                    "arguments": { "left": 19, "right": 23 }
                }
            }))
            .await
            .expect("tools/call succeeds")
            .expect("tools/call returns response");
        assert_eq!(call_resp["result"]["isError"], false);
        assert_eq!(call_resp["result"]["content"][0]["type"], "text");
        assert_eq!(call_resp["result"]["content"][0]["text"], "42");
        assert_eq!(call_resp["result"]["structuredContent"]["sum"], 42);
    });
}

#[test]
fn rejects_invalid_arguments_and_maps_tool_execution_errors() {
    block_on(async {
        let mut driver = McpScopeDriver::new(McpScopeConfig::new("ewe-test-server", "0.1.0"));
        driver
            .register_tool(Arc::new(echo_message))
            .expect("register echo_message");
        driver
            .register_tool(Arc::new(failing_tool))
            .expect("register failing_tool");

        // Invalid argument violates minLength: 1 before tool execution.
        let invalid_resp = driver
            .send_json(&json!({
                "jsonrpc": "2.0",
                "id": 10,
                "method": "tools/call",
                "params": {
                    "name": "echo_message",
                    "arguments": { "message": "" }
                }
            }))
            .await
            .expect("returns JSON-RPC error response")
            .expect("has response");
        assert_eq!(invalid_resp["error"]["code"], -32602);
        assert!(invalid_resp["error"]["data"]["errors"]
            .as_array()
            .is_some_and(|errs| !errs.is_empty()));

        // Tool returning McpError::ToolExecution maps to MCP isError: true payload.
        let exec_err_resp = driver
            .send_json(&json!({
                "jsonrpc": "2.0",
                "id": 11,
                "method": "tools/call",
                "params": {
                    "name": "failing_tool",
                    "arguments": {}
                }
            }))
            .await
            .expect("returns MCP tool error response")
            .expect("has response");
        assert_eq!(exec_err_resp["result"]["isError"], true);
        let err_text = exec_err_resp["result"]["content"][0]["text"]
            .as_str()
            .expect("error content text");
        assert!(err_text.contains("simulated downstream outage"));
    });
}

#[test]
fn handles_jsonrpc_batch_requests_and_omits_notifications() {
    block_on(async {
        let mut driver = McpScopeDriver::new(
            McpScopeConfig::new("ewe-test-server", "0.1.0").with_max_batch_size(5),
        );
        driver
            .register_tool(Arc::new(echo_message))
            .expect("register echo_message");

        let batch_resp = driver
            .send_json(&json!([
                { "jsonrpc": "2.0", "id": 1, "method": "ping" },
                { "jsonrpc": "2.0", "method": "notifications/initialized" },
                {
                    "jsonrpc": "2.0",
                    "id": 2,
                    "method": "tools/call",
                    "params": { "name": "echo_message", "arguments": { "message": "batch" } }
                }
            ]))
            .await
            .expect("batch succeeds")
            .expect("batch returns JSON array");

        let items = batch_resp.as_array().expect("batch response is array");
        assert_eq!(items.len(), 2);
        assert_eq!(items[0]["id"], 1);
        assert_eq!(items[0]["result"], json!({}));
        assert_eq!(items[1]["id"], 2);
        assert_eq!(items[1]["result"]["content"][0]["text"], "echo: batch");

        // Empty batch array is rejected.
        let empty_err = driver
            .send_raw(b"[]")
            .await
            .expect_err("empty batch must fail");
        assert!(matches!(empty_err, McpError::Codec(_)));
    });
}

#[test]
fn struct_tool_dispatches_via_ctx_route_dispatcher() {
    block_on(async {
        assert_eq!(StructHealthTool.meta().name, "service_health");
        assert_eq!(StructHealthTool.meta().version, "1.0.0");

        let mut driver = McpScopeDriver::new(McpScopeConfig::new("http-mcp", "1.0.0"));
        driver
            .ctx()
            .store(McpRouteDispatcher::new(Arc::new(StubRouteInvoker)));
        driver
            .register_tool(Arc::new(StructHealthTool))
            .expect("register StructHealthTool");

        let resp = driver
            .send_json(&json!({
                "jsonrpc": "2.0",
                "id": 99,
                "method": "tools/call",
                "params": {
                    "name": "service_health",
                    "arguments": { "verbose": true }
                }
            }))
            .await
            .expect("struct tool call succeeds")
            .expect("has response");

        assert_eq!(resp["result"]["isError"], false);
        assert_eq!(resp["result"]["content"][0]["text"], "MCP service_health");
        assert_eq!(
            resp["result"]["structuredContent"]["args"]["verbose"],
            json!(true)
        );

        let block = McpContentBlock::Text(String::from("ok"));
        let encoded = serde_json::to_value(&block).expect("encode block");
        assert_eq!(encoded, json!({ "type": "text", "text": "ok" }));
    });
}
