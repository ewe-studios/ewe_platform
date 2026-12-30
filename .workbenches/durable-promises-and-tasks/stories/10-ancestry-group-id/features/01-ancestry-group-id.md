# Feature: Flat ancestry group identifiers and ancestry snapshots

## Glossary

| Term | Definition |
| --- | --- |
| Ancestry group | A flat logical sequence of unique promises that share one normalized `ancestry_group_id` string. |
| Ancestry snapshot | A pair of optional promises (`latest` and `latest_resolved`) representing the head of one ancestry group. |
| Application Programming Interface (API) | A set of Rust traits, structs, and methods that callers use to interact with a subsystem. |
| American Standard Code for Information Interchange (ASCII) | The 7-bit character set used for normalized ancestry group identifiers (`a-z`, `0-9`, `-`, `_`). |
| Coordinated Universal Time (UTC) | The global time standard used for all millisecond timestamps read from the injected `Clock`. |
| Data Definition Language (DDL) | The database table and index statements in `0001_setup_tables.sql`. |
| Hypertext Transfer Protocol (HTTP) | The wire protocol for ConnectRPC and plain JSON endpoints. |
| JavaScript Object Notation (JSON) | A text data format used in HTTP routes and Connect JSON messages. |
| Protocol Buffers (Protobuf) | The schema language in `promise.proto` compiled by `buffa-build` and `foundation_connectrpc_codegen`. |
| Remote Procedure Call (RPC) | A typed network request and response exchange over Connect, gRPC, or gRPC-Web. |
| Structured Query Language (SQL) | The database language used separately by `SqlitePromiseStore` and `PostgresPromiseStore`. |
| Universally Unique Identifier (UUID) | The 128-bit version eight identifier used for deterministic `PromiseId` values. |
| WebAssembly (Wasm) | A portable compilation target verified alongside native macOS and Linux builds. |

## Context

### 1. Domain types, validation, and configuration

#### 1.1 `AncestrySnapshot` and `PromiseConfig`

Add `AncestrySnapshot` to `backends/foundation_core/src/durable/promises/shared/types.rs` and re-export it from `durable::promises::shared`:

```rust
/// Snapshot of the latest promises in one flat `ancestry_group_id`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AncestrySnapshot {
    /// Latest promise in the group regardless of status (pending, resolved, or rejected).
    pub latest: Option<Promise>,
    /// Latest promise in the group whose status is `PromiseStatus::Resolved`.
    pub latest_resolved: Option<Promise>,
}

impl AncestrySnapshot {
    /// Returns `true` when neither `latest` nor `latest_resolved` is present.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.latest.is_none() && self.latest_resolved.is_none()
    }

    /// Borrows the result payload of `latest_resolved`, if present.
    #[must_use]
    pub fn latest_resolved_result(&self) -> Option<&PromisePayload> {
        self.latest_resolved
            .as_ref()
            .and_then(|promise| promise.result.as_ref())
    }
}
```

Add `pub max_ancestry_group_id_bytes: usize` to `PromiseConfig`:
- Default value: `256` bytes (matching standard bounded database identifier columns).
- Builder method: `pub const fn with_max_ancestry_group_id_bytes(mut self, bytes: usize) -> Self`.

Add `InvalidAncestryGroupId { reason: String }` to `PromiseStoreError` in `backends/foundation_core/src/durable/promises/shared/error.rs`:

```rust
/// Ancestry group identifier fails normalization, character set, or length checks.
#[display("invalid ancestry_group_id: {reason}")]
InvalidAncestryGroupId {
    /// Explanation of the validation failure.
    reason: String,
},
```

#### 1.2 Normalization and flat validation

Define `normalize_ancestry_group_id` in `backends/foundation_core/src/durable/promises/shared/types.rs`:

```rust
/// Normalizes and validates a flat `ancestry_group_id` against `max_bytes`.
///
/// Trims surrounding whitespace, converts ASCII letters to lowercase, enforces
/// non-emptiness and `max_bytes`, and allows only `[a-z0-9_-]`.
///
/// # Errors
///
/// Returns [`PromiseStoreError::InvalidAncestryGroupId`] when validation fails.
pub fn normalize_ancestry_group_id(
    raw: &str,
    max_bytes: usize,
) -> Result<String, PromiseStoreError>;
```

Validation rules:
1. Trim leading and trailing whitespace (`raw.trim()`).
2. Convert American Standard Code for Information Interchange (ASCII) letters to lowercase (`to_ascii_lowercase()`).
3. Reject an empty string with `InvalidAncestryGroupId`.
4. Reject any string whose 8-bit Unicode Transformation Format (UTF-8) byte length exceeds `max_bytes` (or when `max_bytes == 0`) with `InvalidAncestryGroupId`.
5. Reject any character outside `b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_'` with `InvalidAncestryGroupId`. This forbids `.`, `/`, `:`, `\`, spaces, and control characters so ancestry groups stay strictly flat and URL-safe.

Apply `normalize_ancestry_group_id` identically on `create_promise`, `create_task`, `create_schedule`, and `get_ancestry_latest`.
On create operations, run `normalize_ancestry_group_id` in Step 1 before acquiring state locks or checking quarantine.

#### 1.3 Model, request, and `CreateOutcome` updates

Add `pub ancestry_group_id: Option<String>` to:
- `Promise` (stores the normalized lowercase value when present).
- `PromiseHandle` (populated from `promise.ancestry_group_id` in `PromiseHandle::from_promise`).
- `CreatePromiseRequest` (included in `CanonicalSigningPayload` via `push_opt_str(&mut out, self.ancestry_group_id.as_deref())`).
- `CreateTaskRequest` (included in `CanonicalSigningPayload` via `push_opt_str(&mut out, self.ancestry_group_id.as_deref())`).
- `CreateScheduleRequest` and `Schedule` (included in `CanonicalSigningPayload` and copied onto every task spawned by `tick_schedules`).

Update `CreateOutcome` to carry `ancestry: Option<AncestrySnapshot>` on both variants:

```rust
/// Result of `create_promise` or `create_task` distinguishing new creation from idempotent replay.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CreateOutcome {
    /// Store persisted a new promise record.
    Created {
        /// Newly created promise.
        promise: Promise,
        /// Latest prior promises in `promise.ancestry_group_id` when set.
        ancestry: Option<AncestrySnapshot>,
    },
    /// Store returned an existing matching promise record unchanged.
    Existing {
        /// Existing matched promise.
        promise: Promise,
        /// Current group head excluding `promise.id` when `promise.ancestry_group_id` is set.
        ancestry: Option<AncestrySnapshot>,
    },
}
```

On `Created`, `ancestry` holds the latest prior promise and latest prior resolved promise.
On `Existing`, `ancestry` holds the current group head (`latest` and `latest_resolved`) excluding `promise.id`.
`CreateOutcome::Existing` does not return a historical snapshot frozen at `created_at`.

Keep all existing helper methods on `CreateOutcome` (`is_created`, `is_existing`, `promise`, `into_promise`, `id`, `unique_name`, `status`, `task`, `task_id`, `handle`, `into_handle`, `into_future`), and add:
- `pub const fn created(promise: Promise, ancestry: Option<AncestrySnapshot>) -> Self`
- `pub const fn existing(promise: Promise, ancestry: Option<AncestrySnapshot>) -> Self`
- `pub const fn ancestry(&self) -> Option<&AncestrySnapshot>`
- `pub fn into_parts(self) -> (Promise, Option<AncestrySnapshot>)`

---

### 2. Deterministic ordering, self-exclusion, and idempotency semantics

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
*Caption: Create-time outcomes and `TaskContext::ancestry_latest` return the current group head excluding the current promise.*

#### 2.1 Deterministic total ordering and read-only execution

All three stores (`MemoryPromiseStore`, `SqlitePromiseStore`, and `PostgresPromiseStore`) MUST produce identical results for `AncestrySnapshot`:
- **`latest`**: Consider all promises in the store whose normalized `ancestry_group_id == Some(group_id)` (and `id != exclude_id` when `exclude_promise_id == Some(exclude_id)`), regardless of `PromiseStatus`.
  Order by **`created_at DESC, id DESC`** and select the first row.
- **`latest_resolved`**: Consider all promises in the store whose normalized `ancestry_group_id == Some(group_id)`, `status == PromiseStatus::Resolved`, and `id != exclude_id` when `exclude_promise_id == Some(exclude_id)`.
  Order by **`settled_at DESC, created_at DESC, id DESC`** in memory and SQLite, and **`settled_at DESC NULLS LAST, created_at DESC, id DESC`** in PostgreSQL.
- **UUID tie-breaking**: Compare `id` by canonical lowercase hyphenated Universally Unique Identifier (UUID) text order, which matches `PromiseId` `Ord` order.
- **`MemoryPromiseStore` tracking**: Add `settled_at_by_id: BTreeMap<PromiseId, u64>` to `MemoryState`. Record `now` in `settled_at_by_id` on every terminal settlement (`settle_promise`, `settle_task`, `cancel`, `expire_deadline`) and in `MemoryPromiseStore::create_inner` whenever `status.is_terminal()`.
- **Read-only snapshots (no lazy expiry)**: `get_ancestry_latest` and create-time snapshots are strictly read-only. They do not mutate expired `Pending` promises. This keeps `GetAncestryLatest` compliant with `NO_SIDE_EFFECTS`.

#### 2.2 Self-exclusion and current-head rules

`exclude_promise_id` removes `promise.id` from the **current** group head (`latest` and `latest_resolved`).
It never computes a historical snapshot frozen at `created_at`.
- On `CreateOutcome::Created`, this returns the latest prior promise.
- On `CreateOutcome::Existing` or `TaskContext::ancestry_latest()`, this returns the current group head excluding `promise.id`, including any later promises in the same group.

| Operation | `exclude_promise_id` | Returned `AncestrySnapshot` |
| --- | --- | --- |
| `create_promise` / `create_task` (`ancestry_group_id == None`) | Not applicable | `ancestry: None` |
| `create_promise` / `create_task` (`Created`, `ancestry_group_id == Some(g)`) | `Some(new_promise.id)` | `Some(snapshot)` of latest prior promises in `g`, computed atomically in the same transaction |
| `create_promise` / `create_task` (`Existing`, `ancestry_group_id == Some(g)`) | `Some(existing.id)` | `Some(snapshot)` of the current group head in `g` excluding `existing.id` (not frozen at `created_at`) |
| `TaskContext::ancestry_latest()` | `Some(self.promise_id)` | `Ok(None)` if `ancestry_group_id == None`, else `Ok(Some(snapshot))` of the current group head in `g` excluding `self.promise_id` |
| `get_ancestry_latest(g, None)` | `None` | Current `AncestrySnapshot` across all promises in `g` (including pending and settled) |
| `get_ancestry_latest(g, Some(id))` | `Some(id)` | Current `AncestrySnapshot` across all promises in `g` except `id` |

Note on `get_by_id` and `get_by_name`:
- `get_by_id` and `get_by_name` continue to return `Option<Promise>` without breaking existing callers.
- Callers inspect `promise.ancestry_group_id` and invoke `get_ancestry_latest` when they need the current group snapshot.

#### 2.3 Validation order and idempotency parameter checks

In `create_promise`, `create_task`, and `create_schedule`:
1. Run `normalize_ancestry_group_id` in Step 1 alongside `retry_policy.validate` and `quarantine_policy.validate`, before acquiring state locks or checking quarantine. Return `InvalidAncestryGroupId` on invalid input.
2. When an existing record matches `unique_name`, verify `existing.ancestry_group_id == normalized_ancestry_group_id`.
3. If they differ, return `Err(PromiseStoreError::ParameterConflict)`.

---

### 3. Store, Transport, Client, Builder, and Worker APIs

#### 3.1 `PromiseStore`, `PromiseTransport`, and `PromiseServer`

Add one method to `PromiseStore`, `PromiseTransport`, `LocalStoreTransport`, `RemotePromiseTransport`, and `PromiseServer`:

```rust
/// Reads the current [`AncestrySnapshot`] for `ancestry_group_id`,
/// optionally excluding `exclude_promise_id`.
fn get_ancestry_latest<'a>(
    &'a self,
    ancestry_group_id: &'a str,
    exclude_promise_id: Option<PromiseId>,
) -> PromiseFuture<'a, AncestrySnapshot>;
```

#### 3.2 `DurableTaskClient`, `DurablePromises`, builders, and handles

Add to `DurableTaskClient`:
- `pub fn get_ancestry_latest<'a>(&'a self, ancestry_group_id: &'a str) -> ClientFuture<'a, AncestrySnapshot>`: delegates with `exclude_promise_id = None`.
- `pub fn get_ancestry_latest_excluding<'a>(&'a self, ancestry_group_id: &'a str, exclude_promise_id: PromiseId) -> ClientFuture<'a, AncestrySnapshot>`: delegates with `exclude_promise_id = Some(exclude_promise_id)`.

Add to `backends/foundation_core/src/durable/promises/valtron/mod.rs`:
- On `BoundCreateOutcome<S>`: `pub const fn ancestry(&self) -> Option<&AncestrySnapshot>`.
- On `DurablePromises<S>`: `pub async fn get_ancestry_latest(&self, ancestry_group_id: &str, exclude_promise_id: Option<PromiseId>) -> Result<AncestrySnapshot, PromiseStoreError>`.

Add `.with_ancestry_group_id(mut self, group_id: impl Into<String>) -> Self` to:
- `ExecutionBuilder`
- `RemoteScheduleBuilder`
- `ChildExecutionBuilder`
- `ChildTaskBuilder`
- `ChildScheduleBuilder`

Add `.ancestry(&self) -> Option<&AncestrySnapshot>` to:
- `TaskHandle`
- `ChildHandle`

#### 3.3 `TaskContext`

Store `ancestry_group_id: Option<String>` on `TaskContext`.
Keep the existing `TaskContext::new` signature unchanged (defaulting `ancestry_group_id` to `None`).
Add `pub fn with_ancestry_group_id(mut self, group_id: Option<String>) -> Self`.
`DurableWorker::dispatch_inner` passes `locked.ancestry_group_id` via `.with_ancestry_group_id(...)`.
`ChildTaskBuilder::execute` passes `promise.ancestry_group_id` via `.with_ancestry_group_id(...)`.
Expose two query methods on `TaskContext`:
- `pub fn ancestry_group_id(&self) -> Option<&str>`: borrows the normalized ancestry group identifier, if any.
- `pub fn ancestry_latest(&self) -> WorkerFuture<'_, Option<AncestrySnapshot>>`:
  - Returns `Ok(None)` immediately when `self.ancestry_group_id` is `None`.
  - Calls `self.transport.get_ancestry_latest(group_id, Some(self.promise_id)).await` when `Some(group_id)`. This returns the current group head excluding `self.promise_id`.

---

### 4. Structured Query Language (SQL) schema and backend separation

Update both `0001_setup_tables.sql` files in place. Do not create a `0002` migration file.
Keep `SqlitePromiseStore` (`backends/foundation_db/src/stores/durable_promises/sqlite/store.rs`) and `PostgresPromiseStore` (`backends/foundation_db/src/stores/durable_promises/postgres/store.rs`) strictly separate with zero SQL in `backends/foundation_db/src/stores/durable_promises/shared/helpers.rs`.

#### 4.1 SQLite (`sqlite/migrations/durable_promises_sqlite/0001_setup_tables.sql`)

Add `ancestry_group_id TEXT` to `durable_promises` and `durable_schedules`.
Add two partial indexes on `durable_promises`:

```sql
CREATE INDEX IF NOT EXISTS idx_durable_promises_ancestry_latest
    ON durable_promises(ancestry_group_id, created_at DESC, id DESC)
    WHERE ancestry_group_id IS NOT NULL;

CREATE INDEX IF NOT EXISTS idx_durable_promises_ancestry_latest_resolved
    ON durable_promises(ancestry_group_id, settled_at DESC, created_at DESC, id DESC)
    WHERE ancestry_group_id IS NOT NULL AND status = 'resolved';
```

#### 4.2 PostgreSQL (`postgres/migrations/durable_promises_postgres/0001_setup_tables.sql`)

Add `ancestry_group_id TEXT` to `durable_promises` and `durable_schedules`.
Add two partial indexes on `durable_promises`, using `settled_at DESC NULLS LAST` for `latest_resolved`:

```sql
CREATE INDEX IF NOT EXISTS idx_durable_promises_ancestry_latest
    ON durable_promises(ancestry_group_id, created_at DESC, id DESC)
    WHERE ancestry_group_id IS NOT NULL;

CREATE INDEX IF NOT EXISTS idx_durable_promises_ancestry_latest_resolved
    ON durable_promises(ancestry_group_id, settled_at DESC NULLS LAST, created_at DESC, id DESC)
    WHERE ancestry_group_id IS NOT NULL AND status = 'resolved';
```

In `PostgresPromiseStore`, the `latest_resolved` query MUST order by `settled_at DESC NULLS LAST, created_at DESC, id DESC`.

---

### 5. Protocol Buffers (Protobuf), ConnectRPC, and HTTP/JSON layers

#### 5.1 `proto/ewe/promise/v1/promise.proto`

- Add `PROMISE_ERROR_KIND_INVALID_ANCESTRY_GROUP_ID = 42;` to `enum PromiseErrorKind`.
- Add message `AncestrySnapshot`:
  ```protobuf
  message AncestrySnapshot {
    Promise latest = 1;
    Promise latest_resolved = 2;
  }
  ```
- Extend existing messages with additive fields:
  - `Promise`: `optional string ancestry_group_id = 22;`
  - `PromiseHandle`: `optional string ancestry_group_id = 14;`
  - `CreatePromiseRequest`: `optional string ancestry_group_id = 15;`
  - `CreatePromiseResponse`: `AncestrySnapshot ancestry = 3;`
  - `CreateTaskRequest`: `optional string ancestry_group_id = 16;`
  - `CreateTaskResponse`: `AncestrySnapshot ancestry = 3;`
  - `Schedule`: `optional string ancestry_group_id = 22;`
  - `CreateScheduleRequest`: `optional string ancestry_group_id = 14;`
- Add RPC request, response, and service method:
  ```protobuf
  message GetAncestryLatestRequest {
    string ancestry_group_id = 1;
    optional string exclude_promise_id = 2;
  }

  message GetAncestryLatestResponse {
    AncestrySnapshot snapshot = 1;
  }
  ```
  In `service PromiseService`:
  ```protobuf
  rpc GetAncestryLatest(GetAncestryLatestRequest) returns (GetAncestryLatestResponse) {
    option idempotency_level = NO_SIDE_EFFECTS;
  }
  ```
- Map `PromiseStoreError::InvalidAncestryGroupId { reason }` to ConnectRPC `Code::InvalidArgument` with lossless `PromiseErrorDetail { kind: PROMISE_ERROR_KIND_INVALID_ANCESTRY_GROUP_ID, message: reason }`.
- In `backends/foundation_promise/src/core/codec.rs`, encode and decode `ancestry_group_id` verbatim without normalization. This ensures server signature verification runs on the raw client-signed string before store normalization.

#### 5.2 Plain Hypertext Transfer Protocol (HTTP) JavaScript Object Notation (JSON) routes

Update `backends/foundation_promise/src/http/mod.rs`:
- `POST /v1/promises` and `POST /v1/tasks`: unpack `let (promise, ancestry) = outcome.into_parts();` and return `"created"`, `"promise": promise`, and `"ancestry": ancestry` in the JSON response.
- `GET /v1/ancestry/:group_id` (optional query parameter `exclude_promise_id=<uuid>`) -> calls `server.get_ancestry_latest(&group_id, exclude_promise_id)` and returns `200 OK` JSON `AncestrySnapshot`.
- Map `PromiseStoreError::InvalidAncestryGroupId { .. }` to HTTP status `400` with code `"invalid_argument"`.

---

## Scenarios

```gherkin
Feature: Flat ancestry group identifiers and ancestry snapshots

  Rule: Ancestry group identifiers are flat, normalized, and validated strictly

    Scenario: Ancestry group identifier trims whitespace and normalizes to lowercase
      Given a PromiseStore with default PromiseConfig
      When a requester creates a promise with ancestry_group_id "  Stream-Orders_01  "
      Then the stored promise has ancestry_group_id "stream-orders_01"
      And get_ancestry_latest("STREAM-ORDERS_01", None) returns that promise as latest

    Scenario: Invalid or nested ancestry group identifiers fail with InvalidAncestryGroupId
      Given a PromiseStore with max_ancestry_group_id_bytes 64
      When a requester calls create_promise or get_ancestry_latest with "", "   ", "a/b", "a.b", "a:b", or a 65-byte identifier
      Then the store returns Err(PromiseStoreError::InvalidAncestryGroupId)

    Scenario: Idempotent create rejects a mismatched ancestry_group_id with ParameterConflict
      Given an existing promise "commit-001" with ancestry_group_id "stream-a"
      When a requester replays create_promise for "commit-001" with ancestry_group_id "stream-b" or None
      Then the store returns Err(PromiseStoreError::ParameterConflict)

  Rule: Create-time ancestry snapshots exclude the returned promise and track both latest and latest_resolved

    Scenario: First promise in an ancestry group receives an empty AncestrySnapshot
      Given an empty PromiseStore
      When a requester creates promise "offset-1" with ancestry_group_id "orders-p0"
      Then create_promise returns Created with ancestry Some(AncestrySnapshot { latest: None, latest_resolved: None })

    Scenario: Subsequent promises see the latest prior promise and the last resolved checkpoint
      Given promise "offset-1" in "orders-p0" created at T1 and resolved at T2 with offset 100
      And promise "offset-2" in "orders-p0" created at T3 and settled as RejectedFailed at T4
      When a requester creates promise "offset-3" in "orders-p0" at T5
      Then create_promise returns Created with latest equal to "offset-2" and latest_resolved equal to "offset-1"
      And "offset-3" does not appear in its own create-time AncestrySnapshot

    Scenario: Idempotent replay returns the current group head excluding the replayed promise itself
      Given promise "offset-1" in "orders-p0" resolved at T2
      And promise "offset-2" in "orders-p0" created at T3
      And promise "offset-3" in "orders-p0" created at T4 and resolved at T5
      When the requester replays create_promise for "offset-2" with identical parameters
      Then create_promise returns Existing with latest equal to "offset-3" and latest_resolved equal to "offset-3"
      And "offset-2" does not appear in the returned AncestrySnapshot

    Scenario: Invalid ancestry_group_id fails before quarantine rejection and snapshots stay read-only
      Given a PromiseStore with an active quarantine record and an expired Pending promise in "orders-p0"
      When a requester sends an invalid ancestry_group_id "bad/group" on create_task
      Then the store returns Err(PromiseStoreError::InvalidAncestryGroupId) without incrementing quarantine rejection counters
      And calling get_ancestry_latest("orders-p0", None) does not mutate the expired Pending promise

    Scenario: Deterministic tie-breaking orders same-millisecond promises identically across backends
      Given two promises in "orders-p0" created at the exact same Clock timestamp T1
      When a caller invokes get_ancestry_latest("orders-p0", None)
      Then latest equals the promise with the greater canonical UUID id
      And when both resolve at the same timestamp T2, latest_resolved equals the promise with the greater created_at then id

  Rule: Workers, schedules, SQL drivers, and network transports expose identical ancestry behavior

    Scenario: Running worker reads prior checkpoint through TaskContext::ancestry_latest
      Given a resolved task "sync-1" in "ledger-sync" with result offset 42 and a pending task "sync-2" in "ledger-sync"
      When DurableWorker dispatches "sync-2" and the handler calls ctx.ancestry_latest()
      Then ctx.ancestry_latest() returns Some(AncestrySnapshot) with latest "sync-1" and latest_resolved "sync-1" excluding "sync-2"

    Scenario: Recurring schedule propagates ancestry_group_id to every spawned task
      Given an active Schedule with ancestry_group_id "nightly-rollup"
      When tick_schedules fires two consecutive scheduled runs
      Then each spawned task carries ancestry_group_id "nightly-rollup" and links to the prior run in that group

    Scenario: SQLite, PostgreSQL, ConnectRPC, and HTTP/JSON round-trip ancestry snapshots and errors losslessly
      Given SqlitePromiseStore and PostgresPromiseStore wired into define_driver_suite! and PromiseServer exposed over ConnectRPC and HTTP/JSON
      When clients create grouped promises, call GetAncestryLatest, call GET /v1/ancestry/:group_id, and send an invalid group id
      Then AncestrySnapshot and InvalidAncestryGroupId round-trip identically across every backend and transport
```

## Task breakdown

1. **Core types, error, config, and validation (`foundation_core`)**:
   - Add `PromiseStoreError::InvalidAncestryGroupId { reason }` in `error.rs`.
   - Add `AncestrySnapshot`, `normalize_ancestry_group_id`, `PromiseConfig::max_ancestry_group_id_bytes`, `ancestry_group_id` fields, `CanonicalSigningPayload` encoding, and `CreateOutcome` updates in `types.rs` and `mod.rs`.
2. **Store, memory backend, Valtron wrapper, client, builders, and worker (`foundation_core`)**:
   - Add `get_ancestry_latest` to `PromiseStore`, `PromiseTransport`, `LocalStoreTransport`, `DurablePromises` (`valtron/mod.rs`), and `DurableTaskClient`.
   - Add `.ancestry()` on `BoundCreateOutcome` (`valtron/mod.rs`).
   - Update `MemoryPromiseStore`: validate `ancestry_group_id` in Step 1 before lock acquisition or quarantine, record `settled_at_by_id` in `create_inner` when `status.is_terminal()` and on terminal settlements, compute read-only snapshots, enforce idempotency checks, propagate schedule `ancestry_group_id`, and implement `get_ancestry_latest`.
   - Add `.with_ancestry_group_id(...)` on all builders, `.ancestry()` on `TaskHandle` and `ChildHandle`, and `.with_ancestry_group_id(...)` / `.ancestry_group_id()` / `.ancestry_latest()` on `TaskContext` (keeping `TaskContext::new` unchanged).
   - Add acceptance tests in `backends/foundation_core/tests/promises/`.
3. **SQLite and PostgreSQL stores (`foundation_db`)**:
   - Update both `0001_setup_tables.sql` files in place with `ancestry_group_id` columns and partial indexes (`settled_at DESC NULLS LAST` in PostgreSQL).
   - Implement ancestry storage, Step 1 validation, idempotency checks, read-only create-time snapshots, schedule propagation, and `get_ancestry_latest` (`ORDER BY settled_at DESC NULLS LAST` in PostgreSQL) separately in `sqlite/store.rs` and `postgres/store.rs`.
   - Update the two `CreateOutcome` match sites in `backends/foundation_db/tests/sql_promise_store_tests.rs` (lines 5462 and 5491) and extend `define_driver_suite!` tests in `backends/foundation_db/tests/`.
4. **Protobuf, ConnectRPC, and HTTP/JSON (`foundation_promise`)**:
   - Update `promise.proto` and regenerate Protobuf code.
   - Update `core/codec.rs` (verbatim `ancestry_group_id` encoding and decoding without normalization), `core/server.rs`, `core/rpc.rs`, `http/mod.rs` (`POST /v1/promises` and `POST /v1/tasks` unpacking `outcome.into_parts()` to return `"ancestry": ancestry`, plus `GET /v1/ancestry/:group_id`), and `client/mod.rs` (`RemotePromiseTransport`).
   - Add ConnectRPC and HTTP/JSON integration tests in `backends/foundation_promise/tests/`.

## Scope

This feature owns:
- `AncestrySnapshot`, `normalize_ancestry_group_id`, `PromiseStoreError::InvalidAncestryGroupId`, `PromiseConfig::max_ancestry_group_id_bytes`, model/request/outcome updates, `PromiseStore`, `PromiseTransport`, `MemoryPromiseStore`, `DurablePromises`, `BoundCreateOutcome`, `DurableTaskClient`, builders, handles, and `TaskContext` in `backends/foundation_core/src/durable/promises/`
- In-place `0001_setup_tables.sql` updates, separate `SqlitePromiseStore` (`sqlite/store.rs`) and `PostgresPromiseStore` (`postgres/store.rs`) implementations, and `CreateOutcome` match updates in `backends/foundation_db/`
- `promise.proto`, `PromiseServer`, `PromiseRpcService`, `core/codec.rs`, plain HTTP/JSON routes in `http/mod.rs`, and `RemotePromiseTransport` in `backends/foundation_promise/`
- Acceptance and driver tests under `tests/` across `foundation_core`, `foundation_db`, and `foundation_promise`

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Flat Grouping | An `ancestry_group_id` is a flat `[a-z0-9_-]` string with no nesting or hierarchy semantics. |
| L2 | Self Exclusion | Create-time snapshots and `TaskContext::ancestry_latest` return the current group head excluding `promise.id`. |
| L3 | Deterministic Order | `latest` orders by `(created_at DESC, id DESC)` and `latest_resolved` orders by `(settled_at DESC [NULLS LAST in PostgreSQL], created_at DESC, id DESC)` identically across all stores. |
| L4 | Idempotency Safety | Replaying an existing `unique_name` with a different normalized `ancestry_group_id` returns `ParameterConflict`. |
| L5 | Configurable Bounds | `PromiseConfig::max_ancestry_group_id_bytes` (default `256`) controls the length cap; no hard-coded limit sits in the code path. |
| L6 | Backend Separation | `SqlitePromiseStore` and `PostgresPromiseStore` own their own native SQL separately; `shared/helpers.rs` contains zero SQL. |
| L7 | Read-Only Snapshots | `get_ancestry_latest` and create-time snapshots never mutate expired `Pending` promises. |

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | `CreateOutcome::ancestry()` is `Some(_)` if and only if `promise.ancestry_group_id` is `Some(_)`. |
| I2 | `AncestrySnapshot::latest_resolved` is always `None` or a promise with `status == PromiseStatus::Resolved`. |
| I3 | A stored `ancestry_group_id` is always trimmed, lowercase, non-empty, within `max_ancestry_group_id_bytes`, and restricted to `[a-z0-9_-]`. |
| I4 | `TaskContext::ancestry_latest()` never returns the running task's own `PromiseId` in `latest` or `latest_resolved`. |
| I5 | Every test lives under `tests/` with zero inline `#[cfg(test)]` modules in source files. |
