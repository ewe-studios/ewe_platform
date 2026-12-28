# Task authoring, TaskContext, and version-locked worker dispatch

## Product goals

- `../../GOAL.md`

## Context

Application developers author durable task handlers with the `#[valtron::durable_task]` procedural macro (proc macro) in `foundation_macros`, re-exported at `foundation_core::valtron::durable_task`.
Both `name` and `version` attributes are optional:
- `name` defaults to the Rust function name (for example `async fn process_order(...)` -> `"process_order"`).
- `version` defaults to `"0.0.1"`.

Matching `#[valtron::task]` (`foundation_macros/src/state_task.rs`), `#[valtron::durable_task]` leaves the annotated `async fn` directly callable in the value namespace and emits a same-named **braced** struct (`#[allow(non_camel_case_types)] pub struct process_order {}`, type namespace only, avoiding Rust `E0428`) with `ACTION_NAME`, `VERSION`, `pub fn new() -> Self`, `Default`, and `impl DurableTask`.
Callers register it via `registry.register(process_order::new())` and schedule it from `DurableTaskClient` via `client.create_for_task(&process_order::new(), payload).schedule()`.

A durable task function receives a concrete, non-generic `TaskContext` wrapping `foundation_context::Ctx`, the task's `PromiseId`, `PromiseName`, `root_scope`, `action_name`, `version`, active `fence`, atomic `document_version`, and private `Arc<dyn PromiseTransport>` and `Arc<dyn ActorSigner>`.
Through `TaskContext`, the running task accesses `ctx()` (`&Ctx`), `fence()`, `renew_lease(lease_duration_ms)` (rejecting `0`), `update_document(document)` (automatically passing `expected_fence = Some(fence)` and syncing `document_version` from the store response), and `get_promise()`.

`ActionRegistry` maps `(action_name, version)` to `Arc<dyn DurableTask>`, validates nonempty `action_name` and `version`, and rejects duplicate registrations.
`DurableWorker` (`Clone`, `Arc`-backed) holds `Arc<dyn PromiseTransport>`, `Arc<dyn ActorSigner>`, `Ctx`, `ActionRegistry`, and `WorkerConfig` (`default_lease_duration_ms > 0`, default `30_000` ms).
Before locking any task, `DurableWorker` verifies `(promise.action_name, promise.version)` in `ActionRegistry` — rejecting unknown actions or mismatched versions without locking or advancing `fence`.
When matched, `DurableWorker` locks the task, builds `TaskContext` with the active `fence`, runs the handler while polling `wait_settled` before `task.run` (dropping the handler immediately on cancellation or timeout), settles with `fence` and `version`, and returns `Result<Promise, ErrorTrace<WorkerError>>` (`Ok(promise)` ONLY on `Resolved`; typed `Failed`, `Cancelled`, `TimedOut` errors carrying `Box<Promise>` on non-resolved terminal states).

Under Valtron, `worker.task_for(promise_id)` uses Valtron's native `from_future(...)` wake-queue `TaskIterator` (`'static + Send`, zero busy-spinning on native and WebAssembly) so `valtron::execute(worker.task_for(promise_id), None)?` parks and resurrects tasks cleanly and bridges to any async runtime via `.into_ready_future().await`.

## Rust runtime

Valtron (`#[valtron_test]`)

## Owner's outcome

As an application developer, I want to annotate an `async fn` with `#[valtron::durable_task]`, receive a concrete `TaskContext` wrapping `foundation_context::Ctx`, and dispatch version-locked tasks through Valtron's wake-queue engine or standard async futures.

## Start

A `PromiseTransport` (`LocalStoreTransport<MemoryPromiseStore>` or `LocalStoreTransport<SqlPromiseStore>`), an `ActionRegistry`, and a `DurableWorker` with an `ActorSigner` and `Ctx` are ready.

## Behaviours

- B1: `#[valtron::durable_task]` (optional `name` and `version`, defaulting to function name and `"0.0.1"`) keeps the `async fn` callable and emits a same-named braced struct (`process_order::new()`, `ACTION_NAME`, `VERSION`, `impl DurableTask`).
- B2: `ActionRegistry` validates and registers `(action_name, version)` handlers and rejects duplicate `(action_name, version)` pairs.
- B3: `DurableWorker` checks `(action_name, version)` against `ActionRegistry` before locking; unregistered actions or mismatched versions fail with `ActionNotRegistered` or `VersionMismatch` without locking or changing `fence`.
- B4: `DurableWorker` locks a matching `Pending` or `Unlocked` task, constructs `TaskContext` with the active `fence` and `Ctx`, runs the task while polling `wait_settled`, settles with `fence` and `version`, returns `Ok(promise)` on `Resolved`, and returns `Err(ErrorTrace<WorkerError::{Failed, Cancelled, TimedOut}>)` on non-resolved terminal states.
- B5: Inside the task, `ctx.renew_lease(...)` extends the active lease (rejecting `0`) and `ctx.update_document(...)` persists documents using the active `fence` and synced `document_version`.
- B6: `DurableTaskClient::create_for_task(&task, payload)` schedules any `DurableTask`, and `worker.task_for(promise_id)` schedules natively on Valtron via `execute(..., None)?.into_ready_future().await`.

## Checks

| Order | Check | Trigger | Purpose |
| --- | --- | --- | --- |
| 01 | 01-durable-task-and-worker | after-feature | Macro expansion tests, worker dispatch scenarios, Valtron `TaskIterator` tests, and SQL-backed worker tests pass. |
| 02 | 02-story-verification | after-story | Full verification passes on macOS, Kiri Linux, and WebAssembly. |

## Authority and boundaries

This story owns `#[valtron::durable_task]` in `foundation_macros`, `TaskContext`, `DurableTask`, `ActionRegistry`, `WorkerConfig`, `WorkerError` (`ErrorTrace<WorkerError>`), `DurableWorker`, `DurableTaskClient::create_for_task`, and Valtron `worker.task_for(promise_id)`.
Child step spawning (`ctx.create(...).execute()` / `.schedule()`, detached children, and replay) belongs to Story 5.
