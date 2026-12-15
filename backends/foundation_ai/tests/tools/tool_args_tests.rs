//! Proposal 15, item 12: `ToolArgs` reads a call's arguments the same way
//! whichever backend produced them, and `ToolCallResult::text` builds a plain
//! result.

use foundation_core::valtron::valtron_test;
use std::sync::Arc;

use foundation_ai::agentic::tool_impl::{ToolArgs, ToolCallResult, ToolError, ToolImpl};
use foundation_ai::agentic::tools::files::EditTool;
use foundation_ai::types::{TextContent, ToolArguments, UserModelContent};
use foundation_nativeapis::shared::vfs::AsyncVfsFileSystem;
use foundation_nativeapis::MemoryFs;
use serde::Deserialize;

fn args(pairs: &[(&str, serde_json::Value)]) -> ToolArguments {
    pairs
        .iter()
        .map(|(k, v)| ((*k).to_string(), v.clone()))
        .collect()
}

fn reason(err: ToolError) -> String {
    match err {
        ToolError::InvalidArguments { tool, reason } => {
            assert_eq!(tool, "t", "errors name the tool");
            reason
        }
        other => panic!("expected InvalidArguments, got {other:?}"),
    }
}

/// The explicit real clock backend for tests.
fn test_clock() -> foundation_context::Ctx {
    let ctx = foundation_context::Ctx::fixed(std::sync::Arc::new(
        foundation_context::MonotonicClock::new(),
    ));
    foundation_core::env::install(&ctx, |ctx| foundation_core::env::simulated(ctx, 0))
        .expect("a seeded effect environment");
    ctx
}

#[test]
fn strings() {
    let map = args(&[
        ("s", serde_json::Value::String("hi".into())),
        ("n", serde_json::json!(1)),
    ]);
    let a = ToolArgs::new("t", &map);
    assert_eq!(a.str("s").unwrap(), "hi");
    assert_eq!(a.opt_str("s").unwrap(), Some("hi"));
    assert_eq!(a.opt_str("absent").unwrap(), None);
    assert!(reason(a.str("absent").unwrap_err()).contains("missing required argument `absent`"));
    assert!(reason(a.str("n").unwrap_err()).contains("`n` must be a string"));
}

#[test]
fn integers_in_every_spelling() {
    let map = args(&[
        ("i64", serde_json::json!(-4)),
        ("u64", serde_json::json!(7)),
        ("usize", serde_json::json!(3)),
        ("text", serde_json::Value::String(" 12 ".into())),
        ("fraction", serde_json::json!(2.5)),
        ("bad", serde_json::Value::String("lots".into())),
        ("huge", serde_json::json!(u64::MAX)),
    ]);
    let a = ToolArgs::new("t", &map);
    assert_eq!(a.i64("i64").unwrap(), -4);
    assert_eq!(a.i64("u64").unwrap(), 7);
    assert_eq!(a.i64("usize").unwrap(), 3);
    assert_eq!(a.i64("text").unwrap(), 12);
    assert!(reason(a.opt_i64("fraction").unwrap_err()).contains("must be an integer"));
    assert_eq!(a.opt_i64("absent").unwrap(), None);
    assert!(reason(a.i64("bad").unwrap_err()).contains("must be an integer"));
    assert!(reason(a.i64("huge").unwrap_err()).contains("must be an integer"));

    assert_eq!(a.usize("u64").unwrap(), 7);
    assert_eq!(a.opt_usize("absent").unwrap(), None);
    assert!(reason(a.usize("i64").unwrap_err()).contains("non-negative"));
}

#[test]
fn floats() {
    let map = args(&[
        ("f", serde_json::json!(2.5)),
        ("i", serde_json::json!(2)),
        ("text", serde_json::Value::String("0.25".into())),
        ("bad", serde_json::Value::String("x".into())),
    ]);
    let a = ToolArgs::new("t", &map);
    assert!((a.f64("f").unwrap() - 2.5).abs() < f64::EPSILON);
    assert!((a.f64("i").unwrap() - 2.0).abs() < f64::EPSILON);
    assert!((a.f64("text").unwrap() - 0.25).abs() < f64::EPSILON);
    assert!(reason(a.f64("bad").unwrap_err()).contains("must be a number"));
}

#[test]
fn booleans_from_json_or_text() {
    let map = args(&[
        ("json", serde_json::json!(true)),
        ("text", serde_json::Value::String("false".into())),
        ("bad", serde_json::Value::String("yes".into())),
        ("num", serde_json::json!(1)),
    ]);
    let a = ToolArgs::new("t", &map);
    assert!(a.bool("json").unwrap());
    assert_eq!(a.opt_bool("text").unwrap(), Some(false));
    assert_eq!(a.opt_bool("absent").unwrap(), None);
    assert!(reason(a.opt_bool("bad").unwrap_err()).contains("must be a boolean"));
    assert!(reason(a.bool("num").unwrap_err()).contains("must be a boolean"));
}

#[test]
fn values_and_whole_struct_parsing() {
    #[derive(Debug, Deserialize, PartialEq)]
    struct Call {
        path: String,
        count: i64,
        #[serde(default)]
        flag: bool,
        tags: Vec<String>,
        nested: Nested,
    }
    #[derive(Debug, Deserialize, PartialEq)]
    struct Nested {
        depth: u32,
    }

    // Built the way a backend builds them: from the model's JSON.
    let raw = serde_json::json!({
        "path": "a.txt",
        "count": 3,
        "flag": true,
        "tags": ["x", "y"],
        "nested": {"depth": 2}
    });
    let map: ToolArguments = raw.as_object().unwrap().clone();
    assert!(matches!(
        map.get("nested"),
        Some(serde_json::Value::Object(_))
    ));

    let a = ToolArgs::new("t", &map);
    assert_eq!(a.opt_value("tags"), Some(serde_json::json!(["x", "y"])));
    assert_eq!(
        a.parse::<Call>().unwrap(),
        Call {
            path: "a.txt".into(),
            count: 3,
            flag: true,
            tags: vec!["x".into(), "y".into()],
            nested: Nested { depth: 2 },
        }
    );

    let missing = args(&[("path", serde_json::Value::String("a".into()))]);
    let err = ToolArgs::new("t", &missing).parse::<Call>().unwrap_err();
    assert!(reason(err).contains("missing field"));
}

#[test]
fn tool_call_result_text() {
    let result = ToolCallResult::text("done");
    assert!(matches!(
        result.content,
        UserModelContent::Text(TextContent { ref content, signature: None }) if content == "done"
    ));
    assert!(result.error_detail.is_none());
}

/// `edit` reads `replace_all` the same way from every backend: a JSON boolean
/// (`OpenAI` / Anthropic) or the text `"true"` (some local models).
#[test]
fn edit_accepts_replace_all_in_either_spelling() {
    futures_lite::future::block_on(async {
        for flag in [
            serde_json::json!(true),
            serde_json::Value::String("true".into()),
        ] {
            let fs = Arc::new(MemoryFs::new(foundation_context::Ctx::fixed(
                std::sync::Arc::new(foundation_context::MonotonicClock::new()),
            )));
            fs.write_file_async("f.txt".into(), b"a a a".to_vec())
                .await
                .expect("seed file");
            let tool = EditTool::new(Arc::clone(&fs));
            let result = tool
                .execute(
                    test_clock(),
                    args(&[
                        ("path", serde_json::Value::String("f.txt".into())),
                        ("old_string", serde_json::Value::String("a".into())),
                        ("new_string", serde_json::Value::String("b".into())),
                        ("replace_all", flag.clone()),
                    ]),
                )
                .await
                .unwrap_or_else(|e| panic!("replace_all {flag:?} must be accepted: {e}"));
            assert!(matches!(
                result.content,
                UserModelContent::Text(TextContent { ref content, .. })
                    if content.contains("replaced 3")
            ));
            let bytes = fs.read_file_async("f.txt".into()).await.expect("read back");
            assert_eq!(bytes, b"b b b");
        }
    });
}

// ---------------------------------------------------------------------------
// Item 13 — closure tools
// ---------------------------------------------------------------------------

fn greet_tool() -> foundation_ai::agentic::FnTool {
    use foundation_ai::agentic::FnTool;
    use foundation_ai::types::Args;
    use foundation_jsonschema::scheme;

    FnTool::new(
        "greet",
        "Greet someone by name.",
        Args::new(scheme::object().required("name", scheme::string()).build()),
        |_ctx, args: ToolArgs<'_>| {
            let name = args.str("name").map(str::to_owned);
            async move { Ok(ToolCallResult::text(format!("Hello, {}!", name?))) }
        },
    )
}

#[test]
fn fn_tool_declares_itself_and_runs_the_closure() {
    let tool = greet_tool();
    let def = tool.definition();
    assert_eq!(def.name(), "greet");
    assert_eq!(
        def.category(),
        Some("custom"),
        "category defaults to custom"
    );

    let out = futures_lite::future::block_on(tool.execute(
        test_clock(),
        args(&[("name", serde_json::Value::String("Ada".into()))]),
    ))
    .expect("greets");
    assert!(matches!(
        out.content,
        UserModelContent::Text(TextContent { ref content, .. }) if content == "Hello, Ada!"
    ));

    // Argument errors from the closure surface as tool errors.
    let err = futures_lite::future::block_on(tool.execute(test_clock(), ToolArguments::new()))
        .unwrap_err();
    assert!(matches!(
        err,
        ToolError::InvalidArguments { ref tool, ref reason }
            if tool == "greet" && reason.contains("`name`")
    ));

    let renamed = greet_tool().with_category("social");
    assert_eq!(renamed.definition().category(), Some("social"));
}

#[valtron_test]
async fn fn_tool_goes_into_a_toolshed_and_validates_through_the_manager() {
    use foundation_ai::agentic::internals::ToolCallRequest;
    use foundation_ai::agentic::{AgentSession, ToolShed};
    use foundation_ai::types::{ExecutionHint, ProviderRouter};

    let session = AgentSession::builder(ProviderRouter::builder().build(), test_clock())
        .with_model("test-model")
        .with_toolshed(ToolShed::new().tool(greet_tool()))
        .build()
        .await
        .expect("session builds");
    let manager = session.tool_manager();
    assert!(manager.names().contains(&"greet".to_string()));

    let request = |arguments| ToolCallRequest {
        id: "c1".into(),
        name: "greet".into(),
        arguments,
        depends_on: Vec::new(),
        execution_hint: ExecutionHint::default(),
    };
    let ok = futures_lite::future::block_on(manager.execute_one(
        test_clock(),
        &request(args(&[("name", serde_json::Value::String("Bo".into()))])),
    ))
    .expect("runs");
    assert!(matches!(
        ok.content,
        UserModelContent::Text(TextContent { ref content, .. }) if content == "Hello, Bo!"
    ));
    // The schema is enforced before the closure runs.
    let err = futures_lite::future::block_on(manager.execute_one(
        test_clock(),
        &request(args(&[("name", serde_json::json!(3))])),
    ))
    .unwrap_err();
    assert!(matches!(err, ToolError::InvalidArguments { .. }), "{err:?}");
}
