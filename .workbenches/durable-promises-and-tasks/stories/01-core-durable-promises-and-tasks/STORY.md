# Core durable promises and tasks

## Product goals

- `../../GOAL.md`

## Context

A promise is a durable record of an asynchronous operation that finishes now or later.
Each promise has a deterministic identifier (ID) seeded from its unique promise name alone (never from `version`), an intent-scoped unique name, an `action_name`, an immutable `version` (default `"0.0.1"` for a local taskless promise), opaque data, a server-computed `data_hash`, metadata, a verified requester public-key identity, a nullable `result`, an optional `parent` reference, a `detached` flag (default `false`), and a `deadline` (default 24 hours).
A promise has five states: `pending`, `resolved`, `rejected_failed`, `rejected_timeout`, and `rejected_cancelled`.
`result` holds the nullable outcome payload for any terminal state: success value on `resolved`, or details on `rejected_failed`, `rejected_cancelled`, or `rejected_timeout`.
Only the server sets `rejected_timeout` because the server owns the clock.

A promise exists with or without a task.
A task is an optional linked record named `task::{promise_name}` with a deterministic ID seeded from `task::{promise_name}` alone.
Its `action_name` is also stored as a separate field, so workers match `(action_name, version)` against their action registry before locking work.
A task has an incremental `fence`, an optional `locked_by` worker public-key identity, an optional `lock_expires_at` timestamp (capped at `deadline`), and eight states: `pending`, `locked`, `unlocked`, `blocked`, `fulfilled`, `failed`, `expired`, and `cancelled`.
Each caller or worker proves its public-key identity by signing its requests with its private key, and the server rejects requests with missing or invalid signatures.
A promise with a task stays `pending` until its task settles into `fulfilled`, `failed`, `expired`, or `cancelled`.
Task settlement settles the linked promise in the same step.

The parent-child tree itself drives blocking and downward cancellation:
Creating a non-detached (`detached = false`) pending child promise under a locked or blocked parent task marks the parent task `blocked` while keeping the owning worker's active lock (`locked_by`, `lock_expires_at`, `fence`).
A detached (`detached = true`) child never blocks its parent and does not count toward parent unblocking checks.
If the owning worker's lease expires while `blocked`, the server clears `locked_by` and `lock_expires_at` and increments `fence`, while the parent stays `blocked` until all of its children settle.
When the last pending child settles, the parent returns to `locked` if the owning worker still holds an unexpired lock, or to `pending` (with incremented `fence`) if `locked_by` is null.

A local taskless promise executes where its originator calls it and settles with matching `version`.
Promises stay durable by default and are not deleted when they settle.

## Rust runtime

Valtron (`#[valtron_test]`)

## Owner's outcome

As an application developer, I want to durably create promises with or without tasks and settle them safely from any worker.
Every promise guarantees eventual settlement by explicit completion or by server timeout when its deadline expires.

## Start

The durable promise and task store is ready.
No promise exists yet for the requested unique name.

## Behaviours

- B1: A caller creates a promise with or without a task and receives a promise handle marked as `Created`.
- B2: A second caller creates the same unique name with matching parameters (`action_name`, `version`, task shape, and `data_hash`) and receives the existing promise unchanged marked as `Existing`; mismatched parameters fail immediately.
- B3: A caller creates a taskless promise with a past deadline and receives a `resolved` promise with a null result.
- B4: A caller attempts to create a promise with a task and a past deadline, and the system rejects the request.
- B5: A worker matching `(action_name, version)` locks a `pending` or `unlocked` task with a strictly positive lease duration (`locked_by`, `lock_expires_at`, incremented `fence`), renews before expiry, or explicitly releases its lock.
- B6: When `server_now >= lock_expires_at`, the server clears `locked_by` and `lock_expires_at` and increments `fence`; a `locked` task moves to `unlocked`, while a `blocked` task stays `blocked`.
- B7: A stale or non-owning worker tries to create a child, renew, cancel, or settle with an outdated fence or wrong `locked_by`, and the system rejects the write.
- B8: An owning worker creates one or more pending children under a parent task, moving the parent to `blocked` while keeping its active lock; a `blocked` task cannot settle until all children settle.
- B9: When the last pending child of a `blocked` parent settles into any terminal state, the parent returns to `locked` (if an unexpired lock remains) or `pending` with incremented `fence` (if unlocked).
- B10: A promise settles once ever into its terminal state; any later settle or cancel attempt writes nothing and returns `AlreadySettled` with the existing record.
- B11: The recorded requester or the owning worker cancels a promise immediately, cascading downward to all still-pending descendants without cancelling its parent or siblings.
- B12: Once `server_now >= deadline`, every mutating operation triggers `rejected_timeout` (and `expired` for a task) and rejects the mutation.

## Examples

The examples extracted from the owner during the conversation, written in the owner's terms.

### Example: Create, run, spawn children, and settle durable work

I execute a durable task, which creates a root promise and task in state `pending`.
A matching worker locks the task, sets `locked_by`, `lock_expires_at`, and `fence`, and runs the action.
When the action creates one or more pending child promises, the parent task immediately enters `blocked` while the owning worker keeps its active lock and can continue spawning parallel children or heartbeating.
If the owning worker stays live and holds its lock when all children settle, the parent returns to `locked` and finishes directly.
If the owning worker crashes or hibernates, its lease expires (clearing `locked_by` and incrementing `fence`) while the parent stays `blocked`; once all children settle, the parent moves to `pending` so another worker locks it, replays past the already-settled children, and finishes the task.

#### Narratives

1. A caller creates a root promise with a task and a future deadline.
2. Worker A locks the task, sets `locked_by`, `lock_expires_at`, and `fence`, and runs the action.
3. Worker A creates pending Child 1 (and optionally Child 2) under Parent P; Parent P moves to `blocked` while Worker A keeps its active lock.
4. All children settle into terminal states.
5. If Worker A still holds an unexpired lock, Parent P returns to `locked` so Worker A continues; if Worker A lost its lease, Parent P moves to `pending` so Worker B locks and replays it.
6. The owning worker fulfills the task to `fulfilled` and resolves the promise to `resolved` in one step.

#### Activities

- Start durable work: caller creates the root promise with a task; server stores the record and returns the promise handle.
- Claim and protect work: worker locks the task with `locked_by`, `lock_expires_at`, and `fence`; worker renews the lease before expiry.
- Spawn children and block: owning worker creates pending children under the parent; parent enters `blocked` while keeping active lease; lease expiry clears worker ownership while keeping parent `blocked`.
- Unblock and finish: last pending child settles; parent returns to `locked` or `pending`; owning worker settles task and promise together.

### Example: Recover from a stalled worker and reject stale writes

A worker locks a task and stops renewing `lock_expires_at`.
Once `server_now >= lock_expires_at`, the server increments `fence`, clears `locked_by` and `lock_expires_at`, and moves a `locked` task to `unlocked`.
A second worker locks the task with its own `locked_by`, a new `lock_expires_at`, and a newer `fence`.
The first worker wakes up and tries to create a child, renew, or settle using its old fence, and the system rejects the stale write.

#### Narratives

1. Worker A locks the task with `locked_by = Worker A` and `fence = 1`.
2. Worker A fails to renew before `lock_expires_at` passes on the server clock.
3. The server moves the task to `unlocked`, clears `locked_by` and `lock_expires_at`, and increments `fence`.
4. Worker B locks the task and receives `locked_by = Worker B` and a newer `fence`.
5. Worker A sends a child create, heartbeat, or settle with `fence = 1`.
6. The system rejects Worker A's stale request and preserves Worker B's state.

#### Activities

- Expire stale lease: server unlocks the task, clears `locked_by` and `lock_expires_at`, and increments `fence`.
- Take over work: Worker B locks the unlocked task with a newer fence.
- Reject stale worker: server rejects Worker A's outdated fence and writes nothing.

### Example: Cancel a parent vs cancel a child

I submit a parent promise with a task that spawns pending child promises.
If I cancel the parent promise, the server immediately marks the parent `rejected_cancelled` (and its task `cancelled` with cleared lock fields and incremented `fence`) and cascades downward to every still-pending descendant, leaving already-settled descendants unchanged.
If instead a child promise is cancelled, its parent and siblings are not cancelled; once no pending children remain, the parent unblocks and observes the child's `rejected_cancelled` outcome.

#### Narratives

1. The requester submits Parent P, which spawns pending Child 1 and Child 2.
2. Case A: Requester cancels Parent P; server marks Parent P and all still-pending descendants `rejected_cancelled` / `cancelled` and increments their fences.
3. Case B: Requester cancels Child 1 only; Parent P and Child 2 stay intact, and when all children finish, Parent P unblocks and reads Child 1's `rejected_cancelled` state.

#### Activities

- Cancel parent downward: requester cancels Parent P; server cascades cancellation only to still-pending descendants.
- Cancel child locally: cancelling Child 1 leaves parent and siblings intact and helps unblock Parent P.

### Example: Reject invalid creation and overdue mutations

A caller attempts to create a promise with a task and a deadline already in the past, and the system rejects the request.
A duplicate create with different arguments (`data_hash`), `action_name`, `version`, or task shape fails immediately as a conflict.
Once the server clock reaches `deadline`, any mutating request fails and the server marks the promise `rejected_timeout` and any task `expired`.

#### Narratives

1. A caller submits a promise with a task and a past deadline, and the server rejects it.
2. A caller submits a duplicate unique name with different parameters, and the server rejects it as a conflict.
3. A pending promise reaches its `deadline` on the server clock, and a late worker or caller sends a mutation.
4. The server marks the promise `rejected_timeout` (and any task `expired`) and rejects the late mutation.

#### Activities

- Reject invalid creation: server rejects task-backed past deadlines and mismatched duplicate creates.
- Enforce server deadline: server times out overdue promises and rejects all post-deadline mutations.

## Entities and aggregates

- **Promise**: Durable record of an asynchronous operation and aggregate root for a promise-and-task pair.
- **Task**: Optional executable face linked to one promise, owning `fence`, `locked_by`, `lock_expires_at`, and execution status.
- **Parent-child lineage**: Directed tree link from each child promise to its parent promise within the same root, driving both blocking and downward cancel cascade.

## End

Promises and tasks move only through valid state transitions.
Every promise settles at most once and stays durable by default.
Stale workers, unauthorized cancellers, past-deadline task creations, mismatched duplicate creates, and post-deadline mutations all fail without corrupting state.

## Checks

| Order | Check | Trigger | Purpose |
| --- | --- | --- | --- |
| 01 | research-approval | during-writing | Every research note has owner approval metadata and a quote check. |
| 02 | 01-promise-and-task-lifecycle | after-feature | Executable specification, unit tests, and invariants pass for Feature 01. |
| 03 | 02-intent-scoped-naming | after-feature | Executable specification, unit tests, lineage invariants, and benchmarks pass for Feature 02. |
| 04 | 03-story-verification | after-story | Full story verification passes on required hosts. |

## Authority and boundaries

This story owns the core promise and task state machines, deadlines, leases, fences, parent-child blocking and unblocking, downward cancellation cascade, and intent-scoped naming and lineage (`root.child::sub_child` and `task::{promise_name}`).
Attached documents (`document_blob` and `document_metadata`), retention pruning, client transport adapters, proc macros, and `TaskContext` helpers belong to later stories.
