//! Live acceptance tests for exposing `agentic_v2` Durable Actions through `McpServiceScope`.

use std::collections::BTreeMap;
use std::sync::Arc;

use foundation_ai::agentic_v2::{MockToolAction, ToolActionDescriptor, ToolActionRegistry};
use foundation_ai::types::Args;
use foundation_auth::authorization::{ActionKind, AuthDecision, CapabilityRule};
use foundation_core::durable::promises::shared::{ActionFuture, DurableAction, PromisePayload};
use foundation_jsonschema::scheme;
use foundation_mcp::{Ctx, McpScopeConfig, McpServiceScope};
use serde_json::{json, Value};

struct UppercaseDurableAction {
    schema: Args,
    capability: CapabilityRule,
}

impl UppercaseDurableAction {
    fn new() -> Self {
        let opts = scheme::object()
            .required("text", scheme::string().min_len(1))
            .build();
        Self {
            schema: Args::new(opts),
            capability: CapabilityRule::new(
                "text.uppercase",
                vec![ActionKind::Read],
                AuthDecision::Allow,
            ),
        }
    }
}

impl DurableAction for UppercaseDurableAction {
    fn action_name(&self) -> &str {
        "text.uppercase"
    }

    fn version(&self) -> &str {
        "1.0.0"
    }

    fn run(&self, payload: PromisePayload) -> ActionFuture<'_> {
        Box::pin(async move {
            let input = match payload {
                PromisePayload::Json { value, .. } => value
                    .get("text")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned(),
                _ => String::new(),
            };
            Ok(PromisePayload::Json {
                value: json!({ "upper": input.to_uppercase() }),
                metadata: BTreeMap::new(),
            })
        })
    }
}

impl ToolActionDescriptor for UppercaseDurableAction {
    fn description(&self) -> &str {
        "Convert input text to uppercase"
    }

    fn schema(&self) -> &Args {
        &self.schema
    }

    fn capability(&self) -> &CapabilityRule {
        &self.capability
    }
}

#[test]
fn agentic_v2_durable_actions_expose_and_execute_through_mcp_scope() {
    let registry = ToolActionRegistry::new();
    registry
        .register(Arc::new(MockToolAction::new()), 256)
        .expect("register mock tool action");
    registry
        .register(Arc::new(UppercaseDurableAction::new()), 256)
        .expect("register uppercase durable action");

    let mut scope = McpServiceScope::new(McpScopeConfig::new("agentic-v2-mcp", "1.0.0"));
    let count = registry
        .register_into_mcp(&mut scope)
        .expect("register durable actions into MCP scope");
    assert_eq!(count, 2);

    // 1. tools/list returns both durable actions with their descriptions and schemas.
    let list_req = serde_json::to_vec(&json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "tools/list",
        "params": {}
    }))
    .expect("serialize tools/list");

    let raw = futures_lite::future::block_on(scope.handle_json_bytes(Ctx::host(), &list_req))
        .expect("handle tools/list")
        .expect("response bytes");
    let list_resp: Value = serde_json::from_slice(&raw).expect("parse tools/list");
    let tools = list_resp["result"]["tools"].as_array().expect("tools array");
    assert_eq!(tools.len(), 2);
    let names: Vec<&str> = tools
        .iter()
        .filter_map(|t| t["name"].as_str())
        .collect();
    assert_eq!(names, vec!["text.uppercase", "tool.mock"]);

    // 2. tools/call invokes the durable action directly without a parallel loop.
    let call_req = serde_json::to_vec(&json!({
        "jsonrpc": "2.0",
        "id": 2,
        "method": "tools/call",
        "params": {
            "name": "text.uppercase",
            "arguments": { "text": "durable mcp" }
        }
    }))
    .expect("serialize tools/call");

    let raw = futures_lite::future::block_on(scope.handle_json_bytes(Ctx::host(), &call_req))
        .expect("handle tools/call")
        .expect("response bytes");
    let call_resp: Value = serde_json::from_slice(&raw).expect("parse tools/call");
    assert_eq!(call_resp["result"]["isError"], false);
    assert_eq!(
        call_resp["result"]["structuredContent"]["upper"],
        "DURABLE MCP"
    );

    // 3. Invalid arguments fail JSON Schema validation (-32602).
    let invalid_req = serde_json::to_vec(&json!({
        "jsonrpc": "2.0",
        "id": 3,
        "method": "tools/call",
        "params": {
            "name": "text.uppercase",
            "arguments": {}
        }
    }))
    .expect("serialize invalid tools/call");

    let raw = futures_lite::future::block_on(scope.handle_json_bytes(Ctx::host(), &invalid_req))
        .expect("handle invalid tools/call")
        .expect("response bytes");
    let err_resp: Value = serde_json::from_slice(&raw).expect("parse error response");
    assert_eq!(err_resp["error"]["code"], -32602);
}
