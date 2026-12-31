# Durable agentic system

## Product goals

- `../../GOAL.md`

## Context

The platform adds a new durable agentic system (`agentic_v2`) alongside the existing agentic session system.
The existing agentic session system and existing demos stay completely untouched.
No existing demo or session flow changes behavior when the new durable agentic system runs.

An agentic session acts as a multi-conversation hub.
One agentic session manages one or more durable conversations.
A session can hold a main conversation, forked branches, and sub-agent conversations.
Each conversation relies on a durable conversation record and a durable message stream.

Each conversation separates persisted durable fields from host-supplied runtime context.
Persisted fields hold the conversation identifier, session identity, conversation kind, parent conversation identifier, fork offset, active tool descriptors, assigned scope, durable message stream reference, and turn ancestry snapshots.
Host-supplied runtime context provides the live caller principal, live authorizer, model adapter, and host clock bindings.
Any host resurrects a conversation from its conversation identifier alone by loading persisted fields and attaching local runtime context.
If a host crashes mid-turn, another host resurrects the conversation, inspects its ancestry snapshot, and recovers the turn from durable state without local memory from the crashed host.

A conversation supports multiple concurrent turns across devices without a mutable active-turn lock that can wedge on crash.
Each turn runs as its own unique promise in the conversation ancestry group.
Every stream event appended to the conversation's durable message stream carries its turn identifier (`turn_id`).
The durable message stream serializes concurrent appends atomically, and each turn stream filters events by its own turn identifier.
Every tool-call stream event carries both its turn identifier (`turn_id`) and its tool call identifier (`tool_call_id`), plus an optional stage index (`stage_index`), so parallel tool calls in the same turn never collide or interleave.
Context assembly for later turns groups messages by turn identifier in settlement order so model turn alternation stays valid.

Turn 1 performs a cold start with empty consolidated memories, an empty rolling window, and stream offset 0.
Forking a branch conversation copies the parent conversation's `latest_resolved` checkpoint as its starting baseline and opens an independent durable message stream.
Parent and forked branch conversations diverge cleanly without modifying each other's stream or checkpoints.

Each conversation turn records its outcome in the conversation ancestry group.
Only `resolved` turns advance the `latest_resolved` turn checkpoint.
Failed, aborted, and timed-out turns never overwrite `latest_resolved`.
The turn ancestry snapshot explicitly indicates whether `latest` differs from `latest_resolved`, showing when the newest turn failed, aborted, or timed out.
A `latest_resolved` checkpoint holds consolidated memories across three tiers (working, observation, and reflection), a configurable rolling window of recent messages (for example, 10 messages), the exact stream offset (`latest_resolved.stream_offset`), token totals, and active tools.
The next turn starts from `latest_resolved` and reads only stream events after `latest_resolved.stream_offset`, never scanning full message history.

Live turn output streams from the conversation durable message stream filtered by turn identifier (`turn_id`).
Tool-call events in the stream also carry `tool_call_id` and an optional `stage_index` so callers can filter or group parallel tool calls by `(turn_id, tool_call_id)`.
Streaming starts at the requested valid offset and ends when that turn appends its terminal settlement event (`resolved`, `failed`, `aborted`, or `rejected_timeout`).
Clients on any host can attach to the stream, detach at any time, and resume from their last seen offset.
Every stream attach and stream resume checks live authorization first and rejects unauthorized or invalid-offset requests.

Every tool in the durable agentic system runs as a durable action.
This rule covers file read, file write, file edit, shell, context search, file search, memory access, tool discovery, sub-agent spawn, and custom tools.
No non-durable tool execution path exists.
Every tool carries a complete typed tool descriptor.
The typed tool descriptor defines the action name, version, optional scope, model description, input schema, and capability rule.
The capability rule specifies the action kind and allowed audience.
The system rejects any incomplete tool descriptor.

Every external interaction by a conversation passes through one central capability handle.
These interactions include tool calls, scoped virtual file system access, documents, memory, models, and sub-agents.
The capability handle carries the caller principal, agent principal, session identity, and authorizer.
Agents never hold raw filesystem, shell, or network handles directly.
Agents cannot escape their assigned scope.
Every action call runs live authorization right before execution.

One parent durable action orchestrates each conversation turn in sequential and parallel stages.
A sequential stage runs tools one by one in order and stops immediately when any tool fails, is denied, or times out.
A parallel stage schedules all tools first (fan-out) and waits for all scheduled siblings together (fan-in).
On a single sibling failure in a parallel stage, the stage still waits for remaining siblings unless the turn aborts.
When a parallel stage contains mixed `RequireApproval` decisions, approval-gated tools park cleanly while sibling results remain preserved before fan-in settles.

Memory distillation and compaction run inline as a child durable action before the parent turn settles.
Running compaction inline prevents any race with the next turn.
Compaction updates consolidated memories and trims the rolling window on the turn checkpoint.
If compaction fails or times out, the turn handles the failure explicitly without corrupting the durable message stream.

Turns, tool executions, memory compaction actions, and approval waits each enforce explicit deadlines.
Exceeding a deadline settles that operation with `rejected_timeout`.
A timed-out turn emits a terminal settlement event and does not advance `latest_resolved`.

When a caller aborts a turn, the system cancels attached in-flight local and remote child tool promises, cancels parked approval waits (invalidating any future approval for that wait), and cancels in-flight memory compaction.
The aborted turn appends a terminal abort settlement event and does not advance `latest_resolved`.
Detached background sub-agents continue running unless explicitly cancelled.

When the authorizer returns `RequireApproval` for an agent action, the turn parks on a triggerable approval wait at zero cost.
The system publishes a bound approval request to the `approval-requests` stream.
Approvals reuse the platform `Human`-only, non-self-approval, single-use `Approved` to `Consumed` lifecycle.
Each approval binds strictly to `(conversation_id, caller_principal, agent_principal, action_name, target_scope, input_hash)`.
Resuming with a valid `approval_id` runs live authorization with the approval attached.
An explicit policy `Deny` (such as revocation during the wait) still blocks execution, while the valid `approval_id` satisfies `RequireApproval` so the turn never loops.
Any replay of a `Consumed` `approval_id` or any change to bound arguments (`input_hash` mismatch) fails.

Elevated authority outside the session means any permission, credential, or scope granted to an agent beyond the baseline shared session scope or from an authority boundary outside the session's shared participant set.
When an agent receives outside elevated authority, the session locks to `Private` atomically before the elevation activates.
The caller who triggered the outside elevation becomes the sole owner of the `Private` session.
Locking immediately revokes turn-submit and stream-read access for all other participants until the outside elevation expires or drops.

When a parent conversation spawns a sub-agent conversation, the parent passes the exact typed tool descriptors and scope that the sub-agent receives.
The system performs zero runtime tool stripping on the sub-agent.
Non-escalation checks verify tool identity (`action_name`), tool version, capability rule, tool-level scope, conversation scope, and transitive grandchild spawning.
When a sub-agent receives outside elevated authority, the parent session locks to `Private` with the triggering caller as sole owner.
Passing an empty tool list produces an answer-only sub-agent that rejects any tool call attempt.

## Owner's outcome

As an application developer, I want a new durable agentic system added alongside the existing system without touching existing sessions or demos.
I want multi-conversation sessions that resurrect cleanly across hosts and crashes, support parallel `turn_id`-tagged turns and `tool_call_id`-tagged parallel tool calls on the same conversation, resume turns from `latest_resolved` checkpoints without scanning full history, and stream authorized live output until terminal settlement.
I also want every tool and external interaction governed as a durable action through one capability handle with strict bound approvals, atomic `Private` session locking, explicit timeouts, clean abort semantics, and transitive sub-agent non-escalation.

## Start

The durable promise runtime, durable stream runtime, action routing, scope filtering, and authorization boundary (including `Human`-only single-use approvals) are ready.
The existing agentic session system and existing demos are present and untouched.

## Behaviours

- B1: The new durable agentic system (`agentic_v2`) runs alongside the existing agentic session system and demos, leaving them completely untouched.
- B2: One agentic session manages one or more durable conversations, including a main conversation, forked branches, and sub-agent conversations.
- B3: Each conversation separates persisted durable fields from host-supplied runtime context, and any host resurrects it from its conversation identifier alone, including after a mid-turn crash.
- B4: A conversation supports multiple concurrent turns across devices, tagging every stream event with `turn_id` and every tool-call event with both `turn_id` and `tool_call_id` (plus optional `stage_index`), filtering each turn stream by its `turn_id`, and grouping messages by `turn_id` in settlement order for valid model alternation.
- B5: Turn 1 starts cold with empty memories and stream offset 0; a forked branch starts from the parent conversation's `latest_resolved` checkpoint with its own independent durable message stream.
- B6: Only `resolved` turns advance `latest_resolved`; the turn ancestry snapshot indicates whether `latest` differs from `latest_resolved`, and the next turn starts from `latest_resolved` and reads only stream events after `latest_resolved.stream_offset`.
- B7: Every settled `latest_resolved` checkpoint stores working, observation, and reflection memories, a configurable rolling window of recent messages, `latest_resolved.stream_offset`, token totals, and active tools.
- B8: Live turn output streams from the durable message stream from a valid offset until a terminal settlement event (`resolved`, `failed`, `aborted`, or `rejected_timeout`), with live authorization on every attach and resume.
- B9: Every built-in and custom tool runs exclusively as a durable action with a complete typed tool descriptor (action name, version, optional scope, model description, input schema, and capability rule); incomplete descriptors are rejected.
- B10: Every external interaction passes through one central capability handle carrying caller principal, agent principal, session identity, and authorizer, with zero raw handles and live pre-execution authorization on every call.
- B11: Sequential tool stages run tools one by one and stop immediately on failure, denial, or timeout; parallel tool stages fan out all tools before fan-in, wait for siblings unless aborted, and handle mixed `RequireApproval` cleanly.
- B12: Memory compaction runs inline as a child durable action before turn settlement so it never races the next turn, and handles failure or timeout without corrupting the message stream.
- B13: Turns, tools, memory compaction actions, and approval waits enforce explicit deadlines and settle with `rejected_timeout` on expiry.
- B14: Aborting a turn cancels attached in-flight local and remote child tool promises, cancels parked approval waits (invalidating future approval), and cancels in-flight compaction, while detached background sub-agents keep running unless explicitly cancelled.
- B15: `RequireApproval` parks the turn at zero cost and publishes a request bound to `(conversation_id, caller_principal, agent_principal, action_name, target_scope, input_hash)` on `approval-requests`.
- B16: Approvals enforce `Human`-only non-self-approval and atomic `Approved` to `Consumed` single-use consumption; resuming runs live authorization with the approval attached so explicit `Deny` still blocks while valid `approval_id` satisfies `RequireApproval` without looping.
- B17: Outside elevated authority commits a `Private` session lock atomically before activation, naming the triggering caller as sole owner and immediately revoking turn-submit and stream-read access for other participants until elevation expires or drops.
- B18: Sub-agent spawning passes exact typed tool descriptors and scope without runtime stripping, enforces non-escalation across tool identity, version, capability rule, tool-level scope, conversation scope, and transitive grandchild spawning, locks the parent session `Private` on sub-agent outside elevation, and produces an answer-only sub-agent for an empty tool list.

## Examples

The examples extracted from the owner during the conversation, written in plain domain terms.

### Example: Add the durable agentic system without changing existing sessions or demos

I enable the new durable agentic system alongside the existing agentic session system.
Existing demos and existing session workflows continue to run with zero behavior changes.
New durable conversations run in the new system without disturbing existing sessions.

#### Narratives

1. I keep the existing agentic session system and demos in place.
2. I add the new durable agentic system (`agentic_v2`) alongside them.
3. I run existing demos and confirm they remain untouched.
4. I start a durable conversation in the new system.

#### Activities

- Keep existing system untouched: existing sessions and demos stay unchanged.
- Start durable conversation: caller creates a durable conversation in the new system.

### Example: Resurrect a multi-conversation session, recover from failed turns, and stream authorized output

I create an agentic session on host A with a main conversation.
Turn 1 runs as a cold start from offset 0 and settles the first `latest_resolved` checkpoint.
I fork a branch conversation from the main conversation's `latest_resolved` checkpoint with its own durable message stream.
On turn 2 of the main conversation, a tool fails and turn 2 settles as `failed` with a terminal settlement event.
The ancestry snapshot keeps turn 1 as `latest_resolved` and marks `latest` as different from `latest_resolved`.
Host A crashes.
Host B resurrects the main conversation from its conversation identifier alone and attaches local runtime context.
Host B starts turn 3 from `latest_resolved`, reading only stream events after `latest_resolved.stream_offset`.
While turn 3 runs on host B, a caller on host D starts a parallel turn 4 on the same conversation.
Both turns append `turn_id`-tagged events atomically to the durable message stream, and each turn stream receives only its own turn's events.
An authorized client on host C attaches to turn 3's stream, detaches mid-turn, and resumes from its last seen offset until turn 3's terminal settlement event arrives.

#### Narratives

1. Turn 1 settles the first `latest_resolved` checkpoint on host A.
2. A forked branch starts from `latest_resolved` with its own stream.
3. Turn 2 fails without advancing `latest_resolved` and marks `latest` different from `latest_resolved`.
4. Host B resurrects the conversation after host A crashes and starts turn 3 from `latest_resolved.stream_offset`.
5. Host D starts a parallel turn 4 on the same conversation; each turn stream filters events by its own `turn_id`.
6. An authorized client on host C attaches, detaches, and resumes turn 3 until its terminal settlement event arrives.

#### Activities

- Fork branch conversation: branch inherits parent `latest_resolved` baseline and opens an independent stream.
- Track checkpoint divergence: ancestry snapshot keeps `latest_resolved` immutable on failed turns and flags `latest` divergence.
- Run parallel `turn_id`-tagged turns: conversation appends concurrent turn events atomically and filters each stream by `turn_id`.
- Resurrect conversation: another host loads persisted fields and attaches host-supplied runtime context.
- Stream authorized output: client passes live authorization on attach and resume until terminal settlement.

### Example: Route every tool and external interaction through one capability handle

An agent runs a turn that reads a file, searches context, and calls a custom tool.
Each tool declares a complete typed tool descriptor with action name, version, optional scope, model description, input schema, and capability rule.
Every tool call runs as a durable action through the conversation central capability handle.
The capability handle carries the caller principal, agent principal, session identity, and authorizer.
The agent attempts to access a path outside its assigned scope.
The capability handle rejects the out-of-scope access because the agent holds no raw filesystem, shell, or network handles.
Right before each tool runs, the system runs live authorization.

#### Narratives

1. The conversation registers built-in and custom tools with complete typed tool descriptors.
2. The agent invokes file read, context search, and a custom tool as durable actions.
3. Every call passes through the single capability handle carrying caller principal, agent principal, session identity, and authorizer.
4. The system runs live authorization right before each tool executes.
5. An out-of-scope access attempt fails because no raw handles exist outside the capability handle.

#### Activities

- Validate tool descriptor: system rejects incomplete descriptors lacking required fields.
- Invoke durable tool: conversation routes every tool and external interaction through the single capability handle.
- Enforce live authorization: system runs live authorization right before execution.

### Example: Orchestrate stages, run inline compaction, enforce deadlines, and cancel cleanly on abort

One parent durable action runs a conversation turn.
In a sequential stage, tool A fails, so the stage stops immediately and never starts tool B.
In a parallel stage on the next turn, the turn fans out tool C and tool D together and waits for both results together.
When memory crosses its configured threshold, the turn runs memory compaction inline as a child durable action before settling.
Compaction updates consolidated memories and trims the rolling window on the settled checkpoint.
On a later turn with in-flight local and remote child tools, a parked approval wait, in-flight compaction, and a detached background sub-agent, the caller aborts the turn.
The system cancels the attached child tools, the parked approval wait, and the in-flight compaction, while the detached background sub-agent keeps running.

#### Narratives

1. A sequential stage stops immediately when tool A fails and skips tool B.
2. A parallel stage fans out tool C and tool D and waits for both results together.
3. Memory compaction runs inline as a child durable action before turn settlement.
4. Aborting a turn cancels attached child tools, parked approval waits, and in-flight compaction.
5. Detached background sub-agents continue running unless explicitly cancelled.

#### Activities

- Orchestrate stages: parent turn runs sequential stages with stop-on-failure and parallel fan-out/fan-in stages.
- Compact memory inline: child durable action distills memories before turn settlement without racing the next turn.
- Abort turn cleanly: abort cancels attached tools, approval waits, and compaction while sparing detached sub-agents.

### Example: Enforce bound approvals, atomic Private session locking, and transitive sub-agent non-escalation

An agent calls a guarded tool and the authorizer returns `RequireApproval`.
The turn parks at zero cost and publishes an approval request bound to `(conversation_id, caller_principal, agent_principal, action_name, target_scope, input_hash)` on `approval-requests`.
Another `Human` (not the requester) approves the request.
The turn resumes, runs live authorization with the `approval_id` attached, verifies no explicit `Deny` exists, consumes `Approved` to `Consumed` atomically, and runs the tool without looping.
Later, caller Alice triggers outside elevated authority for an agent in a shared session with Bob.
The session locks to `Private` atomically before elevation activates, naming Alice as sole owner and immediately blocking Bob from submitting turns or reading the stream.
Next, the parent conversation spawns a sub-agent with an explicit subset of typed tool descriptors and scope.
Attempts to escalate tool identity, version, capability rule, tool-level scope, or grandchild authority fail.
When the parent passes an empty tool list, the spawned answer-only sub-agent rejects any tool call attempt.

#### Narratives

1. `RequireApproval` parks the turn at zero cost and publishes a strictly bound approval request.
2. A `Human` approver (not the requester) approves the request; resume runs live auth without looping and consumes `approval_id` once.
3. Outside elevated authority locks the shared session to `Private` atomically with Alice as sole owner, blocking Bob immediately.
4. Parent spawns a sub-agent with exact descriptors and scope; tool, version, rule, scope, and grandchild escalations fail.
5. An empty tool list creates an answer-only sub-agent that rejects tool calls.

#### Activities

- Gate turn on bound approval: park at zero cost, require `Human` non-self approval, run live auth on resume, and consume once.
- Lock shared session atomically: commit `Private` lock and sole owner before elevation activates, revoking other participants immediately.
- Enforce sub-agent non-escalation: validate exact descriptors, version, capability rule, tool scope, and grandchild limits.

## Entities and aggregates

- **Agentic session**: Multi-conversation hub tracking a main conversation, forked branches, and sub-agent conversations, with sharing visibility and sole-owner `Private` lock state.
- **Durable conversation**: Persistent conversation separating persisted durable fields (identifier, session identity, kind, parent identifier, fork offset, active tool descriptors, assigned scope, stream reference, turn ancestry) from host-supplied runtime context (caller principal, authorizer, model adapter, host clock).
- **Turn ancestry snapshot**: Per-conversation record tracking `latest` turn outcome, `latest_resolved` checkpoint, and an explicit divergence indicator showing whether `latest` differs from `latest_resolved`.
- **Turn checkpoint**: Settled `resolved` turn snapshot holding working, observation, and reflection memories, a configurable rolling window of recent messages, `latest_resolved.stream_offset`, token totals, and active tools.
- **Durable message stream**: Append-only durable stream carrying `turn_id`-tagged live turn output, `(turn_id, tool_call_id)`-tagged tool-call events with optional `stage_index`, and a terminal settlement event (`resolved`, `failed`, `aborted`, or `rejected_timeout`) for every turn.
- **Typed tool descriptor**: Complete tool definition carrying action name, version, optional scope, model description, input schema, and capability rule (action kind and allowed audience).
- **Capability handle**: Single central boundary for every conversation external interaction carrying caller principal, agent principal, session identity, and authorizer.
- **Turn orchestration action**: Parent durable action running as a unique promise in the conversation ancestry group, orchestrating sequential and parallel stages, inline memory compaction, explicit deadlines (`rejected_timeout`), approval waits, and abort cancellation.
- **Bound approval request**: Single-use `Human`-decided approval bound to `(conversation_id, caller_principal, agent_principal, action_name, target_scope, input_hash)` transitioning atomically from `Approved` to `Consumed`.
- **Outside elevated authority**: Any permission, credential, or scope granted to an agent beyond the baseline shared session scope or from an authority boundary outside the session's shared participant set.
- **Sub-agent conversation**: Child durable conversation spawned with exact parent-provided typed tool descriptors and scope, bounded by transitive non-escalation rules, or answer-only when given an empty tool list.

## End

The new durable agentic system (`agentic_v2`) runs alongside the untouched existing agentic system.
Sessions manage multiple durable conversations that resurrect across hosts and crashes, support parallel `turn_id`-tagged turns and `(turn_id, tool_call_id)`-tagged parallel tool calls, resume from `latest_resolved` checkpoints without scanning full history, and stream authorized live output until terminal settlement.
Every tool and external interaction executes as a live-authorized durable action through one capability handle, with strictly bound `Human`-only approvals, atomic `Private` session locking with sole-owner enforcement, explicit `rejected_timeout` deadlines, inline durable memory compaction, clean abort semantics, and transitive sub-agent non-escalation.

## Checks

| Order | Check | Trigger | Purpose |
| --- | --- | --- | --- |
| 01 | 01-durable-agentic-v2 | after-feature | Executable specification and verification tests pass for multi-conversation resurrection, parallel `turn_id`-tagged turns, checkpoints, durable tools, turn orchestration, inline compaction, timeouts, bound approvals, atomic `Private` session locking, and transitive sub-agent non-escalation. |
| 02 | 02-story-verification | after-story | Full native and WebAssembly verification passes across all required hosts with zero warnings. |

## Authority and boundaries

This story owns the additive durable agentic system (`agentic_v2`), multi-conversation sessions, persisted versus runtime context separation, cross-host and crash resurrection, parallel `turn_id`-tagged turns and `(turn_id, tool_call_id)`-tagged tool events, fork semantics, `latest` versus `latest_resolved` checkpoints, and authorized live turn streaming with terminal settlement events.
It owns durable-only tool execution, complete typed tool descriptors, the central capability handle, live pre-execution authorization, sequential and parallel turn orchestration, inline durable memory compaction, explicit `rejected_timeout` deadlines, and clean abort cancellation semantics.
It owns strictly bound zero-cost approval waits with loop-free live authorization on resume, atomic `Private` session locking with sole-owner access control on outside elevated authority, and exact-descriptor sub-agent spawning with transitive non-escalation and answer-only enforcement.
Modifying the existing agentic session system or existing demos, building external approval notification adapters, and implementing external identity providers stay outside this story.
