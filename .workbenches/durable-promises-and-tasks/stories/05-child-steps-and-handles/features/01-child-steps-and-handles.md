# Feature: Child steps, handles, and idempotent replay on TaskContext

## Context

Inside a `#[valtron::durable_task]` handler, `TaskContext` exposes `deadline(&self) -> u64` (the parent promise's deadline) and provides three child-creation entry points:
1. `ctx.create<A: DurableAction + 'static>(action: A, payload: PromisePayload) -> ChildExecutionBuilder<'_, A>` (finalized by `.execute()` for local memoized taskless child steps, or `.schedule()` for remote task-backed children returning `ChildHandle`).
2. `ctx.task<D: DurableTask + Default>(payload: PromisePayload) -> ChildScheduleBuilder<'_>` (finalized by `.schedule()`, for `#[valtron::durable_task]` remote/worker children returning `ChildHandle`).
3. `ctx.create_remote(action_name: impl Into<String>, version: impl Into<String>, payload: PromisePayload) -> ChildScheduleBuilder<'_>` (finalized by `.schedule()`, for remote `(action_name, version)` pairs returning `ChildHandle`).

Both builders support:
- `.with_child_id(raw)` — explicit child segment string (validated via `NameSegment::parse`); last-call-wins with `.with_intent_key(...)`.
- `.with_intent_key(label, &key)` — builds `{label}-{compact_id}` via `key.to_segment(label, child_version, limits)`; last-call-wins with `.with_child_id(...)`.
- `.with_deadline_ms(duration_ms)` — relative duration (`> 0`, checked addition to `clock.wall_now()`); last-call-wins with `.with_deadline_at(...)`.
- `.with_deadline_at(epoch_ms)` — explicit absolute deadline timestamp in epoch milliseconds; last-call-wins with `.with_deadline_ms(...)`.
- Server ceiling `PromiseConfig::max_deadline_duration_ms` (default 24 hours = `86_400_000` ms; operators can override this default via `PromiseConfig`): the ceiling measures from the promise's effective start (`effective_start + max_deadline_duration_ms`, which equals `now + max_deadline_duration_ms` for immediate promises and `start_at + max_deadline_duration_ms` when future scheduled promises are added). Any create request with `deadline > effective_start + max_deadline_duration_ms` fails with `InvalidDeadline`.
- When a **non-detached** child requests `deadline > parent.deadline`, the store expands `parent.deadline` (and waiting non-detached ancestors up to root) to `child.deadline`, rejecting with `InvalidDeadline` if any ancestor would exceed `ancestor.created_at + max_deadline_duration_ms`. Detached children leave parent deadlines unchanged.
- `.with_metadata(key, value)` — inserts metadata entry (last-call-wins on duplicate key).
- `.with_document(doc)` — attaches initial `PromiseDocument`.
- `.detached()` — sets `detached = true` (default `false`) so the child does not block the parent task.

When neither `.with_child_id` nor `.with_intent_key` is set, the builder auto-derives `{action_name}-{CompactId::from_bytes(child_version, &payload_hash)}` and nests it under `ctx.promise_name()` via `ctx.promise_name().child(segment, transport.name_limits())`:
- Depth 0 parent `order-42` -> direct child `order-42.charge-<compact_id>`.
- Depth 1 parent `order-42.charge-1` -> nested sub-child `order-42.charge-1::refund-<compact_id>`.

Every child create request automatically sets:
- `root_scope = ctx.root_scope().to_string()`
- `parent = Some(ctx.promise_id())`
- `expected_parent_fence = Some(ctx.fence())`
- `detached` from `.detached()` (default `false`)
- Default deadline (when neither `with_deadline_ms` nor `with_deadline_at` is set): `ctx.deadline()` (the parent promise's deadline).
An owning worker holding a valid unexpired lock on a `Locked` or `Blocked` parent can spawn parallel children, renew its lease, and update documents.
Duplicate create replay ignores `deadline` differences when `action_name`, `version`, task shape, and `data_hash` match.

Finalizers:
- `ChildExecutionBuilder::execute(self) -> WorkerFuture<'a, Promise>`:
  - Creates a taskless child promise via `transport.create_promise(...)`.
  - On `CreateOutcome::Created(p)` OR `CreateOutcome::Existing(p)` where `p.status == Pending`:
    - Races `transport.wait_settled(p.id)` (polled FIRST) against `action.run(payload)` so if Worker 1 crashed before settling a taskless `Pending` child, Worker 2 resurrects and executes `action.run(payload)` and settles it cleanly!
    - When `action.run(payload)` finishes first, signs and sends `SettlePromiseRequest` with `version = action.version()` (`Resolved` on `Ok`, `RejectedFailed` on `Err`), mapping `Ok`, `AlreadySettled(settled)`, and `DeadlineExceeded` (via `get_by_id`) uniformly to `Ok(promise)` on `Resolved` or `Err(ErrorTrace<WorkerError::{Failed, Cancelled, TimedOut}>)` on non-resolved terminal states.
    - When `wait_settled` wins first, drops `action.run` and maps the settled promise uniformly.
  - On `CreateOutcome::Created(p)` or `CreateOutcome::Existing(p)` where `p.status != Pending` (already settled or created past deadline):
    - Skips `action.run` and maps `p` directly to `Ok(p)` (`Resolved`) or `Err(ErrorTrace<WorkerError::{Failed, Cancelled, TimedOut}>)`.
- `ChildExecutionBuilder::schedule(self) -> WorkerFuture<'a, ChildHandle>`:
  - Delegates to the same remote task scheduling logic as `ChildScheduleBuilder::schedule()`, using `action.action_name()` and `action.version()`, without running `action.run` locally.
- `ChildScheduleBuilder::schedule(self) -> WorkerFuture<'a, ChildHandle>`:
  - Creates a task-backed child promise via `transport.create_task(...)` and returns `ChildHandle`.

`ChildHandle` (concrete, non-generic, cloneable) wraps `CreateOutcome`, private `Arc<dyn PromiseTransport>`, private `Arc<dyn ActorSigner>`, and `Ctx`:
- `is_created()`, `is_existing()`, `handle() -> PromiseHandle`, `initial_promise() -> &Promise`, `id() -> PromiseId`, `task_id() -> Option<TaskId>`
- `wait(&self) -> WorkerFuture<'_, Promise>` and `into_future(self) -> WorkerFuture<'static, Promise>` (maps `Resolved` -> `Ok`, non-resolved -> typed `ErrorTrace<WorkerError>`)
- `refresh(&self) -> WorkerFuture<'_, Promise>` (returns `WorkerError::NotFound` if missing)
- `cancel(&self, result: Option<PromisePayload>) -> WorkerFuture<'_, Promise>` (signs and sends `CancelPromiseRequest`, returning the cancelled `Promise` or `WorkerError::Store(...)`).

## Scenarios

```gherkin
Feature: Child steps, handles, and idempotent replay on TaskContext

  Rule: TaskContext spawns nested local child steps and remote child tasks with automatic lineage and fencing

    Scenario: Parent task executes a local child step via ctx.create(action, payload).execute() and settles Resolved
      Given a DurableWorker running a parent task under root "order-42"
      When the parent calls ctx.create(validate_action, payload).with_child_id("validate").execute().await
      Then the store records a taskless child named "order-42.validate" with parent equal to the parent PromiseId
      And the parent receives Ok(resolved_child) and settles Resolved with the combined output

    Scenario: Parent task schedules a remote child task via ctx.task::<T>(payload).schedule() and awaits ChildHandle::wait()
      Given a DurableWorker with both parent and child #[valtron::durable_task] handlers registered
      When the parent calls ctx.task::<charge_card>(payload).with_child_id("charge").schedule().await
      Then the parent task moves to Blocked while keeping its active lock and ChildHandle reports is_created() true
      And when a worker dispatches and fulfills "order-42.charge", ChildHandle::wait() resolves Ok and the parent unblocks to Locked and settles Resolved

    Scenario: Parent task schedules a remote child task via ctx.create(action, payload).schedule() and awaits ChildHandle::wait()
      Given a DurableWorker with the parent and remote child handler registered
      When the parent calls ctx.create(action, payload).with_child_id("charge_action").schedule().await
      Then the action does not run locally, the parent task moves to Blocked with an active lock, and ChildHandle reports is_created() true with the action name and version
      And when a remote worker executes the scheduled child, ChildHandle::wait() resolves Ok and the parent settles Resolved

    Scenario: Nested sub-child inside a child task extends lineage with double colons
      Given a root task "order-42" that schedules direct child "order-42.charge"
      When "order-42.charge" calls ctx.create(receipt_action, payload).with_child_id("receipt").execute().await
      Then the sub-child has unique_name "order-42.charge::receipt", root equal to "order-42", and parent equal to "order-42.charge"

    Scenario: Auto-derived child segment bakes version into CompactId without colliding across versions
      Given a parent task running under root "order-42"
      When the parent executes v1 ("1.0.0") and v2 ("2.0.0") of the same action and payload without calling with_child_id
      Then each child derives a distinct nested name "order-42.<action>-<compact_id>" and both succeed

    Scenario: Parent task can inspect ChildHandle metadata, refresh(), and cancel() a scheduled child
      Given a parent task that schedules a child via ctx.create_remote("slow_job", "1.0.0", payload).with_child_id("slow").schedule().await
      When the parent inspects handle.handle(), calls handle.cancel(Some(reason)), and calls handle.refresh()
      Then cancel transitions the child to RejectedCancelled, handle.wait() returns Err(WorkerError::Cancelled), and the parent unblocks cleanly

  Rule: Detached children do not block parent settlement

    Scenario: Detached child spawned with .detached().schedule() keeps parent Locked and allows independent settlement
      Given a parent task running under root "order-42"
      When the parent spawns a detached child via ctx.create_remote("audit_log", "1.0.0", payload).with_child_id("audit").detached().schedule().await
      Then the child is stored with detached equal to true, the parent stays Locked without blocking, and the parent settles Resolved while the detached child remains Pending

  Rule: Idempotent replay fast-forwards past settled children and resurrects unsettled taskless children

    Scenario: Replaying a parent task on a second worker skips already-settled local and remote children
      Given a parent task whose first worker completed child step 1 ("order-42.step1") and scheduled child step 2 ("order-42.step2"), then lost its lease
      And child step 2 subsequently settled Resolved on another worker so the parent unblocked to Pending
      When Worker 2 dispatches the parent task from the beginning
      Then step 1 returns Existing without re-running step 1's action, step 2 returns Existing with is_existing() true, and the parent finishes step 3 and settles Resolved

    Scenario: Replaying a parent task resurrects and settles an Existing Pending taskless child left by a crashed worker
      Given Worker 1 created a taskless Pending child "order-42.step1" and crashed before settling it
      And Worker 2 takes over parent "order-42" with fence 2
      When Worker 2 runs ctx.create(step1_action, payload).with_child_id("step1").execute().await
      Then Worker 2 executes step1_action, settles "order-42.step1" to Resolved, and completes the parent

  Rule: Stale parent fence and invalid child configurations fail cleanly

    Scenario: Stale worker whose parent lease expired cannot spawn a child from TaskContext
      Given Worker 1 locked parent "order-42" with fence 1, then its lease expired and Worker 2 locked "order-42" with fence 2
      When Worker 1 attempts ctx.create(step_action, payload).with_child_id("rogue").execute().await using stale fence 1
      Then creation fails with WorkerError::Store(FenceMismatch) and stores no rogue child

    Scenario: Non-detached child with a longer deadline expands its parent deadline up to max_deadline_duration_ms
      Given a running parent task under root "order-42" with a 60-second deadline and server max_deadline_duration_ms of 300 seconds
      When the parent schedules a non-detached child with a 120-second deadline
      Then the store expands parent "order-42"'s deadline to match the child's 120-second deadline
      When the parent attempts to schedule another non-detached child with a 600-second deadline exceeding max_deadline_duration_ms
      Then creation fails with InvalidDeadline and leaves the parent deadline unchanged

    Scenario: Invalid child ID or zero relative deadline fails before touching the store
      Given a running parent task with TaskContext
      When the parent calls .with_child_id("bad.child") or .with_deadline_ms(0)
      Then execute() and schedule() fail with WorkerError::Store(InvalidSegment) or WorkerError::InvalidConfig and store nothing
```

## Scope

This feature owns `TaskContext::deadline`, `TaskContext::create`, `TaskContext::task::<T>`, `TaskContext::create_remote`, `ChildExecutionBuilder`, `ChildScheduleBuilder`, and `ChildHandle` in `backends/foundation_core/src/durable/promises/shared/worker.rs`, acceptance tests in `backends/foundation_core/tests/promises/acceptance/children.rs` (strict spec-by-example DSL, zero `#[path]`), SQL driver tests in `backends/foundation_db/tests/sql_promise_store_tests.rs`, and a runnable end-to-end example in `backends/foundation_core/examples/durable_promises_workflow.rs`.

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Lineage | Every child created through `TaskContext` sets `root_scope = ctx.root_scope()`, `parent = Some(ctx.promise_id())`, `expected_parent_fence = Some(ctx.fence())`, and nests `unique_name` via `ctx.promise_name().child(...)`. |
| L2 | Detached Isolation | `.detached()` sets `detached = true`; detached children never block the parent task and never prevent parent settlement. |
| L3 | Replay & Resurrection | Already-settled children skip `action.run` and return immediately; an `Existing(Pending)` taskless child is resurrected and settled by the active parent worker. |
| L4 | Default Deadline | When no explicit deadline is set, the child inherits `ctx.deadline()` (parent's deadline); explicit `.with_deadline_ms(0)` or overflow fails with `WorkerError::InvalidConfig`. |
| L5 | ErrorTrace & Uniform Outcomes | Every fallible child builder and `ChildHandle` method returns `foundation_errstacks::ErrorTrace<WorkerError>`; `execute()` and `wait()` return `Ok(promise)` only on `Resolved` and typed `Err` (`Failed`, `Cancelled`, `TimedOut`) on non-resolved terminal states. |
| L6 | Runtime Neutrality | All Story 5 types live in `durable/promises/shared/worker.rs` with zero `valtron`, `tokio`, or `hyper` dependencies. |

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | `ChildHandle` keeps `transport` and `signer` private. |
| I2 | A stale `TaskContext` with an outdated `fence` can never persist a child promise or task. |
| I3 | Every Story 5 acceptance test lives in `tests/promises/acceptance/children.rs` with zero `#[path]` attributes and strict `given_*`/`when_*`/`then_*`/`and_*` DSL steps. |
