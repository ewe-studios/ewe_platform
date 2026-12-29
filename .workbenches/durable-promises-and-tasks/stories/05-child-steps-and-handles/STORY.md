# Child steps, handles, replay, and runnable examples

## Product goals

- `../../GOAL.md`

## Context

Inside a `#[valtron::durable_task]` handler, `TaskContext` lets a running parent task spawn durable child promises and child tasks under its own lineage (`{parent}.{child}` at depth 0, `{parent}::{sub_child}` at depth >= 1) using the exact same builder mental model as `DurableTaskClient`:

- **`ctx.create(action, payload)`** (`ChildExecutionBuilder<A>`): Takes a `DurableAction` (no `TaskContext` needed). Supports `.with_child_id(...)`, `.with_intent_key(label, &key)`, `.with_deadline_ms(...)`, `.with_deadline_at(...)`, `.with_metadata(k, v)`, `.with_document(doc)`, and `.detached()`. Finalized by `.execute()` (memoized local taskless child step returning `Result<Promise, ErrorTrace<WorkerError>>`) or `.schedule()` (remote task-backed child returning `Result<ChildHandle, ErrorTrace<WorkerError>>`).
- **`ctx.task::<T>(payload)`** and **`ctx.create_remote(name, version, payload)`** (`ChildScheduleBuilder`): Same child builder for `#[valtron::durable_task]` handlers or remote `(action_name, version)` pairs, finalized by `.schedule()` returning `Result<ChildHandle, ErrorTrace<WorkerError>>`.
- **`ChildHandle`**: Concrete non-generic handle bound to `Arc<dyn PromiseTransport>`, `Arc<dyn ActorSigner>`, and `Ctx`. Exposes `is_created()`, `is_existing()`, `handle() -> PromiseHandle`, `initial_promise() -> &Promise`, `id() -> PromiseId`, `task_id() -> Option<TaskId>`, `wait() -> WorkerFuture<'_, Promise>`, `into_future() -> WorkerFuture<'static, Promise>`, `refresh() -> WorkerFuture<'_, Promise>`, and `cancel(result) -> WorkerFuture<'_, Promise>`.

Every child creation from `TaskContext` automatically sets:
- `parent = Some(ctx.promise_id())`
- `root_scope = ctx.root_scope().to_string()`
- `expected_parent_fence = Some(ctx.fence())`
- Child `PromiseName` built via `ctx.promise_name().child(child_segment, limits)` (enforcing backend `NameLimits` and depth bounds without truncating).

The store enforces a server ceiling `PromiseConfig::max_deadline_duration_ms` (default 24 hours = `86_400_000` ms; operators can override this default via `PromiseConfig`). The ceiling measures from the promise's effective start (`effective_start + max_deadline_duration_ms`, which equals `now + max_deadline_duration_ms` for immediate promises and `start_at + max_deadline_duration_ms` when future scheduled promises are added). Non-detached children with a longer deadline expand waiting non-detached ancestors up to each ancestor's ceiling.

For a non-detached child (`detached = false`, default), creating a pending child moves the parent task to `Blocked` while preserving the owning worker's active lock; once all non-detached children settle, the parent returns to `Locked` (if the worker's lease is still unexpired) or `Pending` (if the lease expired, ready for replay on a new worker).
For a detached child (`detached = true`), the parent stays `Locked` and can settle independently without waiting for the detached child.
When a parent replays on a second worker after a crash or lease expiry, every already-settled child returns `CreateOutcome::Existing` immediately without re-executing `action.run`, fast-forwarding the parent cleanly to the next unsettled step.

## Rust runtime

Valtron (`#[valtron_test]`)

## Owner's outcome

As an application developer, I want to spawn local memoized child steps, remote child tasks, and detached background children directly from `TaskContext` with automatic lineage nesting, handle inspection, and idempotent replay across worker restarts.

## Start

A `DurableWorker` backed by `LocalStoreTransport` (`MemoryPromiseStore` or `SqlPromiseStore`) is running a locked parent `#[valtron::durable_task]` handler with `TaskContext`.

## Behaviours

- B1: `ctx.create(action, payload).execute()` creates a nested taskless child under `ctx.promise_name()`, runs `action.run` only when `Created(Pending)`, settles it, and returns `Ok(promise)` on `Resolved` or `Err(ErrorTrace<WorkerError::{Failed, Cancelled, TimedOut}>)` on non-resolved terminal states.
- B2: `ctx.create(action, payload).schedule()`, `ctx.task::<T>(payload).schedule()`, and `ctx.create_remote(name, version, payload).schedule()` create a nested task-backed child (moving the parent to `Blocked` when not detached) and return `ChildHandle` (`is_created()`, `is_existing()`, `handle()`, `wait()`, `refresh()`, `cancel()`).
- B3: `.detached()` marks the child `detached = true` so the parent stays `Locked` and settles without waiting for the detached child.
- B4: Nested sub-children inside a child `#[valtron::durable_task]` automatically extend the lineage with `::` (`{root}.{c1}::{c2}`) and preserve `root_scope` and `root_id`.
- B5: When a parent task replays on a new worker after lease expiry, already-settled local and remote children return `CreateOutcome::Existing` immediately without re-executing, and the parent completes with the remaining steps.
- B6: A stale worker whose parent fence expired fails when spawning a child from `TaskContext` (`WorkerError::Store(FenceMismatch | LeaseExpired)`).
- B7: Runnable end-to-end examples demonstrate `#[valtron::durable_task]`, `DurableTaskClient`, `DurableWorker` with `ValtronTaskExecutor`, child steps, detached children, documents, and replay.

## Checks

| Order | Check | Trigger | Purpose |
| --- | --- | --- | --- |
| 01 | 01-child-steps-and-handles | after-feature | Strict spec-by-example acceptance scenarios in `tests/promises/acceptance/children.rs` and SQL driver tests pass. |
| 02 | 02-story-verification | after-story | Full verification passes on macOS, Kiri Linux, WebAssembly, and runnable example builds/runs cleanly. |

## Authority and boundaries

This story owns `TaskContext::create`, `TaskContext::task::<T>`, `TaskContext::create_remote`, `ChildExecutionBuilder`, `ChildScheduleBuilder`, `ChildHandle`, acceptance tests in `tests/promises/acceptance/children.rs`, SQL driver tests in `foundation_db/tests/sql_promise_store_tests.rs`, and runnable examples in `backends/foundation_core/examples/`.
Network HTTP/AgentRPC transport implementations and external Content-Addressable Storage (CAS) crates remain outside this story.
