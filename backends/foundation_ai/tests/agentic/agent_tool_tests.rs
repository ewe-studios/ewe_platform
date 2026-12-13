// Tests build the effect sources on purpose (spec 84, section 6, item 2).
#![allow(clippy::disallowed_methods)]

//! The `agent` tool (sub-agent delegation): definitions, argument checks and
//! the start / check / result / pause / resume / stop cycle over a mock
//! provider. Moved here from the inline module in `src/agentic/tools/agent.rs`.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use foundation_ai::agentic::memory_store::KvMemoryStore;
use foundation_ai::agentic::testing::{mock_text, zero_usage, MockModelProvider, MockTool};
use foundation_ai::agentic::tool_impl::{ToolCallManager, ToolCallResult, ToolError, ToolImpl};
use foundation_ai::agentic::tools::agent::{register_agent_tool, AgentTool, SessionStoreFactory};
use foundation_ai::agentic::UserId;
use foundation_ai::errors::GenerationResult;
use foundation_ai::types::routable_provider::{ProviderRouter, RoutableProvider};
use foundation_ai::types::{
    BoxModel, Messages, Model, ModelId, ModelInteraction, ModelParams, ModelProviderDescriptor,
    ModelProviders, ModelSpec, ModelState, ModelStreamBox, SessionId, TextBasedFormatter, Tool,
    ToolArguments, ToolFormatter, UsageReport, UserModelContent,
};
use foundation_core::valtron::{valtron_test, Stream, WakeableStream};
use foundation_db::{MemoryDocumentStore, MemoryStorage, StorageError};
use futures_lite::future::block_on;

type D = MemoryDocumentStore;
type M = KvMemoryStore<MemoryStorage>;

// ------------------------------------------------------------------
// Helpers
// ------------------------------------------------------------------

fn cmd(command: &str, pairs: &[(&str, &str)]) -> ToolArguments {
    let mut m = ToolArguments::new();
    m.insert(
        "command".to_string(),
        serde_json::Value::String(command.to_string()),
    );
    for (k, v) in pairs {
        m.insert(
            (*k).to_string(),
            serde_json::Value::String((*v).to_string()),
        );
    }
    m
}

fn empty_router() -> ProviderRouter {
    ProviderRouter::builder().build()
}

fn test_user() -> UserId {
    UserId("test".into())
}

fn test_tool() -> AgentTool<D, M> {
    AgentTool::new(
        empty_router(),
        0,
        5,
        ModelId::Name("mock".into(), None),
        "/tmp/test-delegation".into(),
        test_user(),
        vec![],
        test_clock(),
    )
}

fn tool_router(router: ProviderRouter) -> AgentTool<D, M> {
    AgentTool::new(
        router,
        0,
        5,
        ModelId::Name("mock".into(), None),
        "/tmp/test-delegation".into(),
        test_user(),
        vec![],
        test_clock(),
    )
}

fn as_json(result: &ToolCallResult) -> serde_json::Value {
    match &result.content {
        UserModelContent::Text(t) => serde_json::from_str(&t.content)
            .unwrap_or_else(|_| serde_json::json!({"raw": t.content})),
        _ => serde_json::json!({}),
    }
}

fn poll_until_done(t: &AgentTool<D, M>, id: &str, max_iters: usize) -> Option<serde_json::Value> {
    for _ in 0..max_iters {
        let check = block_on(t.execute(test_clock(), cmd("check", &[("id", id)]))).expect("check");
        let check_json = as_json(&check);
        let state = check_json["state"].as_str().unwrap_or("unknown");
        match state {
            "Done" => return Some(check_json),
            "Failed" => return Some(check_json),
            _ => thread::sleep(Duration::from_millis(10)),
        }
    }
    None
}

// ------------------------------------------------------------------
// definition
// ------------------------------------------------------------------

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
fn definition_is_multi_commands() {
    let t = test_tool();
    match t.definition() {
        Tool::MultiCommands(name, cmds) => {
            assert_eq!(name, "agent");
            assert_eq!(cmds.len(), 6);
            let names: Vec<&str> = cmds.iter().map(|c| c.name.as_str()).collect();
            for cmd in &["start", "check", "result", "pause", "resume", "stop"] {
                assert!(names.contains(cmd), "missing command: {cmd}");
            }
            let start = cmds.iter().find(|c| c.name == "start").unwrap();
            let required: Vec<&str> = start.arguments.schema["required"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_str().unwrap())
                .collect();
            assert!(required.contains(&"command"));
            assert!(required.contains(&"task"));
        }
        other => panic!("expected MultiCommands, got {other:?}"),
    }
}

#[test]
fn definition_name_is_agent() {
    assert_eq!(test_tool().definition().name(), "agent");
}

#[test]
fn definition_function_spec_discriminated() {
    let t = test_tool();
    let spec = t.definition().function_spec();
    assert_eq!(spec.name, "agent");
    assert!(spec.description.contains("start"));
    let branches = spec.parameters["oneOf"].as_array().unwrap();
    assert_eq!(branches.len(), 6);
    for (i, expected) in ["start", "check", "result", "pause", "resume", "stop"]
        .iter()
        .enumerate()
    {
        let got = branches[i]["properties"]["command"]["const"]
            .as_str()
            .unwrap();
        assert_eq!(got, *expected);
    }
}

// ------------------------------------------------------------------
// argument validation
// ------------------------------------------------------------------

#[test]
fn unknown_command_errors() {
    block_on(async {
        let err = test_tool()
            .execute(test_clock(), cmd("nonexistent", &[]))
            .await
            .unwrap_err();
        match err {
            ToolError::InvalidArguments { reason, .. } => {
                assert!(reason.contains("unknown agent command"));
            }
            other => panic!("expected InvalidArguments, got {other:?}"),
        }
    });
}

#[test]
fn start_missing_task_errors() {
    block_on(async {
        let err = test_tool()
            .execute(test_clock(), cmd("start", &[]))
            .await
            .unwrap_err();
        match err {
            ToolError::InvalidArguments { reason, .. } => {
                assert!(
                    reason.contains("missing required argument `task`"),
                    "{reason}"
                );
            }
            other => panic!("expected InvalidArguments, got {other:?}"),
        }
    });
}

#[test]
fn start_empty_task_errors() {
    block_on(async {
        let err = test_tool()
            .execute(test_clock(), cmd("start", &[("task", "   ")]))
            .await
            .unwrap_err();
        match err {
            ToolError::InvalidArguments { reason, .. } => {
                assert!(reason.contains("must not be empty"));
            }
            other => panic!("expected InvalidArguments, got {other:?}"),
        }
    });
}

#[test]
fn depth_cap_blocks_delegation() {
    block_on(async {
        let t = AgentTool::<D, M>::new(
            empty_router(),
            5,
            5,
            ModelId::Name("mock".into(), None),
            "/tmp".into(),
            test_user(),
            vec![],
            test_clock(),
        );
        let err = t
            .execute(test_clock(), cmd("start", &[("task", "anything")]))
            .await
            .unwrap_err();
        match err {
            ToolError::Execution { reason, .. } => {
                assert!(reason.contains("depth cap"));
            }
            other => panic!("expected Execution, got {other:?}"),
        }
    });
}

// ------------------------------------------------------------------
// unknown ids
// ------------------------------------------------------------------

fn assert_unknown_id(command: &str) {
    block_on(async {
        let err = test_tool()
            .execute(test_clock(), cmd(command, &[("id", "ghost")]))
            .await
            .unwrap_err();
        assert!(
            matches!(err, ToolError::InvalidArguments { .. }),
            "{command}: expected InvalidArguments, got {err:?}"
        );
    });
}

#[test]
fn check_unknown_id_errors() {
    assert_unknown_id("check");
}

#[test]
fn result_unknown_id_errors() {
    assert_unknown_id("result");
}

#[test]
fn pause_unknown_id_errors() {
    assert_unknown_id("pause");
}

#[test]
fn resume_unknown_id_errors() {
    assert_unknown_id("resume");
}

#[test]
fn stop_unknown_id_errors() {
    assert_unknown_id("stop");
}

// ------------------------------------------------------------------
// integration: full cycle with mock provider (valtron pool)
// ------------------------------------------------------------------

#[valtron_test]
fn start_returns_immediately_with_id() {
    let mut mock = MockModelProvider::new();
    mock.on_any(vec![mock_text("sub-agent result")]);
    let t = tool_router(mock.into_router());

    let result = block_on(t.execute(test_clock(), cmd("start", &[("task", "write hello world")])))
        .expect("start");

    let json = as_json(&result);
    assert_eq!(json["status"], "running");
    assert!(!json["id"].as_str().unwrap().is_empty());
    assert!(!json["session_id"].as_str().unwrap().is_empty());
    assert!(json["output_location"]
        .as_str()
        .unwrap()
        .contains("test-delegation"));
}

#[valtron_test]
fn full_cycle_start_check_result() {
    let mut mock = MockModelProvider::new();
    mock.on_any(vec![mock_text("task completed successfully")]);
    let t = tool_router(mock.into_router());

    let start =
        block_on(t.execute(test_clock(), cmd("start", &[("task", "write hello")]))).expect("start");
    let id = as_json(&start)["id"].as_str().unwrap().to_string();

    let done = poll_until_done(&t, &id, 200);
    assert!(done.is_some(), "sub-agent never completed after 2s");
    let done_json = done.unwrap();
    assert_eq!(done_json["state"], "Done");
    assert!(!done_json["location"].as_str().unwrap().is_empty());

    let result = block_on(t.execute(test_clock(), cmd("result", &[("id", &id)]))).expect("result");
    let rj = as_json(&result);
    assert!(!rj["location"].as_str().unwrap().is_empty());
    assert!(rj["summary"].as_str().unwrap().len() > 0);

    // Cleanup: after result, id is freed → check fails
    let err = block_on(t.execute(test_clock(), cmd("check", &[("id", &id)]))).unwrap_err();
    assert!(matches!(err, ToolError::InvalidArguments { .. }));
}

// ------------------------------------------------------------------
// pause / resume
// ------------------------------------------------------------------

#[valtron_test]
fn pause_reports_paused_on_check() {
    let mut mock = MockModelProvider::new();
    mock.on_any(vec![mock_text("ok")]);
    let t = tool_router(mock.into_router());

    let start =
        block_on(t.execute(test_clock(), cmd("start", &[("task", "stuff")]))).expect("start");
    let id = as_json(&start)["id"].as_str().unwrap().to_string();

    // Pause
    let pause = block_on(t.execute(test_clock(), cmd("pause", &[("id", &id)]))).expect("pause");
    assert_eq!(as_json(&pause)["status"], "paused");

    // Check → Paused
    let check = block_on(t.execute(test_clock(), cmd("check", &[("id", &id)]))).expect("check");
    assert_eq!(as_json(&check)["state"], "Paused");

    // Resume
    let resume = block_on(t.execute(test_clock(), cmd("resume", &[("id", &id)]))).expect("resume");
    assert_eq!(as_json(&resume)["status"], "resumed");
}

#[valtron_test]
fn resume_idempotent_when_not_paused() {
    let mut mock = MockModelProvider::new();
    mock.on_any(vec![mock_text("ok")]);
    let t = tool_router(mock.into_router());

    let start =
        block_on(t.execute(test_clock(), cmd("start", &[("task", "stuff")]))).expect("start");
    let id = as_json(&start)["id"].as_str().unwrap().to_string();

    // Resume without prior pause — succeeds
    let resume = block_on(t.execute(test_clock(), cmd("resume", &[("id", &id)]))).expect("resume");
    assert_eq!(as_json(&resume)["status"], "resumed");
}

// ------------------------------------------------------------------
// stop
// ------------------------------------------------------------------

#[valtron_test]
fn stop_removes_run_without_keep_session() {
    let mut mock = MockModelProvider::new();
    mock.on_any(vec![mock_text("reply")]);
    let t = tool_router(mock.into_router());

    let start =
        block_on(t.execute(test_clock(), cmd("start", &[("task", "stuff")]))).expect("start");
    let id = as_json(&start)["id"].as_str().unwrap().to_string();

    let stop = block_on(t.execute(test_clock(), cmd("stop", &[("id", &id)]))).expect("stop");
    assert_eq!(as_json(&stop)["status"], "stopped");

    // Run removed → check errors
    let err = block_on(t.execute(test_clock(), cmd("check", &[("id", &id)]))).unwrap_err();
    assert!(matches!(err, ToolError::InvalidArguments { .. }));
}

#[valtron_test]
fn stop_with_keep_session_preserves_run() {
    let mut mock = MockModelProvider::new();
    mock.on_any(vec![mock_text("reply")]);
    let t = tool_router(mock.into_router());

    let start = block_on(t.execute(
        test_clock(),
        cmd("start", &[("task", "stuff"), ("keep_session", "true")]),
    ))
    .expect("start");
    let id = as_json(&start)["id"].as_str().unwrap().to_string();

    // Stop with keep_session
    block_on(t.execute(test_clock(), cmd("stop", &[("id", &id)]))).expect("stop");

    // The contract under test: `keep_session` means `stop` must NOT drop the
    // run from the map, so the id still resolves. `check` returning Ok (i.e.
    // not `unknown delegation id`) is exactly that guarantee.
    //
    // Deliberately no assertion on the reported state: whether the pool has
    // advanced the sub-agent past `Started` by this point is a scheduling
    // race, and asserting on it made this test flaky across codegen
    // backends (it passed on cranelift, failed on LLVM).
    let check = block_on(t.execute(test_clock(), cmd("check", &[("id", &id)])))
        .expect("keep_session=true must preserve the run, so check resolves the id");
    let state = as_json(&check)["state"].as_str().unwrap_or("").to_string();
    assert!(
        !state.is_empty(),
        "check must report some state for a preserved run, got: {state:?}"
    );
}

#[valtron_test]
fn stop_without_keep_session_drops_the_run() {
    // The contrast case that gives the test above its meaning: without
    // `keep_session`, `stop` removes the run and the id stops resolving.
    let mut mock = MockModelProvider::new();
    mock.on_any(vec![mock_text("reply")]);
    let t = tool_router(mock.into_router());

    let start =
        block_on(t.execute(test_clock(), cmd("start", &[("task", "stuff")]))).expect("start");
    let id = as_json(&start)["id"].as_str().unwrap().to_string();

    block_on(t.execute(test_clock(), cmd("stop", &[("id", &id)]))).expect("stop");

    let err = block_on(t.execute(test_clock(), cmd("check", &[("id", &id)])))
        .expect_err("without keep_session the run must be gone");
    assert!(matches!(err, ToolError::InvalidArguments { .. }));
}

// ------------------------------------------------------------------
// child tool provisioning
// ------------------------------------------------------------------

#[valtron_test]
fn child_tools_provisioned_on_sub_agent() {
    let write_tool: Arc<dyn ToolImpl> =
        Arc::new(MockTool::returning("write", "wrote /tmp/out.json"));

    let mut mock = MockModelProvider::new();
    mock.on_any(vec![mock_text("result")]);

    let t = AgentTool::<D, M>::new(
        mock.into_router(),
        0,
        5,
        ModelId::Name("mock".into(), None),
        "/tmp/test-delegation".into(),
        test_user(),
        vec![write_tool],
        test_clock(),
    );

    let result = block_on(t.execute(test_clock(), cmd("start", &[("task", "write something")])))
        .expect("start");
    let json = as_json(&result);
    assert_eq!(json["status"], "running");
    assert!(!json["session_id"].as_str().unwrap().is_empty());
}

// ------------------------------------------------------------------
// registration
// ------------------------------------------------------------------

#[test]
fn register_adds_to_manager() {
    let manager = ToolCallManager::new(SessionId::new());
    assert!(!manager.names().contains(&"agent".to_string()));

    register_agent_tool::<D, M>(
        &manager,
        empty_router(),
        0,
        5,
        ModelId::Name("mock".into(), None),
        "/tmp/delegation",
        test_user(),
        vec![],
        test_clock(),
    );

    assert!(manager.names().contains(&"agent".to_string()));
}

#[test]
fn toolshed_contains_agent_after_registration() {
    let manager = ToolCallManager::new(SessionId::new());
    register_agent_tool::<D, M>(
        &manager,
        empty_router(),
        0,
        5,
        ModelId::Name("mock".into(), None),
        "/tmp/delegation",
        test_user(),
        vec![],
        test_clock(),
    );

    let shed = manager.all_declarations();
    assert!(
        shed.tools.iter().any(|t| t.name() == "agent"),
        "toolshed should contain agent: {shed:?}"
    );
}

// ------------------------------------------------------------------
// start() — optional argument branches
// ------------------------------------------------------------------

/// Build a `start` arg map with arbitrary extra typed args.
fn start_args(pairs: Vec<(&str, serde_json::Value)>) -> ToolArguments {
    let mut m = ToolArguments::new();
    m.insert(
        "command".to_string(),
        serde_json::Value::String("start".into()),
    );
    m.insert(
        "task".to_string(),
        serde_json::Value::String("do stuff".into()),
    );
    for (k, v) in pairs {
        m.insert(k.to_string(), v);
    }
    m
}

#[valtron_test]
fn start_accepts_an_explicit_model() {
    let mut mock = MockModelProvider::new();
    mock.on_any(vec![mock_text("ok")]);
    let t = tool_router(mock.into_router());

    // Exercises the `Some(Text)` arm of the `model` lookup rather than
    // falling back to the parent session's default.
    let out = block_on(t.execute(
        test_clock(),
        start_args(vec![("model", serde_json::Value::String("mock".into()))]),
    ))
    .expect("start with explicit model");
    assert_eq!(as_json(&out)["status"], "running");
}

#[valtron_test]
fn start_ignores_an_empty_model_and_uses_the_default() {
    let mut mock = MockModelProvider::new();
    mock.on_any(vec![mock_text("ok")]);
    let t = tool_router(mock.into_router());

    // An empty string must NOT become ModelId::Name("") — the guard falls
    // through to the parent model, which is known to resolve.
    let out = block_on(t.execute(
        test_clock(),
        start_args(vec![("model", serde_json::Value::String(String::new()))]),
    ))
    .expect("empty model falls back to the default");
    assert_eq!(as_json(&out)["status"], "running");
}

#[valtron_test]
fn start_accepts_a_system_prompt() {
    let mut mock = MockModelProvider::new();
    mock.on_any(vec![mock_text("ok")]);
    let t = tool_router(mock.into_router());

    let out = block_on(t.execute(
        test_clock(),
        start_args(vec![(
            "system",
            serde_json::Value::String("be terse".into()),
        )]),
    ))
    .expect("start with system prompt");
    assert_eq!(as_json(&out)["status"], "running");
}

#[valtron_test]
fn start_accepts_max_iterations_in_every_numeric_spelling() {
    // Models emit integers inconsistently (u64 / i64 / stringified), so all
    // three must parse rather than silently dropping the runaway guard.
    for arg in [
        serde_json::json!(7),
        serde_json::json!(7),
        serde_json::Value::String("7".into()),
    ] {
        let mut mock = MockModelProvider::new();
        mock.on_any(vec![mock_text("ok")]);
        let t = tool_router(mock.into_router());

        let out = block_on(t.execute(
            test_clock(),
            start_args(vec![("max_iterations", arg.clone())]),
        ))
        .unwrap_or_else(|e| panic!("max_iterations {arg:?} must be accepted: {e:?}"));
        assert_eq!(as_json(&out)["status"], "running");
    }
}

#[test]
fn start_rejects_a_zero_or_negative_max_iterations() {
    // A cap of 0 (or negative) would create a sub-agent that can never take
    // a step — reject it at the boundary instead of hanging at Started.
    block_on(async {
        for bad in [
            serde_json::json!(0),
            serde_json::json!(0),
            serde_json::json!(-3),
        ] {
            let t = test_tool();
            let result = t
                .execute(
                    test_clock(),
                    start_args(vec![("max_iterations", bad.clone())]),
                )
                .await;
            let err = match result {
                Err(e) => e,
                Ok(_) => panic!("max_iterations {bad:?} must be rejected, not accepted"),
            };
            match err {
                ToolError::InvalidArguments { reason, .. } => {
                    assert!(
                        reason.contains("max_iterations"),
                        "expected a max_iterations message for {bad:?}, got: {reason}"
                    );
                }
                other => panic!("expected InvalidArguments for {bad:?}, got {other:?}"),
            }
        }
    });
}

#[test]
fn start_rejects_an_unparseable_max_iterations() {
    // A stringified cap that is not a number must be an explicit error, not
    // a silently-dropped guard.
    block_on(async {
        let t = test_tool();
        let err = t
            .execute(
                test_clock(),
                start_args(vec![(
                    "max_iterations",
                    serde_json::Value::String("lots".into()),
                )]),
            )
            .await
            .unwrap_err();
        match err {
            ToolError::InvalidArguments { reason, .. } => {
                assert!(
                    reason.contains("max_iterations"),
                    "expected a max_iterations message, got: {reason}"
                );
            }
            other => panic!("expected InvalidArguments, got {other:?}"),
        }
    });
}

#[valtron_test]
fn start_returns_distinct_ids_per_delegation() {
    // Two delegations must not collide in the runs map, or `check` on one
    // would report the other.
    let mut mock = MockModelProvider::new();
    mock.on_any(vec![mock_text("ok")]);
    let t = tool_router(mock.into_router());

    let a = block_on(t.execute(test_clock(), cmd("start", &[("task", "first")]))).expect("start a");
    let b =
        block_on(t.execute(test_clock(), cmd("start", &[("task", "second")]))).expect("start b");

    let id_a = as_json(&a)["id"].as_str().unwrap().to_string();
    let id_b = as_json(&b)["id"].as_str().unwrap().to_string();
    assert_ne!(id_a, id_b, "each start must mint a fresh delegation id");

    // …and distinct output locations, or they would overwrite each other.
    assert_ne!(
        as_json(&a)["output_location"],
        as_json(&b)["output_location"]
    );
}

// ------------------------------------------------------------------
// result() — the not-done branch
// ------------------------------------------------------------------

#[valtron_test]
fn result_while_paused_reports_not_done() {
    // Pausing pins the status at Paused, which makes the "not done yet"
    // branch of `result` deterministic (no scheduler race).
    let mut mock = MockModelProvider::new();
    mock.on_any(vec![mock_text("ok")]);
    let t = tool_router(mock.into_router());

    let start =
        block_on(t.execute(test_clock(), cmd("start", &[("task", "stuff")]))).expect("start");
    let id = as_json(&start)["id"].as_str().unwrap().to_string();

    block_on(t.execute(test_clock(), cmd("pause", &[("id", &id)]))).expect("pause");

    let err = block_on(t.execute(test_clock(), cmd("result", &[("id", &id)])))
        .expect_err("a paused run is not done, so result must error");
    match err {
        ToolError::Execution { reason, .. } => {
            assert!(
                reason.contains("not done yet"),
                "expected a not-done message, got: {reason}"
            );
        }
        other => panic!("expected Execution, got {other:?}"),
    }
}

#[valtron_test]
fn paused_run_is_not_advanced_by_check() {
    // While paused, drain_run must return early without pulling the stream,
    // so repeated checks keep reporting Paused rather than drifting.
    let mut mock = MockModelProvider::new();
    mock.on_any(vec![mock_text("ok")]);
    let t = tool_router(mock.into_router());

    let start =
        block_on(t.execute(test_clock(), cmd("start", &[("task", "stuff")]))).expect("start");
    let id = as_json(&start)["id"].as_str().unwrap().to_string();

    block_on(t.execute(test_clock(), cmd("pause", &[("id", &id)]))).expect("pause");

    for _ in 0..3 {
        let c = block_on(t.execute(test_clock(), cmd("check", &[("id", &id)]))).expect("check");
        assert_eq!(as_json(&c)["state"], "Paused");
    }
}

#[valtron_test]
fn resume_after_pause_lets_the_run_progress_again() {
    let mut mock = MockModelProvider::new();
    mock.on_any(vec![mock_text("done text")]);
    let t = tool_router(mock.into_router());

    let start =
        block_on(t.execute(test_clock(), cmd("start", &[("task", "stuff")]))).expect("start");
    let id = as_json(&start)["id"].as_str().unwrap().to_string();

    block_on(t.execute(test_clock(), cmd("pause", &[("id", &id)]))).expect("pause");
    block_on(t.execute(test_clock(), cmd("resume", &[("id", &id)]))).expect("resume");

    // After resuming, the run must be able to reach a terminal state.
    let done = poll_until_done(&t, &id, 200);
    assert!(
        done.is_some(),
        "a resumed run must still be able to complete"
    );
}

// ------------------------------------------------------------------
// depth
// ------------------------------------------------------------------

#[valtron_test]
fn start_below_the_cap_is_allowed() {
    // depth < max_depth must pass the guard (the cap test covers ==).
    let mut mock = MockModelProvider::new();
    mock.on_any(vec![mock_text("ok")]);
    let t = AgentTool::<D, M>::new(
        mock.into_router(),
        4,
        5,
        ModelId::Name("mock".into(), None),
        "/tmp/test-delegation".into(),
        test_user(),
        vec![],
        test_clock(),
    );
    let out = block_on(t.execute(test_clock(), cmd("start", &[("task", "stuff")])))
        .expect("depth 4 of max 5 must be allowed");
    assert_eq!(as_json(&out)["status"], "running");
}

#[test]
fn depth_cap_of_zero_refuses_all_delegation() {
    block_on(async {
        let t = AgentTool::<D, M>::new(
            empty_router(),
            0,
            0,
            ModelId::Name("mock".into(), None),
            "/tmp".into(),
            test_user(),
            vec![],
            test_clock(),
        );
        let err = t
            .execute(test_clock(), cmd("start", &[("task", "anything")]))
            .await
            .unwrap_err();
        match err {
            ToolError::Execution { reason, .. } => {
                assert!(reason.contains("depth cap"), "got: {reason}");
            }
            other => panic!("expected Execution, got {other:?}"),
        }
    });
}

// ------------------------------------------------------------------
// store factory
// ------------------------------------------------------------------

fn tool_with_stores(
    router: ProviderRouter,
    stores: Arc<dyn SessionStoreFactory<D, M>>,
) -> AgentTool<D, M> {
    AgentTool::with_store_factory(
        router,
        0,
        5,
        ModelId::Name("mock".into(), None),
        "/tmp/test-delegation".into(),
        test_user(),
        vec![],
        stores,
        test_clock(),
    )
}

#[valtron_test]
fn store_factory_builds_fresh_stores_for_each_start() {
    let mut mock = MockModelProvider::new();
    mock.on_any(vec![mock_text("done")]);
    let created = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&created);
    let t = tool_with_stores(
        mock.into_router(),
        Arc::new(move || {
            counter.fetch_add(1, Ordering::SeqCst);
            async {
                Ok((
                    MemoryDocumentStore::new(),
                    KvMemoryStore::new(MemoryStorage::new()),
                ))
            }
        }),
    );

    for task in ["first", "second"] {
        let out =
            block_on(t.execute(test_clock(), cmd("start", &[("task", task)]))).expect("start");
        assert_eq!(as_json(&out)["status"], "running");
    }
    assert_eq!(
        created.load(Ordering::SeqCst),
        2,
        "one set of stores per sub-agent"
    );
}

#[test]
fn a_failing_store_factory_fails_start() {
    block_on(async {
        let t = tool_with_stores(
            empty_router(),
            Arc::new(|| async { Err::<(D, M), _>(StorageError::Backend("disk full".into())) }),
        );
        let err = t
            .execute(test_clock(), cmd("start", &[("task", "anything")]))
            .await
            .unwrap_err();
        match err {
            ToolError::Execution { reason, .. } => {
                assert!(
                    reason.contains("stores") && reason.contains("disk full"),
                    "got: {reason}"
                );
            }
            other => panic!("expected Execution, got {other:?}"),
        }
    });
}

// ------------------------------------------------------------------
// agent_tool_does_not_spin_while_sub_agent_waits (E2)
// ------------------------------------------------------------------

/// A model stream that answers only after `wait`: it yields `Init`, then
/// `Stream::Wait` until `deadline`, then the reply. Its `wake` keeps the
/// default (`NotSupported`), so the agent loop re-polls it and the sub-agent's
/// channel floods with `Stream::Wait` — the shape that used to make the
/// `agent` tool's drain loop spin for the whole wait.
struct WaitingStream {
    deadline: Instant,
    reply: Messages,
    sent_init: bool,
    sent_reply: bool,
    polls: Arc<AtomicUsize>,
}

impl Iterator for WaitingStream {
    type Item = Stream<Messages, ModelState>;

    fn next(&mut self) -> Option<Self::Item> {
        self.polls.fetch_add(1, Ordering::SeqCst);
        if !self.sent_init {
            self.sent_init = true;
            return Some(Stream::Init);
        }
        if !self.sent_reply && Instant::now() < self.deadline {
            return Some(Stream::Wait);
        }
        if !self.sent_reply {
            self.sent_reply = true;
            return Some(Stream::Next(self.reply.clone()));
        }
        None
    }
}

impl WakeableStream for WaitingStream {}

/// A single-model provider whose `stream()` waits `wait` before answering.
struct WaitingProvider {
    wait: Duration,
    reply: Messages,
    polls: Arc<AtomicUsize>,
}

impl WaitingProvider {
    fn new(polls: Arc<AtomicUsize>, wait: Duration) -> Self {
        Self {
            wait,
            reply: mock_text("done"),
            polls,
        }
    }

    fn into_router(self) -> ProviderRouter {
        ProviderRouter::single(Box::new(self))
    }
}

/// The `Model` handed out by `WaitingProvider`.
struct WaitingModel {
    wait: Duration,
    reply: Messages,
    polls: Arc<AtomicUsize>,
    model_id: ModelId,
}

impl Model for WaitingModel {
    fn spec(&self) -> ModelSpec {
        ModelSpec {
            name: self.model_id.name().to_owned(),
            id: self.model_id.clone(),
            devices: None,
            model_location: None,
            lora_location: None,
        }
    }

    fn tool_formatter(&self) -> Box<dyn ToolFormatter> {
        Box::new(TextBasedFormatter)
    }

    fn descriptor(&self) -> Option<ModelProviderDescriptor> {
        None
    }

    fn costing(&self) -> GenerationResult<UsageReport> {
        Ok(zero_usage())
    }

    fn generate(
        &self,
        _interaction: ModelInteraction,
        _specs: Option<ModelParams>,
    ) -> GenerationResult<Vec<Messages>> {
        Ok(vec![self.reply.clone()])
    }

    fn stream(
        &self,
        _interaction: ModelInteraction,
        _specs: Option<ModelParams>,
    ) -> GenerationResult<ModelStreamBox> {
        Ok(Box::new(WaitingStream {
            deadline: Instant::now() + self.wait,
            reply: self.reply.clone(),
            sent_init: false,
            sent_reply: false,
            polls: Arc::clone(&self.polls),
        }))
    }
}

impl RoutableProvider for WaitingProvider {
    fn name(&self) -> &str {
        "waiting"
    }

    fn provider_id(&self) -> ModelProviders {
        ModelProviders::Custom("waiting".into())
    }

    fn describe(&self) -> Option<ModelProviderDescriptor> {
        None
    }

    fn serves(&self, _model_id: &ModelId) -> bool {
        true
    }

    fn get_one(&self, model_id: &ModelId) -> Option<ModelSpec> {
        Some(ModelSpec {
            name: model_id.name().to_owned(),
            id: model_id.clone(),
            devices: None,
            model_location: None,
            lora_location: None,
        })
    }

    fn get_all(&self, model_id: &ModelId) -> Vec<ModelSpec> {
        self.get_one(model_id).into_iter().collect()
    }

    fn get_model(&self, model_id: &ModelId) -> Option<BoxModel> {
        Some(Box::new(WaitingModel {
            wait: self.wait,
            reply: self.reply.clone(),
            polls: Arc::clone(&self.polls),
            model_id: model_id.clone(),
        }))
    }
}

/// A sub-agent whose model waits 500 ms on I/O must not make `check` spin.
///
/// The drain loop parks on `Stream::Wait` (reports `Working`) instead of
/// re-pulling it in a tight loop. A spinning drain would consume the flood of
/// `Wait` items the sub-agent emits and hold the caller for the whole 500 ms
/// wait, so the wall-clock bound below is the observable for "polls < 10".
#[valtron_test]
fn agent_tool_does_not_spin_while_sub_agent_waits() {
    let polls = Arc::new(AtomicUsize::new(0));
    let t = tool_router(
        WaitingProvider::new(Arc::clone(&polls), Duration::from_millis(500)).into_router(),
    );

    let start =
        block_on(t.execute(test_clock(), cmd("start", &[("task", "wait for io")]))).expect("start");
    let id = as_json(&start)["id"].as_str().unwrap().to_string();

    // Wait until the sub-agent has entered its generation loop and emitted
    // Init + at least one Wait (so the channel holds the Wait flood).
    let deadline = Instant::now() + Duration::from_secs(5);
    while polls.load(Ordering::SeqCst) < 2 {
        assert!(
            Instant::now() < deadline,
            "sub-agent never reached the waiting state"
        );
        thread::yield_now();
    }

    // Drain the initial Pending/Ignore control items so the measured check
    // observes the Stream::Wait flood itself.
    for _ in 0..8 {
        block_on(t.execute(test_clock(), cmd("check", &[("id", &id)]))).expect("warm-up check");
    }

    // One check must park on the wait, not drain through it.
    let t0 = Instant::now();
    let check = block_on(t.execute(test_clock(), cmd("check", &[("id", &id)]))).expect("check");
    let elapsed = t0.elapsed();

    let check_json = as_json(&check);
    assert_eq!(
        check_json["state"], "Working",
        "a waiting sub-agent must report Working, got {check_json}"
    );
    assert!(
        elapsed < Duration::from_millis(100),
        "check must not spin through the 500 ms wait; took {elapsed:?}"
    );
}
