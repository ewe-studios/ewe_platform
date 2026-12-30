# Feature: Append-only audit log and chronological history queries

## Glossary

| Term | Definition |
| --- | --- |
| Application Programming Interface (API) | A set of Rust traits, structs, and methods that callers use to interact with a subsystem. |
| Audit event | An immutable record that captures one real state transition on a durable promise or task. |
| Coordinated Universal Time (UTC) | The global time standard used for millisecond timestamps from the injected `Clock`. |
| Cursor pagination | Page-by-page retrieval that resumes after the previous page's highest `seq` value (`after_seq`). |
| Domain-Specific Language (DSL) | The structured `given_*`, `when_*`, `then_*`, and `and_*` test helpers used in acceptance tests. |
| Fence token | A monotonically increasing `u64` counter on a task that rejects stale worker mutations. |
| JavaScript Object Notation (JSON) | A structured object format stored in the `details` column (`TEXT` on SQLite, `JSONB` on PostgreSQL). |
| Root scope | The normalized lowercase workflow scope string shared by a root promise and all descendants. |
| Structured Query Language (SQL) | The relational database language used by the SQLite and PostgreSQL store backends. |
| Version eight universally unique identifier (UUIDv8) | A deterministic 128-bit identifier derived from a BLAKE3 seed with no global randomness. |

## Context

### 1. Append-only SQL schema

Add `durable_promise_audit_events` in place to both `0001_setup_tables.sql` migration files.
Do not create a `0002` migration file.

SQLite (`backends/foundation_db/src/stores/durable_promises/sqlite/migrations/durable_promises_sqlite/0001_setup_tables.sql`):

```sql
CREATE TABLE IF NOT EXISTS durable_promise_audit_events (
    seq            BIGINT PRIMARY KEY,
    event_id       TEXT NOT NULL UNIQUE,
    promise_id     TEXT NOT NULL REFERENCES durable_promises(id) ON DELETE RESTRICT,
    root_scope     TEXT NOT NULL,
    task_id        TEXT,
    event_type     TEXT NOT NULL,
    actor_identity TEXT,
    fence          BIGINT,
    from_status    TEXT,
    to_status      TEXT NOT NULL,
    occurred_at    BIGINT NOT NULL,
    details        TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_durable_promise_audit_promise_seq
    ON durable_promise_audit_events(promise_id, seq);

CREATE INDEX IF NOT EXISTS idx_durable_promise_audit_root_scope_seq
    ON durable_promise_audit_events(root_scope, seq);
```

PostgreSQL (`backends/foundation_db/src/stores/durable_promises/postgres/migrations/durable_promises_postgres/0001_setup_tables.sql`):

```sql
CREATE TABLE IF NOT EXISTS durable_promise_audit_events (
    seq            BIGINT PRIMARY KEY,
    event_id       TEXT NOT NULL UNIQUE,
    promise_id     TEXT NOT NULL REFERENCES durable_promises(id) ON DELETE RESTRICT,
    root_scope     TEXT NOT NULL,
    task_id        TEXT,
    event_type     TEXT NOT NULL,
    actor_identity TEXT,
    fence          BIGINT,
    from_status    TEXT,
    to_status      TEXT NOT NULL,
    occurred_at    BIGINT NOT NULL,
    details        JSONB NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_durable_promise_audit_promise_seq
    ON durable_promise_audit_events(promise_id, seq);

CREATE INDEX IF NOT EXISTS idx_durable_promise_audit_root_scope_seq
    ON durable_promise_audit_events(root_scope, seq);
```

Column rules:
- `seq`: strictly monotonic `u64` starting at `1` (`BIGINT PRIMARY KEY` on both SQLite and PostgreSQL, with no `AUTOINCREMENT` or `BIGSERIAL`). `SqlPromiseStore` assigns `seq` under `write_lock` using `COALESCE(MAX(seq), 0) + 1`, and executes state mutations and audit inserts atomically in `execute_batch_statements`. `MemoryPromiseStore` assigns `seq` from a monotonic counter under its state lock.
- `event_id`: deterministic version eight universally unique identifier (UUIDv8) derived via `PromiseAuditEvent::derive_event_id(promise_id, seq, event_type)` using `UuidV8::from_blake3_seed` over domain tag `"durable_promise_audit:v1"`, `promise_id` bytes, `seq.to_be_bytes()`, and `event_type.as_str().as_bytes()`. Never call `thread_rng` or `getrandom`.
- `promise_id`: foreign key to `durable_promises(id)` with `ON DELETE RESTRICT`.
- `root_scope`: normalized lowercase root workflow scope.
- `task_id`: nullable task UUID text; every event on a task-backed promise sets `task_id: Some(task.id)`.
- `event_type`: lowercase snake-case string matching `AuditEventType`.
- `actor_identity`: nullable lowercase hexadecimal public key; `NULL` for system clock expiries (`lease_expired` and `expired`).
- `fence`: nullable post-transition task fence token (`Some(task.fence)` for every event on a task-backed promise, `None` for taskless promises).
- `from_status`: nullable prior status string (`None` on `created`).
- `to_status`: resulting status string after the transition.
- `occurred_at`: Coordinated Universal Time (UTC) unix milliseconds read from the injected `Clock`.
- `details`: structured JavaScript Object Notation (JSON) object carrying transition-specific fields.

### 2. Configuration on `PromiseConfig`

Add two fields and two builder methods to `PromiseConfig` in `backends/foundation_core/src/durable/promises/shared/types.rs`:
- `pub audit_heartbeats: bool` — defaults to `false`. The store skips `Heartbeated` events unless set to `true`. Builder: `pub const fn with_audit_heartbeats(mut self, enabled: bool) -> Self`.
- `pub max_audit_page_size: usize` — defaults to `100` (matching standard REST pagination bounds). Builder: `pub const fn with_max_audit_page_size(mut self, max_page_size: usize) -> Self`.

### 3. Audit data types

Define these runtime-neutral types in `backends/foundation_core/src/durable/promises/shared/types.rs` and re-export them from `durable::promises::shared`:

- `AuditEventType` enum (`Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize`, with `#[serde(rename_all = "snake_case")]`, `as_str(&self) -> &'static str`, and `from_str_name(&str) -> Result<Self, PromiseStoreError>`):
  - `Created` (`"created"`)
  - `Locked` (`"locked"`)
  - `Heartbeated` (`"heartbeated"`)
  - `Unlocked` (`"unlocked"`)
  - `LeaseExpired` (`"lease_expired"`)
  - `DocumentUpdated` (`"document_updated"`)
  - `DeadlineExpanded` (`"deadline_expanded"`)
  - `Settled` (`"settled"`)
  - `Cancelled` (`"cancelled"`)
  - `Expired` (`"expired"`)
- `PromiseAuditEvent` struct (`Clone, Debug, PartialEq, Eq, Serialize, Deserialize`):
  - `pub seq: u64`
  - `pub event_id: UuidV8`
  - `pub promise_id: PromiseId`
  - `pub root_scope: String`
  - `pub task_id: Option<TaskId>`
  - `pub event_type: AuditEventType`
  - `pub actor_identity: Option<ActorPublicKey>`
  - `pub fence: Option<u64>`
  - `pub from_status: Option<String>`
  - `pub to_status: String`
  - `pub occurred_at: u64`
  - `pub details: serde_json::Value`
- `AuditEventQuery` struct (`Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize`):
  - `pub promise_id: Option<PromiseId>`
  - `pub root_scope: Option<String>`
  - `pub after_seq: Option<u64>`
  - `pub limit: Option<usize>`
  - Fluent builders: `for_promise(mut self, id: PromiseId) -> Self`, `for_root_scope(mut self, scope: impl Into<String>) -> Self`, `after_seq(mut self, seq: u64) -> Self`, `with_limit(mut self, limit: usize) -> Self`.
  - Filtering by `root_scope` normalizes the query string to lowercase before matching.
- `AuditEventPage` struct (`Clone, Debug, PartialEq, Eq, Serialize, Deserialize`):
  - `pub events: Vec<PromiseAuditEvent>`
  - `pub next_after_seq: Option<u64>`

### 4. Atomic recording rules

```mermaid
sequenceDiagram
    participant Caller
    participant Store as PromiseStore
    participant Clock as Injected Clock
    participant Log as durable_promise_audit_events

    Caller->>Store: State transition request
    Store->>Clock: Read UTC unix millis
    Store->>Store: Validate actor, fence, status, limits
    alt Transition rejected or idempotent no-op
        Store-->>Caller: Return error or Existing (zero audit rows)
    else Real state transition
        Store->>Log: Append PromiseAuditEvent in same transaction
        Store-->>Caller: Return updated Promise
    end
```
*Caption: Every real store mutation appends its audit event in the same atomic transaction, while rejected and no-op calls append nothing.*

Transition mapping rules:
- Every event on a task-backed promise sets `task_id: Some(task.id)` and records the post-transition `fence: Some(task.fence)`. Every event on a taskless promise sets `task_id: None` and `fence: None`.
- Parent blocking and unblocking transitions are implicit; the store emits no separate `Blocked` or `Unblocked` event types.
- `Created`: written on new `create_promise` or `create_task` (`CreateOutcome::Created`). `from_status` is `None`. `to_status` is `"pending"` or `"resolved"` (for an immediately expired taskless promise). `actor_identity` is `Some(requester)`. `details` contains `{"detached": bool, "has_task": bool}`.
- `Locked`: written on `lock_task`. `from_status` is in `{"pending", "unlocked", "blocked"}`. `to_status` is in `{"locked", "blocked"}`. `actor_identity` is `Some(worker)`. `fence` is `Some(new_fence)`. `details` contains `{"lock_expires_at": u64}`.
- `Heartbeated`: written on `renew_lease` only when `PromiseConfig::audit_heartbeats == true`. `from_status` and `to_status` record the active task status (`"locked"` or `"blocked"`). `actor_identity` is `Some(worker)`. `fence` is `Some(task.fence)`. `details` contains `{"lock_expires_at": u64}`.
- `Unlocked`: written on voluntary `release_lock`. `from_status` is the prior task status (`"locked"` or `"blocked"`). `to_status` is in `{"unlocked", "blocked"}`. `actor_identity` is `Some(worker)`. `fence` is `Some(new_fence)`. `details` is `{}`.
- `LeaseExpired`: written when server clock lease expiry runs (`expire_lease` or lazy lease expiry during an authorized call). `from_status` is the prior task status. `to_status` is `"unlocked"` or `"blocked"`. `actor_identity` is `None`. `fence` is `Some(new_fence)`. `details` is `{}`. When triggered lazily during an authorized call, the store writes the `LeaseExpired` row atomically before returning `Err(PromiseStoreError::LeaseExpired)`.
- `DocumentUpdated`: written on `update_document`. `from_status` and `to_status` are `"pending"`. `actor_identity` is `Some(signer)`. `details` contains `{"document_version": u64, "content_hash": Option<String>}` (64-character lowercase hex when present, `null` when absent or cleared).
- `DeadlineExpanded`: written atomically bottom-up on each waiting non-detached ancestor whose deadline increases during child creation, preceding the child `Created` event. `from_status` and `to_status` are `"pending"`. `actor_identity` is `Some(child_requester)`. `details` contains `{"old_deadline": u64, "new_deadline": u64, "trigger_child_id": child.id.to_string()}`.
- `Settled`: written on `settle_promise` or `settle_task`. `from_status` is `"pending"`. `to_status` is `"resolved"` or `"rejected_failed"`. `actor_identity` is `Some(signer)`. `details` is `{}`.
- `Cancelled`: written on `cancel` for the target promise and each pending descendant cancelled in the cascade. Cascade cancellation orders children deterministically (`ORDER BY created_at ASC, id ASC`). `from_status` is `"pending"`. `to_status` is `"rejected_cancelled"`. `actor_identity` is `Some(signer)`. `details` is `{}`.
- `Expired`: written when server clock deadline expiry transitions a pending promise (`expire_deadline` or lazy deadline expiry during an authorized call). `from_status` is `"pending"`. `to_status` is `"rejected_timeout"`. `actor_identity` is `None`. `details` is `{}`. When triggered lazily during an authorized call, the store writes the `Expired` row atomically before returning `Err(PromiseStoreError::DeadlineExpired)`.
- Pure rejections (unauthorized caller, `FenceMismatch`, `InvalidDeadline`, `ParameterConflict`, `AlreadySettled`, `InvalidSignature`) and idempotent no-op replays (`CreateOutcome::Existing` on `create_promise` or `create_task`) write zero audit rows.
- Repeated `expire_deadline` on an already-settled promise returns `Err(PromiseStoreError::AlreadySettled)` and writes zero new audit rows.

### 5. Query Application Programming Interface (API) and pagination

Add `list_audit_events` across all three layers:
- `PromiseStore::list_audit_events(&self, query: AuditEventQuery) -> PromiseFuture<'_, AuditEventPage>`
- `PromiseTransport::list_audit_events(&self, query: AuditEventQuery) -> PromiseFuture<'_, AuditEventPage>` (forwarded by `LocalStoreTransport`)
- `DurableTaskClient::list_audit_events(&self, query: AuditEventQuery) -> ClientFuture<'_, AuditEventPage>`

Pagination rules:
- Non-`None` filters (`promise_id`, `root_scope`, `after_seq`) combine with logical `AND`. `AuditEventQuery::default()` scans all events in strict ascending `seq` order.
- Results return in strict ascending `seq` order (`seq > after_seq` when `after_seq` is `Some`).
- Compute `effective_limit = query.limit.unwrap_or(config.max_audit_page_size).min(config.max_audit_page_size)`.
- When `effective_limit == 0`, return an empty `AuditEventPage { events: Vec::new(), next_after_seq: None }` without error.
- Otherwise fetch `effective_limit.saturating_add(1)` rows, truncate to `effective_limit`, and set `next_after_seq` to `Some(last.seq)` only when an extra row exists; otherwise set `next_after_seq` to `None`.

## Scenarios

```gherkin
Feature: Append-only audit log and chronological history queries

  Rule: State transitions record ordered audit events with exact actor, fence, status, and timestamp fields

    Scenario: Full promise and task lifecycle records ordered Created, Locked, Unlocked, Locked, and Settled events
      Given a PromiseStore with an injected simulated Clock
      When a requester creates task promise "order-1", Worker 1 locks it, Worker 1 releases the lock, Worker 2 locks it, and Worker 2 settles it Resolved
      Then list_audit_events for "order-1" returns 5 events in strict seq order: Created, Locked, Unlocked, Locked, and Settled
      And each event carries the exact actor_identity, fence, from_status, to_status, task_id, and occurred_at timestamp

    Scenario: Idempotent replays and rejected mutations write zero duplicate audit rows
      Given a created task promise "order-2" locked by Worker 1 with fence 1
      When the requester replays create_task with matching parameters, Worker 2 attempts settle_task with a stale fence, and a caller attempts create_task with conflicting parameters
      Then the store returns Existing for the replay and errors for the rejected mutations
      And list_audit_events for "order-2" still contains only the original Created and Locked events

    Scenario: Cancelling a pending promise records Cancelled with actor_identity and rejected_cancelled status
      Given a pending promise "order-3" created by Requester 1
      When Requester 1 signs and sends cancel for "order-3"
      Then list_audit_events for "order-3" records a Cancelled event with actor_identity equal to Requester 1, from_status "pending", and to_status "rejected_cancelled"

  Rule: Optional heartbeat auditing and system clock expiry follow explicit configuration and actor rules

    Scenario: Heartbeat auditing is disabled by default and enabled when audit_heartbeats is true
      Given a store with default PromiseConfig where audit_heartbeats is false
      When Worker 1 locks task "hb-off" and calls renew_lease
      Then list_audit_events for "hb-off" records no Heartbeated event
      Given a second store with PromiseConfig::default().with_audit_heartbeats(true)
      When Worker 1 locks task "hb-on" and calls renew_lease
      Then list_audit_events for "hb-on" records a Heartbeated event with fence and lock_expires_at in details

    Scenario: LeaseExpired and Expired record None for actor_identity on system clock expiry
      Given a locked task promise "exp-1" with lease expiry at T+10s and deadline at T+30s
      When the simulated Clock advances to T+10s and expire_lease runs
      Then the store appends a LeaseExpired event with actor_identity None
      When the simulated Clock advances to T+30s and expire_deadline runs twice
      Then the store appends exactly one Expired event with actor_identity None, from_status "pending", and to_status "rejected_timeout"

  Rule: Document updates and ancestor deadline expansions record structured transition details

    Scenario: DocumentUpdated records document_version and content_hash in details
      Given a pending promise "doc-1"
      When the requester attaches an inline document via update_document
      Then list_audit_events for "doc-1" appends a DocumentUpdated event whose details contain document_version 1 and the lowercase hex content_hash

    Scenario: Non-detached child deadline expansion atomically records DeadlineExpanded on each expanded ancestor
      Given a root task "wf-1" with a 60-second deadline and a direct non-detached child task "wf-1.step1" with a 60-second deadline
      When "wf-1.step1" creates a non-detached sub-child "wf-1.step1::sub" with a 120-second deadline
      Then the store atomically appends a DeadlineExpanded event on "wf-1.step1" and on "wf-1" with old_deadline, new_deadline, and trigger_child_id in details

  Rule: Scoped queries, cursor pagination, and client transport return consistent chronological timelines

    Scenario: root_scope query returns the full workflow timeline with case-insensitive normalization while promise_id scopes to one promise
      Given root task "Order-Scope" with direct child "Order-Scope.charge" and nested sub-child "Order-Scope.charge::receipt"
      When a caller queries list_audit_events with for_root_scope("ORDER-SCOPE")
      Then the response contains events for the root, child, and sub-child in strict ascending seq order
      When the caller queries list_audit_events with for_promise(child_id)
      Then the response contains only events belonging to "Order-Scope.charge"

    Scenario: Cursor pagination with after_seq, limit, and max_audit_page_size returns complete non-overlapping pages
      Given a store configured with max_audit_page_size equal to 2 and a promise with 5 audit events
      When a caller requests limit 0
      Then list_audit_events returns an empty page with next_after_seq None
      When the caller requests limit 10 repeatedly using after_seq from each page's next_after_seq
      Then the store clamps each page to at most 2 events and yields 3 non-overlapping pages covering all 5 events in strict seq order with next_after_seq None on the final page

    Scenario: DurableTaskClient lists audit events through LocalStoreTransport
      Given a DurableTaskClient backed by LocalStoreTransport over a PromiseStore
      When the client schedules a task and calls client.list_audit_events(AuditEventQuery::default().for_promise(handle.id()))
      Then the client returns Ok with the Created audit event matching the scheduled task
```

## Scope

This feature owns:
- SQLite and PostgreSQL `durable_promise_audit_events` tables and indexes in `0001_setup_tables.sql`
- `PromiseConfig::audit_heartbeats`, `PromiseConfig::max_audit_page_size`, `AuditEventType`, `PromiseAuditEvent`, `AuditEventQuery`, and `AuditEventPage` in `backends/foundation_core/src/durable/promises/shared/types.rs`
- `PromiseStore::list_audit_events` in `backends/foundation_core/src/durable/promises/shared/store.rs`
- `MemoryPromiseStore` atomic audit recording and query pagination in `backends/foundation_core/src/durable/promises/shared/memory.rs`
- `PromiseTransport::list_audit_events`, `LocalStoreTransport::list_audit_events`, and `DurableTaskClient::list_audit_events` in `backends/foundation_core/src/durable/promises/shared/client.rs`
- `SqlPromiseStore` atomic audit recording and query pagination in `backends/foundation_db/src/stores/durable_promises/shared/store.rs`
- Strict spec-by-example acceptance tests in `backends/foundation_core/tests/promises/acceptance/audit.rs`
- SQLite and PostgreSQL driver tests in `backends/foundation_db/tests/sql_promise_store_tests.rs`

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Atomicity | Every real state transition writes its `PromiseAuditEvent` in the same store lock or SQL transaction as the state change. |
| L2 | Zero Noise | Idempotent no-op replays and rejected mutations write zero audit rows. |
| L3 | Append-Only | No API updates or deletes rows in `durable_promise_audit_events`. |
| L4 | Deterministic Identity | Every `event_id` is a deterministic `UuidV8` derived from `(promise_id, seq, event_type)` via BLAKE3 with no global randomness. |
| L5 | Injected Time | Every `occurred_at` value reads UTC unix milliseconds from the injected `Clock`, never from `SystemTime::now()`. |
| L6 | Bounded Pagination | Effective page size never exceeds `PromiseConfig::max_audit_page_size`, and `limit == Some(0)` returns an empty page with `next_after_seq: None`. |
| L7 | Runtime Neutrality | All audit types and traits in `foundation_core` carry zero `valtron`, `tokio`, or `hyper` dependencies. |

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | `seq` strictly increases across all audit events in a store, starting at `1`. |
| I2 | `actor_identity` is `None` for `LeaseExpired` and `Expired`, and `Some(actor)` for all actor-signed transitions. |
| I3 | `root_scope` is stored and queried in normalized lowercase form. |
| I4 | `Heartbeated` events appear if and only if `PromiseConfig::audit_heartbeats` is `true`. |
| I5 | Every Story 6 acceptance test lives in `tests/promises/acceptance/audit.rs` with zero `#[path]` attributes and strict `given_*`/`when_*`/`then_*`/`and_*` Domain-Specific Language (DSL) steps. |
