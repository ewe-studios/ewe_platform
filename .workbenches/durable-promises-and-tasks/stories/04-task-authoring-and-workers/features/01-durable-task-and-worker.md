# Feature: Task authoring, TaskContext, and version-locked worker dispatch

## Context

`#[valtron::durable_task]` (in `foundation_macros/src/durable_task.rs`, re-exported at `foundation_core::valtron::durable_task`) annotates an `async fn(ctx: TaskContext, payload: PromisePayload) -> Result<PromisePayload, PromisePayload>` (inheriting visibility, rejecting non-`async` and generic functions).
Attribute arguments are optional:
- `name = "..."`: defaults to the Rust function identifier (validated at compile time as nonempty trimmed text containing no `.`, `:`, whitespace, or control characters).
- `version = "..."`: defaults to `"0.0.1"` (validated at compile time as nonempty trimmed text).

Matching `#[valtron::task]` (`foundation_macros/src/state_task.rs`), the macro leaves the `async fn` directly callable in the value namespace and emits a same-named **braced** struct (`#[allow(non_camel_case_types)] pub struct process_order {}`, type namespace only — zero `E0428` collision) with `pub const ACTION_NAME: &'static str`, `pub const VERSION: &'static str`, `pub const fn new() -> Self`, `Default`, and `impl DurableTask`.
`DurableTaskClient<T>` adds `create_for_task<D: DurableTask + ?Sized>(&self, task: &D, payload: PromisePayload) -> RemoteScheduleBuilder<'_, T>` so callers schedule any `#[valtron::durable_task]` directly.

`TaskContext` is a concrete, non-generic, cloneable handle in `durable/promises/shared/worker.rs` holding:
- `ctx: Ctx` (`foundation_context::Ctx`)
- `promise_id: PromiseId`, `promise_name: PromiseName`, `root_scope: String`, `action_name: String`, `version: String`
- `fence: u64` (active worker lock fence)
- `document_version: Arc<AtomicU64>` (initialized from `promise.document_version` and synced to `updated.document_version` after each confirmed store update)
- Private `transport: Arc<dyn PromiseTransport>` and private `signer: Arc<dyn ActorSigner>` (never leaked to user task code)

Methods on `TaskContext`:
- `ctx(&self) -> &Ctx`, `promise_id(&self) -> PromiseId`, `promise_name(&self) -> &PromiseName`, `root_scope(&self) -> &str`, `action_name(&self) -> &str`, `version(&self) -> &str`, `fence(&self) -> u64`, `document_version(&self) -> u64`
- `renew_lease(&self, lease_duration_ms: u64) -> WorkerFuture<'_, Promise>`: rejects `0` with `WorkerError::InvalidConfig`, then signs and sends `RenewLeaseRequest` with `self.fence`.
- `update_document(&self, document: PromiseDocument) -> WorkerFuture<'_, Promise>`: signs and sends `UpdateDocumentRequest` with `expected_fence = Some(self.fence)` and current `expected_document_version`, syncing `document_version` to `updated.document_version` on success.
- `get_promise(&self) -> WorkerFuture<'_, Promise>`: reads the latest `Promise` via `transport.get_by_id(self.promise_id)` (returning `WorkerError::NotFound(self.promise_id)` if missing).

`ActionRegistry` stores `BTreeMap<(String, String), Arc<dyn DurableTask>>`:
- `register<T: DurableTask + 'static>(&mut self, task: T) -> Result<(), ErrorTrace<WorkerError>>`: validates nonempty `action_name` and `version`, and rejects duplicate `(action_name, version)` with `WorkerError::DuplicateRegistration`.
- `lookup(&self, action_name: &str, version: &str) -> Result<Arc<dyn DurableTask>, ErrorTrace<WorkerError>>`: returns `Ok(task)` on exact match, `WorkerError::VersionMismatch` when `action_name` exists under other versions, or `WorkerError::ActionNotRegistered` when unknown.

`WorkerConfig` holds `default_lease_duration_ms: u64` (default `30_000` ms, validated `> 0`).
`WorkerError` (wrapped in `foundation_errstacks::ErrorTrace<WorkerError>`):
- `NotFound(PromiseId)`
- `ActionNotRegistered { action_name: String, version: String }`
- `VersionMismatch { action_name: String, requested_version: String, registered_versions: Vec<String> }`
- `DuplicateRegistration { action_name: String, version: String }`
- `MissingTask(PromiseId)`
- `AlreadyTerminal(Box<Promise>)`
- `Failed(Box<Promise>)`
- `Cancelled(Box<Promise>)`
- `TimedOut(Box<Promise>)`
- `Store(PromiseStoreError)`
- `InvalidConfig(String)`

`DurableWorker` (`Clone`, `Arc`-backed, in `shared/worker.rs`) executes a scheduled promise via `dispatch_promise(&self, promise_id: PromiseId) -> WorkerFuture<'_, Promise>` (and `dispatch_promise_owned(self, promise_id: PromiseId) -> WorkerFuture<'static, Promise>`):
1. Load promise via `transport.get_by_id(promise_id)` (`WorkerError::NotFound(promise_id)` if `None`).
2. Verify `promise.task.is_some()` (else `MissingTask`) and `promise.status == Pending` (else `AlreadyTerminal`).
3. Look up `(promise.action_name, promise.version)` in `ActionRegistry` **before** calling `lock_task` — on mismatch or unknown action, return `VersionMismatch` or `ActionNotRegistered` without locking or changing `fence`.
4. Sign and call `transport.lock_task(LockTaskRequest { promise_id, lease_duration_ms })` to obtain the locked promise and active `fence`.
5. Build `TaskContext` from the locked promise (`fence`, `document_version`, `PromiseName`, `Ctx`, private `transport`, private `signer`).
6. Run `task.run(task_ctx, promise.data)` while polling `transport.wait_settled(promise_id)` FIRST on every poll so in-flight cancellation or timeout drops the task future immediately and maps the settled promise (`Resolved` -> `Ok`, `RejectedFailed` -> `Failed`, `RejectedCancelled` -> `Cancelled`, `RejectedTimeout` -> `TimedOut`); any `wait_settled` transport error returns `Err(WorkerError::Store(e))`.
7. When `task.run` finishes first, sign and call `transport.settle_task` with `fence`, `version = task.version()`, and `Fulfilled` (`Ok`) or `Failed` (`Err`), mapping the settled promise uniformly (`Resolved` -> `Ok`, `RejectedFailed` -> `Failed`, `RejectedCancelled` -> `Cancelled`, `RejectedTimeout` -> `TimedOut`). If `settle_task` returns `AlreadySettled(settled)`, map `*settled` uniformly. If `settle_task` returns `DeadlineExceeded`, read `get_by_id` and map the authoritative `RejectedTimeout` promise to `Err(WorkerError::TimedOut)`.

Under Valtron (`durable/promises/valtron/worker.rs`), `worker.task_for(promise_id)` constructs a Valtron `TaskIterator` directly via `crate::valtron::from_future(self.clone().dispatch_promise_owned(promise_id))` (using Valtron's native wake-queue `FutureTask`, `'static + Send`, zero busy-spinning on native and WebAssembly, bridging via `valtron::execute(..., None)?.into_ready_future().await`).

## Scenarios

```gherkin
Feature: Task authoring, TaskContext, and version-locked worker dispatch

  Rule: #[valtron::durable_task] emits a same-named braced DurableTask struct with optional name and version

    Scenario: Default #[valtron::durable_task] uses function name and version 0.0.1 while keeping the function callable
      Given an async fn process_order annotated with #[valtron::durable_task]
      When a caller inspects process_order::ACTION_NAME and process_order::VERSION and registers process_order::new()
      Then action_name equals "process_order" and version equals "0.0.1"
      And calling process_order(ctx, payload).await directly still compiles and runs

    Scenario: #[valtron::durable_task(name = "charge_card", version = "2.1.0")] overrides both attributes
      Given an async fn charge_handler annotated with #[valtron::durable_task(name = "charge_card", version = "2.1.0")]
      When a caller registers charge_handler::new() in ActionRegistry and schedules via client.create_for_task(&charge_handler::new(), payload)
      Then action_name equals "charge_card" and version equals "2.1.0"

  Rule: ActionRegistry and DurableWorker enforce version locking before claiming tasks

    Scenario: Registering duplicate (action_name, version) fails with DuplicateRegistration
      Given an ActionRegistry with ("charge_card", "1.0.0") registered
      When a caller registers ("charge_card", "1.0.0") a second time
      Then registration fails with WorkerError::DuplicateRegistration

    Scenario: Registering two versions of the same action succeeds independently
      Given an ActionRegistry with ("charge_card", "1.0.0") registered
      When a caller registers ("charge_card", "2.0.0")
      Then both versions are registered and dispatch to their respective handlers

    Scenario: Dispatching a task whose version does not match the registry fails with VersionMismatch without locking
      Given a scheduled Pending task for ("charge_card", "2.0.0") with fence 0
      And a DurableWorker whose ActionRegistry only has ("charge_card", "1.0.0")
      When the worker calls dispatch_promise(promise_id)
      Then dispatch fails with WorkerError::VersionMismatch listing ["1.0.0"]
      And the task stays Pending with locked_by None and fence 0

    Scenario: Dispatching an unregistered action fails with ActionNotRegistered without locking
      Given a scheduled Pending task for ("unknown_action", "1.0.0") with fence 0
      When the worker calls dispatch_promise(promise_id)
      Then dispatch fails with WorkerError::ActionNotRegistered
      And the task stays Pending with locked_by None and fence 0

    Scenario: Dispatching a missing or taskless promise fails with NotFound or MissingTask
      Given an unknown PromiseId and a taskless Pending promise
      When the worker calls dispatch_promise on each
      Then the unknown ID fails with WorkerError::NotFound and the taskless promise fails with WorkerError::MissingTask

  Rule: DurableWorker locks, injects TaskContext, runs the handler, and settles atomically

    Scenario: Dispatching a matching task locks it, runs the handler with TaskContext, and returns Ok(Resolved)
      Given a scheduled Pending task for ("process_order", "1.0.0")
      And a DurableWorker with process_order registered
      When the worker calls dispatch_promise(promise_id)
      Then the handler receives TaskContext with matching promise_id, promise_name, version "1.0.0", active fence 1, and Ctx
      And dispatch returns Ok(settled_promise) in state Resolved with the handler's output

    Scenario: Handler returning Err settles Failed/RejectedFailed and returns Err(WorkerError::Failed)
      Given a scheduled Pending task whose registered handler returns Err(error_payload)
      When the worker calls dispatch_promise(promise_id)
      Then dispatch returns Err carrying WorkerError::Failed with the RejectedFailed Promise and error_payload

    Scenario: Inside a handler, TaskContext::renew_lease and TaskContext::update_document use the active fence and synced document_version
      Given a scheduled Pending task whose handler calls ctx.renew_lease(60_000) and ctx.update_document(inline_doc) twice
      When the worker dispatches the task
      Then both lease renewal and document updates succeed using the active fence
      And the final settled promise preserves the latest document at document_version 2

    Scenario: TaskContext::renew_lease(0) and WorkerConfig::new(0) fail with InvalidConfig
      Given a running TaskContext and a caller building WorkerConfig
      When ctx.renew_lease(0) or WorkerConfig::new(0) is called
      Then both fail with WorkerError::InvalidConfig

    Scenario: Cancelling a task while its handler is in flight drops the handler immediately and returns WorkerError::Cancelled
      Given a scheduled Pending task whose handler stays Pending after starting
      When the requester cancels the promise while the worker is running it
      Then dispatch_promise wakes immediately, drops the handler, and returns Err(WorkerError::Cancelled)

    Scenario: Dispatching through Valtron TaskIterator (worker.task_for) drives completion via execute and into_ready_future
      Given a scheduled Pending task and a DurableWorker
      When the caller schedules worker.task_for(promise_id) on Valtron via execute(..., None) and awaits into_ready_future()
      Then Valtron drives the task to completion and returns Ok(settled_promise) in state Resolved
```

## Scope

This feature owns `#[valtron::durable_task]` in `backends/foundation_macros/src/durable_task.rs` (re-exported at `foundation_core::valtron::durable_task`), `DurableTaskClient::create_for_task` in `shared/client.rs`, `TaskContext`, `DurableTask`, `ActionRegistry`, `WorkerConfig`, `WorkerError`, and `DurableWorker` in `shared/worker.rs`, and `DurableWorker::task_for` in `valtron/mod.rs`.
Child step spawning (`ctx.create(...).execute()` / `.schedule()`) belongs to Story 5.

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Version Lock | `DurableWorker` checks `(action_name, version)` in `ActionRegistry` before calling `lock_task`; mismatched versions never lock or advance `fence`. |
| L2 | Concrete Context | `TaskContext` is non-generic (`Arc<dyn PromiseTransport>`), keeps `transport` and `signer` private, and wraps `foundation_context::Ctx`, active `fence`, and synced atomic `document_version`. |
| L3 | ErrorTrace & Uniform Outcomes | Every fallible worker API returns `foundation_errstacks::ErrorTrace<WorkerError>`; `dispatch_promise` returns `Ok(promise)` only on `Resolved` and typed `Err` (`Failed`, `Cancelled`, `TimedOut`) for all non-resolved terminal states. |
| L4 | Cancellation Responsiveness | While `task.run` is in flight, `DurableWorker` polls `wait_settled` before `task.run` and drops `task.run` immediately on cancel or timeout. |
| L5 | Valtron Wake-Queue | `worker.task_for(promise_id)` builds on Valtron's `from_future` wake-queue `TaskIterator` (`'static + Send`, zero busy-spinning) and bridges via `.into_ready_future()`. |
| L6 | Macro Hygiene | `#[valtron::durable_task]` defaults `name` to the function identifier and `version` to `"0.0.1"`, inherits visibility, keeps the `async fn` callable, and emits a same-named braced struct (`new()`, `ACTION_NAME`, `VERSION`, `impl DurableTask`). |

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | `durable/promises/shared/worker.rs` has zero `valtron`, `tokio`, or `hyper` dependencies and compiles on `wasm32-unknown-unknown`. |
| I2 | `TaskContext::update_document` always supplies `expected_fence = Some(self.fence)` and syncs `document_version` from the store's returned `Promise`. |
| I3 | `DurableWorker` never settles a task with a different `version` than the registered `DurableTask::version()`. |
