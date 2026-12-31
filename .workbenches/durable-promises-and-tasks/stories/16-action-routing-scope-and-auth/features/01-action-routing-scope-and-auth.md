# Feature: Action routing, scope filtering, and authorization

## Context

Callers create tasks for both typed actions and raw named actions through one unified creation verb.
Each creation chooses either local execution or remote execution.
A client defaults to local execution unless the owner configures remote execution as the default.
Routing resolves execution targets in strict precedence order.
A per-call target override beats an exact action name rule.
An exact action name rule beats the longest matching dot-delimited category prefix rule.
For example, the prefix `pay.` matches `pay.charge`, and it never matches `payload`.
When no rule matches, the default execution target applies.
The client and the server each own their own independent routing table.
Client routing rules govern client task creation.
Server routing rules apply only when the server dispatches actions itself.
An operator can inspect, update, and delete shared routing rules at runtime with serialized concurrency.
Workers and running durable actions never mutate shared routing rules and receive an error if they try.
They only override local or remote execution on an individual creation call.

A durable promise can carry an optional text scope.
The default scope is none.
One shared scope validator validates every scope on promise creation, worker configuration, and approval target scopes.
A valid scope is non-empty when present and obeys a configured maximum length.
It uses lowercase American Standard Code for Information Interchange (ASCII) letters, digits, hyphens, and underscores separated by single dots.
It contains no leading dot, no trailing dot, and no consecutive dots.
A dotted child scope such as `a.b` is narrower than `a`.
A worker with a configured scope sees and claims only tasks whose scope equals that scope or its dotted prefix.
Direct lookup or claim by task identifier also rejects any task outside the worker scope, including unscoped and parent-scoped tasks.
An unscoped worker sees and claims only unscoped tasks, and scoped tasks stay invisible to it on polling and direct lookup.

Every guarded server call carries a principal with a principal kind (`Human`, `Agent`, or `Worker`) and a non-empty subject identity.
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
Authorization runs before checking whether a target resource exists.
Unauthorized callers therefore receive the exact same opaque `Deny` response for existing and missing targets.
When the authorizer returns `Deny`, the server records an `AuthorizationDenied` audit entry.
This entry contains caller principal, requested action name, reason, and timestamp, with zero target existence details.
Operators and hooks use `AuthorizationDenied` entries to detect unauthorized probing and random action-name attempts.

For an authorized `Write` or `Destructive` mutation targeting an existing resource, the server checks target existence first.
If the target does not exist, the server returns a missing-target rejection.
Creation `Write` mutations skip the target-existence check.
Before running any authorized `Write` or `Destructive` mutation, the server records a `pending` audit entry and aborts unchanged if recording fails.
After running the mutation, the server transitions the audit entry to `succeeded` or `failed`.
If updating `pending` to `succeeded` or `failed` fails after the mutation runs, the server keeps the `pending` audit entry and reports the audit-update error.
If the server crashes during execution, the audit entry remains `pending`.
Authorized `Read` actions skip audit recording.

When the authorizer returns `RequireApproval`, the server blocks the guarded mutation without running it and without leaking target existence.
The server records a pending approval request with an approval identifier (`approval_id`), requester, action, target scope, reason, expiry time, and `Pending` status.
Approval request status is one of `Pending`, `Approved`, `Denied`, `Consumed`, or `Expired`.
The server records an `ApprovalRequested` audit entry.
The server publishes the approval request onto the standard `approval-requests` durable event stream so subscribed hooks can deliver it to external endpoints such as Slack, a webhook, or a user interface (UI).
If recording `ApprovalRequested` or publishing to `approval-requests` fails, the server fails closed and leaves no orphaned `Pending` approval request.
The server returns `ApprovalRequired` carrying `approval_id`, target scope, reason, and expiry time.

An approval decision verb is exposed on the approval interface, server boundary, and protocol endpoints.
`Decide approval` always enforces a `Human` principal, even when no authorizer attaches to the server.
`Agent` and `Worker` principals can never approve or deny a request.
When an authorizer attaches to the server, `Decide approval` also checks the authorizer policy for that `Human` principal.
The server rejects a `Human` requester attempting to approve their own request.
An `Approved` decision carries a `granted_scope` equal to or narrower than requested and a `granted_expiry` not later than requested.
Target scope uses the exact same dot-delimited lowercase grammar as action scope, where `a.b` is narrower than `a`.
A `Denied` decision carries a non-empty reason, and empty `Denied` reasons are rejected.
The server rejects decisions on already-decided (`Approved`, `Denied`, `Consumed`) or `Expired` approval requests.
Every approval decision always records an `ApprovalGranted` or `ApprovalDenied` audit entry, failing closed if audit recording fails.

After a `Human` approves a request, the original requester resubmits the guarded request referencing `approval_id`.
The server verifies that status equals `Approved`, current time (`now`) is before `granted_expiry`, requester identity matches the original requester, action matches, and requested scope equals or is narrower than `granted_scope`.
If any check fails, the server rejects the request without running the action and marks expired requests `Expired`.
On verification success, the server atomically transitions `Approved` to `Consumed` before running the action so replaying a consumed `approval_id` fails.

Both the durable promise server and the durable stream server support an optional authorizer at the server boundary.
When no authorizer attaches, the server allows incoming requests, except `Decide approval` still enforces `Human` and no self-approval.
Cedar policies evaluate identically on both native and WebAssembly hosts within configured policy size and depth bounds.
Cedar policy precedence resolves `forbid` (`Deny`) over `RequireApproval`, and `RequireApproval` over `permit` (`Allow`).
A Cedar authorizer rejects policies exceeding size or depth bounds or containing invalid syntax.
A Cedar authorizer maps a valid approval-required annotation to `RequireApproval` with target scope, reason, and expiry time.
Any approval annotation missing a valid target scope, a non-empty reason, or a valid expiry time fails closed with `Deny`.

## Scenarios

```gherkin
Feature: Action routing, scope filtering, and authorization

  Rule: One unified creation verb creates typed actions and raw named actions with local or remote execution

    Scenario: Unified creation runs a typed action locally by default
      Given the client uses default execution configuration
      When I create a typed action through the unified creation verb with no target override
      Then the task targets local execution

    Scenario: Unified creation runs a raw named action remotely when the client defaults to remote
      Given the client defaults to remote execution
      When I create a raw named action through the unified creation verb with no target override
      Then the task targets remote execution

  Rule: Routing resolves per-call override, exact action name, longest dot-delimited category prefix, then default execution target

    Scenario: Per-call target override beats an exact action name routing rule
      Given the client defaults to local execution
      And a routing rule maps exact action "pay.preview" to local execution
      When I create action "pay.preview" with a remote target override
      Then the task targets remote execution

    Scenario: Exact action name routing rule overrides a matching category prefix rule
      Given the client defaults to local execution
      And a routing rule maps category prefix "pay." to remote execution
      And a routing rule maps exact action "pay.preview" to local execution
      When I create action "pay.preview" with no target override
      Then the task targets local execution

    Scenario: Longest dot-delimited category prefix beats a shorter prefix
      Given the client defaults to local execution
      And a routing rule maps category prefix "pay." to remote execution
      And a routing rule maps category prefix "pay.internal." to local execution
      When I create action "pay.internal.audit" with no target override
      Then the task targets local execution

    Scenario: Category prefix boundary matches dotted children and rejects non-dotted prefix collisions
      Given the client defaults to local execution
      And a routing rule maps category prefix "pay." to remote execution
      When I create action "pay.charge" and action "payload" with no target override
      Then "pay.charge" targets remote execution
      And "payload" targets local execution

    Scenario: Server routing rules do not override client-dispatched actions
      Given the server routing table maps "sync.run" to remote execution
      And the client owns a separate routing table defaulting to local execution
      When a client dispatches "sync.run" locally without server dispatch
      Then the server routing rule does not override the client dispatch

    Scenario: Server routing rules apply when the server dispatches actions itself
      Given the server routing table maps "sync.run" to remote execution
      When the server dispatches "sync.run" itself
      Then the server routes "sync.run" to remote execution

  Rule: Operators inspect, update, and delete shared routing rules at runtime with serialized concurrency

    Scenario: Updating a routing rule at runtime changes routing for later creations
      Given a routing rule maps action "jobs.run" to remote execution
      When an operator inspects the routing rules and updates "jobs.run" to local execution
      And I create action "jobs.run" with no target override
      Then the inspected rules show the updated target
      And the new task targets local execution

    Scenario: Deleting a routing rule at runtime restores the fallback target
      Given the client defaults to local execution
      And a routing rule maps action "jobs.run" to remote execution
      When an operator deletes the routing rule for "jobs.run"
      And I create action "jobs.run" with no target override
      Then the new task targets local execution

    Scenario: Concurrent routing rule inspections and updates observe consistent rule sets
      Given shared routing rules contain initial rules
      When operators inspect and update shared routing rules concurrently
      Then every inspection observes a complete consistent rule set without torn updates

  Rule: Workers and running durable actions never mutate shared routing rules and only override one creation call

    Scenario: A running durable action overrides execution for one child creation without changing shared rules
      Given a shared routing rule directs action "jobs.run" to local execution
      When a running durable action creates "jobs.run" with a remote target override
      Then that child task targets remote execution
      And the shared routing rules still direct "jobs.run" to local execution

    Scenario: A worker attempt to mutate shared routing rules fails with an error
      Given a worker runs with access to shared routing rules
      When the worker attempts to update or delete shared routing rules
      Then the system rejects the mutation with an error
      And the shared routing rules remain unchanged

    Scenario: A running durable action attempt to mutate shared routing rules fails with an error
      Given a durable action runs on a worker with access to shared routing rules
      When the running durable action attempts to update or delete shared routing rules
      Then the system rejects the mutation with an error
      And the shared routing rules remain unchanged

  Rule: A single scope validator enforces optional scope syntax and maximum length on promises and workers

    Scenario: Creating a promise without a scope defaults its scope to none
      Given the durable promise store is ready
      When I create a promise without a scope
      Then the stored promise has no scope

    Scenario: Creating a promise with a valid dotted scope preserves that scope
      Given the durable promise store is ready
      When I create a promise with scope "sandbox-linux-1.build_job"
      Then the stored promise carries scope "sandbox-linux-1.build_job"

    Scenario: Promise creation rejects a scope with invalid characters or dot placement
      Given the durable promise store enforces the shared scope validator
      When a caller creates a promise with an empty, uppercase, leading-dot, trailing-dot, or consecutive-dot scope
      Then promise creation rejects the scope as invalid

    Scenario: Promise creation rejects a scope exceeding the configured maximum length
      Given the durable promise store enforces a configured maximum scope length
      When a caller creates a promise with a scope longer than the configured maximum length
      Then promise creation rejects the scope as invalid

    Scenario: Worker configuration rejects an invalid scope using the same validator
      Given worker configuration enforces the shared scope validator
      When an operator configures a worker with an invalid scope or a scope exceeding maximum length
      Then worker configuration rejects the scope as invalid

  Rule: A scoped worker accesses only exact-scope and dotted-prefix tasks while an unscoped worker accesses only unscoped tasks

    Scenario: A scoped worker polls and claims exact-scope and dotted-prefix tasks while other scopes stay invisible
      Given a task exists with scope "sandbox-linux-1"
      And a task exists with scope "sandbox-linux-1.build"
      And a task exists with scope "sandbox-linux-10"
      And a task exists with scope "sandbox-macos-1"
      And a task exists with no scope
      When a worker with scope "sandbox-linux-1" inspects and claims tasks
      Then the worker sees and claims only "sandbox-linux-1" and "sandbox-linux-1.build"
      And the tasks with scope "sandbox-linux-10", "sandbox-macos-1", and no scope stay invisible

    Scenario: A scoped worker direct lookup by identifier rejects an out-of-scope task
      Given a task exists with scope "sandbox-macos-1"
      When a worker with scope "sandbox-linux-1" requests or claims that task by its exact identifier
      Then the system rejects the access as out of scope

    Scenario: A scoped worker direct lookup by identifier rejects an unscoped task
      Given a task exists with no scope
      When a worker with scope "sandbox-linux-1" requests or claims that task by its exact identifier
      Then the system rejects the access as out of scope

    Scenario: A scoped worker direct lookup by identifier rejects a parent-scoped task
      Given a task exists with scope "sandbox-linux-1"
      When a worker with scope "sandbox-linux-1.build" requests or claims that task by its exact identifier
      Then the system rejects the access as out of scope

    Scenario: An unscoped worker polls and claims only unscoped tasks while scoped tasks stay invisible
      Given a task exists with no scope
      And a task exists with scope "sandbox-linux-1"
      When an unscoped worker inspects and claims tasks
      Then the worker sees and claims only the unscoped task
      And the task with scope "sandbox-linux-1" stays invisible

    Scenario: An unscoped worker direct lookup by identifier rejects a scoped task
      Given a task exists with scope "sandbox-linux-1"
      When an unscoped worker requests or claims that task by its exact identifier
      Then the system rejects the access as out of scope

  Rule: Audience rules enforce strict symmetric principal-kind eligibility before policy evaluation

    Scenario: Human audience allows a Human principal when policy permits
      Given a guarded action declares allowed audience Human
      And an authorizer permits a Human principal for that action
      When that Human principal requests the action
      Then the authorizer returns Allow

    Scenario: Human audience denies an Agent principal even when a policy would permit
      Given a guarded action declares allowed audience Human
      And a policy permits the action for all principals
      When an Agent principal requests that action
      Then the authorizer returns Deny with a non-empty reason

    Scenario: Human audience denies a Worker principal even when a policy would permit
      Given a guarded action declares allowed audience Human
      And a policy permits the action for all principals
      When a Worker principal requests that action
      Then the authorizer returns Deny with a non-empty reason

    Scenario: Agent audience allows an Agent principal when policy permits
      Given a guarded action declares allowed audience Agent
      And an authorizer permits an Agent principal for that action
      When that Agent principal requests the action
      Then the authorizer returns Allow

    Scenario: Agent audience denies a Human principal even when a policy would permit
      Given a guarded action declares allowed audience Agent
      And a policy permits the action for all principals
      When a Human principal requests that action
      Then the authorizer returns Deny with a non-empty reason

    Scenario: Agent audience denies a Worker principal even when a policy would permit
      Given a guarded action declares allowed audience Agent
      And a policy permits the action for all principals
      When a Worker principal requests that action
      Then the authorizer returns Deny with a non-empty reason

    Scenario: Worker audience allows a Worker principal when policy permits
      Given a guarded action declares allowed audience Worker
      And an authorizer permits a Worker principal for that action
      When that Worker principal requests the action
      Then the authorizer returns Allow

    Scenario: Worker audience denies a Human principal even when a policy would permit
      Given a guarded action declares allowed audience Worker
      And a policy permits the action for all principals
      When a Human principal requests that action
      Then the authorizer returns Deny with a non-empty reason

    Scenario: Worker audience denies an Agent principal even when a policy would permit
      Given a guarded action declares allowed audience Worker
      And a policy permits the action for all principals
      When an Agent principal requests that action
      Then the authorizer returns Deny with a non-empty reason

    Scenario: Any audience allows Human, Agent, and Worker principals when policy permits
      Given a guarded action declares allowed audience Any
      And an authorizer permits Human, Agent, and Worker principals for that action
      When each principal requests that action
      Then the authorizer returns Allow for each principal

  Rule: Every authorization check fails closed on missing rules, missing principal, or empty subject identity

    Scenario: Missing authorization rules fail closed with Deny
      Given an authorizer has no rule matching a requested action
      When a caller requests that action
      Then the authorizer returns Deny with a non-empty reason

    Scenario: Missing principal identity fails closed with Deny
      Given a server enforces an authorizer
      When a request arrives with no principal identity
      Then the server returns Deny with a non-empty reason

    Scenario: Empty subject identity fails closed with Deny
      Given a server enforces an authorizer
      When a caller submits a principal with an empty subject identity
      Then the server returns Deny with a non-empty reason

    Scenario: A denied caller receives Deny with a non-empty reason
      Given an authorizer denies a Worker principal from running a destructive action
      When that Worker principal requests the destructive action
      Then the authorizer returns Deny with a non-empty reason

  Rule: Authorization runs before target existence checks so unauthorized callers never learn whether a target exists

    Scenario: An unauthorized caller receives the exact same opaque Deny response for existing and missing promise targets
      Given a durable promise server enforces an authorizer and an audit sink
      And one target promise exists and another target identifier does not exist
      When an unauthorized caller requests the same action on both targets
      Then both calls return the exact same opaque Deny response with zero resource details
      And both recorded AuthorizationDenied audit entries contain zero target existence details

    Scenario: Denied requests record an AuthorizationDenied audit entry without checking target existence
      Given a durable promise server enforces an authorizer and an audit sink
      When an unauthorized caller requests a guarded action on an existing or missing target
      Then the server returns an opaque Deny without checking target existence
      And the server records an AuthorizationDenied audit entry with caller principal, requested action name, reason, and timestamp
      And the AuthorizationDenied audit entry contains zero target existence details

    Scenario: An authorized caller requesting a missing target receives a missing-target rejection
      Given a durable promise server enforces an authorizer
      And no target promise exists for the requested identifier
      When an authorized caller requests an action on that missing identifier
      Then the server returns a missing-target rejection

  Rule: Authorized write and destructive mutations follow the pending audit lifecycle while creation skips existence checks and reads skip audit

    Scenario: A Read action completes without recording an audit entry
      Given a server enforces an authorizer and an audit sink
      When an authorized caller executes a Read action
      Then the action succeeds
      And the server records no audit entry

    Scenario: A creation Write mutation skips target existence checks and records pending then succeeded audit
      Given a server enforces an authorizer and an audit sink
      And no target resource exists yet for the new identifier
      When an authorized caller executes a creation Write mutation
      Then the server skips target existence checks
      And the server records a pending audit entry before creating the resource
      And the server transitions that audit entry to succeeded

    Scenario: A Write mutation on an existing target records a pending audit entry and transitions it to succeeded
      Given a server enforces an authorizer and an audit sink
      And the target resource exists
      When an authorized caller executes a Write action
      Then the server records a pending audit entry before running the mutation
      And the mutation completes
      And the server transitions that audit entry to succeeded

    Scenario: A Write mutation aborts without mutating state when audit recording fails
      Given a server enforces an authorizer and the audit sink fails on write
      And the target resource exists
      When an authorized caller executes a Write action
      Then the server aborts the mutation
      And the target state remains unchanged

    Scenario: A Destructive mutation records a pending audit entry and transitions it to succeeded
      Given a server enforces an authorizer and an audit sink
      And the target resource exists
      When an authorized caller executes a Destructive action
      Then the server records a pending audit entry before running the mutation
      And the mutation completes
      And the server transitions that audit entry to succeeded

    Scenario: A Destructive mutation aborts without mutating state when audit recording fails
      Given a server enforces an authorizer and the audit sink fails on write
      And the target resource exists
      When an authorized caller executes a Destructive action
      Then the server aborts the mutation
      And the target state remains unchanged

    Scenario: A failed mutation transitions its pending audit entry to failed
      Given a server enforces an authorizer and an audit sink
      And the target resource exists
      When an authorized Write mutation fails during execution
      Then the server transitions the pending audit entry to failed

    Scenario: A failed post-mutation audit update keeps the pending audit entry and reports the audit-update error
      Given a server enforces an authorizer and an audit sink that fails when updating audit entries
      And the target resource exists
      When an authorized Write mutation completes
      Then the audit entry remains in pending status
      And the server reports the audit-update error

    Scenario: A server crash during mutation execution leaves the audit entry pending
      Given a server enforces an authorizer and an audit sink
      And the target resource exists
      When the server crashes after recording the pending audit entry and before completion
      Then the recorded audit entry remains in pending status

  Rule: RequireApproval blocks the mutation, records an audited pending approval request, publishes it to approval-requests, and leaves no orphan on failure

    Scenario: RequireApproval blocks the mutation, records an audited pending request, publishes to approval-requests, and returns ApprovalRequired
      Given a server enforces an authorizer, an audit sink, and the approval-requests durable event stream
      And the authorizer returns RequireApproval with target scope, reason, and expiry time
      When a caller requests that guarded mutation
      Then the server blocks the mutation without running it
      And the server records a pending approval request with an approval identifier, requester, action, target scope, reason, expiry time, and Pending status
      And the server records an ApprovalRequested audit entry
      And the server publishes the approval request onto the approval-requests durable event stream
      And the server returns ApprovalRequired carrying the approval identifier, target scope, reason, and expiry time

    Scenario: RequireApproval hides target existence for existing and missing targets
      Given a server enforces an authorizer, an audit sink, and the approval-requests durable event stream
      And the authorizer returns RequireApproval for a guarded mutation
      And one target exists and another target identifier does not exist
      When a caller requests that guarded mutation on both targets
      Then both calls return ApprovalRequired with zero resource existence details

    Scenario: RequireApproval fails closed and leaves no orphaned Pending request when recording ApprovalRequested fails
      Given a server enforces an authorizer and the audit sink fails on write
      And the authorizer returns RequireApproval for a guarded mutation
      When a caller requests that guarded mutation
      Then the server aborts without running the mutation
      And the server publishes no event to the approval-requests stream
      And no Pending approval request remains in storage

    Scenario: RequireApproval fails closed and leaves no orphaned Pending request when publishing to approval-requests fails
      Given a server enforces an authorizer, an audit sink, and a failing approval-requests stream
      And the authorizer returns RequireApproval for a guarded mutation
      When a caller requests that guarded mutation
      Then the server aborts without running the mutation
      And no Pending approval request remains in storage

  Rule: Decide approval always enforces Human, policy when attached, no self-approval, bounded scope and expiry, non-empty reason, and mandatory audit

    Scenario: A Human principal approves a pending request with equal or narrower dotted scope and records ApprovalGranted
      Given a pending approval request exists with target scope "pay" and a requested expiry time
      When a different Human principal decides Approved with target scope "pay.charge" and an expiry time not later than requested
      Then the server marks the approval request Approved
      And the server records an ApprovalGranted audit entry

    Scenario: A Human principal denies a pending request with a non-empty reason and records ApprovalDenied
      Given a pending approval request exists
      When a Human principal decides Denied with a non-empty reason
      Then the server marks the approval request Denied
      And the server records an ApprovalDenied audit entry

    Scenario: Denying a pending approval request with an empty reason fails
      Given a pending approval request exists
      When a Human principal decides Denied with an empty reason
      Then the server rejects the decision
      And the approval request remains Pending

    Scenario: An Agent principal attempting to decide an approval request receives Deny even when no authorizer attaches
      Given a pending approval request exists on a server with no authorizer attached
      When an Agent principal invokes the decide approval verb
      Then the server returns Deny with a non-empty reason
      And the approval request remains Pending

    Scenario: A Worker principal attempting to decide an approval request receives Deny even when no authorizer attaches
      Given a pending approval request exists on a server with no authorizer attached
      When a Worker principal invokes the decide approval verb
      Then the server returns Deny with a non-empty reason
      And the approval request remains Pending

    Scenario: Decide approval checks the attached authorizer policy and rejects an unauthorized Human principal
      Given a pending approval request exists on a server with an attached authorizer
      And the authorizer denies a Human principal from deciding approvals
      When that Human principal invokes the decide approval verb
      Then the server returns Deny with a non-empty reason
      And the approval request remains Pending

    Scenario: A Human requester attempting to approve their own request is rejected
      Given a Human principal submitted a request that produced a pending approval request
      When that same Human requester decides Approved on their own request
      Then the server rejects the self-approval
      And the approval request remains Pending

    Scenario: Approving a request with a wider or non-dotted target scope fails
      Given a pending approval request exists with target scope "pay" and a requested expiry time
      When a different Human principal decides Approved with target scope "billing" or "payload"
      Then the server rejects the decision
      And the approval request remains Pending

    Scenario: Approving a request with a later expiry time fails
      Given a pending approval request exists with target scope "pay" and a requested expiry time
      When a different Human principal decides Approved with a later expiry time
      Then the server rejects the decision
      And the approval request remains Pending

    Scenario: Deciding an already-decided approval request fails
      Given an approval request is already Approved
      When a Human principal invokes the decide approval verb on that request
      Then the server rejects the decision
      And the existing decision stays unchanged

    Scenario: Deciding an expired approval request fails
      Given a pending approval request has passed its expiry time
      When a Human principal invokes the decide approval verb on that request
      Then the server rejects the decision as expired

    Scenario: An approval decision fails closed when audit recording fails
      Given a pending approval request exists and the audit sink fails on write
      When a different Human principal decides Approved on that request
      Then the server fails closed and leaves the approval request Pending

  Rule: Resubmitting an approved request verifies identity, action, scope, and expiry, atomically consumes the approval once, and rejects replays

    Scenario: Original requester executes an approved action once and transitions the approval to Consumed
      Given an Approved approval request exists for an Agent requester with granted scope "pay" and a future granted expiry
      When the original Agent requester resubmits the guarded request with that approval identifier and scope "pay.charge" before granted expiry
      Then the server atomically transitions the approval request from Approved to Consumed before running the action
      And the server executes the action

    Scenario: Replaying a consumed approval identifier is rejected
      Given an approval request has already transitioned to Consumed
      When the original requester resubmits the guarded request with that consumed approval identifier
      Then the server rejects the replay without running the action

    Scenario: Resubmitting an approved request after granted expiry is rejected as Expired
      Given an Approved approval request has passed its granted expiry time
      When the original requester resubmits the guarded request with that approval identifier
      Then the server rejects the submission as Expired without running the action

    Scenario: A different requester using another caller approval identifier is rejected
      Given an Approved approval request exists for requester "agent-1"
      When requester "agent-2" resubmits the guarded request with that approval identifier
      Then the server rejects the submission without running the action
      And the approval request remains Approved

    Scenario: Resubmitting an approved request for a different action is rejected
      Given an Approved approval request exists for action "pay.charge"
      When the original requester resubmits action "pay.refund" with that approval identifier
      Then the server rejects the submission without running the action
      And the approval request remains Approved

    Scenario: Resubmitting an approved request with a scope wider than granted scope is rejected
      Given an Approved approval request exists with granted scope "pay.charge"
      When the original requester resubmits the guarded request with scope "pay" or "payload" and that approval identifier
      Then the server rejects the submission without running the action
      And the approval request remains Approved

  Rule: Both the durable promise server and the durable stream server support an optional authorizer

    Scenario: A durable promise server with no authorizer attached allows incoming requests
      Given a durable promise server runs with no authorizer attached
      When a caller sends a promise request
      Then the server allows and processes the request

    Scenario: A durable stream server with no authorizer attached allows incoming requests
      Given a durable stream server runs with no authorizer attached
      When a caller sends a stream request
      Then the server allows and processes the request

    Scenario: A durable stream server with an authorizer allows a permitted stream request
      Given a durable stream server attaches an authorizer that permits the caller
      When that caller sends a stream request
      Then the server allows and processes the request

    Scenario: A durable stream server with an authorizer denies an unauthorized stream request
      Given a durable stream server attaches an authorizer that denies the caller
      When that caller sends a stream request
      Then the server returns Deny with a non-empty reason

    Scenario: A durable stream server hides target existence from unauthorized callers
      Given a durable stream server attaches an authorizer and an audit sink
      And one stream exists and another stream identifier does not exist
      When an unauthorized caller requests the same action on both streams
      Then both calls return the exact same opaque Deny response with zero resource details
      And both recorded AuthorizationDenied audit entries contain zero target existence details

    Scenario: A durable stream server aborts a write mutation when pending audit recording fails
      Given a durable stream server attaches an authorizer and an audit sink that fails on write
      When an authorized caller executes a write stream mutation on an existing stream
      Then the server aborts the mutation and leaves stream state unchanged

  Rule: Cedar policies enforce forbid over RequireApproval over permit identically on native and WebAssembly hosts within bounds

    Scenario: A valid Cedar policy evaluates identically on native and WebAssembly hosts
      Given a Cedar authorizer enforces configured size and depth bounds
      And a valid Cedar policy fits within those bounds
      When both a native host and a WebAssembly host evaluate the same request
      Then both hosts return the same authorization decision

    Scenario: Cedar forbid overrides both RequireApproval and permit
      Given a Cedar authorizer loads matching forbid, RequireApproval, and permit rules for one action
      When an eligible principal requests that action
      Then the Cedar authorizer returns Deny

    Scenario: Cedar RequireApproval overrides permit when no forbid matches
      Given a Cedar authorizer loads matching RequireApproval and permit rules with no forbid rule
      When an eligible principal requests that action
      Then the Cedar authorizer returns RequireApproval

    Scenario: A Cedar policy with a valid approval-required annotation returns RequireApproval
      Given a Cedar authorizer loads a valid policy carrying a valid approval-required annotation
      When an eligible principal requests the annotated action
      Then the Cedar authorizer returns RequireApproval with target scope, reason, and expiry time

    Scenario: A Cedar approval annotation missing a valid target scope, reason, or expiry fails closed with Deny
      Given a Cedar authorizer loads an approval-required annotation missing a valid target scope, reason, or expiry
      When an eligible principal requests the annotated action
      Then the Cedar authorizer returns Deny with a non-empty reason

    Scenario: A Cedar policy at the exact configured size and depth boundary loads and evaluates
      Given a Cedar authorizer enforces configured maximum size and depth bounds
      When a caller loads a valid Cedar policy matching the exact size and depth limits
      Then the Cedar authorizer accepts and evaluates the policy

    Scenario: The Cedar authorizer rejects a policy exceeding the configured size bound
      Given a Cedar authorizer enforces a configured maximum policy size bound
      When a caller loads a Cedar policy larger than the configured size bound
      Then the Cedar authorizer rejects the policy as exceeding configured bounds

    Scenario: The Cedar authorizer rejects a policy exceeding the configured depth bound
      Given a Cedar authorizer enforces a configured maximum policy depth bound
      When a caller loads a Cedar policy deeper than the configured depth bound
      Then the Cedar authorizer rejects the policy as exceeding configured bounds

    Scenario: The Cedar authorizer rejects a syntactically malformed policy within size and depth bounds
      Given a Cedar authorizer enforces configured size and depth bounds
      When a caller loads a syntactically malformed Cedar policy within those bounds
      Then the Cedar authorizer rejects the policy and fails closed
```

## Verbs (actions)

| Verb | Kind | Trigger | Effect |
| --- | --- | --- | --- |
| Create task | Behaviour | A caller invokes the unified creation verb for a typed action or raw named action. | Resolves local or remote execution from override, exact rule, longest dot-delimited prefix rule, or default, validates optional scope, and creates the task. |
| Inspect routing rules | Entity | An operator reads active client or server routing rules at runtime. | Returns a consistent snapshot of current exact-name and category-prefix routing rules from that routing table without changing them. |
| Update routing rules | Entity | An operator adds or updates client or server routing rules at runtime. | Atomically updates that routing table for later creations; workers and running actions receive an error if they try. |
| Delete routing rule | Entity | An operator removes a routing rule at runtime. | Removes the named exact or prefix rule so later creations fall back to shorter prefixes or default. |
| Poll scoped tasks | Behaviour | A scoped or unscoped worker polls for claimable tasks. | Exposes exact-scope and dotted-prefix tasks to scoped workers, and only unscoped tasks to unscoped workers. |
| Lookup task by identifier | Behaviour | A worker requests or claims a task directly by identifier. | Enforces the same scope isolation boundary as polling and rejects out-of-scope, unscoped (for scoped workers), parent-scoped, or scoped (for unscoped workers) tasks. |
| Authorize request | Entity | A server boundary evaluates principal identity, audience rules, and active policy rules. | Returns `Allow`, `Deny` with a reason (recording `AuthorizationDenied` audit), or `RequireApproval` with target scope, reason, and expiry time. |
| Record audit lifecycle | Entity | A server runs an authorized `Write` or `Destructive` action. | Checks existence for existing-target mutations (skips for creation), writes `pending`, aborts on write failure, updates to `succeeded` or `failed`, and keeps `pending` plus reports errors if update fails. |
| Create approval request | Behaviour | An authorizer returns `RequireApproval` for a guarded mutation. | Blocks the mutation, records a `Pending` approval request, writes `ApprovalRequested`, publishes to `approval-requests`, leaves no orphan on failure, and returns `ApprovalRequired`. |
| Decide approval | Behaviour | A `Human` principal invokes the approval decision verb on the approval interface, server boundary, or protocol endpoint. | Always enforces `Human`, checks authorizer policy when attached, rejects self-approval, validates pending status, expiry, narrower scope/expiry, and non-empty `Denied` reason, sets `Approved` or `Denied`, and writes audit. |
| Execute with approval | Behaviour | The original requester resubmits a guarded request referencing `approval_id`. | Verifies `Approved`, `now < granted_expiry`, matching requester and action, and equal or narrower scope, atomically transitions `Approved` to `Consumed`, runs the action, and rejects replays. |
| Load Cedar policy | Entity | An operator loads a Cedar policy on a native or WebAssembly host. | Validates syntax, size, and depth against configured bounds and enforces `forbid` > `RequireApproval` > `permit` precedence with fail-closed approval annotations. |

## Scope

### Inside scope

- Unified action creation for typed actions and raw named actions with local or remote execution targeting.
- Client default execution target (local by default, configurable to remote) and strict routing precedence (override, exact name, longest dot-delimited prefix, default).
- Independent client and server routing tables, where server rules apply only when the server dispatches actions itself.
- Runtime-inspectable, runtime-updatable, and runtime-deletable shared routing rules with serialized concurrency.
- Isolation rejecting mutation attempts on shared routing rules by workers and running durable actions while allowing per-call overrides.
- Single shared scope validator enforcing optional scope syntax and configured maximum length on promise creation, worker configuration, and approval target scopes.
- Strict worker scope isolation for both scoped workers (exact and dotted prefix) and unscoped workers (unscoped only), on both polling and direct lookup by identifier.
- Lightweight authorization with principal kind (`Human`, `Agent`, `Worker`), non-empty subject identity, action kind (`Read`, `Write`, or `Destructive`), and symmetric audience (`Human`, `Agent`, `Worker`, `Any`).
- Three-way decisions (`Allow`, `Deny`, `RequireApproval`), fail-closed defaults, pre-existence checks, `AuthorizationDenied` auditing on `Deny`, and `pending` to `succeeded`/`failed` audit lifecycle (creation skips existence check; `Read` skips audit; failed post-mutation update keeps `pending` and reports error).
- Approval request lifecycle: blocking mutation without leaking existence, recording pending approval request, mandatory `ApprovalRequested` audit entry, publishing onto `approval-requests`, leaving no orphan on audit or stream failure, and returning `ApprovalRequired`.
- `Human`-only decide approval verb (always enforced even without an authorizer, checking policy when attached, rejecting self-approval) with scope/expiry narrowing, non-empty `Denied` reason, expired/decided guards, and mandatory audit entries.
- Post-approval resubmission with `approval_id`: verifying `Approved`, `now < granted_expiry`, requester, action, and scope, plus atomic `Approved` to `Consumed` transition before execution.
- Optional server-boundary authorizer on both the durable promise server and the durable stream server.
- Native and WebAssembly Cedar policy support with `forbid` > `RequireApproval` > `permit` precedence, fail-closed invalid approval annotations, and configured size, depth, and syntax validation.

### Outside scope

- External notification delivery handlers (such as Slack bots, webhook senders, or user interface panels) that subscribe to the `approval-requests` durable event stream.
- External authentication providers, token issuance, or identity federation.
- Distributed routing-rule replication across independent clusters.
- Audit log querying, retention, or external log shipping.

### One writer per fact

| Fact | Sole writer |
| --- | --- |
| Client routing table | Authorized client operator or client configuration boundary |
| Server routing table | Authorized server operator or server configuration boundary |
| Individual task execution target | Unified task creation verb |
| Promise scope | Promise creation request validated by the shared scope validator |
| Authorization decision | Configured server-boundary authorizer |
| Approval request record and stream event | Server approval boundary on `RequireApproval` (rolled back with no orphan on audit or stream failure) |
| Approval decision status (`Approved`, `Denied`, `Expired`) | Server approval boundary on `Human` decision or expiry check |
| Approval consumption status (`Consumed`) | Server approval boundary atomically before executing an approved submission |
| Audit entry | Server audit boundary for denied calls (`AuthorizationDenied`), mutations (`pending`/`succeeded`/`failed`), and approvals (`ApprovalRequested`/`ApprovalGranted`/`ApprovalDenied`) |

### Data models

| Model | Data and rules | Who controls it |
| --- | --- | --- |
| Execution target | Local execution or remote execution. Defaults to local unless the client configures remote. | Client configuration / routing rules / creation call |
| Routing rule | Maps an exact action name or a dot-delimited category prefix to local or remote execution inside either the client or server routing table. | Client or server routing table |
| Action scope | Optional text label. Non-empty when present, lowercase ASCII letters/digits/hyphens/underscores with single dots, no leading/trailing/consecutive dots, bounded length; `a.b` is narrower than `a`. | Caller or action / shared scope validator |
| Worker scope | Optional validated scope on a worker. Matches exact and dotted prefix when set, or unscoped tasks only when absent. | Worker configuration / shared scope validator |
| Principal | Caller identity carrying principal kind (`Human`, `Agent`, or `Worker`) and non-empty subject identity. | Caller context |
| Guarded action | Operation metadata declaring action kind (`Read`, `Write`, or `Destructive`) and allowed audience (`Human`, `Agent`, `Worker`, or `Any`). | Guarded action definition |
| Authorization decision | `Allow`, `Deny` with non-empty reason, or `RequireApproval` with validated target scope, non-empty reason, and expiry time. | Authorizer |
| Approval request | Record holding `approval_id`, requester, action, target scope (same grammar as `Action scope`), reason, expiry time, optional `granted_scope` and `granted_expiry`, and status (`Pending`, `Approved`, `Denied`, `Consumed`, `Expired`). | Server approval boundary |
| Approval decision | `Approved` (with `granted_scope` equal to or narrower than requested and `granted_expiry` not later than requested) or `Denied` (with non-empty reason). | Non-requester `Human` principal via decide approval verb |
| Audit entry | Record tracking `AuthorizationDenied` (caller principal, action name, reason, timestamp, zero target existence details), mutation status (`pending`, `succeeded`, `failed`), or approval event (`ApprovalRequested`, `ApprovalGranted`, `ApprovalDenied`). | Server audit boundary |
| Cedar policy | Configured limits for maximum policy size and maximum policy depth, syntax validation, `forbid` > `RequireApproval` > `permit` precedence, and valid approval annotations on native and WebAssembly hosts. | Cedar authorizer configuration |

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Consistency | One unified creation verb creates both typed actions and raw named actions with local or remote execution. |
| L2 | Determinism | Routing resolves per-call override, then exact action name, then longest dot-delimited category prefix, then default execution target. |
| L3 | Ordering | Client and server each own their own routing table, and server routing rules apply only when the server dispatches actions itself. |
| L4 | Safety | Operators inspect, update, and delete shared routing rules with serialized concurrency; workers and running durable actions receive an error on any mutation attempt. |
| L5 | Bound | One shared scope validator enforces lowercase dot-delimited syntax and configured maximum length for action scopes, worker scopes, and approval target scopes (`a.b` is narrower than `a`). |
| L6 | Safety | A scoped worker accesses only exact-scope and dotted-prefix tasks, and an unscoped worker accesses only unscoped tasks, on both polling and direct lookup. |
| L7 | Safety | Audience rules enforce `Human` (`Human` only), `Agent` (`Agent` only), `Worker` (`Worker` only), and `Any` (`Human`, `Agent`, and `Worker`) before policy evaluation. |
| L8 | Safety | Missing rules, missing principal identity, empty subject identity, malformed Cedar policies, and incomplete approval annotations always fail closed with `Deny` or rejection. |
| L9 | Ordering | Authorization runs before target existence checks, returning identical opaque `Deny` responses for existing and missing targets and recording `AuthorizationDenied` with caller principal, action name, reason, timestamp, and zero target existence details. |
| L10 | Atomicity | Existing-target `Write` and `Destructive` mutations check existence first, while creation `Write` mutations skip existence checks; both record `pending` audit first (aborting on failure), run, and transition to `succeeded` or `failed` (keeping `pending` and reporting an error if that update fails), while `Read` skips audit. |
| L11 | Atomicity | `RequireApproval` blocks the mutation without leaking existence, records a pending approval request, writes `ApprovalRequested`, publishes to `approval-requests`, returns `ApprovalRequired`, and leaves no orphaned `Pending` request if audit or stream publishing fails. |
| L12 | Safety | `Decide approval` always enforces `Human` (even with no authorizer attached), evaluates authorizer policy when attached, rejects self-approval, validates narrower scope, non-later expiry, non-empty `Denied` reason, and pending/unexpired status, and writes mandatory audit. |
| L13 | Atomicity | Approved resubmissions require `approval_id`, `status == Approved`, `now < granted_expiry`, matching requester and action, and equal or narrower scope, and atomically set `Consumed` before running the action so replays fail. |
| L14 | Completeness | Both the durable promise server and the durable stream server support an optional authorizer and allow general requests when none attaches. |
| L15 | Bound | Cedar policies evaluate identically on native and WebAssembly hosts within configured size, depth, and syntax bounds, enforce `forbid` > `RequireApproval` > `permit`, and fail closed on invalid approval annotations. |

### Must have

- One unified creation verb for typed actions and raw named actions.
- Independent client and server routing tables with runtime inspection, update, deletion, and serialized concurrency.
- One shared scope validator for action scopes, worker scopes, and approval target scopes.
- Strict scope isolation for both scoped and unscoped workers across polling and direct lookup.
- Complete symmetric audience enforcement (`Human`, `Agent`, `Worker`, `Any`), fail-closed authorization, and pending-to-final audit lifecycle.
- Approval request storage, `approval-requests` durable event stream publishing with atomic rollback on failure, `Human`-only decide approval verb with no self-approval, atomic single-use `Consumed` guard, and mandatory approval audit entries.
- Optional server-boundary authorizer on both durable promise and durable stream servers.
- Configured policy size and depth bounds, `forbid` > `RequireApproval` > `permit` precedence, and syntax/annotation validation for Cedar policies on native and WebAssembly hosts.

### Must do

- Default client execution target to local unless configured to remote.
- Enforce dot-delimited category prefix boundaries so `pay.` matches `pay.charge` and never `payload`.
- Fail closed with `Deny` when authorization rules, principal identity, subject identity, or Cedar approval annotation fields are missing or invalid.
- Evaluate authorization before checking target resource existence and record `AuthorizationDenied` (caller principal, action name, reason, timestamp, zero target existence details) on every `Deny`.
- Check target existence before `pending` audit only for existing-target mutations, skip existence checks for creation writes, and keep `pending` plus report an error if post-mutation audit update fails.
- Record an audit entry for every approval request (`ApprovalRequested`) and every approval decision (`ApprovalGranted` or `ApprovalDenied`), leaving no orphaned `Pending` request on failure.
- Verify status, expiry, requester, action, and scope on `approval_id` resubmission and atomically transition `Approved` to `Consumed` before running the action.

### Must not

- Allow workers or running durable actions to mutate shared routing rules.
- Expose out-of-scope, unscoped, or parent-scoped tasks to scoped workers, or scoped tasks to unscoped workers.
- Grant `Allow` or `RequireApproval` to any principal whose kind does not match the action audience (`Human`, `Agent`, or `Worker`).
- Allow an `Agent` or `Worker` principal to approve or deny any approval request, even when no authorizer attaches.
- Allow a `Human` requester to approve their own approval request, or accept an empty `Denied` reason.
- Execute any consumed, expired, denied, mismatched-requester, mismatched-action, or wider-scope `approval_id` submission.
- Reveal whether a target resource exists to an unauthorized caller or on `RequireApproval`.
- Leave an orphaned `Pending` approval request when `ApprovalRequested` audit recording or `approval-requests` stream publishing fails.
- Accept or evaluate a Cedar policy that exceeds configured size or depth bounds or contains invalid syntax.

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | Shared routing rules never change when a worker or running durable action overrides a single creation call or attempts a rule mutation. |
| I2 | A scoped worker never accesses an out-of-scope, unscoped, or parent-scoped task, and an unscoped worker never accesses a scoped task. |
| I3 | Narrow audiences (`Human`, `Agent`, `Worker`) always return `Deny` (never `Allow` and never `RequireApproval`) for any other principal kind, even when a policy permits it. |
| I4 | No unauthorized caller observes any difference between an existing resource and a missing resource, and every `Deny` records `AuthorizationDenied` with zero target existence details. |
| I5 | No `Write` or `Destructive` mutation runs before the server records its `pending` audit entry, and any failed post-mutation audit update preserves `pending` and reports the error. |
| I6 | Every accepted approval request always writes `ApprovalRequested` and publishes to `approval-requests` with zero orphaned `Pending` requests on failure, and every approval decision always writes `ApprovalGranted` or `ApprovalDenied`. |
| I7 | No `Agent` or `Worker` principal ever decides an approval request even without an authorizer, and no `Human` requester ever approves their own request. |
| I8 | No approved request carries a wider target scope or later expiry time than requested, no empty `Denied` reason is accepted, and no already-decided or expired request changes decision state. |
| I9 | Every `approval_id` executes at most once via an atomic `Approved` to `Consumed` transition before execution after verifying `now < granted_expiry`, requester identity, action, and scope. |
| I10 | Cedar evaluation always enforces `forbid` > `RequireApproval` > `permit` and fails closed on missing approval annotation fields, syntax errors, or bound violations on both native and WebAssembly hosts. |
