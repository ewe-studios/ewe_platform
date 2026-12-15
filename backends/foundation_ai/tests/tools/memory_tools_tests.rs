//! Memory tool (single multi-command `memory`: add/remove/replace) over a real
//! in-memory `MemoryHierarchy` — spec-60 F14 / F19. Offline and deterministic.

use std::sync::Arc;

use foundation_ai::agentic::memory::{MemoryConfig, MemoryHierarchy};
use foundation_ai::agentic::memory_coordinator::MemoryCoordinator;
use foundation_ai::agentic::memory_store::KvMemoryStore;
use foundation_ai::agentic::token_ledger::TokenLedger;
use foundation_ai::agentic::tool_impl::{ToolError, ToolImpl};
use foundation_ai::agentic::tools::memory::{register_memory_tool, MemoryTool};
use foundation_ai::types::{SessionId, SessionRecord, Tool, ToolArguments};
use foundation_db::{MemoryDocumentStore, MemoryStorage};

type Hierarchy = MemoryHierarchy<KvMemoryStore<MemoryStorage>, MemoryDocumentStore>;

fn setup() -> Arc<Hierarchy> {
    let coordinator = MemoryCoordinator::new(
        KvMemoryStore::new(MemoryStorage::new()),
        MemoryDocumentStore::new(),
    );
    let ctx = foundation_context::Ctx::fixed(std::sync::Arc::new(
        foundation_context::MonotonicClock::new(),
    ));
    foundation_core::env::install(&ctx, |ctx| foundation_core::env::simulated(ctx, 7))
        .expect("the test Env");
    Arc::new(MemoryHierarchy::new(
        SessionId::new(),
        coordinator,
        TokenLedger::new(),
        MemoryConfig::default(),
        ctx,
    ))
}

/// Build a `command`-bearing arg map.
fn cmd(command: &str, pairs: &[(&str, &str)]) -> ToolArguments {
    let mut m: ToolArguments = ToolArguments::new();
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

async fn facts_of(h: &Hierarchy) -> Vec<String> {
    let mem = h
        .coordinator()
        .hydrate(h.session_id())
        .await
        .expect("hydrate");
    match mem.working {
        Some(SessionRecord::WorkingMemory { facts, .. }) => {
            facts.into_iter().map(|f| f.fact).collect()
        }
        _ => Vec::new(),
    }
}

#[test]
fn memory_add_appends_facts() {
    futures_lite::future::block_on(async {
        let h = setup();
        let tool = MemoryTool::new(h.clone());
        tool.execute(
            foundation_context::Ctx::host(),
            cmd("add", &[("fact", "user prefers dark mode")]),
        )
        .await
        .expect("add 1");
        tool.execute(
            foundation_context::Ctx::host(),
            cmd("add", &[("fact", "user is in GMT")]),
        )
        .await
        .expect("add 2");

        let facts = facts_of(&h).await;
        assert_eq!(facts.len(), 2);
        assert!(facts.contains(&"user prefers dark mode".to_string()));
    });
}

#[test]
fn memory_missing_command_errors() {
    futures_lite::future::block_on(async {
        let tool = MemoryTool::new(setup());
        let err = tool
            .execute(foundation_context::Ctx::host(), ToolArguments::new())
            .await
            .unwrap_err();
        assert!(matches!(err, ToolError::InvalidArguments { .. }));
    });
}

#[test]
fn memory_unknown_command_errors() {
    futures_lite::future::block_on(async {
        let tool = MemoryTool::new(setup());
        let err = tool
            .execute(foundation_context::Ctx::host(), cmd("frobnicate", &[]))
            .await
            .unwrap_err();
        assert!(matches!(err, ToolError::InvalidArguments { .. }));
    });
}

#[test]
fn memory_remove_deletes_matching_fact() {
    futures_lite::future::block_on(async {
        let h = setup();
        let tool = MemoryTool::new(h.clone());
        tool.execute(
            foundation_context::Ctx::host(),
            cmd("add", &[("fact", "keep me")]),
        )
        .await
        .unwrap();
        tool.execute(
            foundation_context::Ctx::host(),
            cmd("add", &[("fact", "delete me")]),
        )
        .await
        .unwrap();
        tool.execute(
            foundation_context::Ctx::host(),
            cmd("remove", &[("fact", "delete me")]),
        )
        .await
        .expect("remove");

        assert_eq!(facts_of(&h).await, vec!["keep me".to_string()]);
    });
}

#[test]
fn memory_remove_absent_fact_errors() {
    futures_lite::future::block_on(async {
        let tool = MemoryTool::new(setup());
        tool.execute(
            foundation_context::Ctx::host(),
            cmd("add", &[("fact", "present")]),
        )
        .await
        .unwrap();
        let err = tool
            .execute(
                foundation_context::Ctx::host(),
                cmd("remove", &[("fact", "not there")]),
            )
            .await
            .unwrap_err();
        assert!(matches!(err, ToolError::Execution { .. }));
    });
}

#[test]
fn memory_replace_updates_fact_text() {
    futures_lite::future::block_on(async {
        let h = setup();
        let tool = MemoryTool::new(h.clone());
        tool.execute(
            foundation_context::Ctx::host(),
            cmd("add", &[("fact", "user likes tea")]),
        )
        .await
        .unwrap();
        tool.execute(
            foundation_context::Ctx::host(),
            cmd(
                "replace",
                &[("old", "user likes tea"), ("new", "user likes coffee")],
            ),
        )
        .await
        .expect("replace");

        assert_eq!(facts_of(&h).await, vec!["user likes coffee".to_string()]);
    });
}

#[test]
fn memory_replace_absent_fact_errors() {
    futures_lite::future::block_on(async {
        let err = MemoryTool::new(setup())
            .execute(
                foundation_context::Ctx::host(),
                cmd("replace", &[("old", "nope"), ("new", "x")]),
            )
            .await
            .unwrap_err();
        assert!(matches!(err, ToolError::Execution { .. }));
    });
}

#[test]
fn memory_registers_as_one_multicommand_tool() {
    use foundation_ai::agentic::tool_impl::ToolCallManager;

    let mgr = ToolCallManager::new(SessionId::new());
    register_memory_tool(&mgr, setup());

    let shed = mgr.all_declarations();
    let memory = shed
        .tools
        .iter()
        .find(|t| t.name() == "memory")
        .expect("memory tool present");
    match memory {
        Tool::MultiCommands(name, cmds) => {
            assert_eq!(name, "memory");
            let names: Vec<&str> = cmds.iter().map(|c| c.name.as_str()).collect();
            assert!(names.contains(&"add"));
            assert!(names.contains(&"remove"));
            assert!(names.contains(&"replace"));
        }
        Tool::SingleCommand(_) => panic!("memory should be a MultiCommands tool"),
    }
}
