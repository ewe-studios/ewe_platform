# Plan for Flat ancestry group identifiers and ancestry snapshots

Feature: [01-ancestry-group-id.md](../../../features/01-ancestry-group-id.md).
Data model plan: [01-ancestry-group-id.md](../../data-models/01-ancestry-group-id.md).
Database plan: [01-ancestry-group-id.md](../../db/01-ancestry-group-id.md).

## Scope

This plan covers Story 10 (`10-ancestry-group-id`), Feature 01 (`01-ancestry-group-id`).

Affected crates:
- `backends/foundation_core`: `AncestrySnapshot`, `normalize_ancestry_group_id`, `PromiseStoreError::InvalidAncestryGroupId`, `PromiseConfig::max_ancestry_group_id_bytes`, `CreateOutcome` updates, `PromiseStore::get_ancestry_latest`, `MemoryPromiseStore`, `DurablePromises`, `BoundCreateOutcome`, `DurableTaskClient`, builders, handles, and `TaskContext`.
- `backends/foundation_db`: in-place `0001_setup_tables.sql` updates, separate `SqlitePromiseStore` and `PostgresPromiseStore` implementations, and `CreateOutcome` match updates in `sql_promise_store_tests.rs`.
- `backends/foundation_promise` (consolidated into `foundation_durables`): `promise.proto`, `core/codec.rs`, `core/server.rs`, `core/rpc.rs`, `http/mod.rs`, and `client/mod.rs`.

## Outcomes

- Flat `[a-z0-9_-]` normalization runs in Step 1 before locks or quarantine checks across all create and lookup paths.
- `CreateOutcome::Created` and `CreateOutcome::Existing` return self-excluding read-only `AncestrySnapshot` values ordered identically across memory, SQLite, and PostgreSQL.
- `TaskContext::ancestry_latest()`, builders, handles, ConnectRPC, and plain Hypertext Transfer Protocol (HTTP) JavaScript Object Notation (JSON) expose lossless ancestry snapshots and `InvalidAncestryGroupId` errors.

## Models and database

- Data model plan: [01-ancestry-group-id.md](../../data-models/01-ancestry-group-id.md).
- Database plan: [01-ancestry-group-id.md](../../db/01-ancestry-group-id.md).

## Agreed technical direction and governing rules

| Outcome | Decision and governing rule | Responsibility and dependency | Prohibited choice and reason | Evidence |
| --- | --- | --- | --- | --- |
| Signature verification fidelity | Encode and decode `ancestry_group_id` verbatim in `core/codec.rs` without normalizing in the codec. | `foundation_promise/src/core/codec.rs` | Normalizing in codec breaks signature verification of raw client-signed strings. | Story 10 settled design |
| Identical cross-store ordering | Order `latest` by `(created_at DESC, id DESC)` and `latest_resolved` by `(settled_at DESC [NULLS LAST in Postgres], created_at DESC, id DESC)`. | `MemoryPromiseStore`, `SqlitePromiseStore`, `PostgresPromiseStore` | Omitting `NULLS LAST` in PostgreSQL diverges from SQLite and memory ordering. | Story 10 settled design |
| Read-only `GetAncestryLatest` | Snapshots never lazily expire `Pending` promises. | All `PromiseStore` backends | Mutating during read violates ConnectRPC `NO_SIDE_EFFECTS`. | Story 10 settled design |
| Current-head self-exclusion | `exclude_promise_id` excludes `promise.id` from the current head; never computes a historical snapshot frozen at `created_at`. | All `PromiseStore` backends | Historical freeze breaks idempotent replay semantics. | Story 10 settled design |

## Design

```mermaid
sequenceDiagram
    participant Caller
    participant Store as "PromiseStore (Tx)"
    participant Worker as "TaskContext"

    Caller->>Store: create_task(unique_name="batch-2", ancestry_group_id="stream-orders-p0")
    Store->>Store: Normalize group id & check idempotency
    Store->>Store: Insert batch-2 (created_at = T2)
    Store->>Store: Query latest & latest_resolved WHERE id != batch-2.id
    Store-->>Caller: Created { promise: batch-2, ancestry: Some(batch-1) }

    Worker->>Store: lock_task(batch-2)
    Worker->>Store: ctx.ancestry_latest() -> get_ancestry_latest("stream-orders-p0", Some(batch-2.id))
    Store-->>Worker: AncestrySnapshot { latest: Some(batch-1), latest_resolved: Some(batch-1) }
```

### 1. Core, Valtron, Client, Builder, and Worker APIs

- `PromiseStore`, `PromiseTransport`, `LocalStoreTransport`, `RemotePromiseTransport`, `PromiseServer`:
  - `fn get_ancestry_latest<'a>(&'a self, ancestry_group_id: &'a str, exclude_promise_id: Option<PromiseId>) -> PromiseFuture<'a, AncestrySnapshot>;`
- `DurableTaskClient`:
  - `get_ancestry_latest(&self, ancestry_group_id: &str)` (`exclude = None`)
  - `get_ancestry_latest_excluding(&self, ancestry_group_id: &str, exclude_promise_id: PromiseId)` (`exclude = Some(id)`)
- `valtron/mod.rs`:
  - `BoundCreateOutcome<S>::ancestry(&self) -> Option<&AncestrySnapshot>`
  - `DurablePromises<S>::get_ancestry_latest(&self, ancestry_group_id: &str, exclude_promise_id: Option<PromiseId>)`
- Builders (`ExecutionBuilder`, `RemoteScheduleBuilder`, `ChildExecutionBuilder`, `ChildTaskBuilder`, `ChildScheduleBuilder`):
  - `.with_ancestry_group_id(mut self, group_id: impl Into<String>) -> Self`
- Handles (`TaskHandle`, `ChildHandle`):
  - `.ancestry(&self) -> Option<&AncestrySnapshot>`
- `TaskContext`:
  - Keep `TaskContext::new` unchanged; add `.with_ancestry_group_id(mut self, group_id: Option<String>) -> Self`.
  - Pass `locked.ancestry_group_id` in `DurableWorker::dispatch_inner` and `promise.ancestry_group_id` in `ChildTaskBuilder::execute`.
  - Expose `ancestry_group_id(&self) -> Option<&str>` and `ancestry_latest(&self) -> WorkerFuture<'_, Option<AncestrySnapshot>>`.

### 2. Protocol Buffers (Protobuf), ConnectRPC, and HTTP/JSON

`proto/ewe/promise/v1/promise.proto`:
- `PROMISE_ERROR_KIND_INVALID_ANCESTRY_GROUP_ID = 42;`
- `message AncestrySnapshot { Promise latest = 1; Promise latest_resolved = 2; }`
- Additive fields:
  - `Promise`: `optional string ancestry_group_id = 22;`
  - `PromiseHandle`: `optional string ancestry_group_id = 14;`
  - `CreatePromiseRequest`: `optional string ancestry_group_id = 15;`
  - `CreatePromiseResponse`: `AncestrySnapshot ancestry = 3;`
  - `CreateTaskRequest`: `optional string ancestry_group_id = 16;`
  - `CreateTaskResponse`: `AncestrySnapshot ancestry = 3;`
  - `Schedule`: `optional string ancestry_group_id = 22;`
  - `CreateScheduleRequest`: `optional string ancestry_group_id = 14;`
- RPC `GetAncestryLatest(GetAncestryLatestRequest) returns (GetAncestryLatestResponse)` with `NO_SIDE_EFFECTS`.
- Map `InvalidAncestryGroupId { reason }` to ConnectRPC `Code::InvalidArgument` with `PROMISE_ERROR_KIND_INVALID_ANCESTRY_GROUP_ID`.

Plain HTTP/JSON (`backends/foundation_promise/src/http/mod.rs`):
- `POST /v1/promises` and `POST /v1/tasks`: unpack `outcome.into_parts()` and return `"created"`, `"promise"`, and `"ancestry"`.
- `GET /v1/ancestry/:group_id` (optional query `exclude_promise_id=<uuid>`) -> `200 OK` JSON `AncestrySnapshot`.
- Map `InvalidAncestryGroupId` to HTTP `400` with code `"invalid_argument"`.

## Code layout

- `backends/foundation_core/src/durable/promises/shared/{mod.rs, types.rs, error.rs, store.rs, client.rs, worker.rs, memory.rs}`
- `backends/foundation_core/src/durable/promises/valtron/mod.rs`
- `backends/foundation_core/tests/promises/`
- `backends/foundation_db/src/stores/durable_promises/{sqlite/..., postgres/...}` and `backends/foundation_db/tests/sql_promise_store_tests.rs`
- `backends/foundation_promise/{proto/ewe/promise/v1/promise.proto, src/core/codec.rs, src/core/server.rs, src/core/rpc.rs, src/http/mod.rs, src/client/mod.rs}` and `backends/foundation_promise/tests/`

## Implementation steps

1. **Core types, error, config, and validation (`foundation_core`)**: add `InvalidAncestryGroupId`, `AncestrySnapshot`, `normalize_ancestry_group_id`, `max_ancestry_group_id_bytes`, `ancestry_group_id` fields, `CanonicalSigningPayload` encoding, and `CreateOutcome` updates.
2. **Store, memory backend, Valtron wrapper, client, builders, and worker (`foundation_core`)**: add `get_ancestry_latest`, `BoundCreateOutcome::ancestry`, Step 1 validation, `settled_at_by_id` tracking, read-only snapshots, schedule propagation, builder/handle methods, `TaskContext` methods, and acceptance tests.
3. **SQLite and PostgreSQL stores (`foundation_db`)**: update both `0001_setup_tables.sql` files, implement ancestry queries separately in `sqlite/store.rs` and `postgres/store.rs` (`settled_at DESC NULLS LAST` in PostgreSQL), update the two `CreateOutcome` match sites in `sql_promise_store_tests.rs`, and extend `define_driver_suite!`.
4. **Protobuf, ConnectRPC, and HTTP/JSON (`foundation_promise`)**: update `promise.proto`, regenerate Protobuf code, update `core/codec.rs` (verbatim encoding), `core/server.rs`, `core/rpc.rs`, `http/mod.rs`, `client/mod.rs`, and add integration tests.

## Executable specification

```text
acceptance-source: backends/foundation_core/tests/promises/acceptance/ancestry.rs
acceptance-package: foundation_core
acceptance-target: promises
```

## Tests and evidence

- `cargo test -p foundation_core --test promises`
- `cargo test -p foundation_db --test sql_promise_store_tests`
- `cargo test -p foundation_promise --test promise_server`

## Risks and rollback

- Risk: Normalizing `ancestry_group_id` before signature check would reject valid signed requests. Mitigation: codec forwards raw string verbatim; store verifies signature before normalizing.
- Rollback: additive columns, fields, and RPCs allow safe rollback without breaking existing promises.

## Owner approval

- Status: Approved (migrated from Story 10 approved specification).
