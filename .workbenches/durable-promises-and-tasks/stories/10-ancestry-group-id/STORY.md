# Flat ancestry group identifiers and ancestry snapshots

## Glossary

| Term | Definition |
| --- | --- |
| Ancestry group | A flat logical sequence of unique promises that share one normalized `ancestry_group_id` string. |
| Ancestry snapshot | A pair of optional promises (`latest` and `latest_resolved`) representing the current head of one ancestry group. |
| Application Programming Interface (API) | A set of Rust traits, structs, and methods that callers use to interact with a subsystem. |
| American Standard Code for Information Interchange (ASCII) | The 7-bit character set used for normalized ancestry group identifiers (`a-z`, `0-9`, `-`, `_`). |
| Continuous Integration (CI) | The automated build, lint, and test pipeline configured in `ci/packages.toml`. |
| Coordinated Universal Time (UTC) | The global time standard used for all millisecond timestamps read from the injected `Clock`. |
| Data Definition Language (DDL) | The database table and index statements in `0001_setup_tables.sql`. |
| Hypertext Transfer Protocol (HTTP) | The network transport protocol for plain JSON routes and ConnectRPC calls. |
| JavaScript Object Notation (JSON) | A text data format used by plain HTTP routes and Connect JSON messages. |
| Protocol Buffers (Protobuf) | The schema language in `promise.proto` that generates wire message structs and service traits. |
| Remote Procedure Call (RPC) | A typed network request and response exchange over Connect, gRPC, or gRPC-Web. |
| Structured Query Language (SQL) | The relational database language used separately by `SqlitePromiseStore` and `PostgresPromiseStore`. |
| Universally Unique Identifier (UUID) | The 128-bit version eight identifier used for deterministic `PromiseId` values. |
| WebAssembly (Wasm) | A portable compilation target verified in CI and executed by Cloudflare Workers. |

## Product goals

- `../../GOAL.md`

## Context

Stories 1 through 9 delivered durable promises, attached documents, `DurableTaskClient`, `DurableWorker`, child steps, audit history, `foundation_promise`, schedules, retries, and quarantine.
Many workflows process ordered sequences of unique promises, such as stream commit offsets, incremental checkpoints, or periodic sync runs.
Each new promise in such a sequence has its own `unique_name` for idempotency.
However, callers and workers also need to know the previous promise's state and the last successfully resolved promise's result.

Story 10 adds a nullable, flat `ancestry_group_id: Option<String>` field on promises and schedules, together with `AncestrySnapshot` lookups across `foundation_core`, `foundation_db`, and `foundation_promise`:
- **Flat grouping without nesting**: A promise belongs to at most one normalized `ancestry_group_id`. Ancestry groups have no parent-child hierarchy.
- **Create-time ancestry snapshots**: When `ancestry_group_id` is set, `create_promise` and `create_task` atomically return an `AncestrySnapshot { latest, latest_resolved }` excluding `promise.id`. On `Created`, this returns the latest prior promise. On `Existing`, this returns the current group head excluding `promise.id`.
- **Read-time and worker ancestry lookup**: `PromiseStore::get_ancestry_latest` queries the current group head directly in read-only mode. `TaskContext::ancestry_latest` reads the current group head excluding the running task's `promise.id`.
- **Deterministic ordering across all backends**: `MemoryPromiseStore`, `SqlitePromiseStore`, and `PostgresPromiseStore` enforce identical ordering and partial indexes without mutating expired `Pending` promises.

```mermaid
flowchart LR
    Caller["Client or Schedule Tick"] -->|"CreateTask (ancestry_group_id)"| Server["PromiseServer (S: PromiseStore)"]
    Server --> Store["Memory / SQLite / PostgreSQL Store"]
    Store -->|"Atomic create + prior snapshot"| Outcome["CreateOutcome (promise + AncestrySnapshot)"]
    Worker["DurableWorker / TaskContext"] -->|"ancestry_latest() excludes self"| Store
    Store -->|"latest & latest_resolved"| Worker
```
*Caption: Creating or running a grouped promise returns or queries the current `AncestrySnapshot` excluding that promise.*

## Rust runtime

Valtron (`#[valtron_test]`) for native tests and `wasm32` Cloudflare Worker runtime for Worker hosts.

## Owner's outcome

As an application developer, I want to group chainable unique promises under a flat `ancestry_group_id` so each new promise and running worker can inspect the latest prior promise and the last resolved checkpoint deterministically.

## Start

`foundation_core` provides `Promise`, `PromiseHandle`, `CreateOutcome`, `CreatePromiseRequest`, `CreateTaskRequest`, `CreateScheduleRequest`, `Schedule`, `PromiseConfig`, `PromiseStoreError`, `PromiseStore`, `PromiseTransport`, `MemoryPromiseStore`, `DurablePromises`, `BoundCreateOutcome`, `DurableTaskClient`, builders, and `TaskContext`.
`foundation_db` provides separate `SqlitePromiseStore` (`sqlite/store.rs`) and `PostgresPromiseStore` (`postgres/store.rs`) implementations with in-place `0001_setup_tables.sql` schemas.
`foundation_promise` provides `PromiseServer`, `PromiseRpcService`, `core/codec.rs`, plain Hypertext Transfer Protocol (HTTP) JavaScript Object Notation (JSON) routes, and `RemotePromiseTransport`.

## Behaviours

- B1: `Promise`, `PromiseHandle`, `CreatePromiseRequest`, `CreateTaskRequest`, `CreateScheduleRequest`, and `Schedule` add `pub ancestry_group_id: Option<String>`. Signed requests include `ancestry_group_id` in `CanonicalSigningPayload`. `tick_schedules` propagates `schedule.ancestry_group_id` onto each spawned task.
- B2: `normalize_ancestry_group_id` runs before lock acquisition or quarantine checks. It trims whitespace, converts American Standard Code for Information Interchange (ASCII) letters to lowercase, checks non-emptiness, enforces `PromiseConfig::max_ancestry_group_id_bytes` (default `256`), and allows only `[a-z0-9_-]`. Invalid values return `PromiseStoreError::InvalidAncestryGroupId { reason }`.
- B3: Idempotent `create_promise`, `create_task`, and `create_schedule` calls compare normalized `ancestry_group_id` values against the stored record. A mismatch returns `PromiseStoreError::ParameterConflict`.
- B4: `AncestrySnapshot { latest: Option<Promise>, latest_resolved: Option<Promise> }` orders `latest` by `(created_at DESC, id DESC)`. It orders `latest_resolved` (filtered to `PromiseStatus::Resolved`) by `(settled_at DESC, created_at DESC, id DESC)` in SQLite and memory, and `(settled_at DESC NULLS LAST, created_at DESC, id DESC)` in PostgreSQL. Snapshots are read-only and do not mutate expired `Pending` promises.
- B5: `CreateOutcome` carries `ancestry: Option<AncestrySnapshot>` on both `Created` and `Existing` variants. When `ancestry_group_id` is `Some(_)`, the store returns `Some(snapshot)` representing the current group head computed with `exclude_promise_id = Some(promise.id)`. It is not a historical snapshot frozen at `created_at`. On `Created`, this returns the latest prior promise. On `Existing`, this returns the current group head excluding `promise.id`. When `ancestry_group_id` is `None`, `ancestry` is `None`.
- B6: `PromiseStore`, `PromiseTransport`, `LocalStoreTransport`, `RemotePromiseTransport`, `PromiseServer`, and `DurablePromises` (`valtron/mod.rs`) expose `get_ancestry_latest`. `DurableTaskClient` exposes `get_ancestry_latest` and `get_ancestry_latest_excluding`. All client and child builders add `.with_ancestry_group_id(...)`. `BoundCreateOutcome`, `TaskHandle`, and `ChildHandle` expose `.ancestry()`. `TaskContext::new` keeps its existing signature (defaulting `ancestry_group_id` to `None`), and `TaskContext` adds `.with_ancestry_group_id(...)`, `.ancestry_group_id()`, and `.ancestry_latest()` (current group head excluding `self.promise_id`).
- B7: SQLite and PostgreSQL `0001_setup_tables.sql` add nullable `ancestry_group_id TEXT` to `durable_promises` and `durable_schedules`, plus two partial indexes (`WHERE ancestry_group_id IS NOT NULL`) for `latest` and `latest_resolved`. `SqlitePromiseStore` and `PostgresPromiseStore` stay strictly separate with zero Structured Query Language (SQL) in `shared/`.
- B8: `foundation_promise` extends `promise.proto` with `AncestrySnapshot`, `GetAncestryLatest` Remote Procedure Call (RPC), `PROMISE_ERROR_KIND_INVALID_ANCESTRY_GROUP_ID`, and `ancestry_group_id` / `ancestry` fields. `core/codec.rs` preserves raw `ancestry_group_id` strings without normalization so server signature verification inspects client-signed inputs. Plain HTTP/JSON unpacks `outcome.into_parts()` to return `"ancestry": ancestry` on `POST /v1/promises` and `POST /v1/tasks`, and adds `GET /v1/ancestry/:group_id`.

## Checks

| Order | Check | Trigger | Purpose |
| --- | --- | --- | --- |
| 01 | 01-ancestry-group-id | after-feature | Acceptance tests in `foundation_core`, `define_driver_suite!` SQLite and PostgreSQL tests in `foundation_db`, and ConnectRPC plus HTTP/JSON tests in `foundation_promise` pass. |
| 02 | 02-story-verification | after-story | Full verification passes on macOS, Kiri Linux, and WebAssembly (Wasm) Continuous Integration (CI) targets. |

## Authority and boundaries

This story owns:
- `AncestrySnapshot`, `normalize_ancestry_group_id`, `PromiseStoreError::InvalidAncestryGroupId`, `PromiseConfig::max_ancestry_group_id_bytes`, `Promise`, `PromiseHandle`, `CreateOutcome`, `CreatePromiseRequest`, `CreateTaskRequest`, `CreateScheduleRequest`, `Schedule`, `PromiseStore`, `PromiseTransport`, `MemoryPromiseStore`, `DurablePromises`, `BoundCreateOutcome`, `DurableTaskClient`, builders, handles, and `TaskContext` updates in `backends/foundation_core/src/durable/promises/`
- In-place `0001_setup_tables.sql` Data Definition Language (DDL) updates, separate `SqlitePromiseStore` (`sqlite/store.rs`) and `PostgresPromiseStore` (`postgres/store.rs`) implementations, and `CreateOutcome` match updates in `backends/foundation_db/`
- Protocol Buffers (Protobuf) additions in `backends/foundation_promise/proto/ewe/promise/v1/promise.proto`, `PromiseServer`, `PromiseRpcService`, `core/codec.rs`, plain HTTP/JSON routes in `http/mod.rs`, and `RemotePromiseTransport` in `backends/foundation_promise/`
- Acceptance and driver tests under `tests/` across `foundation_core`, `foundation_db`, and `foundation_promise`

Hierarchical or nested ancestry groups, full history pagination over an ancestry group, and automatic retention pruning remain outside this story.
