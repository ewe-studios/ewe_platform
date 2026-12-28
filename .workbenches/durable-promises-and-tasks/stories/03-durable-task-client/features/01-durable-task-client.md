# Feature: Durable task client and execution modes

## Context

`DurableTaskClient<T: PromiseTransport>` gives application callers one unified builder API for both local durable execution and remote task scheduling over any pluggable transport, returning `foundation_errstacks::ErrorTrace<ClientError>` on every fallible call.

`PromiseTransport` mirrors the runtime-neutral async boundary of `PromiseStore` (`name_limits`, `create_promise`, `create_task`, `get_by_name`, `get_by_id`, `lock_task`, `renew_lease`, `release_lock`, `expire_lease`, `settle_promise`, `settle_task`, `cancel`, `expire_deadline`, `update_document`, `wait_settled`).
`LocalStoreTransport<S: PromiseStore>` implements `PromiseTransport` directly over `Arc<S>` (`MemoryPromiseStore` or `SqlPromiseStore`) so tests and single-process hosts require no network layer.

`CompactId::from_versioned_bytes(version: &str, content: &[u8]) -> CompactId` bakes `version` directly into the 128-bit BLAKE3 26-character lowercase Base32 digest with length-prefixed framing (`[version.len(), version, content.len(), content]`), so auto-derived versioned IDs never collide across versions.

A local action implements `DurableAction: Send + Sync`:
- `fn action_name(&self) -> &str`
- `fn version(&self) -> &str`
- `fn run(&self, payload: PromisePayload) -> ActionFuture<'_>` returning `Result<PromisePayload, PromisePayload>` (`Ok` -> `Resolved`, `Err` -> `RejectedFailed`).

`ClientError` (derived with `derive_more::{Debug, Display, Error}` and wrapped in `foundation_errstacks::ErrorTrace<ClientError>`):
- `Failed(Box<Promise>)`: promise settled into `RejectedFailed` (carries the settled `Promise` and its error payload).
- `Cancelled(Box<Promise>)`: promise settled into `RejectedCancelled` (carries the settled `Promise` and any cancel payload).
- `TimedOut(Box<Promise>)`: promise settled into `RejectedTimeout` (carries the settled `Promise` and any timeout payload).
- `Store(PromiseStoreError)`: transport, signing, validation, naming, or conflict failure.
- `InvalidConfig(String)`: invalid `ClientConfig` or builder deadline (`0` or timestamp overflow).

Callers construct requests with one unified builder:
1. `client.create(action, payload)` creates an `ExecutionBuilder` supporting:
   - `.with_root_id(root_id)` — explicit root segment string (validated via `NameSegment::parse` against `transport.name_limits()`); last-call-wins with `.with_intent_key(...)`.
   - `.with_intent_key(label, &key)` — builds `{label}-{compact_id}` via `IntentKey::to_segment`; last-call-wins with `.with_root_id(...)`.
   - `.with_deadline_ms(duration_ms)` — relative duration (`> 0`, checked addition to `clock.wall_now()`); last-call-wins with `.with_deadline_at(...)`.
   - `.with_deadline_at(epoch_ms)` — explicit absolute deadline timestamp in epoch milliseconds; last-call-wins with `.with_deadline_ms(...)`.
   - `.with_metadata(key, value)` — inserts metadata entry; calling twice for the same key uses last-call-wins.
   - `.with_document(doc)` — attaches an initial `PromiseDocument`.
   - `.execute()` — returns a standard Rust `Future<Output = Result<Promise, ErrorTrace<ClientError>>>` (driven by Valtron or any async runtime):
     - Without explicit root ID or intent key, derives `{action_name}-{CompactId::from_versioned_bytes(version, &payload_hash)}`.
     - Signs and sends `CreatePromiseRequest` (taskless) with `version = action.version()`.
     - On `CreateOutcome::Created(p)`:
       - If `p.status == Pending`, polls `transport.wait_settled(p.id)` BEFORE `action.run(payload)` on every poll so in-flight cancellation or timeout wakes immediately, drops `action.run`, and returns `Err(ErrorTrace<ClientError::Cancelled | TimedOut>)`.
       - When `action.run(payload)` finishes first, signs and sends `SettlePromiseRequest` with `version = action.version()` (`Resolved` on `Ok`, `RejectedFailed` on `Err`). If `settle_promise` returns `AlreadySettled(settled)`, maps `settled` to `Ok` (`Resolved`) or typed `Err` (`Failed`/`Cancelled`/`TimedOut`). If `settle_promise` returns `DeadlineExceeded`, reads `get_by_id(p.id)` and maps the authoritative `RejectedTimeout` promise to `Err(ErrorTrace<ClientError::TimedOut(Box<Promise>)>)`.
       - If `p` was created directly in `Resolved` (past deadline), skips `action.run` and returns `Ok(p)`.
     - On `CreateOutcome::Existing(p)`: skips `action.run`; if `p.status != Pending`, maps `p` to `Ok` (`Resolved`) or typed `Err` (`Failed`/`Cancelled`/`TimedOut`); if `p.status == Pending`, awaits `transport.wait_settled(p.id)` and maps the settled promise.
   - `.schedule()` — returns a standard Rust `Future<Output = Result<TaskHandle<T>, ErrorTrace<ClientError>>>`:
     - Derives root name the same way, signs and sends `CreateTaskRequest`, and returns `TaskHandle<T>`.
2. `client.create_remote(action_name, version, payload)` creates a `RemoteScheduleBuilder` with the same `.with_*` methods and `.schedule()` only (no `.execute()`).
3. `TaskHandle<T>` carries `CreateOutcome`, `Arc<T>`, `Arc<dyn ActorSigner>`, and `Ctx`:
   - `is_created()`, `is_existing()`, `handle() -> PromiseHandle`, `initial_promise() -> &Promise`, `id() -> PromiseId`, `task_id() -> Option<TaskId>`
   - `wait()` / `into_future()` — awaits `transport.wait_settled(self.id())` and maps `Resolved` -> `Ok(promise)` and `RejectedFailed`/`RejectedCancelled`/`RejectedTimeout` -> typed `Err(ErrorTrace<ClientError>)`.
   - `refresh()` — fetches latest `Promise` via `transport.get_by_id(self.id())`.
   - `cancel(result)` — signs and sends `CancelPromiseRequest`.
4. `client.get_by_name(name)` and `client.get_by_id(id)` return `Result<Option<Promise>, ErrorTrace<ClientError>>`.

## Scenarios

```gherkin
Feature: Durable task client and execution modes

  Rule: Local execution via create(action, payload).execute() runs once, settles durably, and returns typed ErrorTrace outcomes

    Scenario: Executing a local action with auto-derived versioned root ID runs once and returns Ok(Resolved)
      Given a DurableTaskClient backed by LocalStoreTransport
      When the caller runs client.create(action, payload).execute().await
      Then the client derives a deterministic lowercase root name baking version into CompactId
      And the action runs exactly once, passes action.version() to create and settle, and returns Ok(promise) in state Resolved

    Scenario: Auto-derived root IDs for v1 and v2 of the same action and payload do not collide
      Given action v1 ("1.0.0") and action v2 ("2.0.0") sharing action_name and payload
      When the caller executes both without calling with_root_id
      Then each derives a distinct CompactId and both succeed independently

    Scenario: Explicit root ID is strictly unique across versions and rejects version mismatch
      Given a promise created with with_root_id("order-42") and version "1.0.0"
      When a caller creates with with_root_id("order-42") and version "2.0.0"
      Then creation fails with ClientError::Store(PromiseStoreError::ParameterConflict)

    Scenario: Executing a local action that returns Err settles RejectedFailed and returns Err(ClientError::Failed)
      Given a DurableTaskClient backed by LocalStoreTransport
      When the caller runs client.create(failing_action, payload).execute().await
      Then the action runs once, settles the promise to RejectedFailed, and returns Err carrying ClientError::Failed with the settled Promise

    Scenario: Executing with explicit with_root_id or with_intent_key uses the caller's root name and last-call-wins
      Given a DurableTaskClient backed by LocalStoreTransport
      When the caller chains .with_root_id("first").with_root_id("Order-42") and .with_metadata("k", "1").with_metadata("k", "2") and runs execute()
      Then the stored promise has canonical unique_name "order-42" and metadata "k" equal to "2"

    Scenario: Replaying execute() on an already-settled promise skips action.run and returns Ok or typed Err
      Given a promise previously settled by client.create(action, payload).execute().await
      When a caller invokes client.create(action, payload).execute().await again
      Then action.run is NOT invoked a second time
      And the caller receives Ok(existing_resolved_promise)

    Scenario: Replaying execute() while an existing taskless promise is still Pending awaits wait_settled without re-running
      Given a pending taskless promise already exists for the target root name and matching payload
      When a second caller invokes client.create(action, payload).execute().await
      Then the second caller does NOT invoke action.run
      And when the first caller settles the promise, the second caller wakes and receives Ok(settled_promise)

    Scenario: Cancelling an in-flight local execute() drops action.run immediately and returns Err(ClientError::Cancelled)
      Given a local action whose future stays Pending after CreateOutcome::Created
      When the promise is cancelled while action.run is in flight
      Then execute() wakes immediately without waiting for action.run and returns Err carrying ClientError::Cancelled with the settled Promise

    Scenario: Timing out an in-flight local execute() returns Err(ClientError::TimedOut)
      Given a local action whose future completes after the server clock advances past deadline
      When settle_promise triggers deadline timeout
      Then execute() returns Err carrying ClientError::TimedOut with the RejectedTimeout Promise

    Scenario: Executing with a past deadline creates a Resolved promise without invoking action.run
      Given a DurableTaskClient backed by LocalStoreTransport
      When the caller runs client.create(action, payload).with_deadline_at(past_ms).execute().await
      Then action.run is NOT invoked and execute() returns Ok(promise) in state Resolved

  Rule: Remote scheduling via create(...).schedule() and create_remote(...).schedule() returns TaskHandle

    Scenario: Scheduling via create(action, payload).schedule() creates a task-backed promise without running locally
      Given a DurableTaskClient backed by LocalStoreTransport
      When the caller runs client.create(action, payload).with_root_id("job-1").schedule().await
      Then schedule() returns TaskHandle with is_created() true and a linked Pending task
      And action.run is NOT invoked locally

    Scenario: Scheduling via create_remote(name, version, payload).schedule() works without a local action implementation
      Given a DurableTaskClient backed by LocalStoreTransport
      When the caller runs client.create_remote("charge_card", "1.0.0", payload).with_root_id("job-2").schedule().await
      Then schedule() returns TaskHandle with is_created() true, action_name "charge_card", and version "1.0.0"

    Scenario: Replaying schedule() with matching parameters returns TaskHandle marked Existing
      Given a task-backed promise scheduled for root "job-1"
      When a caller replays schedule() with the same root "job-1" and matching payload
      Then schedule() returns TaskHandle with is_existing() true and the same PromiseId

    Scenario: TaskHandle wait() wakes on settlement and returns Ok on Resolved or typed Err on Failed/Cancelled
      Given a TaskHandle returned by schedule()
      When a matching worker locks and fulfills the task while the caller awaits handle.wait()
      Then handle.wait() resolves with Ok(settled_promise) in state Resolved
      When another scheduled handle is cancelled while the caller awaits handle.wait()
      Then handle.wait() resolves with Err carrying ClientError::Cancelled and the settled Promise

    Scenario: TaskHandle cancel() and refresh() sign and forward through transport
      Given a TaskHandle returned by schedule()
      When the caller calls handle.cancel(Some(cancel_payload)) and handle.refresh()
      Then cancel() transitions the promise to RejectedCancelled and refresh() returns the updated RejectedCancelled Promise

  Rule: Client validates inputs, deadline bounds, and lookups cleanly

    Scenario: Zero relative deadline or timestamp overflow fails with ClientError::InvalidConfig
      Given a DurableTaskClient backed by LocalStoreTransport
      When the caller calls .with_deadline_ms(0) or .with_deadline_ms(u64::MAX)
      Then execute() and schedule() fail with ClientError::InvalidConfig and store nothing

    Scenario: Invalid root ID fails before touching the store
      Given a DurableTaskClient backed by LocalStoreTransport
      When the caller passes "bad.root" to with_root_id
      Then execute() and schedule() fail with a naming error and store nothing

    Scenario: Client attaches initial metadata and PromiseDocument through builder methods
      Given a DurableTaskClient backed by LocalStoreTransport
      When the caller builds with .with_metadata("tenant", "acme") and .with_document(inline_doc) and calls schedule()
      Then the persisted promise carries both the metadata entry and the validated Inline document

    Scenario: Client get_by_name and get_by_id look up existing promises cleanly
      Given a scheduled promise under root "Order-99"
      When the caller calls client.get_by_name("order-99") and client.get_by_id(id)
      Then both lookups return Ok(Some(promise)) matching the stored record
```

## Verbs (actions)

| Verb | Kind | Trigger | Effect |
| --- | --- | --- | --- |
| Build versioned compact ID | Entity | Builder auto-derives root segment without explicit `with_root_id` / `with_intent_key`. | Calls `CompactId::from_versioned_bytes(version, &payload_hash)` and joins `{action_name}-{compact_id}`. |
| Create execution builder | Entity | Caller invokes `client.create(action, payload)` or `client.create_remote(name, version, payload)`. | Initializes a builder with default deadline, optional root ID/intent key, metadata, and document (last-call-wins on overrides). |
| Execute locally | Behaviour | Caller polls `builder.execute()`. | Signs `CreatePromiseRequest` (taskless, `version = action.version()`), runs `action.run` only when `Created(Pending)` while checking `wait_settled` on every poll, settles with `action.version()`, returns `Ok(promise)` on `Resolved` or typed `Err(ErrorTrace<ClientError>)` on `Failed`/`Cancelled`/`TimedOut`. |
| Schedule remotely | Behaviour | Caller polls `builder.schedule()`. | Signs `CreateTaskRequest` and returns `TaskHandle<T>`. |
| Operate on `TaskHandle` | Behaviour | Caller invokes `wait()`, `refresh()`, or `cancel(result)`. | Dispatches through `PromiseTransport`, signing mutating calls and mapping terminal states to `Ok`/`ErrorTrace<ClientError>`. |

## Scope

This feature owns `CompactId::from_versioned_bytes`, `PromiseTransport`, `LocalStoreTransport<S>`, `DurableAction`, `ClientConfig`, `ClientError` (`ErrorTrace<ClientError>`), `DurableTaskClient<T>`, `ExecutionBuilder`, `RemoteScheduleBuilder`, and `TaskHandle<T>` in `foundation_core::durable::promises::shared::client` (runtime-neutral) plus re-exports.
Proc macros (`#[valtron::durable_task]`), `TaskContext`, worker polling loops, and HTTP/AgentRPC transport implementations belong to later stories.

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Runtime Neutrality | `PromiseTransport`, `DurableTaskClient<T>`, `ExecutionBuilder`, and `TaskHandle<T>` live in `shared/` with zero `valtron`/`tokio`/`hyper` dependencies and return standard Rust `Future`s. |
| L2 | Signing | Every mutating transport call from `DurableTaskClient` and `TaskHandle` is signed automatically by the client's `ActorSigner`. |
| L3 | Deduplication | `builder.execute()` invokes `action.run(payload)` if and only if `create_promise` returns `CreateOutcome::Created(p)` with `p.status == Pending`. |
| L4 | Typed Outcomes | `execute()` and `TaskHandle::wait()` return `Ok(promise)` ONLY on `Resolved`, and return `Err(ErrorTrace<ClientError::{Failed, Cancelled, TimedOut}>)` carrying the settled `Promise` for non-resolved terminal states. |
| L5 | Versioned Auto-IDs | Auto-derived root names bake `version` into `CompactId::from_versioned_bytes(version, &payload_hash)`; explicit `with_root_id` stays strictly unique and rejects version conflicts via `ParameterConflict`. |
| L6 | Compile-Time Safety | `client.create_remote(...)` exposes `.schedule()` only and does not expose `.execute()`. |
| L7 | Cancellation Responsiveness | While `action.run` is in flight, `execute()` checks `wait_settled` on every poll and drops `action.run` immediately if cancelled or timed out. |

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | `LocalStoreTransport<S>` delegates every operation 1-to-1 to `S: PromiseStore` without altering state machine semantics. |
| I2 | `schedule()` never invokes `action.run(...)` locally. |
| I3 | `execute()` never creates a linked `Task`. |
| I4 | `ClientConfig` validates `default_deadline_ms > 0`, and `.with_deadline_ms(0)` or overflow fails with `ClientError::InvalidConfig`. |
| I5 | All Story 3 public fallible APIs return `foundation_errstacks::ErrorTrace<ClientError>`. |
