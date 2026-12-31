# Feature: Durable agentic system

## Context

The platform introduces a new durable agentic system (`agentic_v2`) alongside the existing agentic session system.
The existing agentic session system and existing demos remain completely untouched.

An agentic session manages one or more durable conversations: a main conversation, forked branches, and sub-agent conversations.
Each conversation separates persisted durable fields from host-supplied runtime context.
Persisted fields hold conversation identifier, session identity, conversation kind, parent conversation identifier, fork offset, active tool descriptors, assigned scope, durable message stream reference, and turn ancestry snapshots.
Host-supplied runtime context provides the live caller principal, live authorizer, model adapter, and host clock bindings.
Any host resurrects a conversation from its conversation identifier alone, including after a mid-turn crash on another host.

A conversation supports multiple concurrent turns across devices without a mutable active-turn lock that can wedge on crash.
Each turn runs as its own unique promise in the conversation ancestry group.
Every stream event appended to the conversation durable message stream carries its turn identifier (`turn_id`).
The durable message stream serializes concurrent appends atomically, and each turn stream filters events by its own `turn_id`.
Every tool-call stream event also carries its tool call identifier (`tool_call_id`) and an optional stage index (`stage_index`) so parallel tool calls in the same turn never collide or interleave.
Context assembly for later turns groups messages by `turn_id` in settlement order so model alternation stays valid.

Turn 1 performs a cold start with empty memories, an empty rolling window, and stream offset 0.
Forking a branch conversation captures the parent conversation's `latest_resolved` checkpoint as its starting baseline and opens an independent durable message stream.

Only `resolved` turns advance the `latest_resolved` turn checkpoint.
Failed, aborted, and timed-out turns never overwrite `latest_resolved`.
The turn ancestry snapshot explicitly indicates whether `latest` differs from `latest_resolved`.
A `latest_resolved` checkpoint holds working, observation, and reflection memories, a configurable rolling window of recent messages (for example, 10 messages), `latest_resolved.stream_offset`, token totals, and active tools.
The next turn starts from `latest_resolved` and reads only stream events after `latest_resolved.stream_offset`, never scanning full message history.

Live turn output streams from the durable message stream until the turn appends a terminal settlement event (`resolved`, `failed`, `aborted`, or `rejected_timeout`).
Clients on any host can attach, detach, and resume streaming from their last seen offset.
Every stream attach and resume checks live authorization and rejects invalid offsets.

Every tool runs exclusively as a durable action with a complete typed tool descriptor.
This rule covers file read, file write, file edit, shell, context search, file search, memory access, tool discovery, sub-agent spawn, and custom tools.
Each typed tool descriptor provides action name, version, optional scope, model description, input schema, and capability rule (action kind and allowed audience).
Incomplete tool descriptors are rejected.

Every external interaction passes through one central capability handle carrying caller principal, agent principal, session identity, and authorizer.
Agents never hold raw filesystem, shell, or network handles and cannot escape their assigned scope.
Every action call runs live authorization right before execution.

One parent durable action orchestrates each turn in sequential and parallel stages.
A sequential stage runs tools one by one and stops immediately on tool failure, denial, or timeout.
A parallel stage schedules all tools first (fan-out) and waits for all scheduled siblings together (fan-in).
On a single sibling failure in a parallel stage, the stage waits for remaining siblings unless the turn aborts.
Mixed `RequireApproval` decisions in a parallel stage park approval-gated tools cleanly without losing sibling results.

Memory distillation and compaction run inline as a child durable action before turn settlement so compaction never races the next turn.
Compaction failure or timeout is handled explicitly without corrupting the durable message stream.

Turns, tools, memory compaction actions, and approval waits enforce explicit deadlines and settle with `rejected_timeout` on expiry.
Aborting a turn cancels attached in-flight local and remote child tool promises, cancels parked approval waits (invalidating future approval), and cancels in-flight memory compaction.
Detached background sub-agents continue running unless explicitly cancelled.

When the authorizer returns `RequireApproval`, the turn parks on a triggerable approval wait at zero cost and publishes a bound request to `approval-requests`.
Approvals reuse `Human`-only, non-self-approval, single-use `Approved` to `Consumed` rules and bind strictly to `(conversation_id, caller_principal, agent_principal, action_name, target_scope, input_hash)`.
Resuming with a valid `approval_id` runs live authorization with the approval attached: an explicit policy `Deny` still blocks execution, while the valid `approval_id` satisfies `RequireApproval` without looping.
Replays of a `Consumed` `approval_id` and modified arguments (`input_hash` mismatch) fail.

Outside elevated authority means any permission, credential, or scope granted to an agent beyond the baseline shared session scope or from an authority boundary outside the session's shared participant set.
Outside elevated authority commits a `Private` session lock atomically before activation, making the triggering caller the sole owner and immediately revoking turn-submit and stream-read access for other participants until the elevation expires or drops.

Sub-agent spawning passes exact typed tool descriptors and scope with zero runtime stripping.
Non-escalation checks tool identity (`action_name`), version, capability rule, tool-level scope, conversation scope, and transitive grandchild spawning.
Outside elevated authority on a sub-agent locks the parent session to `Private`.
An empty tool list produces an answer-only sub-agent that rejects any tool call attempt.

## Scenarios

```gherkin
Feature: Durable agentic system

  Rule: Adding the durable agentic system leaves the existing agentic session system and demos untouched

    Scenario: Enabling the durable agentic system leaves existing agentic sessions and demos unchanged
      Given the existing agentic session system and existing demos are present
      When I create and run a durable conversation in the new durable agentic system
      Then the existing agentic session system reports identical behavior
      And existing demos complete with unchanged outputs

  Rule: One agentic session manages multiple independent durable conversations

    Scenario: One agentic session tracks a main conversation, a forked branch, and a sub-agent conversation
      Given an active agentic session exists
      When I create a main conversation, fork a branch conversation, and spawn a sub-agent conversation
      Then the session lists all three conversation identifiers independently
      And each conversation has its own durable conversation record and durable message stream

    Scenario: Forking a branch conversation starts from the parent latest_resolved checkpoint with an independent stream
      Given a main conversation has a settled latest_resolved checkpoint at stream offset 12
      When I fork a branch conversation from that main conversation
      Then the branch conversation starts with the parent latest_resolved checkpoint as its baseline
      And events appended to the branch durable message stream do not appear in the main conversation stream

  Rule: Any host resurrects a durable conversation from its conversation identifier alone

    Scenario: Another host resurrects a conversation from persisted fields and attaches local runtime context
      Given a durable conversation settles turn 1 on host A
      And host A is offline
      When host B opens the conversation using only its conversation identifier with host B runtime context
      Then host B restores the persisted conversation fields and turn ancestry snapshot
      And host B starts turn 2 from the restored state

    Scenario: Another host recovers a conversation after a mid-turn crash
      Given a durable conversation crashes mid-turn on host A after turn 1 settled
      When host B resurrects the conversation using only its conversation identifier
      Then host B loads the persisted ancestry snapshot and durable stream state
      And host B recovers the conversation without local memory from host A

    Scenario: Opening an unknown conversation identifier fails cleanly
      Given no durable conversation exists with identifier "conv-missing"
      When a host attempts to resurrect conversation "conv-missing"
      Then the system rejects the request with a conversation-not-found error

  Rule: Multiple turns on the same conversation run concurrently with turn_id and tool_call_id isolation

    Scenario: Concurrent turns on the same conversation append atomically and each turn stream filters by its own turn_id
      Given a durable conversation is active across two devices
      When device A and device B start two turns concurrently on the same conversation
      Then both turns run as independent promises in the conversation ancestry group
      And every appended stream event carries its owning turn_id
      And each turn stream yields only events matching its own turn_id

    Scenario: Parallel tool calls in one turn tag every tool-call stream event with turn_id, tool_call_id, and optional stage_index
      Given a turn executes a parallel stage with two concurrent tool calls
      When both tool calls emit progress and completion events to the durable message stream
      Then every tool-call event carries both turn_id and tool_call_id plus its stage_index
      And callers filter and group parallel tool-call events cleanly by turn_id and tool_call_id without interleaving

    Scenario: Later turn context assembly groups messages by turn_id in settlement order
      Given two concurrent turns settled on the same conversation
      When a later turn assembles model context
      Then context assembly groups messages by turn_id in settlement order so model alternation stays valid

  Rule: Only resolved turns advance latest_resolved and later turns read only stream events after latest_resolved.stream_offset

    Scenario: Cold-start turn 1 starts from empty memories at stream offset 0 and settles the first latest_resolved checkpoint
      Given a new durable conversation has no prior turn checkpoints
      When turn 1 completes and resolves with a rolling window limit of 10 messages
      Then turn 1 starts from empty memories and stream offset 0
      And the ancestry snapshot records turn 1 as latest_resolved with memories, at most 10 messages, exact stream offset, token totals, and active tools
      And the ancestry snapshot indicates that latest equals latest_resolved

    Scenario: A failed turn does not advance latest_resolved and flags latest divergence
      Given a durable conversation has turn 1 as latest_resolved at stream offset 8
      When turn 2 fails during execution
      Then the ancestry snapshot keeps turn 1 as latest_resolved at stream offset 8
      And the ancestry snapshot indicates that latest differs from latest_resolved

    Scenario: The next turn after a failed turn starts from latest_resolved without scanning earlier stream history
      Given a durable conversation has turn 1 as latest_resolved at stream offset 8
      And turn 2 failed after appending events up to stream offset 14
      When a host starts turn 3
      Then turn 3 loads consolidated memories and rolling window from turn 1 latest_resolved
      And turn 3 reads only stream events after offset 8 without scanning offsets 0 through 8

  Rule: Live turn output streams from the durable message stream until a terminal settlement event

    Scenario: A client streams live turn output from the turn start offset until terminal settlement
      Given a durable conversation starts a turn at stream offset 8
      When an authorized client on host C attaches to the durable message stream at offset 8
      Then the client receives all turn output events in order
      And the stream ends with a terminal settlement event recording the turn outcome

    Scenario: A client detaches mid-turn and resumes from its last seen offset without losing events
      Given an authorized client read turn output events through offset 11 and detached
      When the client resumes streaming from offset 11 on another host
      Then the client receives every remaining event after offset 11 in order until the terminal settlement event

  Rule: Stream attach and resume enforce live authorization and valid offsets

    Scenario: A revoked participant cannot attach to a conversation durable message stream
      Given participant Bob was revoked from a conversation
      When Bob attempts to attach to the conversation durable message stream
      Then the system denies stream access with an authorization error

    Scenario: A revoked participant cannot resume a conversation durable message stream
      Given participant Bob previously read up to offset 5 and was then revoked from the conversation
      When Bob attempts to resume the conversation durable message stream from offset 5
      Then the system denies stream access with an authorization error

    Scenario: Attaching to a durable message stream with an invalid offset fails cleanly
      Given a durable message stream currently ends at offset 12
      When an authorized client attempts to attach at out-of-range offset 99
      Then the system rejects the attach request with an invalid-offset error

  Rule: Every tool executes exclusively as a durable action with a complete typed tool descriptor

    Scenario: Built-in and custom tools execute exclusively as durable actions
      Given a durable conversation registers file read, file write, file edit, shell, context search, file search, memory access, tool discovery, sub-agent spawn, and custom tools
      When the conversation invokes a registered tool
      Then the system runs that tool as a durable action
      And zero non-durable tool invocations occur

    Scenario: A registered tool exposes its complete typed tool descriptor
      Given a tool is registered for a durable conversation
      When the conversation exposes that tool to a model
      Then the descriptor includes action name, version, optional scope, model description, input schema, and capability rule with action kind and audience

    Scenario: Registering an incomplete tool descriptor fails cleanly
      Given a tool descriptor omits its capability rule
      When a caller attempts to register that tool on a durable conversation
      Then the system rejects the registration with an invalid-tool-descriptor error

  Rule: Every external interaction passes through one central capability handle with scope isolation

    Scenario: Every external interaction routes through the conversation central capability handle
      Given a durable conversation holds one central capability handle with caller principal, agent principal, session identity, and authorizer
      When the conversation performs a tool call, scoped virtual file system read, document read, memory access, model call, and sub-agent spawn
      Then every interaction executes through that single capability handle

    Scenario: Out-of-scope access fails because agents hold no raw handles
      Given a durable conversation operates within scope "workspace.alpha"
      When an agent attempts to read a file in scope "workspace.beta"
      Then the capability handle rejects the call with a scope-denied error
      And the agent holds zero raw filesystem handles, zero raw shell handles, and zero raw network handles

  Rule: Every action call runs live authorization right before execution

    Scenario: Revoking policy mid-conversation blocks a previously allowed action right before execution
      Given an agent action was allowed on turn 1
      And live authorizer policy now denies that action
      When turn 2 invokes that action
      Then live authorization runs right before execution
      And the system rejects the action with a policy-denied error without executing it

  Rule: Sequential tool stages run tools in order and stop immediately on failure, denial, or timeout

    Scenario: A sequential tool stage runs tools one by one in order
      Given a turn contains a sequential stage with tool A followed by tool B
      When the parent durable turn action executes the sequential stage
      Then tool A settles before tool B starts
      And both tool results are recorded in order

    Scenario: A sequential tool stage stops immediately when an earlier tool fails
      Given a turn contains a sequential stage with tool A followed by tool B
      And tool A fails during execution
      When the parent durable turn action executes the sequential stage
      Then the sequential stage stops after tool A fails
      And tool B never starts

  Rule: Parallel tool stages fan out all tools before fan-in and handle sibling failures and approvals cleanly

    Scenario: A parallel tool stage schedules all tools before waiting for all results together
      Given a turn contains a parallel stage with tool C and tool D
      When the parent durable turn action executes the parallel stage
      Then the turn schedules both tool C and tool D before waiting for either result
      And fan-in completes only after both tool C and tool D finish

    Scenario: A parallel tool stage waits for remaining siblings when one sibling fails
      Given a turn contains a parallel stage with tool C and tool D
      And tool C fails while tool D is still running
      When the parent durable turn action executes the parallel stage
      Then the stage waits for tool D to finish before settling the stage result

    Scenario: A parallel tool stage handles mixed RequireApproval without losing sibling results
      Given a turn contains a parallel stage where tool C is allowed and tool D returns RequireApproval
      When the parent durable turn action executes the parallel stage
      Then tool C finishes and preserves its result
      And tool D parks on a triggerable approval wait until decided before fan-in settles

  Rule: Memory compaction runs inline as a child durable action before turn settlement without corrupting the message stream

    Scenario: Memory compaction runs inline before turn settlement and updates the next checkpoint
      Given a durable conversation crosses its configured memory threshold during a turn
      When the turn completes its tool stages
      Then memory compaction runs inline as a child durable action before the turn settles
      And the settled turn checkpoint stores the updated consolidated memories and trimmed rolling window

    Scenario: A failed memory compaction leaves the durable message stream uncorrupted
      Given a durable conversation crosses its configured memory threshold during a turn
      And the inline memory compaction action fails
      When the turn handles the compaction failure
      Then the durable message stream remains intact and uncorrupted
      And the prior consolidated memories are not overwritten with partial data

  Rule: Turns, tools, compaction, and approval waits enforce explicit deadlines with rejected_timeout

    Scenario: A turn exceeding its deadline settles with rejected_timeout without advancing latest_resolved
      Given a durable conversation has turn 1 as latest_resolved
      And turn 2 has an explicit turn deadline
      When turn 2 exceeds its deadline
      Then turn 2 settles with rejected_timeout
      And the durable message stream receives a terminal rejected_timeout settlement event
      And latest_resolved remains turn 1

    Scenario: A tool execution exceeding its deadline fails with rejected_timeout
      Given a turn invokes a tool with an explicit tool deadline
      When the tool exceeds its deadline
      Then the tool settles with rejected_timeout

    Scenario: An inline memory compaction exceeding its deadline fails with rejected_timeout without corrupting the stream
      Given a turn runs inline memory compaction with an explicit compaction deadline
      When compaction exceeds its deadline
      Then compaction settles with rejected_timeout
      And the durable message stream remains intact and uncorrupted

    Scenario: A parked approval wait exceeding its deadline settles with rejected_timeout
      Given a turn is parked on a triggerable approval wait with an explicit approval deadline
      When the approval wait reaches its deadline without a decision
      Then the approval wait settles with rejected_timeout
      And the guarded tool does not execute

  Rule: Aborting a turn cancels attached tools, parked approval waits, and in-flight compaction while sparing detached sub-agents

    Scenario: Aborting a turn cancels attached in-flight local and remote child tool promises
      Given a running turn has an in-flight local child tool promise and an in-flight remote child tool promise
      When a caller aborts the turn
      Then the system cancels both the local and remote child tool promises
      And the durable message stream receives a terminal aborted settlement event

    Scenario: Aborting a turn cancels a parked approval wait and invalidates future approval
      Given a turn is parked on a triggerable approval wait with approval_id "appr-1"
      When a caller aborts the turn
      Then the system cancels the parked approval wait
      And a later human attempt to approve "appr-1" fails

    Scenario: Aborting a turn cancels in-flight inline memory compaction
      Given a running turn is executing inline memory compaction
      When a caller aborts the turn
      Then the system cancels the in-flight memory compaction child action
      And latest_resolved does not advance

    Scenario: Aborting a turn leaves detached background sub-agents running
      Given a running turn previously spawned a detached background sub-agent
      When a caller aborts the parent turn
      Then the parent turn cancels its attached child work
      And the detached background sub-agent continues running

  Rule: RequireApproval parks at zero cost with strict approval binding and Human-only non-self-approval

    Scenario: RequireApproval parks the turn at zero cost and publishes a strictly bound approval request
      Given the authorizer returns RequireApproval for a tool call
      When the turn attempts to execute that tool
      Then the turn parks on a triggerable approval wait at zero cost
      And the system publishes an approval request on approval-requests bound to conversation_id, caller_principal, agent_principal, action_name, target_scope, and input_hash

    Scenario: A non-Human principal cannot approve a pending approval request
      Given a pending approval request "appr-2" exists on approval-requests
      When an Agent principal attempts to decide "appr-2" as Approved
      Then the system rejects the decision as requiring a Human principal

    Scenario: A Human requester cannot approve their own pending approval request
      Given Human caller Alice triggered a pending approval request "appr-3"
      When Human caller Alice attempts to decide "appr-3" as Approved
      Then the system rejects the decision as forbidden self-approval

    Scenario: Denying an approval request blocks tool execution and delivers the denial outcome
      Given a turn is parked on a triggerable approval wait for approval request "appr-4"
      When Human approver Carol decides "appr-4" as Denied with a reason
      Then the guarded tool does not execute
      And the turn receives the denial outcome

  Rule: Approval resume runs live authorization without looping and enforces single-use strict binding

    Scenario: Resuming with a valid approval runs live authorization without looping and consumes the approval once
      Given a turn is parked on approval request "appr-5" approved by Human approver Carol
      And live policy still evaluates RequireApproval with no explicit Deny
      When the turn resumes with approval_id "appr-5" and identical bound inputs
      Then live authorization runs with "appr-5" attached and satisfies RequireApproval without re-parking
      And the approval transitions atomically from Approved to Consumed
      And the guarded tool executes once

    Scenario: An explicit live policy Deny during approval resume blocks execution even with a valid approval
      Given a turn is parked on approval request "appr-6" approved by Human approver Carol
      And live authorizer policy now explicitly returns Deny for that action
      When the turn resumes with approval_id "appr-6"
      Then live authorization blocks the tool with a policy-denied error
      And the guarded tool does not execute

    Scenario: Replaying a Consumed approval identifier fails
      Given approval_id "appr-5" already transitioned from Approved to Consumed
      When an agent attempts to execute another tool call using approval_id "appr-5"
      Then the system rejects the call with an approval-already-consumed error

    Scenario: Resuming with modified tool arguments fails input_hash binding verification
      Given approval_id "appr-7" was approved for a specific input_hash
      When the turn attempts to resume with approval_id "appr-7" and modified tool arguments
      Then the system rejects the call with an approval-binding-mismatch error
      And the guarded tool does not execute

  Rule: Outside elevated authority atomically locks the session to Private with the triggering caller as sole owner

    Scenario: Outside elevated authority commits a Private lock before activation and names the triggering caller as sole owner
      Given a shared agentic session includes participants Alice and Bob
      When Alice triggers outside elevated authority for an agent in that session
      Then the session commits a Private lock with Alice as sole owner before the elevation activates
      And Alice retains turn-submit and stream-read access

    Scenario: Non-owner turn submission fails immediately after a Private session lock
      Given a shared session locked to Private with Alice as sole owner
      When Bob attempts to submit a turn to a conversation in that session
      Then the system rejects Bob's turn request with a session-private-denied error

    Scenario: Non-owner stream attach fails immediately after a Private session lock
      Given a shared session locked to Private with Alice as sole owner
      When Bob attempts to attach to a conversation durable message stream in that session
      Then the system rejects Bob's stream request with a session-private-denied error

    Scenario: Non-owner stream resume fails immediately after a Private session lock
      Given a shared session locked to Private with Alice as sole owner
      And Bob previously read the durable message stream through offset 6
      When Bob attempts to resume the durable message stream from offset 6
      Then the system rejects Bob's stream request with a session-private-denied error

    Scenario: Shared session access restores after outside elevated authority expires
      Given a session is locked to Private because of temporary outside elevated authority
      When that outside elevated authority expires
      Then the Private elevation lock clears
      And authorized session participants regain access according to live policy

  Rule: Sub-agent spawning passes exact descriptors without runtime stripping and enforces transitive non-escalation

    Scenario: A parent conversation spawns a sub-agent with an exact subset of descriptors and narrower scope
      Given a parent conversation holds typed tool descriptors for file read and file write in scope "workspace"
      When the parent spawns a sub-agent with only the file read descriptor and scope "workspace.alpha"
      Then the sub-agent receives that exact file read descriptor and scope "workspace.alpha" with zero runtime stripping

    Scenario: The authorizer rejects a sub-agent spawn that grants an unheld tool identity
      Given a parent conversation does not hold tool "shell.exec"
      When the parent attempts to spawn a sub-agent with tool "shell.exec"
      Then the authorizer rejects the spawn as unauthorized escalation

    Scenario: The authorizer rejects a sub-agent spawn that escalates tool version
      Given a parent conversation holds tool "file.read" version 1 with Read action kind
      When the parent attempts to spawn a sub-agent with tool "file.read" version 2
      Then the authorizer rejects the spawn as unauthorized escalation

    Scenario: The authorizer rejects a sub-agent spawn that escalates capability rule
      Given a parent conversation holds tool "file.read" version 1 with Read action kind
      When the parent attempts to spawn a sub-agent with tool "file.read" version 1 with Write action kind
      Then the authorizer rejects the spawn as unauthorized escalation

    Scenario: The authorizer rejects a sub-agent spawn that grants a scope outside the parent scope
      Given a parent conversation holds scope "workspace.alpha"
      When the parent attempts to spawn a sub-agent with scope "workspace.beta"
      Then the authorizer rejects the spawn as unauthorized escalation

    Scenario: The authorizer rejects a sub-agent spawn that escalates tool-level scope beyond the parent tool scope
      Given a parent conversation holds tool "file.read" limited to tool scope "workspace.alpha.docs"
      When the parent attempts to spawn a sub-agent with tool "file.read" at tool scope "workspace.alpha"
      Then the authorizer rejects the spawn as unauthorized escalation

    Scenario: The authorizer rejects transitive grandchild escalation beyond the child sub-agent authority
      Given a child sub-agent holds only tool "file.read" in scope "workspace.alpha"
      When the child sub-agent attempts to spawn a grandchild sub-agent with tool "file.write"
      Then the authorizer rejects the grandchild spawn as unauthorized escalation

    Scenario: Outside elevated authority on a sub-agent locks the parent session to Private
      Given a shared parent session includes Alice and Bob and has a spawned sub-agent
      When Alice triggers outside elevated authority on that sub-agent
      Then the parent session locks to Private atomically with Alice as sole owner
      And Bob loses turn-submit and stream-read access in the parent session

  Rule: An empty tool descriptor list creates an answer-only sub-agent that cannot invoke tools

    Scenario: Spawning a sub-agent with an empty tool list produces an answer-only sub-agent
      Given a parent conversation spawns a sub-agent with an empty tool descriptor list
      When the sub-agent runs a turn that produces a text answer
      Then the sub-agent resolves with the answer and zero tool descriptors

    Scenario: An answer-only sub-agent attempting a tool call is rejected
      Given an answer-only sub-agent was spawned with an empty tool descriptor list
      When the sub-agent attempts to invoke any tool during a turn
      Then the capability handle rejects the tool call as unauthorized
```

## Verbs (actions)

| Verb | Kind | Trigger | Effect |
| --- | --- | --- | --- |
| Create conversation | Behaviour | A caller starts a main conversation, forks a branch, or spawns a sub-agent inside a session. | Creates persisted conversation fields and an independent durable message stream tracked by the session; a fork inherits the parent `latest_resolved` checkpoint baseline. |
| Resurrect conversation | Behaviour | Any host loads a conversation using its conversation identifier alone and attaches local runtime context. | Restores persisted conversation fields, turn ancestry snapshot (`latest` and `latest_resolved`), and stream position on that host, including after a mid-turn crash. |
| Run conversation turn | Behaviour | A caller starts a turn on a durable conversation. | Runs as its own unique promise in the conversation ancestry group, loads `latest_resolved`, reads only events after `latest_resolved.stream_offset`, groups messages by `turn_id` in settlement order, appends `turn_id`-tagged and `(turn_id, tool_call_id)`-tagged events atomically, runs inline memory compaction when needed, appends a terminal settlement event, and advances `latest_resolved` only on `resolved`. |
| Stream turn output | Behaviour | A client on any host attaches to or resumes the durable message stream at a valid offset for a `turn_id`. | Verifies live authorization and offset validity, filters events by `turn_id` (preserving `tool_call_id` and optional `stage_index`), and streams live turn events until that turn's terminal settlement event arrives. |
| Invoke durable tool | Behaviour | A turn invokes a built-in or custom tool through the capability handle. | Runs live authorization, enforces scope, enforces tool deadline (`rejected_timeout`), and runs the tool as a durable action described by its complete typed tool descriptor. |
| Compact conversation memory | Behaviour | Memory usage crosses configured thresholds during a turn. | Runs memory distillation and compaction inline as a child durable action before turn settlement, updating consolidated memories and rolling window on success without corrupting the message stream on failure or timeout. |
| Abort conversation turn | Behaviour | A caller aborts an in-flight turn. | Cancels attached local and remote child tool promises, cancels parked approval waits (invalidating future approval), cancels in-flight compaction, appends a terminal `aborted` settlement event, and leaves detached background sub-agents running. |
| Park on approval wait | Behaviour | The authorizer returns `RequireApproval` for an agent action. | Parks the turn at zero cost, publishes a strictly bound request to `approval-requests`, enforces `Human`-only non-self-approval, runs live auth on resume without looping, and transitions `Approved` to `Consumed` atomically. |
| Lock session to Private | Entity | A caller triggers outside elevated authority for an agent or sub-agent. | Commits a `Private` lock atomically before elevation activates, sets the triggering caller as sole owner, and revokes turn-submit and stream-read access for other participants until elevation expires or drops. |
| Spawn sub-agent conversation | Behaviour | A parent conversation spawns a child sub-agent with typed tool descriptors and scope. | Verifies non-escalation across tool identity, version, capability rule, tool-level scope, conversation scope, and grandchild depth, then starts the sub-agent with exact descriptors (or answer-only if empty). |

## Scope

### Inside scope

- Additive durable agentic system (`agentic_v2`) alongside the untouched existing agentic session system and existing demos.
- Multi-conversation agentic sessions managing main conversations, forked branches (inheriting parent `latest_resolved`), and sub-agent conversations.
- Explicit separation of persisted durable conversation fields from host-supplied runtime context, with cross-host and mid-turn crash resurrection from a conversation identifier alone.
- Parallel `turn_id`-tagged turns on the same conversation with atomic stream appends, `turn_id` stream filtering, `(turn_id, tool_call_id)`-tagged tool events with optional `stage_index`, and settlement-ordered context assembly.
- Cold-start turn 1, `latest_resolved` checkpoint advancement on `resolved` turns only, explicit `latest` versus `latest_resolved` divergence flag, and reading only stream events after `latest_resolved.stream_offset`.
- Live cross-host turn streaming with live authorization on attach and resume, valid-offset checking, and a terminal settlement event (`resolved`, `failed`, `aborted`, or `rejected_timeout`).
- Durable-only tool execution for all built-in and custom tools with complete typed tool descriptors and rejection of incomplete descriptors.
- Single central capability handle for all external interactions with scope isolation, zero raw handles, and live pre-execution authorization.
- Parent durable turn orchestration covering sequential stop-on-failure stages, parallel fan-out/fan-in stages with sibling wait and mixed `RequireApproval`, inline durable memory compaction with safe failure handling, explicit `rejected_timeout` deadlines, and clean abort cancellation (sparing detached background sub-agents).
- Strictly bound zero-cost approval waits reusing `Human`-only non-self-approval and atomic `Approved` to `Consumed` rules, with loop-free live authorization on resume.
- Atomic `Private` session locking with sole-owner enforcement on outside elevated authority for main agents and sub-agents.
- Exact-descriptor sub-agent spawning with zero runtime stripping, transitive non-escalation checks, and answer-only sub-agent enforcement.

### Outside scope

- Modifying or removing the existing agentic session system or existing demos.
- External approval notification delivery adapters (such as chat bots, webhooks, or external user interfaces).
- External identity providers or credential federation.
- Model training or external model hosting infrastructure.

### One writer per fact

| Fact | Sole writer |
| --- | --- |
| Durable conversation persisted fields | Conversation lifecycle boundary |
| Durable message stream entries and terminal settlement event | Parent durable turn actions appending atomically with `turn_id` and `tool_call_id` tags |
| Turn ancestry `latest` outcome and divergence indicator | Parent durable turn action on turn settlement |
| Turn ancestry `latest_resolved` checkpoint | Parent durable turn action on `resolved` settlement only |
| Consolidated memories and rolling window | Turn checkpoint settlement incorporating completed inline compaction |
| Approval request status (`Pending`, `Approved`, `Denied`, `Consumed`, `Expired`) | Approval boundary (`Human` decision verb and atomic resume consumption) |
| Session `Private` lock state and sole owner | Session authority boundary before outside elevation activates |
| Sub-agent tool descriptors and scope | Parent conversation spawn request validated by the authorizer |
| Live authorization decision | Configured authorizer on the capability handle |

### Data models

| Model | Data and rules | Who controls it |
| --- | --- | --- |
| Agentic session | Session identity, visibility mode, `Private` lock state, sole owner identity while locked, and tracked conversation identifiers. | Session hub / session authority boundary |
| Persisted conversation fields | Conversation identifier, session identity, conversation kind (main, forked branch, or sub-agent), parent conversation identifier, fork offset, active typed tool descriptors, assigned scope, durable message stream reference, and turn ancestry snapshot. | Conversation lifecycle boundary |
| Host-supplied runtime context | Live caller principal, live authorizer instance, model adapter, and host clock bindings attached when a host opens or resurrects a conversation. | Resurrecting host runtime |
| Turn ancestry snapshot | `latest` turn outcome, `latest_resolved` checkpoint reference, and explicit divergence flag indicating whether `latest` differs from `latest_resolved`. | Parent durable turn action |
| Turn checkpoint | Settled `resolved` snapshot holding working, observation, and reflection memories, configurable rolling message window, `latest_resolved.stream_offset`, token totals, and active tools. | Parent durable turn action |
| Durable message stream | Append-only stream of `turn_id`-tagged live turn output events and `(turn_id, tool_call_id)`-tagged tool-call events ending with a terminal settlement event (`resolved`, `failed`, `aborted`, or `rejected_timeout`) per turn. | Parent durable turn actions |
| Typed tool descriptor | Action name, version, optional scope, model description, input schema, and capability rule (action kind and allowed audience); all required fields must be present. | Tool registration / parent spawn request |
| Capability handle | Caller principal, agent principal, session identity, and authorizer gating all external interactions without exposing raw handles. | Conversation runtime boundary |
| Bound approval request | `approval_id`, status (`Pending`, `Approved`, `Denied`, `Consumed`, `Expired`), and strict binding tuple `(conversation_id, caller_principal, agent_principal, action_name, target_scope, input_hash)`. | Approval boundary |
| Outside elevated authority | Any permission, credential, or scope granted to an agent beyond the baseline shared session scope or from an authority boundary outside the session's shared participant set. | Session authority boundary |

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Isolation | Adding the durable agentic system (`agentic_v2`) leaves the existing agentic session system and existing demos untouched. |
| L2 | Isolation | One agentic session manages multiple independent durable conversations, and forked branches start from the parent `latest_resolved` checkpoint with their own stream. |
| L3 | Durability | Any host resurrects a durable conversation from its conversation identifier alone by loading persisted fields and attaching local runtime context, including after a mid-turn crash. |
| L4 | Concurrency | Multiple turns on the same conversation run concurrently as independent ancestry promises; every stream event carries `turn_id`, every tool-call event carries `turn_id`, `tool_call_id`, and optional `stage_index`, each turn stream filters by `turn_id`, and later context assembly groups messages by `turn_id` in settlement order. |
| L5 | Efficiency | Only `resolved` turns advance `latest_resolved`, the ancestry snapshot flags `latest` divergence, and the next turn reads only stream events after `latest_resolved.stream_offset`. |
| L6 | Completeness | Live turn output streams from the durable message stream until a terminal settlement event (`resolved`, `failed`, `aborted`, or `rejected_timeout`). |
| L7 | Safety | Stream attach and resume enforce live authorization and reject invalid offsets. |
| L8 | Safety | Every built-in and custom tool executes exclusively as a durable action with a complete typed tool descriptor, and incomplete descriptors are rejected. |
| L9 | Safety | Every external interaction passes through one central capability handle with strict scope isolation and zero raw handles. |
| L10 | Ordering | Every action call runs live authorization right before execution. |
| L11 | Ordering | Sequential tool stages run tools one by one and stop immediately on tool failure, denial, or timeout. |
| L12 | Ordering | Parallel tool stages fan out all tools before fan-in, wait for remaining siblings unless aborted, and handle mixed `RequireApproval` without losing sibling results. |
| L13 | Durability | Memory compaction runs inline as a child durable action before turn settlement and handles failure or timeout without corrupting the message stream. |
| L14 | Liveness | Turns, tools, memory compaction actions, and approval waits enforce explicit deadlines and settle with `rejected_timeout`. |
| L15 | Atomicity | Aborting a turn cancels attached local and remote child tool promises, parked approval waits (invalidating future approval), and in-flight compaction while sparing detached background sub-agents. |
| L16 | Safety | `RequireApproval` parks at zero cost, publishes a request bound to `(conversation_id, caller_principal, agent_principal, action_name, target_scope, input_hash)`, and requires `Human`-only non-self-approval. |
| L17 | Safety | Approval resume runs live authorization with the approval attached (explicit `Deny` still blocks, valid `approval_id` satisfies `RequireApproval` without looping) and transitions `Approved` to `Consumed` atomically once. |
| L18 | Atomicity | Outside elevated authority commits a `Private` session lock atomically before activation with the triggering caller as sole owner, revoking other participants' turn-submit and stream-read access until elevation expires or drops. |
| L19 | Safety | Sub-agent spawning passes exact typed tool descriptors and scope with zero runtime stripping, enforces non-escalation across identity, version, capability rule, tool-level scope, conversation scope, and transitive grandchild spawning, and locks the parent session `Private` on sub-agent elevation. |
| L20 | Safety | An empty tool descriptor list produces an answer-only sub-agent that rejects any tool call attempt. |

### Must have

- Additive durable agentic system (`agentic_v2`) leaving existing sessions and demos untouched.
- Multi-conversation sessions with persisted versus runtime context separation and cross-host or mid-turn crash resurrection from a conversation identifier alone.
- Parallel `turn_id`-tagged turns on the same conversation with `(turn_id, tool_call_id)`-tagged tool events and settlement-ordered context assembly.
- Cold-start turn 1, fork semantics from `latest_resolved`, explicit `latest` versus `latest_resolved` divergence flag, and turn resume reading only after `latest_resolved.stream_offset`.
- Authorized live turn streaming with offset validation and terminal settlement events.
- Durable-only tool execution with complete typed tool descriptors and rejection of incomplete descriptors.
- Single central capability handle with scope isolation, zero raw handles, and live pre-execution authorization.
- Sequential stop-on-failure stages, parallel fan-out/fan-in stages with sibling wait and mixed `RequireApproval`, inline durable memory compaction, explicit `rejected_timeout` deadlines, and clean abort cancellation sparing detached sub-agents.
- Strictly bound zero-cost `Human`-only non-self-approval waits with loop-free live authorization on resume and atomic `Approved` to `Consumed` replay protection.
- Atomic `Private` session locking with sole-owner enforcement on outside elevated authority for main agents and sub-agents.
- Exact-descriptor sub-agent spawning with transitive non-escalation and answer-only enforcement.

### Must do

- Start every turn after a settled checkpoint from `latest_resolved` and read only stream events after `latest_resolved.stream_offset`.
- Tag every appended stream event with `turn_id`, tag every tool-call event with `turn_id`, `tool_call_id`, and optional `stage_index`, filter each turn stream by `turn_id`, and group context messages by `turn_id` in settlement order.
- Append a terminal settlement event (`resolved`, `failed`, `aborted`, or `rejected_timeout`) to the durable message stream for every turn.
- Verify live authorization on every action call and every stream attach or resume.
- Run memory compaction inline as a child durable action before turn settlement.
- Enforce explicit deadlines yielding `rejected_timeout` on turns, tools, compaction, and approval waits.
- Cancel attached child tools, parked approval waits, and in-flight compaction on turn abort while leaving detached background sub-agents running.
- Bind every approval to `(conversation_id, caller_principal, agent_principal, action_name, target_scope, input_hash)` and run live authorization on resume without looping.
- Commit `Private` session lock with sole owner atomically before outside elevated authority activates.
- Verify tool identity, version, capability rule, tool-level scope, conversation scope, and transitive grandchild limits on every sub-agent spawn.

### Must not

- Modify the existing agentic session system or existing demos.
- Use a mutable active-turn lock that can wedge a conversation on crash, or emit untagged tool-call events that interleave parallel tool calls.
- Advance `latest_resolved` on a failed, aborted, or timed-out turn, or scan full stream history before `latest_resolved.stream_offset`.
- Allow unauthorized or invalid-offset stream attach or resume.
- Provide any non-durable tool path or accept incomplete tool descriptors.
- Give an agent raw filesystem, shell, or network handles or skip live pre-execution authorization.
- Continue a sequential stage after a tool failure, denial, or timeout.
- Run memory compaction asynchronously after turn settlement in a race with the next turn, or corrupt the stream when compaction fails.
- Leave attached tools, parked approval waits, or in-flight compaction active after turn abort, or allow approval after abort.
- Allow non-`Human` approval, self-approval, `Consumed` replay, modified arguments (`input_hash` mismatch), or infinite `RequireApproval` loops on resume.
- Activate outside elevated authority before committing the `Private` session lock, or permit non-owner turn submit or stream read while locked.
- Strip sub-agent tools at runtime, permit tool/version/rule/scope/grandchild escalation, or let an answer-only sub-agent execute tools.

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | Existing agentic sessions and existing demos remain completely unchanged when `agentic_v2` is present. |
| I2 | Every durable conversation resurrects on any host from its conversation identifier alone using persisted fields plus host-supplied runtime context. |
| I3 | Concurrent turns on one conversation run as independent ancestry promises with `turn_id`-tagged stream events, `(turn_id, tool_call_id)`-tagged tool events, and settlement-ordered context assembly. |
| I4 | `latest_resolved` advances only on `resolved` turns, and no turn scans stream events at or before `latest_resolved.stream_offset`. |
| I5 | Every turn ends with a terminal settlement event on its durable message stream, and every stream read passes live authorization. |
| I6 | Every built-in and custom tool executes as a durable action with a complete typed tool descriptor, and no non-durable tool path exists. |
| I7 | Every external interaction passes through one central capability handle with live pre-execution authorization and zero raw handles. |
| I8 | Inline memory compaction finishes or fails cleanly before turn settlement without corrupting the durable message stream. |
| I9 | Aborting a turn cancels attached child tools, parked approval waits, and in-flight compaction while sparing detached background sub-agents. |
| I10 | Every approval is `Human`-decided, non-self-approved, strictly bound to `(conversation_id, caller_principal, agent_principal, action_name, target_scope, input_hash)`, live-authorized on resume without looping, and consumed atomically once. |
| I11 | Every session with an agent or sub-agent holding outside elevated authority is atomically locked to `Private` under the triggering caller as sole owner before elevation activates. |
| I12 | Every sub-agent holds only exact parent-granted typed tool descriptors and scope within transitive parent authority, and an empty tool list yields an answer-only sub-agent. |
