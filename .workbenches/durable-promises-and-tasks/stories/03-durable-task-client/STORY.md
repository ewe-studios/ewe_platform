# Durable task client and execution modes

## Product goals

- `../../GOAL.md`

## Context

Application callers interact with durable promises and tasks through `DurableTaskClient<T: PromiseTransport>` instead of building `SignedRequest<T>` payloads by hand.
Every client and handle operation returns `Result<..., ErrorTrace<ClientError>>` using `foundation_errstacks` so callers get rich structured error traces and typed terminal outcomes.

`PromiseTransport` is a runtime-neutral async trait covering the promise and task remote procedure call (RPC) boundary (`name_limits`, `create_promise`, `create_task`, `get_by_name`, `get_by_id`, `lock_task`, `renew_lease`, `release_lock`, `expire_lease`, `settle_promise`, `settle_task`, `cancel`, `expire_deadline`, `update_document`, `wait_settled`).
`LocalStoreTransport<S: PromiseStore>` implements `PromiseTransport` directly over any `Arc<S>` (`MemoryPromiseStore` or `SqlPromiseStore`) with zero network overhead.

`DurableTaskClient<T>` owns `Arc<T>`, `Arc<dyn ActorSigner>`, `Ctx`, and `ClientConfig` (validated `default_deadline_ms > 0`, default 24 hours), signing every outbound request automatically.
Callers build durable executions through one unified builder API:
- `client.create(action, payload)` starts an `ExecutionBuilder` for a local `DurableAction` (carrying static `action_name` and `version`), with optional `.with_root_id(...)`, `.with_intent_key(...)`, `.with_deadline_ms(...)`, `.with_deadline_at(...)`, `.with_metadata(...)`, and `.with_document(...)`.
  - Without an explicit `.with_root_id(...)` or `.with_intent_key(...)`, the builder derives `{action_name}-{compact_id}` using `CompactId::from_versioned_bytes(version, payload_hash)` so auto-derived IDs are unique per version by construction.
  - With an explicit `.with_root_id("order-42")`, `"order-42"` stays strictly unique across versions (reusing it with a different version fails with `ParameterConflict`).
  - `.execute()` returns a standard Rust `Future<Output = Result<Promise, ErrorTrace<ClientError>>>` (driven by Valtron or any async runtime). It creates a local taskless promise, runs `action.run(payload)` only when `Created` and `Pending` (checking `wait_settled` on every poll so in-flight cancellation or timeout drops `action.run` immediately), settles `Resolved` on `Ok` or `RejectedFailed` on `Err`, returns `Ok(promise)` ONLY on `Resolved`, and returns `Err(ErrorTrace<ClientError::Failed | Cancelled | TimedOut>)` carrying the settled `Promise` for non-resolved terminal states.
  - `.schedule()` returns a standard Rust `Future<Output = Result<TaskHandle<T>, ErrorTrace<ClientError>>>` that creates a task-backed promise (`create_task`) for remote workers.
- `client.create_remote(action_name, version, payload)` starts a `RemoteScheduleBuilder` exposing `.schedule()` only (no `.execute()`).
- `TaskHandle<T>` wraps `CreateOutcome` with `Arc<T>`, `Arc<dyn ActorSigner>`, and `Ctx`, providing `is_created()`, `is_existing()`, `handle()`, `initial_promise()`, `wait()` / `into_future()`, `refresh()`, and `cancel(result)`.
- `client.get_by_name(name)` and `client.get_by_id(id)` return `Result<Option<Promise>, ErrorTrace<ClientError>>`.

## Rust runtime

Valtron (`#[valtron_test]`)

## Owner's outcome

As an application developer, I want one ergonomic client over a pluggable transport trait returning `foundation_errstacks::ErrorTrace<ClientError>` so I can execute local durable promises or schedule remote tasks with automatic signing, version-safe compact IDs, and clean handles.

## Start

A `PromiseTransport` implementation (such as `LocalStoreTransport<MemoryPromiseStore>` or `LocalStoreTransport<SqlPromiseStore>`) and a `DurableTaskClient<T>` with an `ActorSigner` and `Ctx` are ready.

## Behaviours

- B1: `LocalStoreTransport<S>` adapts any `PromiseStore` into `PromiseTransport` with identical semantics.
- B2: `client.create(action, payload).execute()` auto-derives `{action_name}-{compact_id(version, payload_hash)}`, passes `action.version()` to create and settle, runs `action.run(payload)` when `Created` and `Pending`, returns `Ok(promise)` on `Resolved`, and returns `Err(ErrorTrace<ClientError::Failed(Box<Promise>)>)` on `Err`.
- B3: `client.create(action, payload).with_root_id(...)` enforces strict root uniqueness (reusing the same root ID with a different version fails with `ParameterConflict`); chaining `.with_root_id` / `.with_intent_key` or `.with_metadata` twice uses last-call-wins.
- B4: On `CreateOutcome::Existing`, `.execute()` skips calling `action.run(...)` and either maps the already-settled promise to `Ok`/`Err` or awaits `wait_settled(id)`.
- B5: If the promise is cancelled or times out while `action.run(...)` is in flight, `wait_settled` wakes immediately, drops `action.run`, and returns `Err(ErrorTrace<ClientError::Cancelled(Box<Promise>)>)` or `Err(ErrorTrace<ClientError::TimedOut(Box<Promise>)>)`.
- B6: `client.create(action, payload).schedule()` and `client.create_remote(name, version, payload).schedule()` create a task-backed promise and return `TaskHandle<T>` (`is_created()`, `is_existing()`, `handle()`, `initial_promise()`, `wait()`, `refresh()`, `cancel()`).
- B7: `client.get_by_name(...)` and `client.get_by_id(...)` return `Result<Option<Promise>, ErrorTrace<ClientError>>`.

## Entities and aggregates

- **`PromiseTransport`**: Pluggable runtime-neutral async transport trait for all promise and task operations.
- **`LocalStoreTransport<S>`**: Direct in-process `PromiseTransport` over any `PromiseStore`.
- **`DurableAction`**: Trait representing a locally executable durable action (`action_name`, `version`, `run(payload)`).
- **`ClientError`**: Typed error enum (`Failed(Box<Promise>)`, `Cancelled(Box<Promise>)`, `TimedOut(Box<Promise>)`, `Store(PromiseStoreError)`, `InvalidConfig(String)`) carried in `foundation_errstacks::ErrorTrace<ClientError>`.
- **`DurableTaskClient<T>`**: Client holding transport, signer, `Ctx`, and `ClientConfig`.
- **`TaskHandle<T>`**: Requester handle returned by `.schedule()` for waiting, refreshing, and cancelling.

## Checks

| Order | Check | Trigger | Purpose |
| --- | --- | --- | --- |
| 01 | 01-durable-task-client | after-feature | Executable specification, unit tests, and SQL-backed `LocalStoreTransport` tests pass. |
| 02 | 02-story-verification | after-story | Full verification passes on macOS, Kiri Linux, and WebAssembly. |

## Authority and boundaries

This story owns `CompactId::from_versioned_bytes`, `PromiseTransport`, `LocalStoreTransport<S>`, `DurableAction`, `ClientConfig`, `ClientError` (`ErrorTrace<ClientError>`), `DurableTaskClient<T>`, `ExecutionBuilder`, `RemoteScheduleBuilder`, and `TaskHandle<T>` inside `foundation_core::durable::promises::shared`.
Proc macros (`#[valtron::durable_task]`, with optional `name` defaulting to function name), `TaskContext`, worker polling loops, and HTTP/AgentRPC transport implementations belong to Stories 4–5 and transport crates.
