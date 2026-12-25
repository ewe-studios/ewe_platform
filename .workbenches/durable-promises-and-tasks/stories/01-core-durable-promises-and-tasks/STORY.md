# Core durable promises and tasks

## Product goals

- `../../GOAL.md`

## Context

A promise is a durable record of an asynchronous operation that finishes now or later.
Each promise has a deterministic identifier (ID) seeded from its unique promise name alone (never from `version`), an intent-scoped unique name, an `action_name`, an immutable `version` (default `"0.0.1"` for a local taskless promise), opaque data, metadata, a requester identity, a nullable `result`, and a `deadline` (default 24 hours).
A promise has five states: `pending`, `resolved`, `rejected_failed`, `rejected_timeout`, and `rejected_cancelled`.
`result` holds the nullable outcome payload for any terminal state: success value on `resolved`, or details on `rejected_failed`, `rejected_cancelled`, or `rejected_timeout`.
Only the server sets `rejected_timeout` because the server owns the clock.

A promise exists with or without a task.
A task is an optional linked record named `task::{promise_name}` with a deterministic ID seeded from `task::{promise_name}` alone.
Its `action_name` is also stored as a separate field, so workers match `(action_name, version)` against their action registry before locking work.
A task has an incremental `fence`, an optional `locked_by` worker name, an optional `lock_expires_at` timestamp (capped at `deadline`), and eight states: `pending`, `locked`, `unlocked`, `blocked`, `fulfilled`, `failed`, `expired`, and `cancelled`.
A promise with a task stays `pending` until its task settles into `fulfilled`, `failed`, `expired`, or `cancelled`.
Task settlement settles the linked promise in the same step.

A local taskless promise executes where its originator calls it and settles with matching `version`.
Promises stay durable by default and are not deleted when they settle.

## Rust runtime

Unconfirmed

## Owner's outcome

As an application developer, I want to durably create promises with or without tasks and settle them safely from any worker.
Every promise guarantees eventual settlement by explicit completion or by server timeout when its deadline expires.

## Start

The durable promise and task store is ready.
No promise exists yet for the requested unique name.

## Behaviours

- B1: A caller creates a promise with or without a task and receives a promise handle.
- B2: A second caller creates the same unique name with matching parameters (`action_name`, `version`, task shape, and `data` hash) and receives the existing promise unchanged; mismatched parameters fail immediately.
- B3: A caller creates a taskless promise with a past deadline and receives a `resolved` promise with a null result.
- B4: A caller attempts to create a promise with a task and a past deadline, and the system rejects the request.
- B5: A worker matching `(action_name, version)` locks a `pending` or `unlocked` task with `locked_by`, `lock_expires_at`, and incremented `fence`, and renews before expiry.
- B6: When `server_now >= lock_expires_at`, the server moves a `locked` task to `unlocked`, clears `locked_by` and `lock_expires_at`, and increments `fence`.
- B7: A stale or non-owning worker tries to renew, await, cancel, or settle with an outdated fence or wrong `locked_by`, and the system rejects the write.
- B8: A locked task awaits a pending promise in the same root, enters `blocked` (clearing `locked_by` and `lock_expires_at` and incrementing `fence`), and returns to `pending` when that promise reaches any terminal state.
- B9: A locked task awaits an already-settled promise and receives the settled result immediately without blocking.
- B10: A task attempts to await itself, a promise in another root, or a promise that forms a wait cycle, and the system rejects the wait.
- B11: A promise settles once ever into its terminal state; any later settle or cancel attempt writes nothing and returns `AlreadySettled` with the existing record.
- B12: The recorded requester or the owning locked worker cancels a promise immediately, marking the promise `rejected_cancelled`, marking any task `cancelled`, and incrementing `fence`.
- B13: Once `server_now >= deadline`, every mutating operation triggers `rejected_timeout` (and `expired` for a task) and rejects the mutation.

## Examples

The examples extracted from the owner during the conversation, written in the owner's terms.

### Example: Create, run, wait, and settle durable work

I create an execution that promises some task will finish at some point in time and receive a normal promise.
The promise hides whether execution runs locally or remotely.
A worker matching `(action_name, version)` locks the task with `locked_by`, `lock_expires_at`, and `fence`, and renews `lock_expires_at` before expiry.
When the task awaits another promise in the same root, the waiting execution enters `blocked` and drops local state until the awaited promise settles.
When the awaited promise reaches any terminal state, the waiting task returns to `pending` so any matching worker can lock it and continue until it fulfills the task and resolves the promise.

#### Narratives

1. A caller creates a promise with a task and a future deadline.
2. A worker locks the task, sets `locked_by`, `lock_expires_at`, and `fence`, and records them locally.
3. The worker renews `lock_expires_at` while `status == locked`, `locked_by` matches, and `fence` matches.
4. The task awaits a pending promise in the same root and enters `blocked` with `locked_by` and `lock_expires_at` cleared and `fence` incremented.
5. The awaited promise settles, and the system returns the waiting task to `pending`.
6. A matching worker locks the task, finishes the work, and settles the task to `fulfilled` and the promise to `resolved`.

#### Activities

- Start durable work: caller creates the promise with a task; server stores the record and returns the promise handle.
- Claim and protect work: worker locks the task with `locked_by`, `lock_expires_at`, and `fence`; worker renews the lease before expiry.
- Wait on another promise: task awaits a same-root promise; task blocks while pending; awaited promise settles; task returns to `pending`.
- Finish work: worker settles the task and promise together with matching lock ownership and fence.

### Example: Recover from a stalled worker and reject stale writes

A worker locks a task and stops renewing `lock_expires_at`.
Once `server_now >= lock_expires_at`, the server increments `fence`, clears `locked_by` and `lock_expires_at`, and moves the task to `unlocked`.
A second worker locks the task with its own `locked_by`, a new `lock_expires_at`, and a newer `fence`.
The first worker wakes up and tries to renew or settle using its old fence, and the system rejects the stale write.

#### Narratives

1. Worker A locks the task with `locked_by = Worker A` and `fence = 1`.
2. Worker A fails to renew before `lock_expires_at` passes on the server clock.
3. The server moves the task to `unlocked`, clears `locked_by` and `lock_expires_at`, and increments `fence`.
4. Worker B locks the task and receives `locked_by = Worker B` and a newer `fence`.
5. Worker A sends a heartbeat or settle with `fence = 1`.
6. The system rejects Worker A's stale request and preserves Worker B's state.

#### Activities

- Expire stale lease: server unlocks the task, clears `locked_by` and `lock_expires_at`, and increments `fence`.
- Take over work: Worker B locks the unlocked task with a newer fence.
- Reject stale worker: server rejects Worker A's outdated fence and writes nothing.

### Example: Requester cancels a running task

I submit a promise with a task, and a worker locks it.
I decide to cancel my request before the worker finishes.
Because the promise records my requester identity, the server immediately marks the promise `rejected_cancelled`, marks the task `cancelled`, clears `locked_by` and `lock_expires_at`, and increments `fence`.
Only that target promise is cancelled; any waiting task unblocks to `pending` and observes the cancelled result.
When the running worker tries to renew or settle with its old fence, the system rejects the write.

#### Narratives

1. The requester submits a promise with a task.
2. A worker locks the task with its current fence.
3. The requester sends an explicit cancel request.
4. The server sets the promise to `rejected_cancelled`, sets the task to `cancelled`, clears lock fields, and increments `fence`.
5. The worker attempts a heartbeat or settle with its old fence and receives a rejection error.

#### Activities

- Cancel request: requester cancels the target promise; server marks both records cancelled and increments `fence`.
- Stop stale worker: server rejects the worker's next write.

### Example: Reject invalid creation, cycles, and overdue mutations

A caller attempts to create a promise with a task and a deadline already in the past, and the system rejects the request.
A task attempts to await itself, a promise under a different root, or a promise that creates a wait cycle, and the system rejects the wait.
Once the server clock reaches `deadline`, any mutating request fails and the server marks the promise `rejected_timeout` and any task `expired`.

#### Narratives

1. A caller submits a promise with a task and a past deadline, and the server rejects it.
2. A task attempts to await itself, a different root, or a cycle, and the server rejects the wait.
3. A pending promise reaches its `deadline` on the server clock, and a late worker or caller sends a mutation.
4. The server marks the promise `rejected_timeout` (and any task `expired`) and rejects the late mutation.

#### Activities

- Reject invalid creation: server rejects a task-backed promise with a past deadline.
- Reject invalid waits: server rejects self-waits, cross-root waits, and wait cycles.
- Enforce server deadline: server times out overdue promises and rejects all post-deadline mutations.

## Entities and aggregates

- **Promise**: Durable record of an asynchronous operation and aggregate root for a promise-and-task pair.
- **Task**: Optional executable face linked to one promise, owning `fence`, `locked_by`, `lock_expires_at`, and execution status.
- **Wait dependency**: Same-root link from a `blocked` task to the promise it waits on.

## End

Promises and tasks move only through valid state transitions.
Every promise settles at most once and stays durable by default.
Stale workers, unauthorized cancellers, past-deadline task creations, wait cycles, and post-deadline mutations all fail without corrupting state.

## Checks

| Order | Check | Trigger | Purpose |
| --- | --- | --- | --- |
| 01 | research-approval | during-writing | Every research note has owner approval metadata and a quote check. |
| 02 | 01-promise-and-task-lifecycle | after-feature | Executable specification, unit tests, and invariants pass for Feature 01. |
| 03 | 02-story-verification | after-story | Full story verification passes on required hosts. |

## Authority and boundaries

This story owns the core promise and task state machines, deadlines, leases, fences, cancellation authority, and same-root task waits.
Intent-scoped naming syntax (`root.child::sub_child`), attached documents (`document_blob` and `document_metadata`), retention pruning, client transport adapters, proc macros, and `TaskContext` helpers belong to later stories.
