# Plan for durable agentic system

Feature: [01-durable-agentic-v2.md](../../../features/01-durable-agentic-v2.md).
Data model plan: [01-durable-agentic-v2.md](../../data-models/01-durable-agentic-v2.md).

## Glossary

| Term | Definition |
| --- | --- |
| Application Programming Interface (API) | The set of Rust traits, structs, and methods exposed by a crate. |
| Content-Addressable Storage (CAS) | Storage that addresses immutable documents by cryptographic digest (`CasDocumentRef`). |
| Continuous Integration (CI) | The automated build, lint, and test pipeline configured in `ci/packages.toml`. |
| Coordinated Universal Time (UTC) | The reference time standard used for Unix millisecond timestamps. |
| JavaScript Object Notation (JSON) | A text data format used for durable payloads, tool arguments, and stream events. |
| Key-Value (KV) | Storage that maps string keys to serialized byte values (`foundation_db::traits::KeyValueStore`). |
| Remote Procedure Call (RPC) | A network service interface exposing turn streaming, approval decisions, abort, and resurrection. |
| Structured Query Language (SQL) | The relational database language used by existing `foundation_db` stores. |
| Virtual File System (VFS) | The pluggable filesystem abstraction provided by `foundation_nativeapis::vfs`. |
| WebAssembly (Wasm) | A portable compilation target (`wasm32-unknown-unknown`) verified in CI. |

## Scope

This plan covers Story 17 (`17-durable-agentic-v2`), Feature 01 (`01-durable-agentic-v2`).

Affected crates and hosts:
- `backends/foundation_ai`: new additive `pub mod agentic_v2;` module alongside the untouched `pub mod agentic;` module.
  - Core types: `ToolActionDescriptor`, `ToolDescriptor`, `AgenticContext`, `AgenticHandle`, scoped zero-state sub-handles (`ScopedVfsHandle`, `ScopedDocumentHandle`, `ScopedMemoryHandle`, `ScopedToolsHandle`), `ConversationSpec`, `ConversationState`, `ConversationHandle`, `ConversationFactory`, `AgenticSession`, `TurnCheckpoint`, `TurnAncestryView`, `TurnStreamEvent`, `TurnSettlement`, `TurnStream`, `ApprovalBinding`, and `SubAgentSpawnSpec`.
  - Durable orchestration actions (`#[valtron::durable_task]`): `GetOrCreateConversation`, `RunConversationTurn`, `RunModelStep`, `DistillMemory`, and `SpawnSubAgent`.
  - Built-in tools rewritten as durable actions: `VfsReadAction`, `VfsWriteAction`, `VfsEditAction`, `BashExecAction`, `SearchContextAction`, `SearchFileAction`, `MemoryAction`, `ShedDiscoverAction`, `FnToolAction`, and `MockToolAction`.
- `backends/foundation_ai_agentrpc`: new additive `pub mod v2;` thin facade (`AgentRpcV2Service`) alongside the untouched v1 `AgentRpcService` and `core::turn`.
- Verification hosts: Mac (macOS), Dark Tower / Kiri Linux container, and Wasm (`wasm32-unknown-unknown`).

Out of scope:
- Modifying or removing `foundation_ai::agentic`, `foundation_ai_agentrpc` v1, or any existing demos.
- Adding new SQL tables or database migrations.
- External approval notification delivery adapters, external identity providers, or model hosting infrastructure.

## Outcomes

Agreed observable outcomes mapped to feature laws:
- Additive `agentic_v2` module and `foundation_ai_agentrpc::v2` facade leave existing `foundation_ai::agentic`, v1 RPC, and demos untouched (`L1`).
- One `AgenticSession` tracks multiple independent durable conversations (main, forked branches inheriting `latest_resolved`, and sub-agents) with independent streams (`L2`).
- Persisted `ConversationState` separates cleanly from host-supplied `AgenticContext` so any host resurrects any conversation from `conversation_id` alone, including after a mid-turn crash (`L3`).
- Multiple concurrent `turn_id`-tagged turns run cleanly on the same `conversation_id` across devices; every tool-call event also carries `tool_call_id` and optional `stage_index`, `DurableStream` serializes appends atomically, each `TurnStream` filters by `turn_id`, and later context assembly groups messages by `turn_id` in settlement order (`L4`).
- Turn 1 cold-starts at offset 0; only `resolved` turns advance `latest_resolved`; `latest_diverged` flags failed/aborted/timed-out latest turns; next turns read only stream events after `latest_resolved.stream_offset` (`L5`).
- `TurnStream` streams authorized live events from a valid offset until a terminal `TurnSettlement` event (`resolved`, `failed`, `aborted`, or `rejected_timeout`), supporting cross-host detach and resume (`L6`, `L7`).
- Every built-in and custom tool executes exclusively as a durable action with a complete `ToolDescriptor`, rejecting incomplete descriptors (`L8`).
- Every external interaction passes through one central `AgenticHandle` carrying caller principal, agent principal, session identity, and authorizer, with zero raw handles and live pre-execution authorization (`L9`, `L10`).
- `RunConversationTurn` executes sequential stop-on-failure stages and parallel fan-out/fan-in stages preserving sibling results across failures and mixed `RequireApproval` (`L11`, `L12`).
- `DistillMemory` runs inline as a child durable action before turn settlement and handles failure or timeout without corrupting the message stream (`L13`).
- Turns, tools, compaction, and approval waits enforce explicit deadlines settling with `rejected_timeout` (`L14`).
- Aborting a turn cancels attached local and remote child tool promises, cancels parked approval waits (invalidating future approval), and cancels in-flight compaction while sparing detached background sub-agents (`L15`).
- `RequireApproval` parks at zero cost, publishes a strictly bound request on `"approval-requests"`, enforces `Human`-only non-self-approval, runs loop-free live authorization on resume (explicit `Deny` still blocks), verifies BLAKE3 `input_hash`, and consumes `Approved -> Consumed` atomically once (`L16`, `L17`).
- Outside elevated authority atomically commits a `Private` session lock (`closeOutside`) with the triggering caller as sole owner before activation, immediately revoking non-owner turn submit and stream read until expiry or drop (`L18`).
- `SpawnSubAgent` passes exact `ToolDescriptor` lists and scope with zero runtime stripping, enforces non-escalation across tool identity, version, capability rule, tool-level scope, conversation scope, and transitive grandchild depth, locks the parent session `Private` on sub-agent outside elevation, and produces an answer-only sub-agent for an empty tool list (`L19`, `L20`).

## Models and database

- Data model plan: [01-durable-agentic-v2.md](../../data-models/01-durable-agentic-v2.md).
- Database plan: none required. `agentic_v2` introduces zero new SQL tables.
  - Durable turns, checkpoints (`ancestry_group_id = conversation_id`), tool actions, triggerable approval waits, and approvals reuse `foundation_core::durable::promises::shared::store::PromiseStore`.
  - Live turn output and `"approval-requests"` reuse `foundation_core::durable::streams::shared::DurableStreams`.
  - Large system prompts and documents reuse `foundation_core::durable::promises::shared::types::PromiseDocument` (`foundation_storage::cas::CasDocumentRef`).
  - Session hub records (`AgenticSessionRecord`) and persisted conversation records (`ConversationState`) reuse `foundation_db::traits::KeyValueStore` with revision-checked updates.

## Agreed technical direction and governing rules

```mermaid
flowchart TD
    Core["foundation_core (PromiseStore, DurableStreams, ActionDescriptor, Scope)"]
    Auth["foundation_auth (Authorizer, AuthPrincipal, CapabilityRule)"]
    Db["foundation_db (KeyValueStore, DocumentStore)"]
    Vfs["foundation_nativeapis (AsyncVfsFileSystem, VfsSearcher)"]
    Ai["foundation_ai::agentic_v2 (Additive durable agentic system)"]
    Rpc["foundation_ai_agentrpc::v2 (Thin RPC facade)"]

    Core --> Ai
    Auth --> Ai
    Db --> Ai
    Vfs --> Ai
    Ai --> Rpc
    Core --> Rpc
    Auth --> Rpc
```
*Caption: Acyclic dependency graph showing `foundation_ai::agentic_v2` and `foundation_ai_agentrpc::v2` built over existing foundation crates without touching v1 modules.*

| Outcome | Decision and governing rule | Responsibility and dependency | Prohibited choice and reason |
| --- | --- | --- | --- |
| Zero v1 regressions | Implement `agentic_v2` in `foundation_ai::agentic_v2` and thin RPC in `foundation_ai_agentrpc::v2` without editing `foundation_ai::agentic` or v1 RPC files. | `foundation_ai`, `foundation_ai_agentrpc` | Editing `foundation_ai::agentic` or existing demos violates `L1` and `I1`. |
| Complete typed tool descriptors | Define `ToolActionDescriptor: ActionDescriptor` and persist `Vec<ToolDescriptor>` on `ConversationState` with zero runtime tool stripping. | `foundation_ai::agentic_v2::tools` | Stringly-typed tool lists or runtime stripping violates `L8`, `L19`, and `I12`. |
| Single capability handle | Route all tool calls, VFS, documents, memory, model calls, and sub-agent spawns through `AgenticHandle` and thin zero-state scoped sub-handles. | `foundation_ai::agentic_v2::handle` | Passing raw `std::fs`, shell, or network handles to tools violates `L9` and `I7`. |
| Loop-free bound approvals | Bind approvals to `(conversation_id, caller_principal, agent_principal, action_name, target_scope, input_hash)` via BLAKE3 and pass `approval_id` into live `Authorizer::authorize` on resume. | `foundation_ai::agentic_v2::approval`, `foundation_auth` | Skipping live auth on resume misses policy revocations; omitting `approval_id` causes infinite `RequireApproval` loops (`L17`, `I10`). |
| Atomic `Private` lock (`closeOutside`) | Commit `SessionVisibility::Private { owner }` via revision-checked KV write before outside elevated authority activates. | `foundation_ai::agentic_v2::session` | Activating elevation before committing the lock creates a race where non-owners submit turns or read streams (`L18`, `I11`). |
| Inline durable compaction | Run `DistillMemory` as an attached child durable action inside `RunConversationTurn` before settling the turn checkpoint. | `foundation_ai::agentic_v2::actions` | Background async compaction races the next turn and risks partial memory writes (`L13`, `I8`). |

## Design

### Turn execution, approval resume, and inline compaction flow

```mermaid
sequenceDiagram
    participant Caller as Caller (Human / RPC)
    participant Handle as ConversationHandle
    participant Turn as RunConversationTurn
    participant Authz as Authorizer
    participant Tool as Durable Tool Action
    participant Compact as DistillMemory
    participant Stream as DurableStream

    Caller->>Handle: start_turn(prompt)
    Handle->>Turn: schedule unique RunConversationTurn(ancestry_group_id = conv_id)
    Turn->>Turn: load latest_resolved + read stream after latest_resolved.stream_offset (grouped by turn_id)
    Turn->>Turn: RunModelStep (renews lease while streaming)
    Turn->>Stream: append TurnStreamEvent(turn_id, TextDelta)
    Turn->>Authz: live authorize(tool_request)
    alt RequireApproval
        Turn->>Stream: publish bound request to approval-requests
        Turn->>Turn: park on triggerable approval wait (zero cost)
        Note over Turn,Authz: Human approves; resume passes approval_id + BLAKE3 input_hash
        Turn->>Authz: live authorize(tool_request with approval_id)
        Turn->>Turn: atomic Approved -> Consumed
    end
    Turn->>Tool: execute durable tool action (appends events with turn_id, tool_call_id, stage_index)
    opt Memory threshold crossed
        Turn->>Compact: execute inline DistillMemory child action
    end
    Turn->>Stream: append terminal TurnStreamEvent(turn_id, Settled(Resolved))
    Turn->>Turn: settle promise (advances latest_resolved)
```
*Caption: End-to-end durable turn execution with `turn_id`-tagged parallel turns, live authorization, zero-cost bound approval parking, inline memory compaction, and terminal stream settlement.*

### 1. `AgenticContext` injection and cross-host resurrection

- `AgenticContext` is a typed bundle inserted into Valtron `Ctx` (`ctx.get::<AgenticContext>()`).
- It carries `DurableTaskClient`, `DurableStreams`, `ProviderRouter`, `Arc<dyn KeyValueStore>`, `Arc<dyn Authorizer>`, `Arc<ToolActionRegistry>`, optional `Arc<dyn ScopedVfsFactory>`, and injected clock/RNG bindings from `Ctx`.
- `ConversationFactory::resurrect(ctx, caller, conversation_id)` loads `ConversationState` from `KeyValueStore`, loads `AgenticSessionRecord`, checks live authorization and `Private` lock ownership, loads `TurnAncestrySnapshot` from `PromiseStore::get_ancestry_latest(conversation_id, None)`, and returns a hydrated `ConversationHandle`.
- If a host crashes mid-turn, a second host resurrects the conversation from `conversation_id` alone, inspects `TurnAncestrySnapshot` and stream state, and recovers or continues cleanly without local memory from the crashed host.

### 2. Parallel `turn_id`-tagged turns, cold start, fork, and checkpoint resume

- Each `start_turn` schedules its own unique `RunConversationTurn` promise in `ancestry_group_id = conversation_id` with no mutable `active_turn_id` KV lock that can wedge on crash.
- Multiple turns on the same `conversation_id` may run concurrently across devices; `DurableStream` serializes concurrent appends atomically.
- Every `TurnStreamEvent` appended to `DurableStream` carries `turn_id`. Every tool-call event also carries `tool_call_id` and optional `stage_index` so parallel tool calls never interleave or collide.
- Turn 1 cold-starts with empty `Working`, `Observation`, and `Reflection` memories, an empty rolling window, and `stream_offset = 0`.
- `fork_conversation` copies the parent's `latest_resolved` `TurnCheckpoint` as the branch's initial baseline, sets `fork_offset = Some(baseline.stream_offset)`, and opens an independent `DurableStream`.
- Each turn starts by reading `TurnAncestryView`. It hydrates context from `latest_resolved`, reads only stream events strictly after `latest_resolved.stream_offset`, and groups messages by `turn_id` in settlement order so model alternation stays valid. It never scans offsets `0..=latest_resolved.stream_offset`.
- Only `PromiseStatus::Resolved` advances `latest_resolved`. Failed, aborted, and timed-out turns leave `latest_resolved` unchanged and set `latest_diverged = true`.

### 3. `TurnStream` and live authorized streaming

- `ConversationHandle::open_turn_stream(turn_id, offset)` and `AgentRpcV2Service::start_turn_stream` check:
  1. Session `Private` lock ownership (`SessionPrivateDenied` for non-owners).
  2. Live `Authorizer::authorize` for `ActionKind::Read` on `agentic_v2.stream.read` (`PolicyDenied` when revoked).
  3. Offset validity against the stream's current end offset (`InvalidStreamOffset` when `offset > end_offset`).
- `TurnStream` tails the conversation's `DurableStream` from `offset`, filters events by its own `turn_id`, yields matching `TurnStreamEvent` items in order (preserving `tool_call_id` and optional `stage_index`), and ends cleanly right after yielding `TurnEventKind::Settled(_)` for that `turn_id`.
- Clients can detach at any offset and resume on any host by passing their last seen offset.

### 4. `ToolActionDescriptor`, `AgenticHandle`, and built-in durable tools

- Every tool implements `ToolActionDescriptor: ActionDescriptor` and produces a validated `ToolDescriptor`.
- Registering a descriptor with empty `action_name`, empty `version`, empty `description`, invalid `scope`, or invalid `CapabilityRule` fails with `AgenticV2Error::InvalidToolDescriptor`.
- Every external interaction routes through one central `AgenticHandle`:
  - `call_action` and `spawn_action` run live pre-execution authorization, enforce scope isolation, enforce explicit deadlines, and dispatch via `DurableTaskClient`.
  - Thin zero-state sub-handles (`ScopedVfsHandle`, `ScopedDocumentHandle`, `ScopedMemoryHandle`, `ScopedToolsHandle`) borrow `&AgenticHandle` and hold zero raw filesystem, shell, or network handles.
- All ten built-in tool categories run as durable actions (`#[valtron::durable_task]`):
  - `VfsReadAction`, `VfsWriteAction`, `VfsEditAction`, `BashExecAction`, `SearchContextAction`, `SearchFileAction`, `MemoryAction`, `ShedDiscoverAction`, `FnToolAction`, and `MockToolAction`.
  - Note on `#[valtron::durable_task]` naming: the macro validates single-segment names without dots (`vfs_read`, `vfs_write`, etc.), while `ToolActionDescriptor::action_name` exposes the canonical dotted name (`vfs.read`, `vfs.write`, etc.) used in routing, authorization, and `ToolDescriptor`.

### 5. Sequential and parallel stage orchestration, inline compaction, deadlines, and abort

- **Sequential stage**: executes tool actions one by one in order; stops immediately on the first failure, policy denial, or `rejected_timeout`, never starting later tools in the stage.
- **Parallel stage**: schedules all tool actions first (fan-out) before awaiting any result (fan-in).
  - If one sibling fails, the stage still waits for remaining siblings unless the parent turn aborts.
  - If some siblings return `RequireApproval` while others succeed, completed sibling results are preserved while approval-gated siblings park cleanly before fan-in settles.
- **Inline memory compaction**: when token or message counts cross configured `MemoryCompactionConfig` thresholds, `RunConversationTurn` invokes `DistillMemory` inline as an attached child durable action before turn settlement.
  - On success, `RunConversationTurn` writes updated `Working`/`Observation`/`Reflection` memories and the trimmed rolling window into the new `TurnCheckpoint`.
  - On compaction failure or `rejected_timeout`, `RunConversationTurn` handles the error explicitly without corrupting the durable message stream or overwriting prior consolidated memories.
- **Deadlines**: turns, tools, `DistillMemory`, and approval waits each attach explicit deadlines from `TurnDeadlinesConfig`; expiry settles the operation with `PromiseStatus::RejectedTimeout` (`rejected_timeout`).
- **Abort**: `ConversationHandle::abort_turn` cancels the active `RunConversationTurn` promise, which cascades cancellation to attached local and remote child tool promises, parked triggerable approval waits (marking the approval `Cancelled` so future human approval fails), and in-flight `DistillMemory`, appends `TurnSettlement::Aborted`, and leaves detached background sub-agents (`detached = true`) running.

### 6. Bound approvals, loop-free resume, and atomic `Private` lock (`closeOutside`)

- On `AuthDecision::RequireApproval`, `AgenticHandle` computes `input_hash` over canonical JSON tool arguments using `foundation_compact::crypto::Blake3Hasher`, creates a triggerable wait promise, persists a `BoundApprovalRequest` bound to `(conversation_id, caller_principal, agent_principal, action_name, target_scope, input_hash)`, and publishes it to `"approval-requests"`.
- `decide_approval` enforces `PrincipalKind::Human` and rejects self-approval (`decider.subject == requester.subject`).
- When approved and triggered, the resumed turn verifies all six binding fields (including `input_hash`), then calls `Authorizer::authorize` with `approval_id = Some(id)` attached:
  - Explicit policy `Deny` still blocks execution (`PolicyDenied`).
  - `RequireApproval` is satisfied by the valid `approval_id` without re-parking (loop-free).
  - The store transitions `Approved -> Consumed` atomically before running the tool once; any replay fails with `ApprovalAlreadyConsumed`.
- Before activating any outside elevated authority (on a main conversation or a sub-agent), `AgenticSession::close_outside` commits `SessionVisibility::Private { owner: triggering_caller }` atomically via revision-checked KV write.

### 7. Sub-agent spawning and transitive non-escalation

- `SpawnSubAgent` validates every requested `ToolDescriptor` and `vfs_scope` against the parent conversation's authority:
  - Tool identity (`action_name`) must be held by the parent.
  - Tool `version` must match the parent's held version.
  - `CapabilityRule` (`action_kind`, `audience`, `decision`) must not escalate beyond the parent's held rule.
  - Tool-level `scope` must be equal or narrower (`is_scope_equal_or_narrower`) than the parent tool's scope.
  - Conversation `vfs_scope` must be equal or narrower than the parent's `vfs_scope`.
  - Because each child stores only its validated subset, grandchild spawns inherit the child's restricted set and enforce transitive non-escalation automatically.
- Passing `granted_tools: vec![]` creates an answer-only sub-agent whose `AgenticHandle` rejects any tool call with `AgenticV2Error::Unauthorized`.

### 8. Thin `foundation_ai_agentrpc::v2` facade

- `foundation_ai_agentrpc::v2::AgentRpcV2Service` wraps `AgenticContext` and `ConversationFactory` with four async RPC entry points: `start_turn_stream`, `decide_approval`, `abort_turn`, and `resurrect_conversation`.
- Existing `foundation_ai_agentrpc` v1 service, proto, and tests remain untouched.

## Trait shapes and public signatures

This section defines compact interface shapes only (no method bodies).

### 1. `ToolActionDescriptor`, `ToolDescriptor`, and `ConversationSpec`

```rust
pub trait ToolActionDescriptor: ActionDescriptor {
    fn description(&self) -> &str;
    fn schema(&self) -> &foundation_ai::types::Args;
    fn capability(&self) -> &foundation_auth::authorization::CapabilityRule;
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolDescriptor {
    pub action_name: String,
    pub version: String,
    pub scope: Option<String>,
    pub description: String,
    pub schema: foundation_ai::types::Args,
    pub capability: foundation_auth::authorization::CapabilityRule,
}

impl ToolDescriptor {
    pub fn from_action(action: &dyn ToolActionDescriptor) -> Self;
    pub fn validate(&self, max_scope_bytes: usize) -> Result<(), AgenticV2Error>;
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TurnDeadlinesConfig {
    pub turn_timeout_ms: u64,
    pub tool_timeout_ms: u64,
    pub compaction_timeout_ms: u64,
    pub approval_timeout_ms: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConversationSpec {
    pub conversation_id: Option<String>,
    pub session_id: String,
    pub kind: ConversationKind,
    pub parent_conversation_id: Option<String>,
    pub model: foundation_ai::types::ModelId,
    pub memory_model: Option<foundation_ai::types::ModelId>,
    pub system_prompt_doc: PromiseDocument,
    pub granted_tools: Vec<ToolDescriptor>,
    pub vfs_scope: Option<String>,
    pub deadlines: TurnDeadlinesConfig,
    pub rolling_window_limit: usize,
}
```

### 2. `AgenticContext` (injected into Valtron `Ctx`)

```rust
pub trait ScopedVfsFactory: Send + Sync {
    fn open_scoped(
        &self,
        scope: &str,
    ) -> Result<Arc<dyn foundation_nativeapis::vfs::AsyncVfsFileSystem>, AgenticV2Error>;
}

#[derive(Clone)]
pub struct AgenticContext {
    pub task_client: Arc<DurableTaskClient<Arc<dyn PromiseTransport>>>,
    pub streams: Arc<dyn AgenticStreamStore>,
    pub router: Arc<foundation_ai::types::ProviderRouter>,
    pub kv: Arc<dyn foundation_db::KeyValueStore>,
    pub authorizer: Arc<dyn foundation_auth::authorization::Authorizer>,
    pub tools: Arc<ToolActionRegistry>,
    pub vfs_factory: Option<Arc<dyn ScopedVfsFactory>>,
}

impl AgenticContext {
    pub fn from_ctx(ctx: &foundation_context::Ctx) -> Result<&Self, AgenticV2Error>;
}
```

### 3. `AgenticHandle` and thin zero-state scoped sub-handles

```rust
#[derive(Clone)]
pub struct AgenticHandle {
    pub caller_principal: AuthPrincipal,
    pub agent_principal: AuthPrincipal,
    pub session_id: String,
    pub conversation_id: String,
    pub authorizer: Arc<dyn Authorizer>,
    pub task_client: Arc<DurableTaskClient<Arc<dyn PromiseTransport>>>,
    pub streams: Arc<dyn DurableStreamStore + Send + Sync>,
    pub vfs_scope: Option<String>,
    pub granted_tools: Vec<ToolDescriptor>,
}

impl AgenticHandle {
    pub async fn call_action(
        &self,
        ctx: &Ctx,
        action_name: &str,
        input: PromisePayload,
        approval_id: Option<&str>,
        deadline_ms: u64,
    ) -> Result<PromisePayload, AgenticV2Error>;

    pub async fn spawn_action(
        &self,
        ctx: &Ctx,
        action_name: &str,
        input: PromisePayload,
        deadline_ms: u64,
    ) -> Result<PromiseId, AgenticV2Error>;

    pub fn vfs(&self) -> ScopedVfsHandle<'_>;
    pub fn documents(&self) -> ScopedDocumentHandle<'_>;
    pub fn memory(&self) -> ScopedMemoryHandle<'_>;
    pub fn tools(&self) -> ScopedToolsHandle<'_>;
}

pub struct ScopedVfsHandle<'a>(&'a AgenticHandle);
pub struct ScopedDocumentHandle<'a>(&'a AgenticHandle);
pub struct ScopedMemoryHandle<'a>(&'a AgenticHandle);
pub struct ScopedToolsHandle<'a>(&'a AgenticHandle);
```

### 4. `ConversationState`, `ConversationHandle`, `ConversationFactory`, and `AgenticSession`

```rust
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SessionVisibility {
    Shared,
    Private {
        owner: String,
        elevation_id: String,
        expires_at_ms: Option<u64>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConversationKind {
    Main,
    ForkedBranch,
    SubAgent,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConversationState {
    pub conversation_id: String,
    pub session_id: String,
    pub kind: ConversationKind,
    pub parent_conversation_id: Option<String>,
    pub fork_offset: Option<u64>,
    pub stream_name: String,
    pub model: foundation_ai::types::ModelId,
    pub memory_model: Option<foundation_ai::types::ModelId>,
    pub system_prompt_doc: PromiseDocument,
    pub granted_tools: Vec<ToolDescriptor>,
    pub vfs_scope: Option<String>,
    pub session_visibility: SessionVisibility,
    pub deadlines: TurnDeadlinesConfig,
    pub rolling_window_limit: usize,
    pub revision: u64,
}

pub struct ConversationHandle {
    state: ConversationState,
    handle: AgenticHandle,
}

impl ConversationHandle {
    pub fn state(&self) -> &ConversationState;
    pub fn capability_handle(&self) -> &AgenticHandle;
    pub async fn ancestry_snapshot(&self, ctx: &Ctx) -> Result<TurnAncestryView, AgenticV2Error>;
    pub async fn start_turn(&self, ctx: &Ctx, prompt: String) -> Result<PromiseId, AgenticV2Error>;
    pub async fn open_turn_stream(
        &self,
        ctx: &Ctx,
        turn_id: PromiseId,
        from_offset: u64,
    ) -> Result<TurnStream, AgenticV2Error>;
    pub async fn abort_turn(
        &self,
        ctx: &Ctx,
        turn_id: PromiseId,
        reason: String,
    ) -> Result<(), AgenticV2Error>;
    pub async fn fork(&self, ctx: &Ctx) -> Result<ConversationHandle, AgenticV2Error>;
    pub async fn spawn_sub_agent(
        &self,
        ctx: &Ctx,
        spec: SubAgentSpawnSpec,
    ) -> Result<ConversationHandle, AgenticV2Error>;
}

pub struct ConversationFactory;

impl ConversationFactory {
    pub async fn get_or_create(
        ctx: &Ctx,
        caller: AuthPrincipal,
        spec: ConversationSpec,
    ) -> Result<ConversationHandle, AgenticV2Error>;

    pub async fn resurrect(
        ctx: &Ctx,
        caller: AuthPrincipal,
        conversation_id: &str,
    ) -> Result<ConversationHandle, AgenticV2Error>;
}

pub struct AgenticSession {
    session_id: String,
}

impl AgenticSession {
    pub async fn create(ctx: &Ctx, caller: AuthPrincipal) -> Result<Self, AgenticV2Error>;
    pub async fn load(ctx: &Ctx, session_id: &str) -> Result<Self, AgenticV2Error>;
    pub async fn list_conversations(&self, ctx: &Ctx) -> Result<Vec<String>, AgenticV2Error>;
    pub async fn close_outside(
        &self,
        ctx: &Ctx,
        triggering_caller: &AuthPrincipal,
        elevation_id: String,
        expires_at_ms: Option<u64>,
    ) -> Result<SessionVisibility, AgenticV2Error>;
    pub async fn release_outside(
        &self,
        ctx: &Ctx,
        elevation_id: &str,
    ) -> Result<SessionVisibility, AgenticV2Error>;
}
```

### 5. `TurnCheckpoint`, `TurnAncestryView`, `TurnStreamEvent`, and `TurnStream`

```rust
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TurnCheckpoint {
    pub turn_number: u64,
    pub working_memory: Vec<SessionMemory>,
    pub observation_memory: Vec<SessionMemory>,
    pub reflection_memory: Vec<SessionMemory>,
    pub rolling_messages: Vec<Messages>,
    pub stream_offset: u64,
    pub token_snapshot: TokenSnapshot,
    pub active_tools: Vec<ToolDescriptor>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TurnAncestryView {
    pub latest_promise_id: Option<PromiseId>,
    pub latest_status: Option<PromiseStatus>,
    pub latest_resolved_promise_id: Option<PromiseId>,
    pub latest_resolved: Option<TurnCheckpoint>,
    pub latest_diverged: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum TurnSettlement {
    Resolved { checkpoint_offset: u64, token_snapshot: TokenSnapshot },
    Failed { reason: String },
    Aborted { reason: String },
    RejectedTimeout { reason: String },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum TurnEventKind {
    TextDelta { text: String },
    ToolCallStarted { action_name: String },
    ToolCallProgress { action_name: String, detail: String },
    ToolCallCompleted { action_name: String, ok: bool },
    ApprovalRequested { approval_id: String, action_name: String, target_scope: String },
    ApprovalDecided { approval_id: String, status: ApprovalStatus },
    MemoryCompacted { working: usize, observation: usize, reflection: usize },
    Settled(TurnSettlement),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TurnStreamEvent {
    pub turn_id: PromiseId,
    pub tool_call_id: Option<String>,
    pub stage_index: Option<u32>,
    pub offset: u64,
    pub timestamp_ms: u64,
    pub kind: TurnEventKind,
}

pub struct TurnStream { /* authorized turn_id-filtered tail reader over DurableStream */ }

impl TurnStream {
    pub async fn next_event(&mut self) -> Result<Option<TurnStreamEvent>, AgenticV2Error>;
    pub fn turn_id(&self) -> PromiseId;
    pub fn last_offset(&self) -> u64;
}
```

### 6. Durable orchestration actions and durable built-in tools (`#[valtron::durable_task]`)

```rust
// Core orchestration actions (all registered as durable tasks):
#[valtron::durable_task(name = "agentic_v2_get_or_create_conversation", version = "1")]
pub async fn get_or_create_conversation(ctx: TaskContext, payload: PromisePayload) -> Result<PromisePayload, PromisePayload>;

#[valtron::durable_task(name = "agentic_v2_run_conversation_turn", version = "1")]
pub async fn run_conversation_turn(ctx: TaskContext, payload: PromisePayload) -> Result<PromisePayload, PromisePayload>;

#[valtron::durable_task(name = "agentic_v2_run_model_step", version = "1")]
pub async fn run_model_step(ctx: TaskContext, payload: PromisePayload) -> Result<PromisePayload, PromisePayload>;

#[valtron::durable_task(name = "agentic_v2_distill_memory", version = "1")]
pub async fn distill_memory(ctx: TaskContext, payload: PromisePayload) -> Result<PromisePayload, PromisePayload>;

#[valtron::durable_task(name = "agentic_v2_spawn_sub_agent", version = "1")]
pub async fn spawn_sub_agent(ctx: TaskContext, payload: PromisePayload) -> Result<PromisePayload, PromisePayload>;

// Built-in tools rewritten exclusively as durable actions implementing ToolActionDescriptor:
pub struct VfsReadAction;
pub struct VfsWriteAction;
pub struct VfsEditAction;
pub struct BashExecAction;
pub struct SearchContextAction;
pub struct SearchFileAction;
pub struct MemoryAction;
pub struct ShedDiscoverAction;
pub struct FnToolAction;
pub struct MockToolAction;

pub fn register_builtin_agentic_v2_actions(worker: &mut DurableWorker);
```

### 7. Bound approval verification and loop-free live authorization

```rust
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApprovalBinding {
    pub conversation_id: String,
    pub caller_principal: AuthPrincipal,
    pub agent_principal: AuthPrincipal,
    pub action_name: String,
    pub target_scope: String,
    pub input_hash: String,
}

impl ApprovalBinding {
    pub fn compute_input_hash(canonical_input_json: &[u8]) -> String;
    pub fn verify_match(&self, other: &Self) -> Result<(), AgenticV2Error>;
}

pub async fn decide_bound_approval(
    ctx: &Ctx,
    decider: &AuthPrincipal,
    approval_id: &str,
    decision: ApprovalDecision,
) -> Result<ApprovalRequest, AgenticV2Error>;
```

### 8. Thin `foundation_ai_agentrpc::v2` facade

```rust
pub struct AgentRpcV2Service {
    agentic_ctx: AgenticContext,
}

impl AgentRpcV2Service {
    pub fn new(agentic_ctx: AgenticContext) -> Self;

    pub async fn start_turn_stream(
        &self,
        ctx: &Ctx,
        caller: AuthPrincipal,
        conversation_id: &str,
        prompt: String,
        from_offset: Option<u64>,
    ) -> Result<(PromiseId, TurnStream), AgentRpcError>;

    pub async fn decide_approval(
        &self,
        ctx: &Ctx,
        decider: AuthPrincipal,
        approval_id: &str,
        decision: ApprovalDecision,
    ) -> Result<ApprovalRequest, AgentRpcError>;

    pub async fn abort_turn(
        &self,
        ctx: &Ctx,
        caller: AuthPrincipal,
        conversation_id: &str,
        turn_id: PromiseId,
        reason: String,
    ) -> Result<(), AgentRpcError>;

    pub async fn resurrect_conversation(
        &self,
        ctx: &Ctx,
        caller: AuthPrincipal,
        conversation_id: &str,
    ) -> Result<(ConversationState, TurnAncestryView), AgentRpcError>;
}
```

## Code layout

- `backends/foundation_ai/src/lib.rs`: expose `pub mod agentic_v2;` without modifying `pub mod agentic;`.
- `backends/foundation_ai/src/agentic_v2/`:
  - `mod.rs`: public re-exports for `agentic_v2`.
  - `error.rs`: `AgenticV2Error` taxonomy (`ConversationNotFound`, `InvalidStreamOffset`, `InvalidToolDescriptor`, `InvalidConfiguration`, `ScopeDenied`, `PolicyDenied`, `SessionPrivateDenied`, `ApprovalBindingMismatch`, `ApprovalAlreadyConsumed`, `SelfApprovalForbidden`, `HumanApproverRequired`, `UnauthorizedEscalation`, `RejectedTimeout`, `Aborted`, `Unauthorized`, `MissingContext`, `Storage`, `Durable`, `Internal`).
  - `context.rs`: `AgenticContext` and `ScopedVfsFactory`.
  - `session.rs`: `SessionVisibility`, `AgenticSessionRecord`, `AgenticSession`, and atomic `close_outside` / `release_outside`.
  - `tools.rs`: `ToolActionDescriptor`, `ToolDescriptor`, descriptor validation, and the ten built-in durable tool actions (`VfsReadAction`, `VfsWriteAction`, `VfsEditAction`, `BashExecAction`, `SearchContextAction`, `SearchFileAction`, `MemoryAction`, `ShedDiscoverAction`, `FnToolAction`, `MockToolAction`).
  - `handle.rs`: `AgenticHandle` and thin zero-state `ScopedVfsHandle`, `ScopedDocumentHandle`, `ScopedMemoryHandle`, `ScopedToolsHandle`.
  - `approval.rs`: `ApprovalBinding`, BLAKE3 `input_hash`, `"approval-requests"` publishing, `decide_bound_approval`, and loop-free live auth resume.
  - `checkpoint.rs`: `TurnCheckpoint` and `TurnAncestrySnapshot` over `PromiseStore::get_ancestry_latest`.
  - `stream.rs`: `TurnEvent`, `TurnEventKind`, `TurnSettlement`, and `TurnStream`.
  - `conversation.rs`: `ConversationSpec`, `ConversationState`, `ConversationHandle`, and `ConversationFactory`.
  - `subagent.rs`: `SubAgentSpawnSpec` and transitive non-escalation validation.
  - `actions.rs`: `#[valtron::durable_task]` orchestration actions (`GetOrCreateConversation`, `RunConversationTurn`, `RunModelStep`, `DistillMemory`, `SpawnSubAgent`) and `register_builtin_agentic_v2_actions`.
- `backends/foundation_ai_agentrpc/src/lib.rs`: expose `pub mod v2;` without modifying v1 modules.
- `backends/foundation_ai_agentrpc/src/v2/mod.rs`: `AgentRpcV2Service` thin facade.
- `backends/foundation_ai/tests/acceptance/durable_agentic_v2.rs`: full 60-scenario executable specification suite.
- `backends/foundation_ai_agentrpc/tests/agentrpc_v2_tests.rs`: integration tests for `AgentRpcV2Service`.

All tests live under `tests/` with zero inline `#[cfg(test)]` modules.

## Implementation steps

1. **T1 (Types, errors, session lock, and descriptors)**: Implement `error.rs`, `context.rs`, `session.rs` (including atomic `close_outside`), `tools.rs` (`ToolActionDescriptor`, `ToolDescriptor` validation), `checkpoint.rs`, and `stream.rs` in `backends/foundation_ai/src/agentic_v2/`.
2. **T2 (Capability handle, approvals, and sub-agent non-escalation)**: Implement `handle.rs` (`AgenticHandle` + zero-state scoped sub-handles), `approval.rs` (BLAKE3 `input_hash`, bound requests, `Human`-only non-self-approval, loop-free live auth resume), and `subagent.rs` (exact descriptors + transitive non-escalation + answer-only enforcement).
3. **T3 (Conversation factory and durable orchestration actions)**: Implement `conversation.rs` (`ConversationHandle`, `ConversationFactory`, single active turn lock, fork, cross-host/crash resurrection) and `actions.rs` (`GetOrCreateConversation`, `RunConversationTurn`, `RunModelStep` with lease renewal, `DistillMemory` inline compaction, `SpawnSubAgent`, deadlines, and abort cancellation).
4. **T4 (Built-in durable tools)**: Implement all ten built-in tools as durable actions (`VfsReadAction`, `VfsWriteAction`, `VfsEditAction`, `BashExecAction`, `SearchContextAction`, `SearchFileAction`, `MemoryAction`, `ShedDiscoverAction`, `FnToolAction`, `MockToolAction`) routed strictly through `AgenticHandle`.
5. **T5 (`foundation_ai_agentrpc::v2` facade)**: Implement `AgentRpcV2Service` (`start_turn_stream`, `decide_approval`, `abort_turn`, `resurrect_conversation`) and integration tests while verifying v1 tests remain unchanged.
6. **T6 (Acceptance suite and cross-host verification)**: Implement all 60 acceptance tests in `backends/foundation_ai/tests/acceptance/durable_agentic_v2.rs`, verify 60-of-60 scenario parity, and run full verification on macOS, Linux, and Wasm with zero Clippy warnings.

## Executable specification

```text
acceptance-source: backends/foundation_ai/tests/acceptance/durable_agentic_v2.rs
acceptance-package: foundation_ai
acceptance-target: durable_agentic_v2
```

| Scenario | Rust test |
| --- | --- |
| Enabling the durable agentic system leaves existing agentic sessions and demos unchanged | `isolation::enabling_durable_agentic_system_leaves_existing_sessions_and_demos_unchanged` |
| One agentic session tracks a main conversation, a forked branch, and a sub-agent conversation | `session::one_session_tracks_main_forked_and_sub_agent_conversations` |
| Forking a branch conversation starts from the parent latest_resolved checkpoint with an independent stream | `session::forking_branch_starts_from_parent_latest_resolved_with_independent_stream` |
| Another host resurrects a conversation from persisted fields and attaches local runtime context | `resurrection::another_host_resurrects_conversation_from_persisted_fields` |
| Another host recovers a conversation after a mid-turn crash | `resurrection::another_host_recovers_conversation_after_mid_turn_crash` |
| Opening an unknown conversation identifier fails cleanly | `resurrection::opening_unknown_conversation_identifier_fails_cleanly` |
| Concurrent turns on the same conversation append atomically and each turn stream filters by its own turn_id | `concurrency::concurrent_turns_append_atomically_and_filter_by_turn_id` |
| Parallel tool calls in one turn tag every tool-call stream event with turn_id, tool_call_id, and optional stage_index | `concurrency::parallel_tool_calls_tag_turn_id_tool_call_id_and_stage_index` |
| Later turn context assembly groups messages by turn_id in settlement order | `concurrency::later_turn_context_assembly_groups_by_turn_id_in_settlement_order` |
| Cold-start turn 1 starts from empty memories at stream offset 0 and settles the first latest_resolved checkpoint | `checkpoint::cold_start_turn_1_starts_at_offset_0_and_settles_latest_resolved` |
| A failed turn does not advance latest_resolved and flags latest divergence | `checkpoint::failed_turn_does_not_advance_latest_resolved_and_flags_divergence` |
| The next turn after a failed turn starts from latest_resolved without scanning earlier stream history | `checkpoint::next_turn_after_failed_turn_reads_only_after_latest_resolved_offset` |
| A client streams live turn output from the turn start offset until terminal settlement | `streaming::client_streams_live_turn_output_until_terminal_settlement` |
| A client detaches mid-turn and resumes from its last seen offset without losing events | `streaming::client_detaches_mid_turn_and_resumes_from_last_seen_offset` |
| A revoked participant cannot attach to a conversation durable message stream | `streaming::revoked_participant_cannot_attach_to_stream` |
| A revoked participant cannot resume a conversation durable message stream | `streaming::revoked_participant_cannot_resume_stream` |
| Attaching to a durable message stream with an invalid offset fails cleanly | `streaming::attaching_with_invalid_offset_fails_cleanly` |
| Built-in and custom tools execute exclusively as durable actions | `tools::builtin_and_custom_tools_execute_exclusively_as_durable_actions` |
| A registered tool exposes its complete typed tool descriptor | `tools::registered_tool_exposes_complete_typed_tool_descriptor` |
| Registering an incomplete tool descriptor fails cleanly | `tools::registering_incomplete_tool_descriptor_fails_cleanly` |
| Every external interaction routes through the conversation central capability handle | `handle::every_external_interaction_routes_through_central_capability_handle` |
| Out-of-scope access fails because agents hold no raw handles | `handle::out_of_scope_access_fails_with_zero_raw_handles` |
| Revoking policy mid-conversation blocks a previously allowed action right before execution | `handle::revoking_policy_mid_conversation_blocks_action_before_execution` |
| A sequential tool stage runs tools one by one in order | `orchestration::sequential_stage_runs_tools_one_by_one_in_order` |
| A sequential tool stage stops immediately when an earlier tool fails | `orchestration::sequential_stage_stops_immediately_when_earlier_tool_fails` |
| A parallel tool stage schedules all tools before waiting for all results together | `orchestration::parallel_stage_schedules_all_tools_before_fan_in` |
| A parallel tool stage waits for remaining siblings when one sibling fails | `orchestration::parallel_stage_waits_for_remaining_siblings_on_single_failure` |
| A parallel tool stage handles mixed RequireApproval without losing sibling results | `orchestration::parallel_stage_handles_mixed_require_approval_preserving_siblings` |
| Memory compaction runs inline before turn settlement and updates the next checkpoint | `compaction::memory_compaction_runs_inline_before_settlement_and_updates_checkpoint` |
| A failed memory compaction leaves the durable message stream uncorrupted | `compaction::failed_memory_compaction_leaves_stream_uncorrupted` |
| A turn exceeding its deadline settles with rejected_timeout without advancing latest_resolved | `deadlines::turn_exceeding_deadline_settles_rejected_timeout_without_advancing_latest_resolved` |
| A tool execution exceeding its deadline fails with rejected_timeout | `deadlines::tool_exceeding_deadline_fails_with_rejected_timeout` |
| An inline memory compaction exceeding its deadline fails with rejected_timeout without corrupting the stream | `deadlines::compaction_exceeding_deadline_fails_rejected_timeout_without_corrupting_stream` |
| A parked approval wait exceeding its deadline settles with rejected_timeout | `deadlines::parked_approval_wait_exceeding_deadline_settles_rejected_timeout` |
| Aborting a turn cancels attached in-flight local and remote child tool promises | `abort::aborting_turn_cancels_attached_local_and_remote_child_tools` |
| Aborting a turn cancels a parked approval wait and invalidates future approval | `abort::aborting_turn_cancels_parked_approval_wait_and_invalidates_future_approval` |
| Aborting a turn cancels in-flight inline memory compaction | `abort::aborting_turn_cancels_in_flight_inline_compaction` |
| Aborting a turn leaves detached background sub-agents running | `abort::aborting_turn_leaves_detached_background_sub_agents_running` |
| RequireApproval parks the turn at zero cost and publishes a strictly bound approval request | `approvals::require_approval_parks_at_zero_cost_and_publishes_bound_request` |
| A non-Human principal cannot approve a pending approval request | `approvals::non_human_principal_cannot_approve_pending_request` |
| A Human requester cannot approve their own pending approval request | `approvals::human_requester_cannot_approve_own_pending_request` |
| Denying an approval request blocks tool execution and delivers the denial outcome | `approvals::denying_approval_blocks_tool_and_delivers_denial_outcome` |
| Resuming with a valid approval runs live authorization without looping and consumes the approval once | `approvals::resuming_with_valid_approval_runs_live_auth_without_looping_and_consumes_once` |
| An explicit live policy Deny during approval resume blocks execution even with a valid approval | `approvals::explicit_live_policy_deny_during_resume_blocks_execution` |
| Replaying a Consumed approval identifier fails | `approvals::replaying_consumed_approval_identifier_fails` |
| Resuming with modified tool arguments fails input_hash binding verification | `approvals::resuming_with_modified_arguments_fails_input_hash_verification` |
| Outside elevated authority commits a Private lock before activation and names the triggering caller as sole owner | `private_lock::outside_elevation_commits_private_lock_before_activation` |
| Non-owner turn submission fails immediately after a Private session lock | `private_lock::non_owner_turn_submission_fails_after_private_lock` |
| Non-owner stream attach fails immediately after a Private session lock | `private_lock::non_owner_stream_attach_fails_after_private_lock` |
| Non-owner stream resume fails immediately after a Private session lock | `private_lock::non_owner_stream_resume_fails_after_private_lock` |
| Shared session access restores after outside elevated authority expires | `private_lock::shared_session_access_restores_after_elevation_expires` |
| A parent conversation spawns a sub-agent with an exact subset of descriptors and narrower scope | `subagent::parent_spawns_sub_agent_with_exact_subset_and_narrower_scope` |
| The authorizer rejects a sub-agent spawn that grants an unheld tool identity | `subagent::rejects_spawn_granting_unheld_tool_identity` |
| The authorizer rejects a sub-agent spawn that escalates tool version | `subagent::rejects_spawn_escalating_tool_version` |
| The authorizer rejects a sub-agent spawn that escalates capability rule | `subagent::rejects_spawn_escalating_capability_rule` |
| The authorizer rejects a sub-agent spawn that grants a scope outside the parent scope | `subagent::rejects_spawn_granting_scope_outside_parent_scope` |
| The authorizer rejects a sub-agent spawn that escalates tool-level scope beyond the parent tool scope | `subagent::rejects_spawn_escalating_tool_level_scope` |
| The authorizer rejects transitive grandchild escalation beyond the child sub-agent authority | `subagent::rejects_transitive_grandchild_escalation` |
| Outside elevated authority on a sub-agent locks the parent session to Private | `subagent::outside_elevation_on_sub_agent_locks_parent_session_private` |
| Spawning a sub-agent with an empty tool list produces an answer-only sub-agent | `subagent::empty_tool_list_produces_answer_only_sub_agent` |
| An answer-only sub-agent attempting a tool call is rejected | `subagent::answer_only_sub_agent_attempting_tool_call_is_rejected` |

## Tests and evidence

| Check or risk | Host and command | Expected result | Evidence |
| --- | --- | --- | --- |
| Story 17 acceptance suite | Mac & Linux: `cargo test -p foundation_ai --test durable_agentic_v2 --features testing` | Exit 0 with all 60 scenarios passing | Recorded in `progress.md` |
| Existing v1 agentic regression | Mac & Linux: `cargo test -p foundation_ai --test agentic_tests --features testing` | Exit 0 with zero behavioral changes | Recorded in `progress.md` |
| AgentRPC v2 facade and v1 regression | Mac & Linux: `cargo test -p foundation_ai_agentrpc --test agentrpc_v2_tests --test service_tests --features multi` | Exit 0 on v2 facade and untouched v1 tests | Recorded in `progress.md` |
| Wasm compilation check | Mac & Linux: `cargo check -p foundation_ai --no-default-features --target wasm32-unknown-unknown` | Exit 0 on `wasm32-unknown-unknown` | Recorded in `progress.md` |
| Strict lint | Mac & Linux: `cargo clippy -p foundation_ai -p foundation_ai_agentrpc --all-targets -- -D warnings` | Exit 0 with zero warnings | Recorded in `progress.md` |

## Risks and rollback

- **Risk: `#[valtron::durable_task]` macro rejects dotted names**: mitigate by using underscore-delimited macro task names (`agentic_v2_vfs_read`) while mapping canonical dotted `ToolActionDescriptor::action_name` (`vfs.read`) at registration and dispatch.
- **Risk: Wasm build pulls native-only VFS search or shell tools**: mitigate by gating `BashExecAction` and native `CascadingVfsSearcher` paths with `#[cfg(not(target_family = "wasm"))]` while keeping `agentic_v2` core and `InCodeVfsSearcher` Wasm-safe.
- **Risk: Stale KV revisions during concurrent metadata writes or `close_outside`**: mitigate with optimistic revision checks and deterministic conflict retries for non-mutually-exclusive metadata, while `start_turn` avoids any mutable active-turn lock by running each turn as an independent promise in `ancestry_group_id`.
- **Rollback**: because `agentic_v2` and `foundation_ai_agentrpc::v2` are strictly additive with zero new SQL tables and zero edits to v1 modules, reverting the commits cleanly restores the prior state with zero data migration rollback.

## Owner approval

- Status: Pending owner review of the Story 17 plan set.
- Revision: Initial technical planning on branch `feat/story-17-agentic-v2`.
