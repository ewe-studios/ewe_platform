# Feature: Server hooks, durable event streams, and paginated store streaming

## Glossary

| Term | Definition |
| --- | --- |
| Application Programming Interface (API) | A set of Rust traits, structs, and methods that callers use to interact with a subsystem. |
| Coordinated Universal Time (UTC) | The global time standard used for all Unix millisecond timestamps and calendar day boundaries. |
| Data Definition Language (DDL) | The table and index creation statements in `0001_setup_tables.sql`. |
| Dead-Letter Queue (DLQ) | A queryable view of terminal failed, timed-out, or cancelled promises for operator inspection. |
| Event queue | Valtron's `foundation_core::valtron::EventQueue<T>`, a concurrent queue that wakes parked `QueueReadiness<T>` tasks on push, pop, or close. |
| JavaScript Object Notation (JSON) | A text data format used to encode `ServerEvent` payloads in durable stream chunks. |
| Prefix trie | An in-memory radix or byte-indexed tree that resolves all `PrefixStream` targets matching a normalized promise name. |
| Structured Query Language (SQL) | The relational database language used separately by `SqlitePromiseStore` and `PostgresPromiseStore`. |
| Universally Unique Identifier version 8 (UUIDv8) | A deterministic 128-bit identifier (`AuditEntryId`) derived from BLAKE3 hashes for each `PromiseAuditEvent`. |
| Virtual File System (VFS) | The pluggable durable stream storage trait (`DurableStreamVfs`) implemented by `MemoryVfs`, `FileVfs`, `SqlVfs`, and `R2Vfs`. |
| WebAssembly (Wasm) | A portable compilation target (`wasm32-unknown-unknown`) verified alongside native macOS and Linux builds. |

## Context

This feature specifies Story 14 in full detail across `foundation_core`, `foundation_db`, and `foundation_durables`.
Part 1 extends `PromiseStore` with paginated promise listing, filtered audit listing, and audit log deletion across memory, SQLite, and PostgreSQL.
Part 2 builds the `PromiseServer` hook system, `QuarantineAlertBridge`, type-erased `PromiseServerHandle` with lazy `futures::Stream` iterators, per-stream `DurableStreamVfs` wiring, an in-memory prefix trie, and a Valtron `TaskIterator` driver backed by `EventQueue`.

```mermaid
sequenceDiagram
    participant Caller as Client or Worker
    participant Server as PromiseServer
    participant Store as PromiseStore
    participant Bridge as QuarantineAlertBridge
    participant Pump as Audit-Tail Mutex & PrefixRouter
    participant Stream as DurableStream (VFS)
    participant Queue as Valtron EventQueue
    participant Driver as StreamEventHookDriver
    participant Hook as StreamEventHook

    Caller->>Server: mutation or tick_schedules
    Server->>Store: execute store call
    Store-->>Bridge: on_alert(QuarantineAlert) via EventQueue
    Server->>Pump: lock audit-tail mutex [skipped if no hooks attached]
    Pump->>Store: list_audit_page(seq > last_emitted_seq)
    Pump->>Store: resolve promise_id -> unique_name (for PrefixStream)
    Pump->>Stream: append JSON bytes (audit and matching prefix streams)
    Pump->>Queue: let _ = force_push(HookNotification)
    Server->>Bridge: drain queued QuarantineAlert items after mutation (including Err(Quarantined))
    Bridge->>Stream: append JSON bytes (quarantine stream)
    Bridge->>Queue: let _ = force_push(HookNotification)
    Queue-->>Driver: QueueReadiness wakes TaskStatus::Depends
    Driver->>Stream: read(from: offset, limit: hook.read_limit())
    Stream-->>Driver: ReadPage { chunks, next_offset }
    Driver->>Hook: on_batch(&ctx, &events, &next_offset)
    Hook-->>Driver: Ok(())
```
*Caption: Mutations and `tick_schedules` serialize through the audit-tail mutex, route `PrefixStream` events from persisted audit rows, drain `QuarantineAlertBridge`, and wake parked drivers through `EventQueue`.*

---

## 1. Part 1 — Store streaming and audit-log pruning (`foundation_core` and `foundation_db`)

Update:
- `backends/foundation_core/src/durable/promises/shared/{types.rs, store.rs, memory.rs, mod.rs}`
- `backends/foundation_db/src/stores/durable_promises/shared/helpers.rs`
- `backends/foundation_db/src/stores/durable_promises/sqlite/{migrations/durable_promises_sqlite/0001_setup_tables.sql, store.rs}`
- `backends/foundation_db/src/stores/durable_promises/postgres/{migrations/durable_promises_postgres/0001_setup_tables.sql, store.rs}`

### 1.1 New types and configuration in `foundation_core::durable::promises::shared::types`

Add `audit_delete_batch_size` to `PromiseConfig`:

```rust
pub struct PromiseConfig {
    // ... existing fields ...
    /// Maximum number of audit identifiers deleted per SQL statement in `AuditDeleteFilter::ByIds`.
    ///
    /// Defaults to `500`, staying well below SQLite's bind parameter limit.
    pub audit_delete_batch_size: usize,
}
```

Add builder method `PromiseConfig::with_audit_delete_batch_size(mut self, batch_size: usize) -> Self` (clamped or validated to at least `1`).

Add the streaming and deletion types:

```rust
/// Unique deterministic identifier of one [`PromiseAuditEvent`].
pub type AuditEntryId = UuidV8;

/// Filter and page-size parameters for paginated promise streaming (`list_promises_page`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PromiseStreamFilter {
    /// Coordinated Universal Time (UTC) time window applied to `created_at`.
    #[serde(default)]
    pub time_filter: MetricsTimeFilter,
    /// Optional exact promise status filter.
    #[serde(default)]
    pub status: Option<PromiseStatus>,
    /// Optional exact action name filter.
    #[serde(default)]
    pub action_name: Option<String>,
    /// Optional root workflow scope filter (matched case-insensitively).
    #[serde(default)]
    pub root_scope: Option<String>,
    /// Optional flat ancestry group identifier filter (normalized to lowercase).
    #[serde(default)]
    pub ancestry_group_id: Option<String>,
    /// Requested page size, clamped to `1..=PromiseConfig::max_list_limit`.
    #[serde(default)]
    pub page_size: Option<usize>,
}

/// Paginated list of promises ordered by `(created_at ASC, id ASC)`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PromisePage {
    /// Matching promises in deterministic `(created_at ASC, id ASC)` order.
    pub items: Vec<Promise>,
    /// Opaque keyset cursor `"{created_at}_{promise_id}"` for the next page, or `None` when done.
    pub next_cursor: Option<String>,
}

/// Filter and page-size parameters for paginated audit streaming (`list_audit_page`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuditStreamFilter {
    /// Restricts results to events for one promise.
    #[serde(default)]
    pub promise_id: Option<PromiseId>,
    /// Restricts results to events matching this root scope (matched case-insensitively).
    #[serde(default)]
    pub root_scope: Option<String>,
    /// Restricts results to events whose promise belongs to this ancestry group (normalized to lowercase).
    #[serde(default)]
    pub ancestry_group_id: Option<String>,
    /// Restricts results to one [`AuditEventType`].
    #[serde(default)]
    pub event_type: Option<AuditEventType>,
    /// UTC time window applied to `occurred_at`.
    #[serde(default)]
    pub time_filter: MetricsTimeFilter,
    /// Requested page size, clamped to `1..=PromiseConfig::max_audit_page_size`.
    #[serde(default)]
    pub page_size: Option<usize>,
}

/// Target selector for pruning audit log entries via `delete_audit_logs`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum AuditDeleteFilter {
    /// Deletes every audit log entry in the store.
    All,
    /// Deletes audit log entries whose `event_id` is in the provided list.
    ByIds(Vec<AuditEntryId>),
    /// Deletes audit log entries matching all predicates in the filter (`page_size` is ignored).
    Matching(AuditStreamFilter),
}
```

Add builder methods on `PromiseStreamFilter` and `AuditStreamFilter` (`with_time_filter`, `with_status`, `with_action_name`, `with_root_scope`, `with_ancestry_group_id`, `with_promise_id`, `with_event_type`, `with_page_size`).

### 1.2 New methods on `PromiseStore` (`store.rs`)

Add three methods to `PromiseStore`:

```rust
/// Lists one bounded page of promises matching `filter` in `(created_at ASC, id ASC)` order.
fn list_promises_page(
    &self,
    filter: PromiseStreamFilter,
    cursor: Option<String>,
) -> PromiseFuture<'_, PromisePage>;

/// Lists one bounded page of audit events matching `filter` with `seq > after_seq` in `seq ASC` order.
fn list_audit_page(
    &self,
    filter: AuditStreamFilter,
    after_seq: Option<u64>,
) -> PromiseFuture<'_, AuditEventPage>;

/// Deletes audit log entries matching `filter` and returns the number of deleted rows.
fn delete_audit_logs(&self, filter: AuditDeleteFilter) -> PromiseFuture<'_, u64>;
```

### 1.3 Pagination, validation, and deletion semantics

1. `list_promises_page`:
   - Validate `filter.time_filter.resolve_bounds()?` (invalid `CalendarDate` or `start_ms >= end_ms` returns `PromiseStoreError::InvalidQuery`).
   - Validate `ancestry_group_id` via `normalize_ancestry_group_id` when present.
   - Normalize `root_scope` to lowercase when present.
   - Clamp `effective_limit = filter.page_size.unwrap_or(config.max_list_limit).clamp(1, config.max_list_limit)`.
   - Parse `cursor` as `"{created_at}_{promise_id}"` (reuse the cursor parser in `shared/helpers.rs`; a malformed cursor returns `PromiseStoreError::InvalidQuery`).
   - Filter with keyset predicate `(created_at > cursor_ts) OR (created_at = cursor_ts AND id > cursor_id)`.
   - Fetch `effective_limit + 1` rows ordered by `created_at ASC, id ASC`.
   - When more than `effective_limit` rows match, truncate to `effective_limit` and set `next_cursor` from the last returned item.
2. `list_audit_page`:
   - Validate `filter.time_filter.resolve_bounds()?` and optional `ancestry_group_id`.
   - Normalize `root_scope` to lowercase when present.
   - Clamp `effective_limit = filter.page_size.unwrap_or(config.max_audit_page_size).clamp(1, config.max_audit_page_size)`.
   - Apply `seq > after_seq` when `after_seq` is `Some`.
   - When `ancestry_group_id` is `Some(group)`, match only audit events whose promise has `ancestry_group_id == Some(group)` (`JOIN durable_promises` in SQLite and PostgreSQL; lookup in `MemoryPromiseStore`).
   - Order by `seq ASC`, fetch `effective_limit + 1`, truncate, and populate `next_after_seq`.
3. `delete_audit_logs`:
   - `AuditDeleteFilter::All`: delete all rows from `durable_promise_audit_events` and return the deleted count.
   - `AuditDeleteFilter::ByIds(ids)`: return `Ok(0)` immediately when `ids` is empty; otherwise chunk `ids` into batches of `config.audit_delete_batch_size` inside one transaction, delete matching `event_id IN (...)` rows per batch, and sum the deleted counts.
   - `AuditDeleteFilter::Matching(filter)`: validate `filter.time_filter.resolve_bounds()?` and optional `ancestry_group_id`; delete all matching rows (ignoring `page_size`) and return the deleted count.
   - When `AuditDeleteFilter::Matching` filters by `ancestry_group_id`, both SQLite and PostgreSQL use a portable subquery rather than dialect-specific `DELETE ... USING` or `DELETE ... JOIN`:
     `DELETE FROM durable_promise_audit_events WHERE promise_id IN (SELECT id FROM durable_promises WHERE ancestry_group_id = ?)` (`$1` in PostgreSQL).
   - Deletion never resets the monotonic `seq` counter: `MemoryPromiseStore` keeps `next_audit_seq` strictly advancing, and SQLite and PostgreSQL allocate every new audit `seq` atomically from the single-row `durable_promise_audit_seq` table.
   - Return `u64` exact count of removed entries.

### 1.4 Database schema and dialect separation (`foundation_db`)

Add the monotonic sequence table and new indexes in place to both `sqlite/.../0001_setup_tables.sql` and `postgres/.../0001_setup_tables.sql`:

SQLite (`sqlite/.../0001_setup_tables.sql`):

```sql
CREATE TABLE IF NOT EXISTS durable_promise_audit_seq (
    id       INTEGER PRIMARY KEY CHECK (id = 1),
    next_seq BIGINT NOT NULL
);

INSERT OR IGNORE INTO durable_promise_audit_seq (id, next_seq) VALUES (1, 1);

CREATE INDEX IF NOT EXISTS idx_durable_promises_created_id
    ON durable_promises(created_at, id);

CREATE INDEX IF NOT EXISTS idx_durable_promise_audit_occurred_seq
    ON durable_promise_audit_events(occurred_at, seq);

CREATE INDEX IF NOT EXISTS idx_durable_promise_audit_event_type_seq
    ON durable_promise_audit_events(event_type, seq);
```

PostgreSQL (`postgres/.../0001_setup_tables.sql`):

```sql
CREATE TABLE IF NOT EXISTS durable_promise_audit_seq (
    id       INTEGER PRIMARY KEY CHECK (id = 1),
    next_seq BIGINT NOT NULL
);

INSERT INTO durable_promise_audit_seq (id, next_seq) VALUES (1, 1)
    ON CONFLICT (id) DO NOTHING;

CREATE INDEX IF NOT EXISTS idx_durable_promises_created_id
    ON durable_promises(created_at, id);

CREATE INDEX IF NOT EXISTS idx_durable_promise_audit_occurred_seq
    ON durable_promise_audit_events(occurred_at, seq);

CREATE INDEX IF NOT EXISTS idx_durable_promise_audit_event_type_seq
    ON durable_promise_audit_events(event_type, seq);
```

Every audit insert transaction atomically increments `durable_promise_audit_seq` (`UPDATE durable_promise_audit_seq SET next_seq = next_seq + 1 WHERE id = 1 RETURNING next_seq - 1` or seeded from existing `COALESCE(MAX(seq), 0) + 1` if upgrading an existing database).
`delete_audit_logs` never updates or resets `durable_promise_audit_seq`, so new audit events after `AuditDeleteFilter::All` or tail deletion always receive strictly higher `seq` values.

Keep zero Structured Query Language (SQL) strings in `foundation_db/src/stores/durable_promises/shared/helpers.rs`.
Put SQLite queries in `sqlite/store.rs` and PostgreSQL queries (`$1`, `$2`, ...) in `postgres/store.rs`.

---

## 2. Part 2 — Server Hook System and Durable Event Streams (`foundation_durables`)

Create module `backends/foundation_durables/src/promises/hooks/` and re-export public items from `backends/foundation_durables/src/promises/mod.rs`:
- `hooks/mod.rs`
- `hooks/types.rs` (`HookError`, `HookConfig`, `HookSubscription`, `ServerEvent`, `PromiseLifecycleEvent`, `HookNotification`, `HookSignal`, `ServerHook`, `StreamEventHook`, `ServerHookContext`)
- `hooks/bridge.rs` (`QuarantineAlertBridge`)
- `hooks/handle.rs` (`PromiseServerHandle`, `PromisePageStream`, `AuditPageStream`)
- `hooks/streams.rs` (`DurableEventStreams`, `StreamVfsRegistry`, standard stream names `"audit"` and `"quarantine"`)
- `hooks/router.rs` (`PrefixRouter` in-memory prefix trie)
- `hooks/driver.rs` (`StreamEventHookDriver` Valtron `TaskIterator`, `QuarantineAlertDrainer`, `HookRuntimeHandle`)

### 2.1 Valtron queue, wake primitive, and `#[must_use]` hygiene

Inspection of `backends/foundation_core/src/valtron/readiness_wake.rs` and `task.rs` confirms Valtron already provides the native wake-on-push queue wrapper:
- `foundation_core::valtron::EventQueue<T>` (wrapping `ConcurrentQueue<T>` with built-in `ReadinessNotifier` instances for `items`, `space`, and `closed`).
- `EventQueue::bounded(capacity)` creates a bounded queue.
- `EventQueue::force_push(item)` returns a `#[must_use]` result indicating whether an older item was evicted, and wakes parked tasks automatically.
- `EventQueue::close()` returns a `#[must_use]` `bool` and wakes every parked task cleanly.
- `EventQueue::readiness()` returns `QueueReadiness<T>`, which implements `EventReadiness` and reports ready when `!is_empty() || is_closed()`.
- `share_readiness(queue.readiness())` wraps `QueueReadiness<T>` into `EventReadinessPtr` for both `multi` and single-threaded WebAssembly (Wasm) builds.

Story 14 MUST use `foundation_core::valtron::EventQueue` for `HookSignal` and `QuarantineAlertBridge` rather than raw `ConcurrentQueue` or polling timers.
Callers discard `EventQueue::close()` and `EventQueue::force_push(...)` return values explicitly with `let _ = ...;` so `cargo clippy --all-targets -- -D warnings` stays clean.

### 2.2 `QuarantineAlertBridge`

Because `PromiseStore::with_quarantine_alert_sink` receives an `Arc<dyn QuarantineAlertSink>` when constructing the store before `PromiseServer::new` is called, `QuarantineAlertSink` lives in a standalone `QuarantineAlertBridge` rather than on `PromiseServer` directly:

```rust
/// Standalone [`QuarantineAlertSink`] backed by a bounded Valtron [`EventQueue`].
///
/// Pass the same `Arc<QuarantineAlertBridge>` to `store.with_quarantine_alert_sink(...)`
/// and `PromiseServer::with_quarantine_alert_bridge(...)`.
#[derive(Debug)]
pub struct QuarantineAlertBridge {
    queue: EventQueue<QuarantineAlert>,
    active: AtomicBool,
}
```

`QuarantineAlertBridge` methods and behaviour:
- `QuarantineAlertBridge::new(config: &HookConfig) -> Self` creates `EventQueue::bounded(config.notification_queue_capacity)` with `active` initialized to `false`.
- `QuarantineAlertSink::on_alert(&self, alert: QuarantineAlert)` checks `self.active.load(Ordering::Acquire)`.
  When `false` (no attached quarantine subscribers), it returns immediately with zero allocation and zero queue writes.
  When `true`, it executes `let _ = self.queue.force_push(alert);` so synchronous store paths never block.
- `try_pop(&self) -> Option<QuarantineAlert>` and `readiness(&self) -> QueueReadiness<QuarantineAlert>` expose queued alerts for asynchronous draining.
- `set_active(&self, active: bool)` is called by `PromiseServer::attach_hooks` when `"quarantine"` has subscribers (and cleared on runtime stop).
- `PromiseServer` drains `QuarantineAlertBridge` asynchronously into the `"quarantine"` durable stream after every mutation, including `Err(PromiseServerError::Store(PromiseStoreError::Quarantined { .. }))` error paths.
- When `"quarantine"` has subscribers, `attach_hooks` also attaches a `QuarantineAlertDrainer` Valtron task parked on `bridge.readiness()` (`TaskStatus::Depends(share_readiness(bridge.readiness()))`) so alerts generated directly against the store reach the durable stream even between server calls.

### 2.3 `HookError`, `HookConfig`, and `HookSubscription`

```rust
/// Errors returned during hook validation, attachment, stream access, or event handling.
#[derive(Debug, Display, Error)]
pub enum HookError {
    /// Subscription target or prefix failed validation.
    #[display("invalid hook subscription: {_0}")]
    InvalidSubscription(#[error(not(source))] String),
    /// Durable event stream operation failed.
    #[display("hook stream error: {_0}")]
    Stream(#[error(not(source))] String),
    /// Underlying promise server call failed.
    #[display("hook server error: {_0}")]
    Server(PromiseServerError),
    /// Hook failed while loading an offset or handling a batch.
    #[display("hook handler error: {_0}")]
    Handler(#[error(not(source))] String),
    /// Valtron task scheduling failed during hook attachment.
    #[display("hook runtime error: {_0}")]
    Runtime(#[error(not(source))] String),
    /// `attach_hooks` was already called on this `PromiseServer` instance.
    #[display("hooks are already attached to this PromiseServer")]
    AlreadyAttached,
}

/// Configurable limits for server hooks and notification queues.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HookConfig {
    /// Bounded capacity of each hook's Valtron [`EventQueue`] notification buffer (defaults to `256`).
    pub notification_queue_capacity: usize,
    /// Maximum number of distinct registered `PrefixStream` targets (defaults to `256`).
    pub max_prefix_streams: usize,
    /// Default maximum chunks read per batch by [`StreamEventHook`] (defaults to `64`).
    pub default_batch_chunks: usize,
    /// Default maximum bytes read per batch by [`StreamEventHook`] (defaults to `1_048_576`, 1 mebibyte,
    /// matching nginx default `client_max_body_size`).
    pub default_batch_bytes: usize,
    /// Retry delay after a transient stream read or `on_batch` error (defaults to `500` milliseconds).
    pub error_backoff: Duration,
}
```

Add builder methods on `HookConfig`: `with_notification_queue_capacity`, `with_max_prefix_streams`, `with_default_batch_chunks`, `with_default_batch_bytes`, and `with_error_backoff`.

`HookSubscription` allows only explicit targets and forbids root wildcards:

```rust
/// Explicit subscription target for a [`ServerHook`] or [`StreamEventHook`].
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum HookSubscription {
    /// Subscribes to the standard `"audit"` durable event stream.
    AuditStream,
    /// Subscribes to the standard `"quarantine"` durable event stream.
    QuarantineStream,
    /// Subscribes to a named durable stream fed by promises matching `prefix`.
    PrefixStream {
        /// Durable stream name receiving matching lifecycle events.
        stream_name: StreamName,
        /// Non-empty normalized prefix matching `PromiseName` grammar
        /// (for example `"orders.*"`, `"orders"`, or `"orders.eu::*"`).
        /// Empty strings, embedded whitespace, bare `"*"`, and `"task::*"` are rejected.
        prefix: String,
    },
    /// Runs background work with no event stream subscription (for example audit pruning).
    BackgroundOnly,
}
```

Prefix validation and matching rules (`normalize_and_validate_prefix(raw: &str) -> Result<String, HookError>`):
1. Trim surrounding whitespace; if empty or if any embedded whitespace remains, return `HookError::InvalidSubscription`.
2. Lowercase the trimmed prefix so matching aligns with `PromiseName` case-insensitive normalization.
3. Reject `"task::"` or any prefix starting with `"task::"` (including `"task::*"`), because `task::` is the reserved task prefix in `PromiseName`.
4. Strip at most one trailing `'*'` character (`"orders.*"` normalizes to `"orders."`; `"orders.eu::*"` normalizes to `"orders.eu::"`; `"orders"` stays `"orders"`).
5. If the remaining prefix is empty, still contains `'*'`, or consists solely of separator characters (`'.'`, `':'`, `'/'`), return `HookError::InvalidSubscription`.
6. Segment-delimited matching rules:
   - `"orders.*"` (normalized to `"orders."`) matches any `unique_name` starting with `"orders."` (such as `"orders.100"` and `"orders.eu::123"`).
   - Bare `"orders"` matches `unique_name == "orders"` OR `unique_name.starts_with("orders.")`, so `"orders"` never matches `"orders2"`.
   - `"orders.eu::*"` (normalized to `"orders.eu::"`) matches any `unique_name` starting with `"orders.eu::"`, so `"orders.eu::123"` matches and `"orders.eu2::123"` does not.
   - Bare `"orders.eu"` matches `unique_name == "orders.eu"` OR `unique_name.starts_with("orders.eu::")`.
7. Stream name rules:
   - Reject `"audit"` or `"quarantine"` as `stream_name` in `PrefixStream` so prefix streams cannot collide with the two standard streams.
   - Multiple hooks may subscribe to the same `(stream_name, prefix)` pair: they share one underlying durable stream and receive fanned-out `EventQueue` notifications.
   - Conflicting prefixes on the same `stream_name` (different normalized prefixes targeting one `stream_name`) return `HookError::InvalidSubscription`.
   - Exceeding `HookConfig::max_prefix_streams` distinct prefix stream names returns `HookError::InvalidSubscription`.

### 2.4 `ServerEvent`, `HookSignal`, and `DurableEventStreams`

```rust
/// Lifecycle event emitted to matching `PrefixStream` targets on promise and task transitions.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PromiseLifecycleEvent {
    /// Audit sequence number of the underlying persisted audit row.
    pub seq: u64,
    /// Transition kind (same vocabulary as [`AuditEventType`]).
    pub event_type: AuditEventType,
    /// Promise identifier.
    pub promise_id: PromiseId,
    /// Normalized promise unique name used for prefix matching.
    pub unique_name: String,
    /// Normalized workflow root scope.
    pub root_scope: String,
    /// Action name.
    pub action_name: String,
    /// Action version.
    pub version: String,
    /// Post-transition promise status.
    pub status: PromiseStatus,
    /// Optional flat ancestry group identifier.
    #[serde(default)]
    pub ancestry_group_id: Option<String>,
    /// Event timestamp in UTC Unix milliseconds.
    pub occurred_at: u64,
}

/// Typed event persisted as JavaScript Object Notation (JSON) chunks in `PromiseServer` durable event streams.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ServerEvent {
    /// Append-only audit event written to the `"audit"` stream.
    Audit(PromiseAuditEvent),
    /// Quarantine state transition or rejection written to the `"quarantine"` stream.
    Quarantine(QuarantineAlert),
    /// Scoped promise or task lifecycle event written to a matching `PrefixStream`.
    PromiseLifecycle(PromiseLifecycleEvent),
}

/// Notification pushed into a hook's Valtron [`EventQueue`] when new events are durable.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HookNotification {
    /// Name of the durable stream that received new events.
    pub stream_name: StreamName,
}

/// Wakeable signal passed to each attached hook, backed by Valtron's [`EventQueue`].
#[derive(Clone, Debug)]
pub struct HookSignal {
    queue: EventQueue<HookNotification>,
}
```

`HookSignal` methods:
- `try_recv(&self) -> Option<HookNotification>` (pops one notification if available)
- `drain(&self) -> usize` (drains queued coalesced notifications before reading the durable stream)
- `readiness(&self) -> QueueReadiness<HookNotification>` (parks a Valtron `TaskIterator` with `TaskStatus::Depends(share_readiness(signal.readiness()))`)
- `is_closed(&self) -> bool` (returns `true` when the server detaches or shuts down hooks)

`DurableEventStreams` gives hooks read access to any configured stream:
- `read(&self, stream_name: &StreamName, req: ReadRequest) -> BoxFuture<'_, Result<ReadPage, HookError>>`
- `head(&self, stream_name: &StreamName) -> BoxFuture<'_, Result<StreamHead, HookError>>`
- `service_for(&self, stream_name: &StreamName) -> Option<Arc<DurableService<DurableStream>>>`
- `audit_stream_name() -> StreamName` (`"audit"`)
- `quarantine_stream_name() -> StreamName` (`"quarantine"`)

### 2.5 `PromiseServerHandle` and lazy `futures::Stream` iterators

`PromiseServerHandle` is a cheap `Clone` handle backed by `Arc<dyn PromiseServerHandleBackend>` so hooks do not carry a `<S: PromiseStore>` generic parameter.

```rust
/// Type-erased handle exposing read, streaming, and audit-pruning operations on `PromiseServer`.
#[derive(Clone)]
pub struct PromiseServerHandle {
    backend: Arc<dyn PromiseServerHandleBackend>,
}

impl PromiseServerHandle {
    pub fn get_by_id(&self, id: PromiseId) -> BoxFuture<'_, Result<Option<Promise>, PromiseServerError>>;
    pub fn get_by_name<'a>(&'a self, unique_name: &'a str) -> BoxFuture<'a, Result<Option<Promise>, PromiseServerError>>;
    pub fn get_quarantine<'a>(
        &'a self,
        action_name: &'a str,
        version: &'a str,
        scope_key: &'a str,
    ) -> BoxFuture<'a, Result<Option<QuarantineRecord>, PromiseServerError>>;
    pub fn get_ancestry_latest<'a>(
        &'a self,
        ancestry_group_id: &'a str,
        exclude_promise_id: Option<PromiseId>,
    ) -> BoxFuture<'a, Result<AncestrySnapshot, PromiseServerError>>;
    pub fn get_operational_metrics(
        &self,
        query: OperationalMetricsQuery,
    ) -> BoxFuture<'_, Result<OperationalMetrics, PromiseServerError>>;
    pub fn list_dead_letters(
        &self,
        query: DeadLetterQuery,
    ) -> BoxFuture<'_, Result<DeadLetterPage, PromiseServerError>>;
    pub fn stream_promises(&self, filter: PromiseStreamFilter) -> PromisePageStream;
    pub fn stream_audit_logs(&self, filter: AuditStreamFilter) -> AuditPageStream;
    pub fn delete_audit_logs(&self, filter: AuditDeleteFilter) -> BoxFuture<'_, Result<u64, PromiseServerError>>;
}
```

`PromisePageStream` and `AuditPageStream`:
- Implement `futures::Stream<Item = Result<Promise, PromiseServerError>> + Send + Unpin` and `futures::Stream<Item = Result<PromiseAuditEvent, PromiseServerError>> + Send + Unpin` using the `futures` crate already in `foundation_durables/Cargo.toml`.
- Hold an internal `VecDeque<Item>` for the current page only, plus the next cursor (`Option<String>` or `Option<u64>`) and an in-flight `Option<BoxFuture<'static, Result<Page, PromiseServerError>>>`.
- Fetch the next page only when the current page buffer is empty and a next cursor exists.
- Stop immediately after yielding an error or reaching `next_cursor == None`.
- Never buffer the full table in memory.

### 2.6 Hook context and traits

```rust
/// Context passed to every attached server hook.
#[derive(Clone)]
pub struct ServerHookContext {
    /// Type-erased handle to query promises, stream pages, and prune audit logs.
    pub server: PromiseServerHandle,
    /// Read handle to durable event streams (`audit`, `quarantine`, and registered prefix streams).
    pub streams: DurableEventStreams,
}

/// Low-level hook that owns its own Valtron task lifecycle after attachment.
pub trait ServerHook: Send + Sync + 'static {
    /// Stable human-readable hook name for diagnostics.
    fn name(&self) -> &str;
    /// Explicit stream subscriptions required by this hook.
    fn subscriptions(&self) -> Vec<HookSubscription>;
    /// Called once when the server attaches hooks.
    /// The hook may spawn its own Valtron work directly using `ctx` and `signal`.
    fn on_attach(
        self: Arc<Self>,
        ctx: ServerHookContext,
        signal: HookSignal,
    ) -> Result<(), HookError>;
}

/// High-level stream-driven hook managed by the framework's Valtron `TaskIterator`.
pub trait StreamEventHook: Send + Sync + 'static {
    /// Stable human-readable hook name for diagnostics.
    fn name(&self) -> &str;
    /// Single explicit stream subscription (`AuditStream`, `QuarantineStream`, or `PrefixStream`).
    /// `BackgroundOnly` is rejected for `StreamEventHook`.
    fn subscription(&self) -> HookSubscription;
    /// Maximum bytes and chunks read per batch (defaults to 1 mebibyte and 64 chunks).
    fn read_limit(&self) -> ReadLimit {
        ReadLimit::new(Some(1_048_576), Some(64))
    }
    /// Loads the last persisted stream offset before the first read (`None` starts from stream start).
    fn load_offset(
        &self,
    ) -> Pin<Box<dyn Future<Output = Result<Option<StreamOffset>, HookError>> + Send + '_>>;
    /// Processes one non-empty batch of [`ServerEvent`] items together with `next_offset`.
    /// The hook persists `next_offset` atomically with its own side effects inside `on_batch`.
    fn on_batch<'a>(
        &'a self,
        ctx: &'a ServerHookContext,
        batch: &'a [ServerEvent],
        next_offset: &'a StreamOffset,
    ) -> Pin<Box<dyn Future<Output = Result<(), HookError>> + Send + 'a>>;
}
```

### 2.7 `StreamEventHookDriver` (Valtron `TaskIterator`)

`StreamEventHookDriver` wraps one `Arc<dyn StreamEventHook>`, its `ServerHookContext`, its target `StreamName`, and its `HookSignal`:
1. State `Init`: runs `hook.load_offset().await` through `from_future(...)` inside `TaskIterator::next_status` (never blocking synchronous code).
   - If `Some(offset)` is returned, starts reading from `ReadFrom::Offset(offset)`.
   - If `None` is returned, starts reading from `ReadFrom::Start`.
2. State `Reading`: drains queued `HookNotification` items from `signal`, then reads one bounded page via `ctx.streams.read(&stream_name, ReadRequest { from, limit: hook.read_limit() })`.
   - If `page.chunks` is non-empty: deserializes JSON chunks into `Vec<ServerEvent>` and invokes `hook.on_batch(&ctx, &events, &page.cursor.next).await`.
   - On `Ok(())`, advances `from = ReadFrom::Offset(page.cursor.next)` and loops immediately to drain any further backlog.
   - On `Err(_)`, does NOT advance `from` and returns `TaskStatus::Delayed(config.error_backoff)` so the batch retries cleanly.
   - If `page.chunks` is empty and `signal.is_closed()` is `true`: returns `None` (clean shutdown).
   - If `page.chunks` is empty and `signal.is_closed()` is `false`: returns `TaskStatus::Depends(share_readiness(signal.readiness()))`.
3. Lost-wakeup prevention:
   - Because `signal.drain()` runs BEFORE `ctx.streams.read(...)`, any event appended after `drain()` pushes a new `HookNotification` into the `EventQueue` (`let _ = queue.force_push(...)`).
   - When `read()` returns empty, `QueueReadiness::is_ready()` is already `true` if a new push arrived, so Valtron re-polls immediately without sleeping.
4. Shutdown:
   - `HookRuntimeHandle::stop()` closes every hook's `EventQueue` (`let _ = queue.close();`), which wakes every parked `StreamEventHookDriver` and `QuarantineAlertDrainer` immediately so they exit cleanly.
   - Library code never calls `valtron::initialize_pool`.

### 2.8 In-memory `PrefixRouter`, unified audit-tail pumping, and `PromiseServer` integration

`PrefixRouter` stores:
- `audit_subscribers: Vec<EventQueue<HookNotification>>`
- `quarantine_subscribers: Vec<EventQueue<HookNotification>>`
- A byte-indexed prefix trie mapping normalized prefixes to `Vec<(StreamName, Vec<EventQueue<HookNotification>>)>`

Lookup complexity for one `unique_name` of length $L$ is $O(L)$ with zero regular-expression scanning or linear scan over registered prefixes.
A promise name `"orders.eu::123"` matches both `"orders.*"` (normalized `"orders."`) and `"orders.eu::*"` (normalized `"orders.eu::"`) if both prefix streams are registered, appending to each distinct `StreamName` once and fanning out `let _ = queue.force_push(...)` notifications to all subscribers of that stream.

Builder and lifecycle methods on `PromiseServer<S>`:
- `pub fn with_default_event_stream_vfs(mut self, vfs: Arc<dyn DurableStreamVfs>) -> Self`
- `pub fn with_audit_stream_vfs(mut self, vfs: Arc<dyn DurableStreamVfs>) -> Self`
- `pub fn with_quarantine_stream_vfs(mut self, vfs: Arc<dyn DurableStreamVfs>) -> Self`
- `pub fn with_prefix_stream_vfs(mut self, stream_name: StreamName, vfs: Arc<dyn DurableStreamVfs>) -> Self`
- `pub fn with_quarantine_alert_bridge(mut self, bridge: Arc<QuarantineAlertBridge>) -> Self`
- `pub fn with_hook_config(mut self, config: HookConfig) -> Self`
- `pub fn with_hook(mut self, hook: Arc<dyn ServerHook>) -> Self`
- `pub fn with_stream_hook(mut self, hook: Arc<dyn StreamEventHook>) -> Self`
- `pub fn handle(self: &Arc<Self>) -> PromiseServerHandle`
- `pub async fn attach_hooks(self: &Arc<Self>) -> Result<HookRuntimeHandle, HookError>`:
  1. Returns `HookError::AlreadyAttached` when hooks are already attached to this `PromiseServer`.
  2. Validates all hook subscriptions (`AuditStream`, `QuarantineStream`, `PrefixStream`, and `BackgroundOnly`), enforcing `HookConfig::max_prefix_streams` and conflicting-prefix rejection.
  3. Initializes only subscribed durable streams using their configured `DurableStreamVfs` (or default `MemoryVfs`), awaiting idempotent `DurableService::create(stream_name, CreateSpec::new(ContentType::json()))` (`application/json`) for every subscribed stream before starting any hook driver.
  4. Reads the store's current maximum audit `seq` (by scanning `list_audit_page` to the current tail) and initializes the audit-tail watermark `last_emitted_seq` to that value, so live hooks stream only new events from attach time forward while `PromiseServerHandle::stream_audit_logs` reads historical rows.
  5. Enables `QuarantineAlertBridge::set_active(true)` when `quarantine` has subscribers, attaches `ServerHook` instances, and schedules `StreamEventHookDriver` and `QuarantineAlertDrainer` tasks onto the active Valtron runtime under `#[cfg(feature = "multi")]` (or returns drivers for single-threaded hosts).

Zero-overhead invariant:
- When no hooks are attached (`!self.has_active_hooks()`), `create_promise`, `create_task`, `lock_task`, `renew_lease`, `release_lock`, `expire_lease`, `settle_promise`, `settle_task`, `cancel`, `expire_deadline`, `update_document`, `trigger_promise`, `clear_quarantine`, and `tick_schedules` skip all event construction, audit-tail queries, prefix trie traversal, JSON serialization, and durable stream appends.

Unified audit-tail pumping and quarantine draining when hooks ARE attached:
- After every mutating server call and `tick_schedules`, `PromiseServer` invokes one serialized helper guarded by an async mutex (`futures::lock::Mutex<u64>` holding `last_emitted_seq`), so concurrent mutations never duplicate or reorder events.
- Inside the mutex guard, the helper fetches newly persisted audit rows via `store.list_audit_page(AuditStreamFilter::default(), Some(last_emitted_seq))` in strict `seq ASC` order.
- For each new `PromiseAuditEvent`:
  1. If `audit` has subscribers, append `ServerEvent::Audit(event.clone())` to `"audit"` and notify all `audit` queues (`let _ = queue.force_push(...)`).
  2. If any `PrefixStream` is registered, resolve `event.promise_id` via `store.get_by_id(event.promise_id)` to obtain `unique_name`, `action_name`, `version`, `status`, and `ancestry_group_id`, build `PromiseLifecycleEvent`, look up matching prefix streams in `PrefixRouter`, append `ServerEvent::PromiseLifecycle(...)` once per matching `StreamName`, and notify each matching stream's queues.
  3. Advance `last_emitted_seq = event.seq`.
- Routing `PrefixStream` events from newly persisted audit rows guarantees uniform coverage for cascaded child cancels, deadline expiries, task retries, external triggers, and `tick_schedules`.
- After every mutation—including `Err(PromiseServerError::Store(PromiseStoreError::Quarantined { .. }))` paths—`PromiseServer` drains any `QuarantineAlert` items queued in `QuarantineAlertBridge`, appends `ServerEvent::Quarantine(alert)` to `"quarantine"` when subscribed, and notifies `quarantine` subscribers (`let _ = queue.force_push(...)`).

---

## 3. Gherkin scenarios

```gherkin
Feature: Paginated store streaming and audit-log pruning
  Scenario: Stream promises page by page with date and status filters
    Given a PromiseStore with 25 promises across two UTC dates and two statuses
    When a caller streams promises via PromiseServerHandle::stream_promises with Date filter, status Resolved, and page_size 4
    Then the stream yields only matching promises in ascending (created_at, id) order
    And each underlying store query fetches at most 4 items per page

  Scenario: Stream and prune audit logs without resetting seq
    Given a PromiseStore with audit events across two root scopes and two ancestry groups
    When a caller streams audit logs filtered by ancestry_group_id and event_type Settled
    Then only matching audit events are yielded in ascending seq order
    When the caller calls delete_audit_logs with AuditDeleteFilter::ByIds for two event IDs
    Then delete_audit_logs returns 2 and those two events no longer appear
    When the caller calls delete_audit_logs with AuditDeleteFilter::Matching for one root scope
    Then only audit events for that root scope are removed and other scopes remain intact
    When the caller deletes all audit logs and creates a new promise
    Then the new audit event receives a seq strictly greater than all deleted seq values

Feature: Server hooks and durable event streams
  Scenario: Reject invalid prefix subscriptions and duplicate attach_hooks
    Given a PromiseServer with a hook subscribing to PrefixStream with prefix "*" or "task::*" or embedded whitespace
    When attach_hooks is awaited
    Then attach_hooks returns HookError::InvalidSubscription
    Given a PromiseServer whose hooks already attached successfully
    When attach_hooks is awaited a second time
    Then attach_hooks returns HookError::AlreadyAttached

  Scenario: Route prefix, audit, and quarantine events to separate durable streams
    Given a QuarantineAlertBridge wired to both PromiseStore and PromiseServer
    And a PromiseServer configured with custom MemoryVfs instances for audit, quarantine, and prefix stream "orders-events" with prefix "orders.*"
    And StreamEventHook implementations attached to AuditStream, QuarantineStream, and PrefixStream "orders-events"
    When promises named "orders.100", "orders.eu::123", and "billing.200" are created, ticked, and settled or quarantined
    Then the "orders-events" hook receives lifecycle events only for "orders.100" and "orders.eu::123"
    And the "audit" hook receives new audit events in seq order starting after the attach watermark
    And the "quarantine" hook receives QuarantineAlert events even when create_task returns Err(Quarantined)
    And the "orders-events" hook resumes from its saved StreamOffset without re-reading earlier events after re-attachment

  Scenario: Zero overhead when no hooks are attached
    Given a PromiseServer with no registered hooks
    When promises are created, locked, ticked, and settled
    Then no durable event streams are created or appended to

  Scenario: BackgroundOnly hook streams and prunes old audit logs
    Given a ServerHook subscribing to HookSubscription::BackgroundOnly
    When attach_hooks is awaited
    Then on_attach receives a valid ServerHookContext with PromiseServerHandle
    And the hook streams old audit events and prunes them via delete_audit_logs
```

---

## 4. Concrete task breakdown

| Task | Crate | Files | Acceptance criteria |
| --- | --- | --- | --- |
| T1 | `foundation_core` | `durable/promises/shared/{types.rs, store.rs, memory.rs, mod.rs}` | Add `AuditEntryId`, `PromiseStreamFilter`, `PromisePage`, `AuditStreamFilter`, `AuditDeleteFilter`, `PromiseConfig::audit_delete_batch_size`, and `PromiseStore::{list_promises_page, list_audit_page, delete_audit_logs}` with `MemoryPromiseStore` implementation and `tests/` coverage. |
| T2 | `foundation_db` | `stores/durable_promises/{shared/helpers.rs, sqlite/..., postgres/...}` | Add `durable_promise_audit_seq` and indexes to both `0001_setup_tables.sql` files, implement `list_promises_page`, `list_audit_page`, and `delete_audit_logs` (portable subquery and chunked `ByIds`) separately in `sqlite/store.rs` and `postgres/store.rs` with zero SQL in `shared/helpers.rs`, and add `tests/` parity tests. |
| T3 | `foundation_durables` | `promises/hooks/{mod.rs, types.rs, bridge.rs, handle.rs, streams.rs, router.rs, driver.rs}` | Implement `QuarantineAlertBridge`, `PromiseServerHandle`, lazy `PromisePageStream` and `AuditPageStream` over `futures::Stream`, `HookSubscription` validation (`PromiseName` grammar, `task::*` rejection, `max_prefix_streams`, shared `(stream_name, prefix)`), `PrefixRouter`, `DurableEventStreams`, `HookSignal` over Valtron `EventQueue` with `let _ = ...` hygiene, `ServerHook`, `StreamEventHook`, `QuarantineAlertDrainer`, and `StreamEventHookDriver` using `TaskStatus::Depends(share_readiness(...))`. |
| T4 | `foundation_durables` | `promises/core/server.rs`, `promises/mod.rs` | Wire per-stream VFS builders, `with_quarantine_alert_bridge`, `with_hook`, `with_stream_hook`, `handle`, `async fn attach_hooks` (idempotent `DurableService::create`, `AlreadyAttached`, initial `seq` watermark), serialized audit-tail pump covering all mutations and `tick_schedules`, async `QuarantineAlertBridge` drain (including `Err(Quarantined)`), and zero-overhead skip when no hooks attach. |
| T5 | `foundation_core`, `foundation_db`, `foundation_durables` | `tests/` | Add strict integration and acceptance tests (memory + SQLite + PostgreSQL + monotonic `durable_promise_audit_seq` + hook streaming + `QuarantineAlertBridge` + offset resume + `PromiseName` prefix trie + `tick_schedules` + zero-overhead + background audit pruning), verify `cargo test`, `cargo clippy --all-targets -- -D warnings`, and `wasm32-unknown-unknown` build. |
