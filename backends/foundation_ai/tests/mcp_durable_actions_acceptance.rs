//! Live acceptance tests for exposing `agentic_v2` Durable Actions through `McpServiceScope`.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use foundation_ai::agentic_v2::{
    DurableActionMcpTool, MockToolAction, ToolActionDescriptor, ToolActionRegistry, ToolDescriptor,
};
use foundation_ai::types::Args;
use foundation_auth::authorization::{ActionKind, AuthDecision, CapabilityRule};
use foundation_core::durable::promises::shared::{ActionFuture, DurableAction, PromisePayload};
use foundation_jsonschema::scheme;
use foundation_mcp::{Ctx, McpScopeConfig, McpServiceScope, McpTool, McpToolSchema};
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

struct DeniedDurableAction {
    schema: Args,
    capability: CapabilityRule,
    invoked: Arc<AtomicBool>,
}

impl DeniedDurableAction {
    fn new(invoked: Arc<AtomicBool>) -> Self {
        let opts = scheme::object().build();
        Self {
            schema: Args::new(opts),
            capability: CapabilityRule::new(
                "secret.delete",
                vec![ActionKind::Read],
                AuthDecision::Deny {
                    reason: String::from("destructive delete is disabled"),
                },
            ),
            invoked,
        }
    }
}

impl DurableAction for DeniedDurableAction {
    fn action_name(&self) -> &str {
        "secret.delete"
    }

    fn version(&self) -> &str {
        "1.0.0"
    }

    fn run(&self, _payload: PromisePayload) -> ActionFuture<'_> {
        let invoked = Arc::clone(&self.invoked);
        Box::pin(async move {
            invoked.store(true, Ordering::SeqCst);
            Ok(PromisePayload::Text {
                value: String::from("should not execute"),
                content_type: None,
                metadata: BTreeMap::new(),
            })
        })
    }
}

impl ToolActionDescriptor for DeniedDurableAction {
    fn description(&self) -> &str {
        "Denied destructive action"
    }

    fn schema(&self) -> &Args {
        &self.schema
    }

    fn capability(&self) -> &CapabilityRule {
        &self.capability
    }
}

struct BinaryDurableAction {
    schema: Args,
    capability: CapabilityRule,
}

impl BinaryDurableAction {
    fn new() -> Self {
        let opts = scheme::object().build();
        Self {
            schema: Args::new(opts),
            capability: CapabilityRule::new(
                "artifact.bytes",
                vec![ActionKind::Read],
                AuthDecision::Allow,
            ),
        }
    }
}

impl DurableAction for BinaryDurableAction {
    fn action_name(&self) -> &str {
        "artifact.bytes"
    }

    fn version(&self) -> &str {
        "2.1.0"
    }

    fn run(&self, _payload: PromisePayload) -> ActionFuture<'_> {
        Box::pin(async move {
            Ok(PromisePayload::Binary {
                data: b"hello".to_vec(),
                content_type: Some(String::from("application/octet-stream")),
                metadata: BTreeMap::new(),
            })
        })
    }
}

impl ToolActionDescriptor for BinaryDurableAction {
    fn description(&self) -> &str {
        "Returns raw binary artifact bytes"
    }

    fn schema(&self) -> &Args {
        &self.schema
    }

    fn capability(&self) -> &CapabilityRule {
        &self.capability
    }
}

#[test]
fn durable_action_mcp_tool_direct_registration_meta_binary_and_capability_denial() {
    // 1. Direct DurableActionMcpTool::meta() returns real descriptor metadata and dynamic schema.
    let uppercase = Arc::new(UppercaseDurableAction::new());
    let uppercase_desc = ToolDescriptor::from_action(uppercase.as_ref());
    let uppercase_tool = DurableActionMcpTool::new(uppercase_desc.clone(), uppercase);
    let meta = uppercase_tool.meta();
    assert_eq!(meta.name.as_ref(), "text.uppercase");
    assert_eq!(meta.version.as_ref(), "1.0.0");
    assert_eq!(meta.description.as_ref(), "Convert input text to uppercase");
    assert_eq!(
        meta.input_schema,
        McpToolSchema::Dynamic(uppercase_desc.schema.schema.clone())
    );
    assert_eq!(meta.output_schema, None);

    // 2. Direct scope.register_tool(Arc::new(DurableActionMcpTool::new(...))) works without side-doors.
    let invoked = Arc::new(AtomicBool::new(false));
    let denied = Arc::new(DeniedDurableAction::new(Arc::clone(&invoked)));
    let denied_desc = ToolDescriptor::from_action(denied.as_ref());
    let denied_tool = Arc::new(DurableActionMcpTool::new(denied_desc, denied));

    let binary = Arc::new(BinaryDurableAction::new());
    let binary_desc = ToolDescriptor::from_action(binary.as_ref());
    let binary_tool = Arc::new(DurableActionMcpTool::new(binary_desc, binary));

    let mut scope = McpServiceScope::new(McpScopeConfig::new("direct-mcp", "1.0.0"));
    scope
        .register_tool(Arc::new(uppercase_tool))
        .expect("register uppercase directly");
    scope
        .register_tool(denied_tool)
        .expect("register denied action directly");
    scope
        .register_tool(binary_tool)
        .expect("register binary action directly");

    // 3. Capability denial blocks execution before action.run and returns isError: true.
    let deny_req = serde_json::to_vec(&json!({
        "jsonrpc": "2.0",
        "id": 10,
        "method": "tools/call",
        "params": {
            "name": "secret.delete",
            "arguments": {}
        }
    }))
    .expect("serialize deny call");
    let raw = futures_lite::future::block_on(scope.handle_json_bytes(Ctx::host(), &deny_req))
        .expect("handle denied tools/call")
        .expect("response bytes");
    let deny_resp: Value = serde_json::from_slice(&raw).expect("parse deny response");
    assert_eq!(deny_resp["result"]["isError"], true);
    assert!(!invoked.load(Ordering::SeqCst));
    assert!(deny_resp["result"]["content"][0]["text"]
        .as_str()
        .is_some_and(|msg| msg.contains("authorization denied")));

    // 4. Binary PromisePayload maps to base64-encoded MCP resource content block.
    let bin_req = serde_json::to_vec(&json!({
        "jsonrpc": "2.0",
        "id": 11,
        "method": "tools/call",
        "params": {
            "name": "artifact.bytes",
            "arguments": {}
        }
    }))
    .expect("serialize binary call");
    let raw = futures_lite::future::block_on(scope.handle_json_bytes(Ctx::host(), &bin_req))
        .expect("handle binary tools/call")
        .expect("response bytes");
    let bin_resp: Value = serde_json::from_slice(&raw).expect("parse binary response");
    assert_eq!(bin_resp["result"]["isError"], false);
    assert_eq!(bin_resp["result"]["content"][0]["type"], "resource");
    assert_eq!(
        bin_resp["result"]["content"][0]["resource"]["blob"],
        "aGVsbG8="
    );
    assert_eq!(
        bin_resp["result"]["content"][0]["resource"]["mimeType"],
        "application/octet-stream"
    );
}
