# Feature: Promise and task lifecycle

## Context

A promise is a durable record of an asynchronous operation that finishes now or later.
Each promise has a deterministic identifier (ID) seeded from its unique promise name alone (never from `version`), a unique name, a root scope, an optional `parent` reference within the same root, a `detached` flag (default `false`), an `action_name`, an immutable `version` (default `"0.0.1"` for a local taskless promise), opaque `data`, a server-computed `data_hash`, `metadata`, a verified `requester_identity` (public key), a nullable `result`, and a `deadline` (default 24 hours).
A promise exists in one of five states: `pending`, `resolved`, `rejected_failed`, `rejected_timeout`, or `rejected_cancelled`.
`result` holds the nullable outcome payload for any terminal state: success value on `resolved`, or details on `rejected_failed`, `rejected_cancelled`, or `rejected_timeout`.
Only the server sets `rejected_timeout` because the server owns the clock.

A promise can include an optional linked task named `task::{promise_name}` with a deterministic ID seeded from `task::{promise_name}` alone.
`action_name` is also stored as a separate field, so workers match `(action_name, version)` against their action registry.
A task carries an incremental `fence`, an optional `locked_by` worker public-key identity, an optional `lock_expires_at` timestamp (capped at `deadline`), and one of eight states: `pending`, `locked`, `unlocked`, `blocked`, `fulfilled`, `failed`, `expired`, or `cancelled`.
Every caller or worker proves its public-key identity by signing requests with its private key; the server verifies the signature before accepting any mutating request.
A promise with a task stays `pending` until its task reaches `fulfilled`, `failed`, `expired`, or `cancelled`.
Settling the task settles the linked promise in the same step.

The parent-child tree itself drives blocking and downward cancellation:
Creating a non-detached (`detached = false`) pending child promise under a `locked` or `blocked` parent task immediately puts the parent task in state `blocked` while preserving the owning worker's active lock (`locked_by`, `lock_expires_at`, `fence`).
A detached (`detached = true`) child never blocks its parent and is ignored by parent blocking and unblocking checks.
If the owning worker's lease expires while `blocked`, the server clears `locked_by` and `lock_expires_at` and increments `fence`, while the parent stays `blocked` until all of its children settle.
When the last pending child of a `blocked` parent settles into any terminal state, the parent returns to `locked` if an unexpired lock remains, or to `pending` (with incremented `fence`) if `locked_by` is null.
Promises stay durable by default and are not deleted on settlement.

## Scenarios

```gherkin
Feature: Promise and task lifecycle

  Rule: Creating a promise or task with an existing unique name returns the existing record when parameters match and fails when they differ

    Scenario: Creating a new taskless promise with a future deadline succeeds
      Given the durable store is ready
      When the requester calls Create promise with a unique name, action name, and future deadline
      Then the store creates one pending taskless promise with a deterministic identifier seeded from the unique name, a stored data hash, and default version
      And the requester receives a handle to that promise

    Scenario: Creating a new task with a future deadline creates both promise and task atomically
      Given the durable store is ready
      When the requester calls Create task with a unique name, action name, version, and future deadline
      Then the store atomically creates one pending promise and one linked pending task named task::{promise_name}
      And the requester receives a handle to that promise and task

    Scenario: Creating a promise or task with an existing unique name and matching parameters is idempotent
      Given a promise or task exists for the requested unique name
      When another caller repeats Create promise or Create task with the same unique name, action name, version, task shape, and data hash (even with a different or past deadline on replay)
      Then the store creates no second record
      And the caller receives the existing record unchanged

    Scenario: Creating a promise or task with an existing unique name and different parameters fails
      Given a promise exists for the requested unique name
      When another caller calls Create promise or Create task with the same unique name but a different data hash, action name, version, or task shape
      Then the store rejects the request as a parameter mismatch conflict
      And the existing record stays unchanged

    Scenario: Creating a promise or task with an existing settled unique name and matching parameters returns the settled record
      Given a resolved promise exists for the requested unique name
      When a caller calls Create promise with the same unique name and matching parameters
      Then the caller receives the existing resolved promise unchanged

  Rule: New past-deadline requests fail for Create task and resolve immediately with null result for Create promise

    Scenario: Creating a taskless promise with a past deadline resolves immediately
      Given the durable store is ready
      When the requester calls Create promise with a deadline at or before server time
      Then the promise is born in state resolved with a null result

    Scenario: Creating a task with a past deadline fails
      Given the durable store is ready
      When the requester calls Create task with a deadline at or before server time
      Then the store rejects the creation as invalid
      And no promise or task is stored

  Rule: Workers lock pending or unlocked tasks exclusively and renew before lease expiry

    Scenario: Worker locks a pending task and renews its lease
      Given a pending promise with a pending task and a future deadline
      When a matching worker locks the task with a positive lease duration
      Then the task enters state locked with incremented fence, locked_by set to the worker, and lock_expires_at capped at deadline
      And the worker renews lock_expires_at while locked_by matches, fence matches, and server time is before lock_expires_at

    Scenario: Locking or renewing a task with a zero lease duration fails unchanged
      Given a pending promise with a pending, unlocked, or locked task and a future deadline
      When a worker attempts to lock or renew the task with a zero (or negative wire) lease duration
      Then the store rejects the request as invalid
      And the task state, lock fields, and fence stay unchanged

    Scenario: Owning worker explicitly releases a locked task back to unlocked
      Given Worker A holds a locked task with matching locked_by and fence before lock_expires_at and deadline
      When Worker A explicitly releases the lock
      Then the server moves the task to unlocked, clears locked_by and lock_expires_at, and increments fence so another worker can lock it

    Scenario: Concurrent lock attempts allow only one worker to win
      Given a pending promise with a pending task and a future deadline
      When Worker A and Worker B attempt to lock the task together
      Then exactly one worker acquires state locked with locked_by set and fence incremented
      And the other worker's lock attempt fails

    Scenario: Worker locks an unlocked task after a previous lease expired
      Given an unlocked task with null locked_by and null lock_expires_at before deadline
      When Worker B locks the task with a positive lease duration
      Then the task enters state locked with locked_by set to Worker B and fence incremented

    Scenario: Worker cannot lock a blocked task
      Given a blocked task with a pending child promise under the same root
      When a worker attempts to lock the blocked task
      Then the store rejects the lock attempt
      And the task stays blocked

    Scenario: Server unlocks a locked task and increments fence when lock_expires_at passes
      Given Worker A holds a locked task with its current fence and lock_expires_at
      When server time reaches or passes lock_expires_at before deadline
      Then the server moves the task to state unlocked
      And the server clears locked_by and lock_expires_at and increments fence

  Rule: Worker writes require an active lock with matching locked_by, matching fence, and an unexpired lease

    Scenario: Stale worker renew fails immediately once lock_expires_at passes
      Given Worker A holds a locked task whose lock_expires_at has passed on the server clock before deadline
      When Worker A attempts to renew the lease with its old fence
      Then the server moves the task to unlocked, clears locked_by and lock_expires_at, increments fence, and rejects the renewal

    Scenario: Stale worker settle fails after another worker locks the task
      Given Worker A lost its lease and Worker B now holds the locked task with a newer fence
      When Worker A attempts to fulfill the task with its old fence
      Then the store rejects the settlement because locked_by and fence do not match
      And Worker B retains ownership and the promise stays pending

    Scenario: Worker cannot settle a pending or unlocked task without locking it first
      Given a pending task with its initial fence and null locked_by
      When a worker attempts to fulfill the task using that fence without locking it
      Then the store rejects the settlement because the task is not locked

    Scenario: Another worker cannot spoof a locked task using the current fence
      Given Worker A holds a locked task with its current fence
      When Worker B attempts to renew, create a child, or settle the task using Worker A's fence
      Then the store rejects the request because locked_by does not match Worker B

    Scenario: Forged or invalidly signed request claiming another actor's public key fails
      Given Worker A holds a locked task with its public key recorded in locked_by
      When another actor sends a request claiming Worker A's public key without a valid signature from Worker A's private key
      Then the server rejects the request as an invalid signature and changes no state

  Rule: Creating pending children blocks the parent while preserving its active lock, and settling the last child unblocks it

    Scenario: Creating one or more pending children marks the parent blocked while keeping the owning worker's lock
      Given Worker A holds a locked parent task with matching locked_by and fence before deadline
      When Worker A creates pending Child 1 and then pending Child 2 under the parent in the same root
      Then both children are stored linked to the parent and the parent task is in state blocked
      And Worker A retains locked_by, lock_expires_at, and fence so it can continue spawning children or renewing its lease

    Scenario: Blocked parent cannot settle while any child remains pending
      Given Worker A holds an active lock on a blocked parent task with a pending child
      When Worker A attempts to fulfill or fail the parent task
      Then the store rejects the settlement because the parent task is still blocked by pending children

    Scenario: Lease expiry while blocked clears worker ownership and keeps the parent blocked
      Given Worker A holds an active lock on a blocked parent task with a pending child
      When server time reaches or passes lock_expires_at before deadline
      Then the server clears locked_by and lock_expires_at and increments fence
      And the parent task stays blocked and cannot be locked by another worker while its child is pending

    Scenario: Settling the last pending child returns a live-locked parent to locked
      Given Worker A holds an unexpired lock on a blocked parent task whose only pending child is Child 1
      When Child 1 settles into any terminal state
      Then the parent task returns to state locked with Worker A's existing locked_by, lock_expires_at, and fence intact

    Scenario: Settling the last pending child moves an unlocked blocked parent to pending
      Given a blocked parent task with null locked_by whose only pending child is Child 1
      When Child 1 settles into resolved, rejected_failed, rejected_cancelled, or rejected_timeout
      Then the parent task moves to state pending with its fence incremented so any matching worker can lock and replay it

    Scenario: Settling one of two pending children keeps the parent blocked until both settle
      Given a blocked parent task with pending Child 1 and pending Child 2
      When Child 1 settles while Child 2 is still pending
      Then the parent task stays blocked until Child 2 also settles

    Scenario: Creating an already-settled child does not block the parent
      Given Worker A holds a locked parent task before deadline
      When Worker A creates a taskless child with a past deadline (born resolved) or replays an already-settled child
      Then the parent task stays locked with Worker A and does not enter state blocked

    Scenario: Creating a detached child does not block the parent
      Given Worker A holds a locked parent task before deadline
      When Worker A creates a pending child promise with detached set to true under the parent
      Then the detached child is stored in state pending
      And the parent task stays locked with Worker A and can settle while the detached child remains pending

    Scenario: Stale worker cannot create a child under a parent task
      Given Worker A lost its lock on Parent P
      When Worker A attempts to create a child promise under Parent P with its old fence
      Then the store rejects the child creation and stores no child promise

    Scenario: Parent task cannot create a child under a different root or create a parent cycle
      Given Worker A holds a locked parent task under Root A
      When Worker A attempts to link a child with a different root or self-parent
      Then the store rejects the request as invalid

  Rule: Taskless promises settle with matching version and task-backed promises settle only through their locked task

    Scenario: Caller settles a taskless promise into resolved with matching version
      Given a pending taskless promise with its version before deadline
      When the caller resolves the promise with matching version and a success result
      Then the promise enters state resolved with that result

    Scenario: Caller settles a taskless promise into rejected_failed with failure details
      Given a pending taskless promise with its version before deadline
      When the caller fails the promise with matching version and failure details
      Then the promise enters state rejected_failed with those failure details in result

    Scenario: Taskless promise rejects settlement with a mismatched version
      Given a pending taskless promise with version "0.0.1"
      When a caller attempts to resolve the promise with version "0.0.2"
      Then the store rejects the settlement as a version mismatch
      And the promise stays pending

    Scenario: Task-backed promise rejects direct taskless settlement
      Given a pending promise with a task
      When a caller attempts to settle the promise directly without a locked task
      Then the store rejects the settlement
      And the promise and task stay unchanged

    Scenario: Owning worker fulfills a locked task
      Given Worker A holds a locked task with matching locked_by, fence, and version before deadline
      When Worker A fulfills the task with a result
      Then the task enters state fulfilled with null locked_by and null lock_expires_at
      And the linked promise enters state resolved with that result in the same step

    Scenario: Owning worker fails a locked task
      Given Worker A holds a locked task with matching locked_by, fence, and version before deadline
      When Worker A fails the task with failure details
      Then the task enters state failed with null locked_by and null lock_expires_at
      And the linked promise enters state rejected_failed with those failure details in result in the same step

  Rule: Settled promises are permanent and stay durable, returning AlreadySettled on later settle or cancel attempts

    Scenario: Settling an already settled promise returns AlreadySettled without modifying state
      Given a promise is already in state resolved with its stored result
      When a caller attempts to settle or fail the same promise again
      Then the store writes nothing and returns AlreadySettled carrying the existing resolved promise
      And the settled promise remains readable in the store

  Rule: Only the server times out overdue promises and once deadline passes every mutation fails

    Scenario: Client cannot directly set rejected_timeout
      Given a pending promise with a future deadline
      When a client attempts to settle the promise as rejected_timeout
      Then the store rejects the request as invalid
      And the promise stays pending

    Scenario: Overdue promise times out and rejects any late mutation
      Given a pending promise with a locked task whose deadline has passed on the server clock
      When a worker or caller attempts to lock, renew, create a child, cancel, or settle the overdue promise or task
      Then the server marks the task expired with null lock fields and incremented fence and marks the promise rejected_timeout
      And the late mutation fails with an error

    Scenario: Pending, unlocked, or blocked overdue task expires when deadline passes
      Given a pending promise with a pending, unlocked, or blocked task whose deadline has passed on the server clock
      When the server processes deadline expiry
      Then the server marks the task expired with null lock fields and incremented fence and marks the promise rejected_timeout

  Rule: Only the recorded requester or owning worker can cancel, cascading downward to pending descendants only

    Scenario: Requester cancels a parent promise and cascades downward to pending descendants only
      Given the requester created Parent P with pending Child 1 and already-resolved Child 2 under the same root
      When the requester explicitly cancels Parent P
      Then the server sets Parent P and Child 1 to rejected_cancelled (and their tasks to cancelled with cleared lock fields and incremented fences)
      And already-resolved Child 2 stays resolved unchanged
      And any running worker's next renew, child create, or settle on Parent P or Child 1 fails

    Scenario: Cancelling a child leaves its parent and siblings intact and helps unblock the parent
      Given a blocked Parent P with pending Child 1 and already-resolved Child 2
      When the requester cancels Child 1
      Then Child 1 enters rejected_cancelled (and any task cancelled) while Parent P and Child 2 are not cancelled
      And because no pending children remain under Parent P, Parent P unblocks and can read Child 1's rejected_cancelled outcome

    Scenario: Owning worker cancels its own locked or blocked task
      Given Worker A holds an active lock on a task with matching locked_by and fence before deadline
      When Worker A explicitly cancels the task
      Then the server sets the promise to rejected_cancelled, sets the task to cancelled, clears lock fields, increments fence, and cascades downward to any pending descendants

    Scenario: Unauthorized caller cannot cancel another requester's promise
      Given the requester created a promise with a locked task
      When an unrelated caller attempts to cancel the promise
      Then the store rejects the cancellation
      And the task stays locked and the promise stays pending

    Scenario: Cancelling an already settled promise returns AlreadySettled
      Given a promise is already in state resolved
      When the requester attempts to cancel the promise
      Then the store writes nothing and returns AlreadySettled carrying the existing resolved promise
```

## Verbs (actions)

| Verb | Kind | Trigger | Effect |
| --- | --- | --- | --- |
| Create promise | Behaviour | A signed requester initiates a taskless durable promise (root or child under an actively locked/blocked parent in the same root). | If `unique_name` exists, compares `action_name`, `version`, taskless shape, and `data_hash`: returns existing promise when matching, or rejects as conflict when differing. Otherwise creates one pending taskless promise (or resolves immediately if `deadline <= server_now`), and marks any parent `blocked` if pending and non-detached. |
| Create task | Behaviour | A signed requester initiates a task-backed durable operation (root or child under an actively locked/blocked parent in the same root). | If `unique_name` exists, compares `action_name`, `version`, task-backed shape, and `data_hash`: returns existing record when matching, or rejects as conflict when differing. Rejects `deadline <= server_now` for new tasks. Otherwise atomically creates one pending promise and one linked pending task (`task::{promise_name}`), and marks any parent `blocked` if non-detached. |
| Lock task | Entity | A worker matching `(action_name, version)` claims a `pending` or `unlocked` task before `deadline`. | Sets `status = locked`, sets `locked_by`, sets `lock_expires_at` (positive duration capped at `deadline`), and increments `fence`. |
| Renew lease | Entity | The owning worker (`locked` or `blocked`) heartbeats with a positive duration before `lock_expires_at` and `deadline`. | Extends `lock_expires_at` (capped at `deadline`) when `locked_by` and `fence` match; rejects zero or negative wire durations unchanged. |
| Release lock | Entity | The owning worker (`locked` or `blocked`) voluntarily releases ownership before `lock_expires_at` and `deadline`. | Clears `locked_by` and `lock_expires_at` and increments `fence`; moves `locked -> unlocked` while keeping `blocked -> blocked`. |
| Expire lease | Entity | `server_now >= lock_expires_at` (before `deadline`) for a task with non-null `locked_by`. | Clears `locked_by` and `lock_expires_at` and increments `fence`; moves `locked -> unlocked` while keeping `blocked -> blocked`. |
| Unblock parent | Entity | The last still-pending child of a `blocked` parent task reaches any terminal state (`resolved`, `rejected_failed`, `rejected_cancelled`, `rejected_timeout`). | Moves parent `blocked -> locked` (if `locked_by` is non-null and unexpired) or `blocked -> pending` with incremented `fence` (if `locked_by` is null). |
| Settle taskless promise | Behaviour | A caller with matching `version` finishes a pending taskless promise before `deadline`. | Moves promise permanently to `resolved` or `rejected_failed` with `result`; triggers `Unblock parent` if it was the last pending child; returns `AlreadySettled` if already terminal. |
| Settle task | Behaviour | The owning worker holds `status == locked` (no pending children), matching `locked_by`, `fence`, and `version` before `lock_expires_at` and `deadline`. | Moves task to `fulfilled` or `failed`, clears lock fields, moves linked promise to `resolved` or `rejected_failed` with `result`, and triggers `Unblock parent` if applicable, all in one step. |
| Cancel promise | Behaviour | The recorded requester (or owning worker with active lock) explicitly cancels before `deadline`. | Sets target promise and all still-pending descendants to `rejected_cancelled` (and their tasks to `cancelled` with cleared lock fields and incremented fences), leaves already-settled descendants unchanged, and triggers `Unblock parent` on the target's parent if applicable. |
| Expire deadline | Behaviour | `server_now >= deadline` for a pending promise. | Sets promise `rejected_timeout`, sets any linked task `expired`, clears lock fields, increments `fence`, and triggers `Unblock parent` if applicable. |

## Scope

This feature owns the promise and task lifecycle inside the durable store.
It relies on a server-owned clock for `deadline` and `lock_expires_at`.
Intent-scoped naming syntax (`root.child::sub_child`), attached documents (`document_blob` and `document_metadata`), optional retention pruning of old settled root trees, remote transports, proc macros, and `TaskContext` helpers belong to later stories.

### Data models

| Model | Data and rules | Who controls it |
| --- | --- | --- |
| Promise | Deterministic ID seeded from `unique_name` alone (never from `version`), `unique_name`, `root_scope`, optional `parent` reference (same root, acyclic), `detached` flag (default `false`; detached children never block their parent), `action_name`, immutable `version` (default `"0.0.1"` for local taskless promises), opaque `data`, `data_hash` (computed by the server directly from received opaque `data` bytes without parsing), `metadata`, `requester_identity` (verified public key), nullable `result` (holds the outcome payload for `resolved`, `rejected_failed`, `rejected_cancelled`, or `rejected_timeout`), `deadline` (default 24 hours), and `status` (`pending`, `resolved`, `rejected_failed`, `rejected_timeout`, `rejected_cancelled`). Aggregate root; created once and settled once. | Durable store |
| Task | Optional linked record named `task::{promise_name}` with a deterministic ID seeded from `task::{promise_name}` alone, `status` (`pending`, `locked`, `unlocked`, `blocked`, `fulfilled`, `failed`, `expired`, `cancelled`), incremental `fence`, optional `locked_by` (verified worker public key), and optional `lock_expires_at` (capped at `deadline`). Shares `action_name`, `version`, `requester_identity`, `deadline`, and `result` with its linked Promise. | Durable store |

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Idempotence | Lookup by `unique_name` runs first: if a record exists (pending or settled) and `action_name`, `version`, task shape, and `data_hash` match, `Create promise` or `Create task` returns the existing record unchanged; if any of those differ, the call fails as a conflict. |
| L2 | Bound | `Create task` fails for a new task when `deadline <= server_now`; `Create promise` immediately resolves a new taskless promise with a null `result` when `deadline <= server_now`. |
| L3 | Monotone | A task `fence` strictly increases on every `Lock task`, `Release lock`, `Expire lease`, `Unblock parent` (when moving `blocked -> pending`), `Cancel promise`, and `Expire deadline`. |
| L4 | Ordering | Worker task writes require matching `locked_by == my_name`, `fence == my_fence`, `server_now < lock_expires_at`, and `server_now < deadline`: `Renew lease`, `Release lock`, child `Create promise` / `Create task`, and worker `Cancel promise` require `status` in `{locked, blocked}`, while `Settle task` requires `status == locked` (zero pending non-detached children); every lease duration must be strictly greater than zero (zero or negative wire duration fails unchanged). |
| L5 | Freeze | Once a promise reaches any terminal state, its state and `result` never change; any later settle or cancel writes nothing and returns `AlreadySettled` with the existing record. |
| L6 | Linkage | A task-backed promise rejects direct taskless settlement and is settled if and only if its task is in the matching terminal state (`fulfilled`/`resolved`, `failed`/`rejected_failed`, `expired`/`rejected_timeout`, `cancelled`/`rejected_cancelled`). |
| L7 | Authority | Only the server can transition a promise to `rejected_timeout` and a task to `expired`; once `server_now >= deadline`, every mutating operation triggers expiry and rejects the mutation. |
| L8 | Authority | Every mutating request must carry a valid signature proving the caller's public-key identity (`requester_identity` or `locked_by`); only the recorded `requester_identity` or the owning worker with an active lock can cancel a promise, cascading downward to all still-pending descendants without cancelling its parent or siblings. |
| L9 | Linkage | A non-terminal task is in state `blocked` if and only if at least one non-detached (`detached = false`) direct child promise under it is `pending`; creating a non-detached pending child under a parent requires an active lock on the parent and same-root acyclic lineage, detached children (`detached = true`) never block their parent, and settling the last non-detached pending child returns the parent to `locked` (if an unexpired lock remains) or `pending` (with incremented `fence`). |
| L10 | Atomicity | A failed create, lock, renew, cancel, or settle leaves no partial state change. |

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | At most one promise exists for any `unique_name`, with its ID seeded from `unique_name` alone and any linked task ID seeded from `task::{promise_name}` alone. |
| I2 | A settled promise never returns to `pending` and never changes its terminal state or `result`. |
| I3 | A task without a linked promise never exists. |
| I4 | A promise with a task is `pending` if and only if its task is `pending`, `locked`, `unlocked`, or `blocked`. |
| I5 | `locked_by` and `lock_expires_at` are non-null only when `task.status` is `locked` (always non-null) or `blocked` (optional), and always null in `pending`, `unlocked`, and terminal states; when non-null, `lock_expires_at <= deadline`. |
| I6 | A `blocked` task is never lockable by another worker while any non-detached direct child promise under it remains `pending`. |
| I7 | Every parent-child link connects two distinct promises within the same root and forms an acyclic tree. |
| I8 | Promises are never deleted on settlement and remain readable in the durable store. |
