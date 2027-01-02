//! Durable orchestration actions and built-in durable tool actions for `agentic_v2`.

use crate::agentic_v2::descriptor::{RegisteredToolAction, ToolActionDescriptor};
use crate::agentic_v2::error::AgenticV2Error;
use crate::agentic_v2::state::{TurnEventKind, TurnStreamEvent};
use crate::types::{Args, Messages};
use foundation_auth::authorization::{ActionKind, AuthDecision, CapabilityRule};
use foundation_core::durable::promises::shared::{
    ActionFuture, ActionRegistry, DurableAction, DurableTask, PromiseId, PromisePayload,
    TaskContext, TaskRunFuture,
};
use std::collections::BTreeMap;
use std::sync::Arc;

fn json_ok(action: &str, input: &PromisePayload) -> PromisePayload {
    let input_val = match input {
        PromisePayload::Json { value, .. } => value.clone(),
        PromisePayload::Text { value, .. } => serde_json::Value::String(value.clone()),
        other => serde_json::to_value(other).unwrap_or(serde_json::Value::Null),
    };
    PromisePayload::Json {
        value: serde_json::json!({
            "action": action,
            "ok": true,
            "input": input_val,
        }),
        metadata: BTreeMap::new(),
    }
}

macro_rules! define_orchestration_action {
    ($struct_name:ident, $doc:literal, $action_name:literal, $version:literal) => {
        #[doc = $doc]
        #[derive(Clone, Copy, Debug, Default)]
        pub struct $struct_name;

        impl DurableAction for $struct_name {
            fn action_name(&self) -> &str {
                $action_name
            }

            fn version(&self) -> &str {
                $version
            }

            fn run(&self, payload: PromisePayload) -> ActionFuture<'_> {
                Box::pin(async move { Ok(json_ok($action_name, &payload)) })
            }
        }
    };
}

define_orchestration_action!(
    GetOrCreateConversation,
    "Durable action creating or opening a durable conversation.",
    "agentic_v2.get_or_create_conversation",
    "1"
);
define_orchestration_action!(
    RunConversationTurn,
    "Parent durable action orchestrating a single `turn_id`-tagged conversation turn.",
    "agentic_v2.run_conversation_turn",
    "1"
);
define_orchestration_action!(
    RunModelStep,
    "Child durable action executing one model inference step with lease renewal.",
    "agentic_v2.run_model_step",
    "1"
);
define_orchestration_action!(
    RunDecisionStep,
    "Child durable action executing one System One decision model evaluation step.",
    "agentic_v2.run_decision_step",
    "1"
);
define_orchestration_action!(
    DistillMemory,
    "Inline child durable action compacting conversation memory before turn settlement.",
    "agentic_v2.distill_memory",
    "1"
);
define_orchestration_action!(
    SpawnSubAgent,
    "Durable action validating non-escalation and spawning a sub-agent conversation.",
    "agentic_v2.spawn_sub_agent",
    "1"
);

/// Assembles model context from `events` by grouping messages by `turn_id`
/// in settlement order so model turn alternation stays valid.
///
/// # Errors
///
/// Returns [`AgenticV2Error`] if event grouping encounters corrupted payloads.
pub fn assemble_turn_context(events: &[TurnStreamEvent]) -> Result<Vec<Messages>, AgenticV2Error> {
    struct TurnAccumulator {
        first_offset: u64,
        settled_offset: Option<u64>,
        text_chunks: Vec<String>,
    }

    let mut groups: BTreeMap<PromiseId, TurnAccumulator> = BTreeMap::new();
    for event in events {
        let entry = groups
            .entry(event.turn_id)
            .or_insert_with(|| TurnAccumulator {
                first_offset: event.offset,
                settled_offset: None,
                text_chunks: Vec::new(),
            });
        if event.offset < entry.first_offset {
            entry.first_offset = event.offset;
        }
        match &event.kind {
            TurnEventKind::TextDelta { text } => {
                entry.text_chunks.push(text.clone());
            }
            TurnEventKind::Settled(_) => {
                entry.settled_offset = Some(event.offset);
            }
            _ => {}
        }
    }

    let mut ordered: Vec<(PromiseId, TurnAccumulator)> = groups.into_iter().collect();
    ordered.sort_by_key(|(_, acc)| {
        (
            acc.settled_offset.is_none(),
            acc.settled_offset.unwrap_or(acc.first_offset),
            acc.first_offset,
        )
    });

    let mut messages = Vec::new();
    for (_, acc) in ordered {
        let combined = acc.text_chunks.join("");
        if !combined.is_empty() {
            messages.push(Messages::agent(combined));
        }
    }
    Ok(messages)
}

macro_rules! define_builtin_tool_action {
    (
        $struct_name:ident,
        $doc:literal,
        $action_name:literal,
        $version:literal,
        $description:literal,
        $action_kind:expr
    ) => {
        #[doc = $doc]
        #[derive(Clone, Debug)]
        pub struct $struct_name {
            schema: Args,
            capability: CapabilityRule,
        }

        impl Default for $struct_name {
            fn default() -> Self {
                Self::new()
            }
        }

        impl $struct_name {
            /// Builds the default typed descriptor instance for this durable tool action.
            #[must_use]
            pub fn new() -> Self {
                Self {
                    schema: Args::empty(),
                    capability: CapabilityRule::new(
                        $action_name,
                        vec![$action_kind],
                        AuthDecision::Allow,
                    ),
                }
            }
        }

        impl DurableAction for $struct_name {
            fn action_name(&self) -> &str {
                $action_name
            }

            fn version(&self) -> &str {
                $version
            }

            fn run(&self, payload: PromisePayload) -> ActionFuture<'_> {
                Box::pin(async move { Ok(json_ok($action_name, &payload)) })
            }
        }

        impl ToolActionDescriptor for $struct_name {
            fn description(&self) -> &str {
                $description
            }

            fn schema(&self) -> &Args {
                &self.schema
            }

            fn capability(&self) -> &CapabilityRule {
                &self.capability
            }
        }
    };
}

define_builtin_tool_action!(
    VfsReadAction,
    "Built-in durable tool action for scoped VFS file reads.",
    "vfs.read",
    "1",
    "Read a file inside the assigned VFS scope.",
    ActionKind::Read
);
define_builtin_tool_action!(
    VfsWriteAction,
    "Built-in durable tool action for scoped VFS file writes.",
    "vfs.write",
    "1",
    "Write a file inside the assigned VFS scope.",
    ActionKind::Write
);
define_builtin_tool_action!(
    VfsEditAction,
    "Built-in durable tool action for scoped VFS file edits.",
    "vfs.edit",
    "1",
    "Edit an existing file inside the assigned VFS scope.",
    ActionKind::Write
);
define_builtin_tool_action!(
    BashExecAction,
    "Built-in durable tool action for scoped shell command execution.",
    "shell.exec",
    "1",
    "Execute a shell command through the capability handle.",
    ActionKind::Destructive
);
define_builtin_tool_action!(
    SearchContextAction,
    "Built-in durable tool action for conversation context search.",
    "search.context",
    "1",
    "Search indexed conversation context.",
    ActionKind::Read
);
define_builtin_tool_action!(
    SearchFileAction,
    "Built-in durable tool action for scoped VFS file search.",
    "search.file",
    "1",
    "Search files inside the assigned VFS scope.",
    ActionKind::Read
);
define_builtin_tool_action!(
    MemoryAction,
    "Built-in durable tool action for scoped memory queries and updates.",
    "memory.access",
    "1",
    "Query or update conversation memory tiers.",
    ActionKind::Write
);
define_builtin_tool_action!(
    ShedDiscoverAction,
    "Built-in durable tool action for discovering granted tool descriptors.",
    "shed.discover",
    "1",
    "Discover available granted tool descriptors.",
    ActionKind::Read
);
define_builtin_tool_action!(
    FnToolAction,
    "Built-in durable tool action wrapping custom function tools.",
    "tool.fn",
    "1",
    "Execute a registered custom durable function tool.",
    ActionKind::Write
);
define_builtin_tool_action!(
    MockToolAction,
    "Built-in durable tool action for deterministic testing and simulation.",
    "tool.mock",
    "1",
    "Execute a deterministic mock durable tool.",
    ActionKind::Read
);

/// Resolves a built-in durable tool action by canonical dotted action name.
pub(crate) fn builtin_tool_action(action_name: &str) -> Option<Arc<dyn RegisteredToolAction>> {
    match action_name {
        "vfs.read" => Some(Arc::new(VfsReadAction::new())),
        "vfs.write" => Some(Arc::new(VfsWriteAction::new())),
        "vfs.edit" => Some(Arc::new(VfsEditAction::new())),
        "shell.exec" => Some(Arc::new(BashExecAction::new())),
        "search.context" => Some(Arc::new(SearchContextAction::new())),
        "search.file" => Some(Arc::new(SearchFileAction::new())),
        "memory.access" => Some(Arc::new(MemoryAction::new())),
        "shed.discover" => Some(Arc::new(ShedDiscoverAction::new())),
        "tool.fn" => Some(Arc::new(FnToolAction::new())),
        "tool.mock" => Some(Arc::new(MockToolAction::new())),
        _ => None,
    }
}

struct DurableActionTaskAdapter<A: DurableAction + 'static> {
    task_name: &'static str,
    inner: A,
}

impl<A: DurableAction + 'static> DurableTask for DurableActionTaskAdapter<A> {
    fn action_name(&self) -> &str {
        self.task_name
    }

    fn version(&self) -> &str {
        self.inner.version()
    }

    fn run(&self, _ctx: TaskContext, payload: PromisePayload) -> TaskRunFuture<'_> {
        self.inner.run(payload)
    }
}

/// Registers all core `agentic_v2` orchestration actions and built-in durable tools.
pub fn register_builtin_agentic_v2_actions(registry: &mut ActionRegistry) {
    let _ = registry.register_instance(DurableActionTaskAdapter {
        task_name: "agentic_v2_get_or_create_conversation",
        inner: GetOrCreateConversation,
    });
    let _ = registry.register_instance(DurableActionTaskAdapter {
        task_name: "agentic_v2_run_conversation_turn",
        inner: RunConversationTurn,
    });
    let _ = registry.register_instance(DurableActionTaskAdapter {
        task_name: "agentic_v2_run_model_step",
        inner: RunModelStep,
    });
    let _ = registry.register_instance(DurableActionTaskAdapter {
        task_name: "agentic_v2_run_decision_step",
        inner: RunDecisionStep,
    });
    let _ = registry.register_instance(DurableActionTaskAdapter {
        task_name: "agentic_v2_distill_memory",
        inner: DistillMemory,
    });
    let _ = registry.register_instance(DurableActionTaskAdapter {
        task_name: "agentic_v2_spawn_sub_agent",
        inner: SpawnSubAgent,
    });
    let _ = registry.register_instance(DurableActionTaskAdapter {
        task_name: "vfs_read",
        inner: VfsReadAction::new(),
    });
    let _ = registry.register_instance(DurableActionTaskAdapter {
        task_name: "vfs_write",
        inner: VfsWriteAction::new(),
    });
    let _ = registry.register_instance(DurableActionTaskAdapter {
        task_name: "vfs_edit",
        inner: VfsEditAction::new(),
    });
    let _ = registry.register_instance(DurableActionTaskAdapter {
        task_name: "shell_exec",
        inner: BashExecAction::new(),
    });
    let _ = registry.register_instance(DurableActionTaskAdapter {
        task_name: "search_context",
        inner: SearchContextAction::new(),
    });
    let _ = registry.register_instance(DurableActionTaskAdapter {
        task_name: "search_file",
        inner: SearchFileAction::new(),
    });
    let _ = registry.register_instance(DurableActionTaskAdapter {
        task_name: "memory_access",
        inner: MemoryAction::new(),
    });
    let _ = registry.register_instance(DurableActionTaskAdapter {
        task_name: "shed_discover",
        inner: ShedDiscoverAction::new(),
    });
    let _ = registry.register_instance(DurableActionTaskAdapter {
        task_name: "tool_fn",
        inner: FnToolAction::new(),
    });
    let _ = registry.register_instance(DurableActionTaskAdapter {
        task_name: "tool_mock",
        inner: MockToolAction::new(),
    });
}
