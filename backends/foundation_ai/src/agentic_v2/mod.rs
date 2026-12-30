//! Additive durable agentic system (`agentic_v2`) built over durable promises,
//! durable streams, and live authorization.
//!
//! This module lives alongside the untouched [`crate::agentic`] system.

pub mod actions;
pub mod context;
pub mod conversation;
pub mod descriptor;
pub mod error;
pub mod handle;
pub mod state;

pub use actions::{
    register_builtin_agentic_v2_actions, BashExecAction, DistillMemory, FnToolAction,
    GetOrCreateConversation, MemoryAction, MockToolAction, RunConversationTurn, RunModelStep,
    SearchContextAction, SearchFileAction, ShedDiscoverAction, SpawnSubAgent, VfsEditAction,
    VfsReadAction, VfsWriteAction,
};
pub use context::{
    AgenticContext, AgenticIoFuture, AgenticKvStore, AgenticStreamStore, ScopedVfs,
    ScopedVfsFactory, StreamStoreFuture,
};
pub use conversation::{
    decide_bound_approval, AgenticSession, ConversationFactory, ConversationHandle, TurnStream,
};
pub use descriptor::{
    RegisteredToolAction, ToolActionDescriptor, ToolActionRegistry, ToolDescriptor,
};
pub use error::AgenticV2Error;
pub use handle::{
    AgenticHandle, ScopedDocumentHandle, ScopedMemoryHandle, ScopedToolsHandle, ScopedVfsHandle,
};
pub use state::{
    AgenticSessionRecord, ApprovalBinding, BoundApprovalRequest, ConversationKind,
    ConversationSpec, ConversationState, MemoryCompactionConfig, SessionVisibility,
    SubAgentSpawnSpec, ToolInvocationSpec, ToolStage, TurnAncestryView, TurnCheckpoint,
    TurnDeadlinesConfig, TurnEventKind, TurnSettlement, TurnStreamEvent,
};
