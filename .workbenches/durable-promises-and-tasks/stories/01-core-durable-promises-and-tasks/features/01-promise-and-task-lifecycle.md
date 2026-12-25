# Feature: Promise and task lifecycle

## Context

A promise is a durable record of an asynchronous operation that finishes now or later.
Each promise has a deterministic identifier (ID) seeded from its unique promise name alone (never from `version`), a unique name, a root scope, an `action_name`, an immutable `version` (default `"0.0.1"` for a local taskless promise), opaque data, metadata, a requester identity, a nullable `result`, and a `deadline` (default 24 hours).
A promise exists in one of five states: `pending`, `resolved`, `rejected_failed`, `rejected_timeout`, or `rejected_cancelled`.
`result` holds the nullable outcome payload for any terminal state: success value on `resolved`, or details on `rejected_failed`, `rejected_cancelled`, or `rejected_timeout`.
Only the server sets `rejected_timeout` because the server owns the clock.

A promise can include an optional linked task named `task::{promise_name}` with a deterministic ID seeded from `task::{promise_name}` alone.
`action_name` is also stored as a separate field, so workers match `(action_name, version)` against their action registry.
A task carries an incremental `fence`, an optional `locked_by` worker name, an optional `lock_expires_at` timestamp (capped at `deadline`), and one of eight states: `pending`, `locked`, `unlocked`, `blocked`, `fulfilled`, `failed`, `expired`, or `cancelled`.
A promise with a task stays `pending` until its task reaches `fulfilled`, `failed`, `expired`, or `cancelled`.
Settling the task settles the linked promise in the same step.

Only a promise with a task can register a durable wait on another promise.
A task can wait only on a different promise within the same root without forming a wait cycle.
Promises stay durable by default and are not deleted on settlement.

## Scenarios

```gherkin
Feature: Promise and task lifecycle

  Rule: Creating a promise with an existing unique name returns the existing promise when parameters match and fails when they differ

    Scenario: Creating a new promise with a future deadline succeeds
      Given the durable store is ready
      When the requester creates a taskless promise with a unique name, action name, and future deadline
      Then the store creates one pending promise with a deterministic identifier seeded from the unique name, a stored data hash, and default version
      And the requester receives a handle to that promise

    Scenario: Creating a promise with an existing unique name and matching parameters is idempotent
      Given a promise exists for the requested unique name
      When another caller creates a promise with the same unique name, action name, version, task shape, and data hash (even with a different or past deadline on replay)
      Then the store creates no second promise
      And the caller receives the existing promise unchanged

    Scenario: Creating a promise with an existing unique name and different parameters fails
      Given a promise exists for the requested unique name
      When another caller creates a promise with the same unique name but a different data hash, action name, version, or task shape
      Then the store rejects the request as a parameter mismatch conflict
      And the existing promise stays unchanged

    Scenario: Creating a promise with an existing settled unique name and matching parameters returns the settled record
      Given a resolved promise exists for the requested unique name
      When a caller creates a promise with the same unique name and matching parameters
      Then the caller receives the existing resolved promise unchanged

  Rule: New past-deadline promises fail when task-backed and resolve immediately with null result when taskless

    Scenario: Creating a taskless promise with a past deadline resolves immediately
      Given the durable store is ready
      When the requester creates a taskless promise with a deadline at or before server time
      Then the promise is born in state resolved with a null result

    Scenario: Creating a promise with a task and a past deadline fails
      Given the durable store is ready
      When the requester attempts to create a promise with a task and a deadline at or before server time
      Then the store rejects the creation as invalid
      And no promise or task is stored

  Rule: Workers lock pending or unlocked tasks exclusively and renew before lease expiry

    Scenario: Worker locks a pending task and renews its lease
      Given a pending promise with a pending task and a future deadline
      When a matching worker locks the task with a positive lease duration
      Then the task enters state locked with incremented fence, locked_by set to the worker, and lock_expires_at capped at deadline
      And the worker renews lock_expires_at while status is locked, locked_by matches, fence matches, and server time is before lock_expires_at

    Scenario: Locking a task with a zero lease duration fails without locking it
      Given a pending promise with a pending or unlocked task and a future deadline
      When a worker attempts to lock the task with a zero (or negative wire) lease duration
      Then the store treats the lease duration as expired and rejects the lock as invalid
      And the task stays pending or unlocked with its fence unchanged

    Scenario: Renewing a locked task with a zero lease duration immediately unlocks it
      Given Worker A holds a locked task with matching locked_by and fence before deadline
      When Worker A renews the lease with a zero (or negative wire) lease duration
      Then the server treats the lease as immediately expired, moves the task to unlocked, clears locked_by and lock_expires_at, and increments fence
      And the server returns a lease-expired error so another worker can lock the task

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
      Given a blocked task awaiting a pending promise in the same root
      When a worker attempts to lock the blocked task
      Then the store rejects the lock attempt
      And the task stays blocked with null locked_by and null lock_expires_at

    Scenario: Server unlocks a task and increments fence when lock_expires_at passes
      Given Worker A holds a locked task with its current fence and lock_expires_at
      When server time reaches or passes lock_expires_at before deadline
      Then the server moves the task to state unlocked
      And the server clears locked_by and lock_expires_at and increments fence

  Rule: Worker writes require state locked, matching locked_by, matching fence, and an unexpired lease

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
      When Worker B attempts to renew or settle the task using Worker A's fence
      Then the store rejects the request because locked_by does not match Worker B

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
      When a worker or caller attempts to lock, renew, await, cancel, or settle the overdue promise or task
      Then the server marks the task expired with null lock fields and incremented fence and marks the promise rejected_timeout
      And the late mutation fails with an error

    Scenario: Pending or unlocked overdue task expires when deadline passes
      Given a pending promise with a pending or unlocked task whose deadline has passed on the server clock
      When the server processes deadline expiry
      Then the server marks the task expired with incremented fence and marks the promise rejected_timeout

  Rule: Only the recorded requester or owning locked worker can cancel, targeting only that promise

    Scenario: Requester cancels a locked task immediately without cascading to children
      Given the requester created a parent promise with a locked task and a pending child promise under the same root
      When the requester explicitly cancels the parent promise
      Then the server immediately sets the parent promise to rejected_cancelled, sets its task to cancelled, clears lock fields, and increments fence
      And the pending child promise stays pending
      And the running worker's next renew or settle fails

    Scenario: Owning locked worker cancels its own task
      Given Worker A holds a locked task with matching locked_by and fence before deadline
      When Worker A explicitly cancels the task
      Then the server sets the promise to rejected_cancelled, sets the task to cancelled, clears lock fields, and increments fence

    Scenario: Unauthorized caller cannot cancel another requester's promise
      Given the requester created a promise with a locked task
      When an unrelated caller attempts to cancel the promise
      Then the store rejects the cancellation
      And the task stays locked and the promise stays pending

    Scenario: Cancelling an already settled promise returns AlreadySettled
      Given a promise is already in state resolved
      When the requester attempts to cancel the promise
      Then the store writes nothing and returns AlreadySettled carrying the existing resolved promise

  Rule: Only a locked task can atomically await a distinct same-root promise without forming a cycle

    Scenario: Locked task blocks on a pending same-root promise and returns to pending on any terminal state
      Given Worker A holds a locked parent task and a pending child promise exists under the same root
      When Worker A awaits the pending child promise
      Then in one atomic step the parent task enters state blocked, clears locked_by and lock_expires_at, increments fence, and records the wait edge while its promise stays pending
      And when the child promise settles into resolved, rejected_failed, rejected_cancelled, or rejected_timeout, the parent task returns to state pending with fence incremented

    Scenario: Multiple blocked tasks awaiting the same promise all return to pending on settlement
      Given Task A and Task B under the same root are both blocked waiting on pending Promise C
      When Promise C reaches any terminal state
      Then both Task A and Task B return to state pending with their fences incremented and their wait edges removed

    Scenario: Locked task awaiting an already settled promise continues immediately
      Given Worker A holds a locked parent task and a settled child promise exists under the same root
      When Worker A awaits the settled child promise
      Then the parent task stays locked with Worker A and does not enter state blocked
      And Worker A receives the settled child promise immediately

    Scenario: Taskless promise cannot register a durable wait
      Given a pending taskless promise and another pending promise under the same root
      When a caller attempts to register a durable wait from the taskless promise
      Then the store rejects the wait as invalid

    Scenario: Locked task cannot await itself
      Given Worker A holds a locked task
      When Worker A attempts to await the task's own promise
      Then the store rejects the wait as invalid
      And the task stays locked

    Scenario: Locked task cannot await a promise under a different root
      Given Worker A holds a locked task under Root A and a pending promise exists under Root B
      When Worker A attempts to await the promise under Root B
      Then the store rejects the wait as invalid
      And no wait edge is recorded

    Scenario: Locked task cannot create a wait cycle of any depth
      Given Task A under Root R is blocked waiting on Task B under Root R and Worker B holds Task B locked
      When Worker B attempts to await Task A
      Then the store rejects the wait as a cycle error
      And Task B stays locked with no cycle edge recorded

    Scenario: Blocked task times out when its deadline passes
      Given a blocked task awaiting a pending promise in the same root
      When server time reaches or passes the blocked task's promise deadline
      Then the server marks the task expired with incremented fence, removes its wait edge, and marks its promise rejected_timeout
```

## Verbs (actions)

| Verb | Kind | Trigger | Effect |
| --- | --- | --- | --- |
| Create promise | Behaviour | A requester initiates a durable operation with or without a task. | If `unique_name` exists, compares `action_name`, `version`, task shape, and `data_hash`: returns existing promise when matching, or rejects as conflict when differing. Otherwise creates one pending promise (and optional task), or resolves immediately if taskless with `deadline <= server_now`. |
| Lock task | Entity | A worker matching `(action_name, version)` claims a `pending` or `unlocked` task before `deadline`. | Sets `status = locked`, sets `locked_by`, sets `lock_expires_at` (positive duration capped at `deadline`), and increments `fence`. |
| Renew lease | Entity | The owning locked worker heartbeats before `lock_expires_at` and `deadline`. | Extends `lock_expires_at` (capped at `deadline`) when `status == locked`, `locked_by` matches, and `fence` matches. |
| Expire lease | Entity | `server_now >= lock_expires_at` (before `deadline`) for a `locked` task. | Sets `status = unlocked`, clears `locked_by` and `lock_expires_at`, and increments `fence`. |
| Await promise | Behaviour | The owning locked worker awaits a distinct same-root promise before `lock_expires_at` and `deadline`. | Atomically returns target if settled, rejects self/cross-root/cycle waits, or moves task `locked -> blocked`, clears lock fields, increments `fence`, and records the wait edge. |
| Unblock task | Entity | An awaited promise reaches any terminal state (`resolved`, `rejected_failed`, `rejected_cancelled`, `rejected_timeout`). | Removes satisfied wait edges and moves each waiting `blocked` task to `pending` with `fence` incremented. |
| Settle taskless promise | Behaviour | A caller with matching `version` finishes a pending taskless promise before `deadline`. | Moves promise permanently to `resolved` or `rejected_failed` with `result`; returns `AlreadySettled` if already terminal. |
| Settle task | Behaviour | The owning locked worker with matching `locked_by`, `fence`, and `version` finishes before `lock_expires_at` and `deadline`. | Moves task to `fulfilled` or `failed`, clears lock fields, and moves linked promise to `resolved` or `rejected_failed` with `result` in the same step. |
| Cancel promise | Behaviour | The recorded requester (or owning locked worker) explicitly cancels before `deadline`. | Cancels only the target promise (`rejected_cancelled`) and its task (`cancelled`), clears lock fields, removes wait edges, and increments `fence`. |
| Expire deadline | Behaviour | `server_now >= deadline` for a pending promise. | Sets promise `rejected_timeout`, sets any linked task `expired`, clears lock fields, removes wait edges, and increments `fence`. |

## Scope

This feature owns the promise and task lifecycle inside the durable store.
It relies on a server-owned clock for `deadline` and `lock_expires_at`.
Intent-scoped naming syntax (`root.child::sub_child`), attached documents (`document_blob` and `document_metadata`), optional retention pruning of old settled root trees, remote transports, proc macros, and `TaskContext` helpers belong to later stories.

### Data models

| Model | Data and rules | Who controls it |
| --- | --- | --- |
| Promise | Deterministic ID seeded from `unique_name` alone (never from `version`), `unique_name`, `root_scope`, `action_name`, immutable `version` (default `"0.0.1"` for local taskless promises), opaque `data`, `data_hash` (computed by the server directly from the received opaque `data` bytes without parsing), `metadata`, `requester_identity`, nullable `result` (holds the outcome payload for `resolved`, `rejected_failed`, `rejected_cancelled`, or `rejected_timeout`), `deadline` (default 24 hours), and `status` (`pending`, `resolved`, `rejected_failed`, `rejected_timeout`, `rejected_cancelled`). Aggregate root; created once and settled once. | Durable store |
| Task | Optional linked record named `task::{promise_name}` with a deterministic ID seeded from `task::{promise_name}` alone, `status` (`pending`, `locked`, `unlocked`, `blocked`, `fulfilled`, `failed`, `expired`, `cancelled`), incremental `fence`, optional `locked_by`, and optional `lock_expires_at` (capped at `deadline`). Shares `action_name`, `version`, `requester_identity`, `deadline`, and `result` with its linked Promise. | Durable store |
| Wait dependency | Directed edge from a `blocked` task to an awaited promise within the same root. Forms a Directed Acyclic Graph (DAG) and is removed on unblock, cancel, or deadline expiry. | Durable store |

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Idempotence | Lookup by `unique_name` runs first: if a promise exists (pending or settled) and `action_name`, `version`, task shape, and `data_hash` match, `Create promise` returns the existing record unchanged; if any of those differ, `Create promise` rejects the call as a conflict. |
| L2 | Bound | Creating a new task-backed promise with `deadline <= server_now` fails; creating a new taskless promise with `deadline <= server_now` immediately resolves it with a null `result`. |
| L3 | Monotone | A task `fence` strictly increases on every `Lock task`, `Expire lease`, `Await promise` (when blocking), `Unblock task`, `Cancel promise`, and `Expire deadline`. |
| L4 | Ordering | Worker task writes (`Renew lease`, `Await promise`, `Settle task`, and worker `Cancel promise`) succeed only when `status == locked`, `locked_by == my_name`, `fence == my_fence`, `server_now < lock_expires_at`, and `server_now < deadline`; a positive lease duration is required (zero or negative wire duration on `Lock task` fails unchanged, and on `Renew lease` immediately moves `locked -> unlocked` with incremented `fence` and returns a lease-expired error). |
| L5 | Freeze | Once a promise reaches any terminal state, its state and `result` never change; any later settle or cancel writes nothing and returns `AlreadySettled` with the existing record. |
| L6 | Linkage | A task-backed promise rejects direct taskless settlement and is settled if and only if its task is in the matching terminal state (`fulfilled`/`resolved`, `failed`/`rejected_failed`, `expired`/`rejected_timeout`, `cancelled`/`rejected_cancelled`). |
| L7 | Authority | Only the server can transition a promise to `rejected_timeout` and a task to `expired`; once `server_now >= deadline`, every mutating operation triggers expiry and rejects the mutation. |
| L8 | Authority | Only the recorded `requester_identity` or the owning locked worker can cancel a promise; cancellation affects only the target promise and immediately clears lock fields and increments `fence`. |
| L9 | Bound | Only a locked task-backed promise can register a durable wait, and only on a distinct promise within the same root without creating a wait cycle; checking settlement and blocking occur in one atomic step. |
| L10 | Atomicity | A failed create, lock, renew, await, cancel, or settle leaves no partial state change. |

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | At most one promise exists for any `unique_name`, with its ID seeded from `unique_name` alone and any linked task ID seeded from `task::{promise_name}` alone. |
| I2 | A settled promise never returns to `pending` and never changes its terminal state or `result`. |
| I3 | A task without a linked promise never exists. |
| I4 | A promise with a task is `pending` if and only if its task is `pending`, `locked`, `unlocked`, or `blocked`. |
| I5 | Both `locked_by` and `lock_expires_at` are non-null if and only if `task.status == locked`, and `lock_expires_at <= deadline`. |
| I6 | A `blocked` task is never lockable by a worker until its awaited promise reaches a terminal state and moves it to `pending`. |
| I7 | All wait dependencies connect distinct promises within the same root and form a Directed Acyclic Graph (DAG) with no cycles. |
| I8 | Promises are never deleted on settlement and remain readable in the durable store. |
