//! Unit tests for `foundation_mcp` content blocks, config limits, schema registration,
//! protocol errors, and extension traits.

use std::sync::Arc;

use foundation_context::{Ctx, MonotonicClock};
use foundation_jsonschema::ConstSchema;
use foundation_mcp::{
    BoxFuture, McpContentBlock, McpError, McpPrompt, McpPromptArgument, McpPromptMessage,
    McpPromptMeta, McpResource, McpResourceMeta, McpResult, McpScopeConfig, McpServiceScope,
    McpTool, McpToolMeta, McpToolOutput,
};
use futures_lite::future::block_on;
use proptest::prelude::*;
use serde_json::{json, Value};

static INVALID_BOUNDS_SCHEMA: ConstSchema =
    ConstSchema::string().with_min_length(10).with_max_length(2);

struct InvalidSchemaTool;

impl McpTool for InvalidSchemaTool {
    fn meta(&self) -> McpToolMeta {
        McpToolMeta::new_static(
            "bad_schema",
            "1.0.0",
            "Tool with inverted string length bounds",
            &INVALID_BOUNDS_SCHEMA,
            None,
        )
    }

    fn call(&self, _ctx: Ctx, _args: Value) -> BoxFuture<'_, McpResult<McpToolOutput>> {
        Box::pin(async { Ok(McpToolOutput::text("unreachable")) })
    }
}

static EMPTY_OBJ_SCHEMA: ConstSchema = ConstSchema::object();

struct EmptyNameTool;

impl McpTool for EmptyNameTool {
    fn meta(&self) -> McpToolMeta {
        McpToolMeta::new_static(
            "   ",
            "1.0.0",
            "Tool with blank name",
            &EMPTY_OBJ_SCHEMA,
            None,
        )
    }

    fn call(&self, _ctx: Ctx, _args: Value) -> BoxFuture<'_, McpResult<McpToolOutput>> {
        Box::pin(async { Ok(McpToolOutput::text("unreachable")) })
    }
}

struct SimpleTool;

impl McpTool for SimpleTool {
    fn meta(&self) -> McpToolMeta {
        McpToolMeta::new_static(
            "simple",
            "1.0.0",
            "Simple test tool",
            &EMPTY_OBJ_SCHEMA,
            Some(&EMPTY_OBJ_SCHEMA),
        )
    }

    fn call(&self, _ctx: Ctx, _args: Value) -> BoxFuture<'_, McpResult<McpToolOutput>> {
        Box::pin(async { Ok(McpToolOutput::text("simple ok")) })
    }
}

struct SampleResource;

impl McpResource for SampleResource {
    fn meta(&self) -> McpResourceMeta {
        McpResourceMeta {
            uri: "mem://status",
            name: "status",
            description: Some("Runtime status"),
            mime_type: Some("text/plain"),
        }
    }

    fn read(&self, _ctx: Ctx) -> BoxFuture<'_, McpResult<McpContentBlock>> {
        Box::pin(async {
            Ok(McpContentBlock::Resource {
                uri: String::from("mem://status"),
                mime_type: Some(String::from("text/plain")),
                text: Some(String::from("ready")),
                blob: None,
            })
        })
    }
}

static PROMPT_ARGS: [McpPromptArgument; 1] = [McpPromptArgument {
    name: "topic",
    description: Some("Topic to summarize"),
    required: true,
}];

struct SamplePrompt;

impl McpPrompt for SamplePrompt {
    fn meta(&self) -> McpPromptMeta {
        McpPromptMeta {
            name: "summarize",
            description: Some("Builds a summary prompt"),
            arguments: &PROMPT_ARGS,
        }
    }

    fn get(&self, _ctx: Ctx, args: Value) -> BoxFuture<'_, McpResult<Vec<McpPromptMessage>>> {
        Box::pin(async move {
            let topic = args
                .get("topic")
                .and_then(Value::as_str)
                .unwrap_or("general");
            Ok(vec![McpPromptMessage {
                role: String::from("user"),
                content: McpContentBlock::Text(format!("Summarize {topic}")),
            }])
        })
    }
}

#[test]
fn content_blocks_roundtrip_wire_json() {
    let blocks = [
        McpContentBlock::Text(String::from("hello")),
        McpContentBlock::Image {
            data: String::from("AQID"),
            mime_type: String::from("image/png"),
        },
        McpContentBlock::Audio {
            data: String::from("BAUG"),
            mime_type: String::from("audio/wav"),
        },
        McpContentBlock::Resource {
            uri: String::from("file:///tmp/a.txt"),
            mime_type: Some(String::from("text/plain")),
            text: Some(String::from("body")),
            blob: None,
        },
    ];

    for block in blocks {
        let json_val = serde_json::to_value(&block).expect("serialize content block");
        let decoded: McpContentBlock =
            serde_json::from_value(json_val).expect("deserialize content block");
        assert_eq!(decoded, block);
    }
}

#[test]
fn register_tool_rejects_invalid_schema_empty_name_and_duplicates() {
    let mut scope = McpServiceScope::new(McpScopeConfig::default());

    let bad = scope
        .register_tool(Arc::new(InvalidSchemaTool))
        .expect_err("invalid schema must fail");
    assert!(matches!(
        bad.current_context(),
        McpError::InvalidSchema { .. }
    ));

    let blank = scope
        .register_tool(Arc::new(EmptyNameTool))
        .expect_err("blank tool name must fail");
    assert!(matches!(
        blank.current_context(),
        McpError::InvalidSchema { .. }
    ));

    scope
        .register_tool(Arc::new(SimpleTool))
        .expect("first registration succeeds");

    let dup = scope
        .register_tool(Arc::new(SimpleTool))
        .expect_err("duplicate registration must fail");
    assert_eq!(
        dup.current_context(),
        &McpError::DuplicateTool {
            name: String::from("simple")
        }
    );

    let listed = scope.list_tools();
    assert_eq!(listed.len(), 1);
    assert!(listed[0].output_schema.is_some());
}

#[test]
fn enforces_max_body_bytes_and_unknown_methods_and_tools() {
    block_on(async {
        let ctx = Ctx::fixed(Arc::new(MonotonicClock::new()));
        let scope = McpServiceScope::new(
            McpScopeConfig::new("srv", "1.0.0")
                .with_protocol_version("2025-03-26")
                .with_max_body_bytes(32),
        );
        assert_eq!(scope.config().max_body_bytes, 32);

        let big = vec![b' '; 64];
        let err = scope
            .handle_jsonrpc(ctx.fork(), &big)
            .await
            .expect_err("oversized body must fail");
        assert_eq!(
            err.current_context(),
            &McpError::PayloadTooLarge {
                actual: 64,
                limit: 32
            }
        );

        let scope = McpServiceScope::new(McpScopeConfig::new("srv", "1.0.0"));

        // Unknown method -> -32601
        let unknown_method = serde_json::to_vec(&json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "unknown/op"
        }))
        .expect("encode");
        let resp: Value = serde_json::from_slice(
            &scope
                .handle_jsonrpc(ctx.fork(), &unknown_method)
                .await
                .expect("dispatch")
                .expect("response"),
        )
        .expect("decode");
        assert_eq!(resp["error"]["code"], -32601);

        // Unknown tool -> -32602
        let unknown_tool = serde_json::to_vec(&json!({
            "jsonrpc": "2.0",
            "id": 2,
            "method": "tools/call",
            "params": { "name": "missing" }
        }))
        .expect("encode");
        let resp: Value = serde_json::from_slice(
            &scope
                .handle_jsonrpc(ctx.fork(), &unknown_tool)
                .await
                .expect("dispatch")
                .expect("response"),
        )
        .expect("decode");
        assert_eq!(resp["error"]["code"], -32602);
    });
}

#[test]
fn resource_and_prompt_extension_traits_execute() {
    block_on(async {
        let ctx = Ctx::fixed(Arc::new(MonotonicClock::new()));
        let res = SampleResource;
        assert_eq!(res.meta().uri, "mem://status");
        let block = res.read(ctx.fork()).await.expect("read resource");
        assert!(matches!(block, McpContentBlock::Resource { .. }));

        let prompt = SamplePrompt;
        assert_eq!(prompt.meta().name, "summarize");
        let messages = prompt
            .get(ctx, json!({ "topic": "rust" }))
            .await
            .expect("get prompt");
        assert_eq!(messages.len(), 1);
        assert_eq!(
            messages[0].content,
            McpContentBlock::Text(String::from("Summarize rust"))
        );
    });
}

struct DynamicOutputCheckedTool {
    return_invalid_output: bool,
}

impl McpTool for DynamicOutputCheckedTool {
    fn meta(&self) -> McpToolMeta {
        McpToolMeta::new_dynamic(
            "dynamic.checked",
            "1.0.0",
            "Dynamic tool with strict output schema",
            json!({
                "type": "object",
                "properties": { "input": { "type": "string" } },
                "required": ["input"]
            }),
            Some(json!({
                "type": "object",
                "properties": { "count": { "type": "integer" } },
                "required": ["count"]
            })),
        )
    }

    fn call(&self, _ctx: Ctx, _args: Value) -> BoxFuture<'_, McpResult<McpToolOutput>> {
        let invalid = self.return_invalid_output;
        Box::pin(async move {
            if invalid {
                Ok(McpToolOutput::text("bad").with_structured(json!({ "count": "not-an-int" })))
            } else {
                Ok(McpToolOutput::text("ok").with_structured(json!({ "count": 42 })))
            }
        })
    }
}

#[test]
fn validates_dynamic_tool_and_rejects_invalid_structured_output() {
    block_on(async {
        let ctx = Ctx::fixed(Arc::new(MonotonicClock::new()));

        let mut valid_scope = McpServiceScope::new(McpScopeConfig::new("srv", "1.0.0"));
        valid_scope
            .register_tool(Arc::new(DynamicOutputCheckedTool {
                return_invalid_output: false,
            }))
            .expect("register dynamic tool");

        let call_req = serde_json::to_vec(&json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "tools/call",
            "params": {
                "name": "dynamic.checked",
                "arguments": { "input": "hello" }
            }
        }))
        .expect("encode call");

        let ok_bytes = valid_scope
            .handle_jsonrpc(ctx.fork(), &call_req)
            .await
            .expect("valid structured output passes")
            .expect("response bytes");
        let ok_resp: Value = serde_json::from_slice(&ok_bytes).expect("decode response");
        assert_eq!(ok_resp["result"]["structuredContent"]["count"], 42);

        let mut invalid_scope = McpServiceScope::new(McpScopeConfig::new("srv", "1.0.0"));
        invalid_scope
            .register_tool(Arc::new(DynamicOutputCheckedTool {
                return_invalid_output: true,
            }))
            .expect("register dynamic tool");

        let err = invalid_scope
            .handle_jsonrpc(ctx, &call_req)
            .await
            .expect_err("invalid structured output must fail validation");
        assert!(matches!(
            err.current_context(),
            McpError::InvalidOutput { tool, .. } if tool == "dynamic.checked"
        ));
    });
}

proptest! {
    #[test]
    fn text_content_block_roundtrips_arbitrary_strings(text in ".*") {
        let block = McpContentBlock::Text(text.clone());
        let encoded = serde_json::to_vec(&block).expect("encode");
        let decoded: McpContentBlock = serde_json::from_slice(&encoded).expect("decode");
        prop_assert_eq!(decoded, McpContentBlock::Text(text));
    }
}
