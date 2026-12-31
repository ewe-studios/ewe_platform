# Data models for durable agentic system

Feature: [01-durable-agentic-v2.md](../../features/01-durable-agentic-v2.md).

## Glossary

| Term | Definition |
| --- | --- |
| American Standard Code for Information Interchange (ASCII) | The standard 7-bit character set used for scope grammar validation. |
| Content-Addressable Storage (CAS) | Storage that addresses immutable documents by cryptographic digest (`CasDocumentRef`). |
| Coordinated Universal Time (UTC) | The reference time standard used for Unix millisecond timestamps. |
| JavaScript Object Notation (JSON) | A text data format used for durable payloads, tool arguments, and stream events. |
| Key-Value (KV) | Storage that maps string keys to serialized byte values (`foundation_db::traits::KeyValueStore`). |
| Remote Procedure Call (RPC) | A network service interface exposing turn streaming, approval decisions, abort, and resurrection. |
| Virtual File System (VFS) | The pluggable filesystem abstraction provided by `foundation_nativeapis::vfs`. |

## Model inventory

| Model | Purpose | Owner and source of truth | Related law or scenario |
| --- | --- | --- | --- |
| `SessionVisibility` and `AgenticSessionRecord` | Tracks multi-conversation hub membership and atomic `Private` lock state | `foundation_ai::agentic_v2::session` (`KeyValueStore`) | `L2`, `L18`, `I11` |
| `ToolActionDescriptor` and `ToolDescriptor` | Defines complete typed tool identity, schema, description, and capability rule | `foundation_ai::agentic_v2::tools` | `L8`, `L19`, `L20`, `I6`, `I12` |
| `ConversationSpec` and `ConversationState` | Separates persisted durable conversation fields from host-supplied runtime context | `foundation_ai::agentic_v2::conversation` (`KeyValueStore` + `PromiseDocument`) | `L2`, `L3`, `L4`, `I2`, `I3` |
| `TurnCheckpoint` and `TurnAncestrySnapshot` | Stores consolidated memories, rolling window, stream offset, and divergence state | `foundation_ai::agentic_v2::checkpoint` (`PromiseStore` ancestry group) | `L5`, `L13`, `I4`, `I8` |
| `TurnStreamEvent` and `TurnSettlement` | Represents `turn_id`-tagged and `(turn_id, tool_call_id)`-tagged live durable stream entries and terminal turn outcomes | `foundation_ai::agentic_v2::state` (`DurableStreams`) | `L4`, `L6`, `L7`, `L14`, `L15`, `I3`, `I5`, `I9` |
| `ApprovalBinding` and `BoundApprovalRequest` | Binds `Human`-only single-use approvals to exact conversation and BLAKE3 input hash | `foundation_ai::agentic_v2::approval` (`PromiseStore` + `"approval-requests"` stream) | `L16`, `L17`, `I10` |
| `SubAgentSpawnSpec` | Captures exact parent-granted descriptors, scope, and detachment mode for sub-agents | `foundation_ai::agentic_v2::subagent` | `L15`, `L19`, `L20`, `I9`, `I12` |

## Model definition for `SessionVisibility` and `AgenticSessionRecord`

Identity: unique `session_id: String` stored in `KeyValueStore` under key `agentic_v2:session:{session_id}`.
Uniqueness: one record per `session_id` with optimistic version checking (`revision: u64`) for atomic visibility transitions.
Lifetime: created when an application opens a session and persisted across host restarts and crashes.
Operations: `create_session`, `load_session`, `register_conversation`, `lock_private_for_outside_elevation` (`closeOutside`), and `release_outside_elevation`.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| `session_id` | Unique session identifier | Non-empty `String` | Yes | Generated via injected RNG/ID | Reject empty string |
| `main_conversation_id` | Primary conversation identifier in this session | `String` | Yes | Set on first main conversation | Must reference a known conversation |
| `conversation_ids` | All main, forked, and sub-agent conversations in this session | `Vec<String>` | Yes | Empty `Vec` | Deduplicated by identifier |
| `participants` | Baseline shared participant subjects | `BTreeSet<String>` | Yes | Caller subject | Reject empty subject strings |
| `visibility` | Current access mode and lock state | `SessionVisibility` (`Shared` or `Private { owner, elevation_id, expires_at_ms }`) | Yes | `SessionVisibility::Shared` | Atomic compare-and-swap on `revision` |
| `revision` | Monotonic concurrency version counter | `u64` | Yes | `0` | Reject stale revision with conflict error |
| `created_at_ms` | Creation timestamp in UTC Unix milliseconds | `u64` | Yes | Injected clock | Always set on creation |
| `updated_at_ms` | Last update timestamp in UTC Unix milliseconds | `u64` | Yes | Injected clock | Updated on every mutation |

Permission rules:
- Outside elevated authority triggers `lock_private_for_outside_elevation` before the elevation activates.
- That call atomically sets `visibility = SessionVisibility::Private { owner: caller.subject, elevation_id, expires_at_ms }` and increments `revision`.
- While `visibility` is `Private`, any non-owner turn submission, stream attach, or stream resume fails with `AgenticV2Error::SessionPrivateDenied`.
- When the elevation expires (`now_ms >= expires_at_ms`) or explicitly drops, `visibility` returns to `SessionVisibility::Shared`.

Valid example: shared session `sess-1` with participants `["alice", "bob"]` locks to `Private { owner: "alice", elevation_id: "elev-1", expires_at_ms: Some(1_800_000) }` before Alice's elevated action runs.
Rejected example: participant `"bob"` calls `attach_stream` while `visibility` is `Private { owner: "alice", .. }` -> returns `AgenticV2Error::SessionPrivateDenied` and leaves session state unchanged.

## Model definition for `ToolActionDescriptor` and `ToolDescriptor`

Identity: `ToolActionDescriptor` extends `foundation_core::durable::promises::shared::routing::ActionDescriptor`.
`ToolDescriptor` is the immutable, serializable snapshot persisted in `ConversationSpec` and `ConversationState`.
Uniqueness: within one conversation, `action_name` is unique across `granted_tools`.
Lifetime: validated at registration or sub-agent spawn and persisted unchanged on the conversation record.
Operations: `ToolDescriptor::from_action(&dyn ToolActionDescriptor)`, `validate(&self, max_scope_bytes)`.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| `action_name` | Durable action name used for routing and dispatch | Non-empty `String` | Yes | None | Reject empty or whitespace-only string |
| `version` | Immutable durable action version string | Non-empty `String` | Yes | None | Reject empty or whitespace-only string |
| `scope` | Optional tool-level scope restriction | `Option<String>` | No | `None` | Must pass `normalize_and_validate_action_scope` when present |
| `description` | Model-facing tool description | Non-empty `String` | Yes | None | Reject empty or whitespace-only string |
| `schema` | Typed JSON Schema input parameters | `foundation_ai::types::Args` | Yes | None | Must be present |
| `capability` | Authorization capability rule (`action_kind`, `audience`, pattern, scope) | `foundation_auth::authorization::CapabilityRule` | Yes | None | Reject missing rule or invalid `scope_prefix` |

Permission rules:
- Incomplete descriptors fail registration with `AgenticV2Error::InvalidToolDescriptor`.
- Conversations and sub-agents never strip `granted_tools` at runtime; they receive exact validated `ToolDescriptor` snapshots at creation.

Valid example: `ToolDescriptor { action_name: "vfs.read", version: "1.0.0", scope: Some("workspace.alpha"), description: "Read a file in scope", schema: Args::..., capability: CapabilityRule { ... } }`.
Rejected example: `ToolDescriptor` with empty `description` or missing `capability` -> returns `AgenticV2Error::InvalidToolDescriptor` and leaves conversation state unchanged.

## Model definition for `ConversationSpec` and `ConversationState`

Identity: unique `conversation_id: String` stored in `KeyValueStore` under key `agentic_v2:conversation:{conversation_id}`.
Uniqueness: one `ConversationState` per `conversation_id` and one independent durable stream `stream_name` per conversation; each turn runs as its own unique promise in `ancestry_group_id = conversation_id` with no mutable `active_turn_id` lock that can wedge on crash.
Lifetime: persisted across host restarts, host migrations, and mid-turn crashes; hydrated into a runtime `ConversationHandle` on any host.
Operations: `create_conversation`, `fork_conversation`, `load_conversation`.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| `conversation_id` | Unique durable conversation identifier | Non-empty `String` | Yes | Generated via injected RNG/ID | Reject empty or duplicate identifier |
| `session_id` | Owning agentic session identifier | Non-empty `String` | Yes | None | Must reference an existing session |
| `kind` | Conversation role in session | `ConversationKind` (`Main`, `ForkedBranch`, `SubAgent`) | Yes | `ConversationKind::Main` | Reject unknown kind |
| `parent_conversation_id` | Parent conversation for forks and sub-agents | `Option<String>` | No | `None` | Required when `kind` is `ForkedBranch` or `SubAgent` |
| `fork_offset` | Parent stream offset captured at fork time | `Option<u64>` | No | `None` | Set from parent `latest_resolved.stream_offset` on fork |
| `stream_name` | Independent durable message stream name | Non-empty `String` (`agentic_v2.conv.{conversation_id}`) | Yes | Derived from `conversation_id` | Must be unique per conversation |
| `model` | Primary model identifier | `foundation_ai::types::ModelId` | Yes | None | Must be non-empty |
| `memory_model` | Optional model identifier for inline memory distillation | `Option<foundation_ai::types::ModelId>` | No | `None` (falls back to `model`) | Non-empty when present |
| `system_prompt_doc` | System prompt stored inline or by CAS reference | `foundation_core::durable::promises::shared::types::PromiseDocument` | Yes | `PromiseDocument::None` | Validated by `PromiseDocument` rules |
| `granted_tools` | Exact validated tool descriptors granted to this conversation | `Vec<ToolDescriptor>` | Yes | Empty `Vec` (answer-only) | Every entry must pass `ToolDescriptor::validate` |
| `vfs_scope` | Optional validated scope for VFS and tool access | `Option<String>` | No | `None` | Must pass `normalize_and_validate_action_scope` when present |
| `session_visibility` | Mirrored snapshot of session visibility mode | `SessionVisibility` | Yes | `SessionVisibility::Shared` | Live checks always read authoritative session record |
| `deadlines` | Configured default deadlines for turn, tool, compaction, and approval | `TurnDeadlinesConfig` | Yes | Configured positive defaults | Every deadline duration must be `> 0` |
| `rolling_window_limit` | Maximum recent messages kept in each checkpoint | `usize`, `>= 1` | Yes | `10` | Reject `0` |

Distinction between missing and explicit null:
- `parent_conversation_id: None` denotes a root `Main` conversation.
- `vfs_scope: None` denotes no VFS scope grant; any VFS tool call rejects access with `ScopeDenied`.
- `granted_tools: vec![]` denotes an answer-only conversation or sub-agent; any tool call fails with `Unauthorized`.

Valid example: `ConversationState` with `kind: ForkedBranch`, `parent_conversation_id: Some("conv-main")`, `fork_offset: Some(12)`, `stream_name: "agentic_v2.conv.conv-branch-1"`.
Rejected example: creating a `ConversationState` with `rolling_window_limit: 0` -> returns `AgenticV2Error::InvalidConfiguration` and persists nothing.

## Model definition for `TurnCheckpoint` and `TurnAncestrySnapshot`

Identity: stored as the resolved `PromisePayload` of each `RunConversationTurn` promise in `PromiseStore` with `ancestry_group_id = conversation_id`.
Uniqueness: each turn creates one durable promise in the conversation ancestry group; `latest_resolved` advances only on `PromiseStatus::Resolved`.
Lifetime: immutable once written on turn settlement; read on the next turn start or on cross-host resurrection.
Operations: `load_ancestry_snapshot(conversation_id)`, `extract_checkpoint(promise)`.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| `turn_number` | Monotonic turn sequence number | `u64`, `>= 1` | Yes | `0` on cold start | Increments by 1 per turn |
| `working_memory` | Working tier consolidated memories | `Vec<SessionMemory>` | Yes | Empty `Vec` | Bounded by `MemoryCompactionConfig` |
| `observation_memory` | Observation tier consolidated memories | `Vec<SessionMemory>` | Yes | Empty `Vec` | Bounded by `MemoryCompactionConfig` |
| `reflection_memory` | Reflection tier consolidated memories | `Vec<SessionMemory>` | Yes | Empty `Vec` | Bounded by `MemoryCompactionConfig` |
| `rolling_messages` | Latest `N` messages retained for context assembly | `Vec<Messages>` | Yes | Empty `Vec` | Length `<= rolling_window_limit` |
| `stream_offset` | Exact durable stream offset after this turn's terminal event | `u64` | Yes | `0` on cold start | Monotonically non-decreasing |
| `token_snapshot` | Cumulative token accounting snapshot | `foundation_ai::agentic::TokenSnapshot` | Yes | Zeroed `TokenSnapshot` | Always present |
| `active_tools` | Tool descriptors active at settlement | `Vec<ToolDescriptor>` | Yes | From `ConversationState` | Always validated |

`TurnAncestrySnapshot` fields:
- `latest_promise_id: Option<PromiseId>` and `latest_status: Option<PromiseStatus>`: newest turn promise in the ancestry group.
- `latest_resolved_promise_id: Option<PromiseId>` and `latest_resolved: Option<TurnCheckpoint>`: newest settled `Resolved` checkpoint.
- `latest_diverged: bool`: `true` when `latest_promise_id != latest_resolved_promise_id` (indicating the newest turn failed, aborted, timed out, or is still pending).

Valid example: turn 1 resolves at offset 8 (`latest_diverged = false`); turn 2 fails at offset 14 -> `latest_resolved` stays turn 1 at offset 8 and `latest_diverged = true`.
Rejected example: failed turn 2 attempting to overwrite `latest_resolved` -> impossible because `PromiseStore::get_ancestry_latest` selects only `PromiseStatus::Resolved` for `latest_resolved`.

## Model definition for `TurnStreamEvent` and `TurnSettlement`

Identity: ordered JSON event records appended atomically to the conversation's `DurableStream` (`stream_name`), addressed by monotonic `offset: u64`.
Uniqueness: each appended event receives a strictly increasing stream offset from `DurableStreams` and carries its owning `turn_id`; every tool-call event also carries `tool_call_id` and optional `stage_index`.
Lifetime: append-only for the life of the conversation; each `TurnStream` filters by its own `turn_id`, and callers can group parallel tool-call events by `(turn_id, tool_call_id)`.
Operations: `append_event`, `open_turn_stream(turn_id, offset)`.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| `turn_id` | Owning turn promise identifier | `PromiseId` | Yes | None | Always set; `TurnStream` filters by `turn_id` |
| `tool_call_id` | Tool call identifier for tool-call events in parallel or sequential stages | `Option<String>` | Conditional | `None` | Required (`Some(non_empty)`) on every tool-call event |
| `stage_index` | Optional zero-based tool stage index within the turn | `Option<u32>` | No | `None` | Set on stage tool-call events |
| `offset` | Monotonic durable stream offset | `u64` | Yes | Assigned by `DurableStreams` | Out-of-range reader offset returns `InvalidStreamOffset` |
| `timestamp_ms` | Event timestamp in UTC Unix milliseconds | `u64` | Yes | Injected clock | Always set |
| `kind` | Event payload variant | `TurnEventKind` (`TextDelta`, `ToolCallStarted`, `ToolCallProgress`, `ToolCallCompleted`, `ApprovalRequested`, `ApprovalDecided`, `MemoryCompacted`, `Settled(TurnSettlement)`) | Yes | None | Every turn appends exactly one terminal `Settled` event |

`TurnSettlement` variants:
- `Resolved { checkpoint_offset: u64, token_snapshot: TokenSnapshot }`
- `Failed { reason: String }`
- `Aborted { reason: String }`
- `RejectedTimeout { reason: String }`

Valid example: client attaches at offset 8, reads `TextDelta`, `ToolCallStarted`, `ToolCallCompleted`, and stops cleanly after `Settled(Resolved { .. })`.
Rejected example: client attaches at offset 99 when stream ends at offset 12 -> returns `AgenticV2Error::InvalidStreamOffset`.

## Model definition for `ApprovalBinding` and `BoundApprovalRequest`

Identity: reuses `foundation_core` `ApprovalRequest` (`approval_id: String`) extended with a strict `ApprovalBinding` stored in the request payload and published to `"approval-requests"`.
Uniqueness: one `approval_id` per parked tool invocation; transitions atomically from `Approved` to `Consumed` once.
Lifetime: created on `AuthDecision::RequireApproval`, decided by a non-requester `Human`, consumed once on resume, or cancelled on turn abort / deadline expiry.
Operations: `create_bound_approval`, `decide_bound_approval`, `verify_and_consume_approval`, `cancel_approval_wait`.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| `conversation_id` | Conversation where the guarded tool ran | Non-empty `String` | Yes | None | Must match exactly on resume |
| `caller_principal` | Triggering caller principal (`Human`, `Agent`, `Worker`) | `AuthPrincipal` | Yes | None | Cannot equal `Human` approver subject (no self-approval) |
| `agent_principal` | Acting agent principal | `AuthPrincipal` | Yes | None | Must match exactly on resume |
| `action_name` | Guarded durable action name | Non-empty `String` | Yes | None | Must match exactly on resume |
| `target_scope` | Validated target scope | `String` | Yes | None | Must pass `normalize_and_validate_action_scope` |
| `input_hash` | Canonical BLAKE3 hex digest of serialized tool input arguments | 64-char lowercase hex `String` | Yes | Computed via `foundation_compact::crypto::Blake3Hasher` | Mismatch returns `ApprovalBindingMismatch` |
| `wait_promise_id` | Triggerable promise identifier parking the turn | `PromiseId` | Yes | None | Cancelled on turn abort so future approval fails |

Valid example: Human approver `"carol"` approves `appr-5` for Human requester `"alice"`; resume verifies all six binding fields, runs live auth with `approval_id = Some("appr-5")`, transitions `Approved -> Consumed` atomically, and executes once.
Rejected example: turn resumes with `appr-7` and modified tool arguments -> `input_hash` mismatch returns `AgenticV2Error::ApprovalBindingMismatch` and tool does not run.

## Model definition for `SubAgentSpawnSpec`

Identity: input payload to the `SpawnSubAgent` durable action.
Lifetime: validated against parent authority before creating the child `ConversationState`.
Operations: `validate_non_escalation(parent, spec)`.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| `child_conversation_id` | Optional explicit child identifier | `Option<String>` | No | Generated via injected RNG/ID | Reject duplicate identifier |
| `model` | Model for the child conversation | `ModelId` | Yes | Parent model | Must be non-empty |
| `system_prompt_doc` | Child system prompt document | `PromiseDocument` | Yes | `PromiseDocument::None` | Validated by `PromiseDocument` rules |
| `granted_tools` | Exact typed tool descriptors for the child | `Vec<ToolDescriptor>` | Yes | Empty `Vec` (answer-only) | Every tool must match parent identity, version, capability rule, and equal-or-narrower tool scope |
| `vfs_scope` | Optional child conversation scope | `Option<String>` | No | `None` | Must be equal or narrower than parent `vfs_scope` |
| `detached` | Whether child survives parent turn abort | `bool` | Yes | `false` | Detached children continue on parent abort |

Valid example: parent holds `vfs.read` (`v1`, `Read`, scope `"workspace"`) and `vfs.write`; child requests only `vfs.read` (`v1`, `Read`, scope `"workspace.alpha"`) -> passes non-escalation with zero runtime stripping.
Rejected example: child requests `vfs.read` (`v2`) or `Write` action kind or scope `"workspace.beta"` -> returns `AgenticV2Error::UnauthorizedEscalation` and creates no child conversation.

## Relationships and model diagram

```mermaid
erDiagram
    AgenticSessionRecord ||--o{ ConversationState : "tracks"
    ConversationState ||--o| ConversationState : "parent of fork or sub-agent"
    ConversationState ||--|| DurableStream : "appends TurnStreamEvent to"
    ConversationState ||--o{ TurnCheckpoint : "ancestry_group_id"
    ConversationState ||--o{ ToolDescriptor : "grants exact"
    TurnCheckpoint ||--o| BoundApprovalRequest : "may park on"
```
*Caption: Relationships between sessions, durable conversations, message streams, turn checkpoints, typed tool descriptors, and bound approvals.*

- One `AgenticSessionRecord` tracks zero or more `ConversationState` records (`Main`, `ForkedBranch`, and `SubAgent`).
- Each `ConversationState` owns exactly one `DurableStream` and one `PromiseStore` ancestry group keyed by `conversation_id`.
- A `ForkedBranch` copies its parent's `latest_resolved` `TurnCheckpoint` as its baseline without modifying the parent stream or parent ancestry group.
- Outside elevated authority on either a main conversation or a sub-agent locks the owning `AgenticSessionRecord` to `Private`.

## State transitions

### Parallel `turn_id`-tagged turn lifecycle

```mermaid
stateDiagram-v2
    [*] --> Running : start_turn creates unique promise in ancestry_group_id
    Running --> ParkedOnApproval : RequireApproval parks on triggerable wait
    ParkedOnApproval --> Running : Human approves and live auth allows
    Running --> Settled : Append TurnStreamEvent Settled (Resolved, Failed, Aborted, RejectedTimeout)
    ParkedOnApproval --> Settled : Denied, Aborted, or RejectedTimeout
```
*Caption: Per-turn lifecycle for concurrent `turn_id`-tagged turns in one conversation without a mutable active-turn KV lock.*

- Multiple turns on the same `conversation_id` may execute concurrently across devices; `DurableStream` serializes concurrent appends atomically and each `TurnStream` filters by `turn_id`.
- On `Settled(Resolved)`, `latest_resolved` advances to the new `TurnCheckpoint`; on `Failed`, `Aborted`, or `RejectedTimeout`, `latest_resolved` stays unchanged and `latest_diverged` becomes `true`.
- Later turns assemble model context by grouping messages by `turn_id` in settlement order so model alternation remains valid.

### Session visibility lock (`closeOutside`)

```mermaid
stateDiagram-v2
    [*] --> Shared
    Shared --> Private : Outside elevated authority commits lock atomically
    Private --> Shared : Outside elevation expires or drops
```
*Caption: Atomic session visibility lock transitions triggered before outside elevated authority activates.*

- Transitioning `Shared -> Private` commits the sole owner before elevated execution begins.
- Non-owner callers attempting turn submit, stream attach, or stream resume while `Private` fail immediately with `AgenticV2Error::SessionPrivateDenied`.

### Bound approval lifecycle

```mermaid
stateDiagram-v2
    [*] --> Pending : RequireApproval parks wait and publishes bound request
    Pending --> Approved : Non-requester Human approves
    Pending --> Denied : Non-requester Human denies
    Pending --> Cancelled : Parent turn aborts (invalidates future approval)
    Pending --> Expired : Approval deadline expires (rejected_timeout)
    Approved --> Consumed : Resume passes live auth + input_hash check once
    Approved --> Cancelled : Parent turn aborts before resume
    Approved --> Expired : Approval deadline expires before resume
```
*Caption: Bound approval lifecycle enforcing Human-only non-self-approval, abort invalidation, deadline expiry, and atomic single-use consumption.*

## Compatibility requirements

- `foundation_ai::agentic` and `foundation_ai_agentrpc` v1 types, modules, and demos stay untouched and keep identical behavior.
- `agentic_v2` reuses `foundation_core` `PromiseStore`, `DurableStreams`, `PromiseDocument` (`CasDocumentRef`), and `foundation_db::traits::KeyValueStore` with zero schema changes to existing SQL tables.
- All `agentic_v2` persisted structs carry serde version-safe defaults so future additive fields remain backward compatible.

## Owner approval

- Status: Pending owner review of the Story 17 plan set.
- Revision: Initial data model planning on branch `feat/story-17-agentic-v2`.
