# Action routing, scope filtering, and authorization

## Product goals

- `../../GOAL.md`

## Context

Applications create durable tasks for both typed actions and raw named actions.
Callers use one unified creation verb for both kinds of actions.
Each creation selects either local execution or remote execution.
A client defaults to local execution unless the owner configures remote execution as the default.
Routing resolves execution targets in strict precedence order.
A per-call target override beats an exact action name rule.
An exact action name rule beats the longest matching dot-delimited category prefix rule.
For example, the prefix `pay.` matches `pay.charge`, and it never matches `payload`.
When no rule matches, the default execution target applies.
The client and the server each own their own independent routing table.
Client routing rules govern client task creation.
Server routing rules apply only when the server dispatches actions itself.
Operators can inspect, update, and delete shared routing rules at runtime with serialized concurrency.
Workers and running durable actions never change shared routing rules.
Any attempt by a worker or running durable action to mutate shared routing rules fails with an error.
Workers and running durable actions only override local or remote execution on one creation call.

A durable promise can carry an optional text scope.
The default scope is none.
One shared scope validator validates every scope on promise creation, worker configuration, and approval target scopes.
A valid scope is non-empty when present and obeys a configured maximum length.
It uses lowercase American Standard Code for Information Interchange (ASCII) letters, digits, hyphens, and underscores separated by single dots.
It contains no leading dot, no trailing dot, and no consecutive dots.
A dotted child scope such as `a.b` is narrower than `a`.
A worker with a configured scope claims and sees only tasks matching that scope or its dotted prefix.
For example, a worker scoped to `sandbox-linux-1` sees `sandbox-linux-1` and `sandbox-linux-1.*`.
Direct lookup or claim by task identifier also rejects any task outside the worker scope.
A scoped worker therefore cannot look up an unscoped task or a parent-scoped task by identifier.
An unscoped worker sees and claims only unscoped tasks.
Scoped tasks stay invisible to an unscoped worker during both polling and direct lookup.

Services also need a lightweight authorization boundary.
Every caller carries a principal kind (`Human`, `Agent`, or `Worker`) and a non-empty subject identity.
Every guarded action declares an action kind (`Read`, `Write`, or `Destructive`) and an allowed audience (`Human`, `Agent`, `Worker`, or `Any`).
Audience rules restrict caller eligibility before policy evaluation:

| Allowed audience | Permitted principals | Denied principals |
| --- | --- | --- |
| `Human` | `Human` only | `Agent` and `Worker`, even when policy permits |
| `Agent` | `Agent` only | `Human` and `Worker`, even when policy permits |
| `Worker` | `Worker` only | `Human` and `Agent`, even when policy permits |
| `Any` | `Human`, `Agent`, and `Worker` | None by audience |

An authorizer evaluates each request and returns `Allow`, `Deny` with a reason, or `RequireApproval` with target scope, reason, and expiry time.
Missing authorization rules, missing principal identity, or an empty subject identity always fail closed with `Deny`.
Authorization runs before any check on whether a target resource exists.
Unauthorized callers therefore receive the exact same opaque `Deny` response for existing and missing targets.
When the authorizer returns `Deny`, the server records an `AuthorizationDenied` audit entry.
This entry carries the caller principal, requested action name, reason, and timestamp, with zero target existence details.
Operators and hooks can inspect `AuthorizationDenied` entries to detect unauthorized probing and random action-name attempts.

For an authorized `Write` or `Destructive` mutation targeting an existing resource, the server checks target existence first.
If the target does not exist, the server returns a missing-target rejection.
Creation `Write` mutations skip the target-existence check.
Before running any authorized `Write` or `Destructive` mutation, the server records a `pending` audit entry.
If recording the `pending` audit entry fails, the server aborts without mutating state.
After running the mutation, the server transitions the audit entry to `succeeded` or `failed`.
If updating `pending` to `succeeded` or `failed` fails after the mutation runs, the server keeps `pending` and reports the audit-update error.
If the server crashes during execution, the audit entry remains `pending`.
Authorized `Read` actions skip audit recording.

When the authorizer returns `RequireApproval`, the server blocks the guarded mutation without running it and without leaking target existence.
The server records a pending approval request with an approval identifier (`approval_id`), requester, action, target scope, reason, expiry time, and `Pending` status.
An approval request status is one of `Pending`, `Approved`, `Denied`, `Consumed`, or `Expired`.
The server records an `ApprovalRequested` audit entry.
The server publishes the approval request onto the standard `approval-requests` durable event stream.
Subscribed hooks can then deliver the approval request to external endpoints such as Slack, a webhook, or a user interface (UI).
If recording `ApprovalRequested` or publishing to `approval-requests` fails, the server fails closed and leaves no orphaned `Pending` approval request.
The server returns `ApprovalRequired` carrying `approval_id`, target scope, reason, and expiry time.

An approval decision verb lets a `Human` principal decide a pending approval request.
This verb is exposed on the approval interface, server boundary, and protocol endpoints.
`Decide approval` always enforces a `Human` principal, even when no authorizer attaches to the server.
`Agent` and `Worker` principals can never approve or deny an approval request.
When an authorizer attaches to the server, `Decide approval` also evaluates the authorizer policy for that `Human` principal.
The server rejects a `Human` requester who attempts to approve their own request.
The human approver decides `Approved` with a `granted_scope` equal to or narrower than requested and a `granted_expiry` not later than requested.
Target scope uses the exact same dot-delimited lowercase grammar as action scope, so `a.b` is narrower than `a`.
Alternatively, the human approver decides `Denied` with a non-empty reason, and empty `Denied` reasons fail.
The server rejects any decision on an already-decided (`Approved`, `Denied`, `Consumed`) or `Expired` approval request.
Every approval decision always records an `ApprovalGranted` or `ApprovalDenied` audit entry, failing closed if audit recording fails.

After a `Human` approves a request, the original requester resubmits the guarded request referencing `approval_id`.
The server verifies five conditions before running the action:
1. Approval status equals `Approved`.
2. Current time (`now`) is strictly before `granted_expiry`.
3. Requester identity matches the original requester identity.
4. Guarded action matches the approved action.
5. Requested scope equals or is narrower than `granted_scope`.
If any check fails, the server rejects the submission without running the action and marks expired approvals as `Expired`.
On verification success, the server atomically transitions `Approved` to `Consumed` before running the action.
Any replay of a consumed `approval_id` fails because its status is `Consumed`.

Both the durable promise server and the durable stream server support an optional authorizer at the server boundary.
When no authorizer attaches to a server, that server allows incoming requests, except `Decide approval` still enforces `Human` and no self-approval.
Cedar policies evaluate identically on both native and WebAssembly hosts within configured policy size and depth bounds.
Cedar policy precedence resolves `forbid` (`Deny`) over `RequireApproval`, and `RequireApproval` over `permit` (`Allow`).
A Cedar authorizer rejects any policy that exceeds configured size or depth bounds or contains invalid syntax.
A Cedar authorizer maps a valid approval-required annotation to `RequireApproval` with target scope, reason, and expiry time.
Any Cedar approval annotation missing a valid target scope, a non-empty reason, or a valid expiry fails closed with `Deny`.
Audience restrictions still apply first, so `Human`, `Agent`, and `Worker` audiences never return `Allow` or `RequireApproval` for ineligible principals.

## Owner's outcome

As an application developer, I want one unified action creation verb with predictable local and remote routing rules.
I want strict scope-filtered task visibility for both scoped and unscoped workers.
I also want a fail-closed, auditable authorization, single-use approval, and bounded Cedar boundary on both durable promise and durable stream servers.

## Start

The durable promise client, durable promise server, durable stream server, and worker runtime are ready.
No custom routing rules, scoped tasks, approval requests, or authorization policies exist yet for the caller's test data.

## Behaviours

- B1: A caller creates a typed action or raw named action through one unified creation verb and chooses local or remote execution.
- B2: A client defaults to local execution unless the caller configures the client to default to remote execution.
- B3: Routing resolves per-call override, exact action name, longest dot-delimited category prefix, then default execution target.
- B4: Client and server each own their own routing table, and server rules apply only when the server dispatches actions itself.
- B5: An operator inspects, updates, or deletes shared routing rules at runtime with serialized concurrency.
- B6: Workers and running durable actions cannot mutate shared routing rules and receive an error if they try.
- B7: One shared scope validator enforces syntax and maximum length for optional action scopes, worker scopes, and approval target scopes.
- B8: A scoped worker accesses only exact-scope and dotted-prefix tasks, and an unscoped worker accesses only unscoped tasks, on polling and direct lookup.
- B9: Audience rules enforce `Human`, `Agent`, `Worker`, and `Any` eligibility before policy evaluation.
- B10: An authorizer returns `Allow`, `Deny` with a reason, or `RequireApproval` with target scope, reason, and expiry time.
- B11: Missing rules, missing principal identity, empty subject identity, malformed Cedar policies, and invalid approval annotations fail closed.
- B12: Authorization runs before target existence checks, returning identical opaque `Deny` responses for existing and missing targets.
  When authorization returns `Deny`, the server records an `AuthorizationDenied` audit entry with zero target existence details.
- B13: Existing-target `Write` and `Destructive` mutations check existence first, while creation `Write` mutations skip existence checks.
  Authorized mutations record `pending` audit first, transition to `succeeded` or `failed`, and keep `pending` plus report an error if that update fails.
  Authorized `Read` actions skip audit recording.
- B14: `RequireApproval` blocks the mutation, records an audited pending approval request, publishes to `approval-requests`, and returns `ApprovalRequired`.
  If recording `ApprovalRequested` or publishing to `approval-requests` fails, the server fails closed and leaves no orphaned `Pending` approval request.
- B15: `Decide approval` always enforces `Human` (even with no authorizer attached), checks authorizer policy when attached, and rejects self-approval.
  It enforces equal or narrower scope, non-later expiry, and non-empty `Denied` reason, rejects decided or expired requests, and records audit.
- B16: Original requesters resubmit approved requests with `approval_id`; the server checks status, expiry, identity, action, and scope, and atomically consumes before execution.
- B17: Both servers support an optional authorizer and allow general requests when none attaches.
- B18: Cedar policies enforce `forbid` > `RequireApproval` > `permit` precedence identically on native and WebAssembly hosts within size and depth bounds.

## Examples

The examples extracted from the owner during the conversation, written in plain domain terms.

### Example: Create typed and raw actions with routing precedence and local defaults

I start with a client that defaults to local execution.
I add a category prefix rule mapping `pay.` to remote execution and an exact rule mapping `pay.preview` to local execution.
I create `pay.preview` with a remote per-call override, and the override beats the exact rule so it runs remotely.
I create `pay.charge` without an override, and the prefix rule routes it remotely.
I create `pay.preview` without an override, and the exact rule beats the prefix rule so it runs locally.
I create a raw named action `payload`, and `pay.` does not match it, so it runs locally.
Later, I inspect, update, and delete routing rules at runtime so later creations follow the updated rules.

#### Narratives

1. I start with a client that defaults to local execution.
2. I add a prefix rule for `pay.` to remote and an exact rule for `pay.preview` to local.
3. I create `pay.preview` with a remote override, and it targets remote execution.
4. I create `pay.charge` without an override, and it targets remote execution.
5. I create `pay.preview` without an override, and the exact rule selects local execution.
6. I create `payload` without an override, and it targets local execution.
7. I inspect, update, and delete the rules at runtime.

#### Activities

- Create task: caller uses the unified creation verb for a typed action or raw named action.
- Route action: system resolves the execution target from per-call override, exact rule, longest dot-delimited prefix rule, or default.
- Manage routing rules: operator inspects, updates, or deletes shared routing rules at runtime.

### Example: Prevent a worker or running durable action from mutating shared routing rules

A running durable action on a worker needs to launch one child task remotely.
The running action overrides execution to remote on that individual creation call.
When the worker or running action attempts to modify shared routing rules, the system rejects the attempt with an error.
Other callers continue to see the original shared routing rules unchanged.

#### Narratives

1. Shared routing rules direct an action to local execution.
2. A running durable action creates a child task with an explicit remote override.
3. The child task runs remotely.
4. The worker attempts to change shared routing rules and receives an error.
5. Shared routing rules stay unchanged for every other caller.

#### Activities

- Override individual call: worker or running durable action selects local or remote execution for one creation call only.
- Protect shared routing rules: system rejects any mutation attempt from workers or running durable actions.

### Example: Filter worker visibility by action scope for scoped and unscoped workers

I create four tasks with scopes `sandbox-linux-1`, `sandbox-linux-1.build`, `sandbox-macos-1`, and none.
A worker with scope `sandbox-linux-1` polls for work and sees only `sandbox-linux-1` and `sandbox-linux-1.build`.
When that worker requests `sandbox-macos-1` or the unscoped task directly by identifier, the system rejects the lookup.
A worker with scope `sandbox-linux-1.build` also fails direct lookup on the parent-scoped task `sandbox-linux-1`.
An unscoped worker polls for work and sees only the task with no scope, and fails direct lookup on scoped tasks.

#### Narratives

1. I create tasks with scopes `sandbox-linux-1`, `sandbox-linux-1.build`, `sandbox-macos-1`, and none.
2. A worker with scope `sandbox-linux-1` sees and claims only the first two tasks.
3. That worker fails direct lookup on `sandbox-macos-1` and the unscoped task.
4. A worker with scope `sandbox-linux-1.build` fails direct lookup on `sandbox-linux-1`.
5. An unscoped worker claims only the unscoped task and fails direct lookup on scoped tasks.

#### Activities

- Validate scope: single scope validator checks syntax and maximum length on promises, worker configurations, and approval target scopes.
- Filter worker tasks: system restricts both polling and direct lookup to matching scopes.

### Example: Enforce fail-closed authorization, pre-existence checks, and pending audit lifecycle

An agent principal requests a `Human` destructive action on an existing resource and on a missing resource.
The server runs authorization before checking target existence.
Both calls return the exact same opaque `Deny` response with zero resource details.
Each denied call records an `AuthorizationDenied` audit entry carrying caller principal, action name, reason, and timestamp without target existence details.
Next, a human principal runs an allowed `Write` action on an existing target.
The server records a `pending` audit entry, runs the write, and transitions that audit entry to `succeeded`.
When a creation `Write` runs, the server skips target existence checks and records `pending` then `succeeded`.
When the audit sink fails on `pending` write, the server aborts without mutating state.
When updating `pending` to `succeeded` fails after mutation, the server keeps `pending` and reports the audit-update error.
When a human principal runs an allowed `Read` action, the server skips audit recording.

#### Narratives

1. An agent principal calls a `Human` action on both an existing target and a missing target.
2. Both calls return the exact same opaque `Deny` response and record `AuthorizationDenied` without target existence details.
3. A human principal calls an allowed `Write` action on an existing target.
4. The server records `pending`, runs the mutation, and marks the entry `succeeded`.
5. A creation `Write` skips target existence checks and records `pending` then `succeeded`.
6. When `pending` recording fails, the server aborts without changing state.
7. When post-mutation audit update fails, the server keeps `pending` and reports the error.
8. An allowed `Read` action completes without writing an audit entry.

#### Activities

- Evaluate authorization: authorizer checks principal identity, audience rules, and policy rules.
- Guard target existence: server denies unauthorized requests before checking target existence, and skips existence checks on creation writes.
- Track audit lifecycle: server writes `AuthorizationDenied` on `Deny`, writes `pending` before `Write` or `Destructive` mutations, updates to `succeeded` or `failed`, and reports update errors.

### Example: Request approval, stream it, decide it as Human, and consume it once

A policy requires approval before an agent runs a sensitive write action.
The authorizer returns `RequireApproval` with target scope `pay`, reason, and expiry time.
The server blocks the mutation without leaking target existence.
The server records a pending approval request, writes `ApprovalRequested`, and publishes to `approval-requests`.
If recording `ApprovalRequested` or publishing fails, the server fails closed with no orphaned `Pending` request.
Otherwise, the server returns `ApprovalRequired` with `approval_id`, target scope, reason, and expiry time.
An agent tries to decide the request, and the server denies it even with no authorizer attached.
A different human principal approves the request with narrower target scope `pay.charge` and valid expiry.
The server records `ApprovalGranted` and marks the request `Approved`.
The original agent resubmits the request with `approval_id` and scope `pay.charge` before `granted_expiry`.
The server verifies status, expiry, requester, action, and scope, transitions `Approved` to `Consumed` atomically, and runs the action.
When the agent replays the consumed `approval_id`, the server rejects the replay.

#### Narratives

1. An agent requests an approval-gated write action.
2. The server blocks the mutation, records `Pending`, audits `ApprovalRequested`, and publishes to `approval-requests`.
3. The server returns `ApprovalRequired` with `approval_id`, target scope, reason, and expiry time.
4. An agent attempts to decide the request and receives `Deny`.
5. A human principal approves the request with narrower scope `pay.charge`, writing `ApprovalGranted`.
6. The original agent resubmits with `approval_id` before expiry; the server sets `Consumed` atomically and runs the action.
7. A replay of the consumed `approval_id` is rejected.

#### Activities

- Create approval request: server blocks the mutation, records the pending request, audits `ApprovalRequested`, and publishes to `approval-requests`.
- Decide approval: `Human` principal (never the requester for self-approval) approves or denies a pending request with mandatory audit recording.
- Execute with approval: server verifies approved request constraints, atomically sets `Consumed`, runs the action, and rejects replays.

### Example: Evaluate bounded Cedar policies on native and WebAssembly servers

I attach a Cedar authorizer at the boundary of both the durable promise server and the durable stream server.
A valid Cedar policy within configured size and depth bounds evaluates identically on native and WebAssembly hosts.
Cedar precedence resolves `forbid` over `RequireApproval`, and `RequireApproval` over `permit`.
The authorizer rejects any Cedar policy that exceeds configured size or depth bounds or contains invalid syntax.
An approval annotation missing a valid target scope, reason, or expiry fails closed with `Deny`.
When no authorizer attaches to either server, general requests succeed, while `Decide approval` still enforces `Human` and no self-approval.

#### Narratives

1. I configure a Cedar authorizer with size and depth bounds on both servers.
2. I evaluate a valid policy on both native and WebAssembly hosts.
3. Both hosts return the same authorization decision under `forbid` > `RequireApproval` > `permit`.
4. I load a policy that exceeds bounds, has invalid syntax, or has an incomplete approval annotation.
5. The authorizer rejects oversized or malformed policies and fails closed on incomplete approval annotations.

#### Activities

- Attach server authorizer: operator configures an optional authorizer on the durable promise server or durable stream server.
- Enforce Cedar bounds: Cedar authorizer validates syntax, size, depth, precedence, and approval annotations on native and WebAssembly hosts.

## Entities and aggregates

- **Action creation request**: Unified creation input for a typed action or raw named action with optional target override and optional scope.
- **Execution target**: Choice of local execution or remote execution for one task creation.
- **Routing rule**: Runtime rule in an independent client or server routing table mapping an exact action name or dot-delimited category prefix to local or remote execution.
- **Action scope**: Optional text label validated by one shared validator for syntax and maximum length.
- **Worker scope filter**: Optional worker scope restricting visibility and claims to exact and dotted-prefix tasks, or only unscoped tasks when absent.
- **Principal**: Caller identity carrying a principal kind (`Human`, `Agent`, or `Worker`) and a non-empty subject identity.
- **Guarded action**: Operation metadata declaring an action kind (`Read`, `Write`, or `Destructive`) and an allowed audience (`Human`, `Agent`, `Worker`, or `Any`).
- **Authorization decision**: Evaluation result returning `Allow`, `Deny` with a reason, or `RequireApproval` with target scope, reason, and expiry time.
- **Approval request**: Record carrying `approval_id`, requester, action, target scope, reason, expiry time, optional `granted_scope` and `granted_expiry`, and status (`Pending`, `Approved`, `Denied`, `Consumed`, or `Expired`).
- **Approval decision**: `Human`-only decision (never self-approval) marking a pending approval request `Approved` (with equal or narrower scope and non-later expiry) or `Denied` (with non-empty reason).
- **Audit entry**: Durable audit record for `AuthorizationDenied`, `Write`/`Destructive` mutations (`pending`, `succeeded`, `failed`), and approval events (`ApprovalRequested`, `ApprovalGranted`, `ApprovalDenied`).
- **Cedar policy**: Declarative authorization policy bounded by configured size, depth, precedence (`forbid` > `RequireApproval` > `permit`), and syntax rules on native and WebAssembly hosts.

## End

Callers create typed and raw actions through one unified verb with deterministic local or remote routing.
Scoped and unscoped workers maintain strict scope isolation during both polling and direct lookup.
Durable promise and durable stream servers enforce optional, fail-closed, pre-existence, auditable authorization, single-use approvals, `Human`-only approval decisions, and bounded Cedar policies on native and WebAssembly hosts.

## Checks

| Order | Check | Trigger | Purpose |
| --- | --- | --- | --- |
| 01 | 01-action-routing-scope-and-auth | after-feature | Executable specification and verification tests pass for routing, scope filtering, authorization, approvals, audit lifecycle, and Cedar bounds. |
| 02 | 02-story-verification | after-story | Full native and WebAssembly verification passes across all required hosts with zero warnings. |

## Authority and boundaries

This story owns unified action creation targeting, independent client and server runtime routing tables, promise scope validation, and worker scope isolation.
It owns the lightweight authorization boundary, symmetric audience enforcement, pre-existence checks, `AuthorizationDenied` auditing, and the mutation audit lifecycle.
It owns the approval request lifecycle, atomic `Approved` to `Consumed` replay protection, mandatory approval audit entries, publishing to `approval-requests`, and the `Human`-only approval decision verb.
It owns optional server-boundary authorization on both servers and bounded Cedar policy evaluation on native and WebAssembly hosts.
External notification delivery adapters (such as Slack, webhook, or user interface delivery handlers), external identity providers, cross-cluster routing replication, and audit log querying or retention stay outside this story.
