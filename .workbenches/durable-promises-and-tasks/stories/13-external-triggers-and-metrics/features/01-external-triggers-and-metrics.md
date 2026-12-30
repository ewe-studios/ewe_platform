# Feature: External-trigger promises and operational failure metrics

## Glossary

| Term | Definition |
| --- | --- |
| Application Programming Interface (API) | A set of Rust traits, structs, and methods that callers use to interact with a subsystem. |
| Coordinated Universal Time (UTC) | The global time standard used for all unix millisecond timestamps and calendar day boundaries. |
| Data Definition Language (DDL) | The table and index creation statements in `0001_setup_tables.sql`. |
| Dead-Letter Queue (DLQ) | A queryable view of terminal failed, timed-out, or cancelled promises for operator inspection. |
| Durable Object (DO) | A stateful single-threaded Cloudflare Workers runtime object backed by embedded SQLite storage. |
| Hypertext Transfer Protocol (HTTP) | The wire protocol for ConnectRPC and plain JSON endpoints. |
| International Organization for Standardization (ISO) | The standards body that defines the `YYYY-MM-DD` calendar date format (ISO-8601). |
| JavaScript Object Notation (JSON) | A text data format used by plain HTTP routes, Connect JSON messages, trigger streams, and database columns. |
| Protocol Buffers (Protobuf) | The schema language in `promise.proto` compiled into wire types and service traits. |
| Remote Procedure Call (RPC) | A typed network request and response exchange over Connect, gRPC, or gRPC-Web. |
| Structured Query Language (SQL) | The database language used separately by `SqlitePromiseStore` and `PostgresPromiseStore`. |
| Trigger gate | A boolean flag (`awaiting_trigger`) on a pending promise that holds execution until an external trigger arrives or a fallback `start_at` elapses. |
| Trigger inbox | A durable stream (`DurableStreamVfs`) whose JSON chunks carry signed trigger requests for waiting promises. |
| Virtual File System (VFS) | The pluggable durable stream storage trait (`DurableStreamVfs`) implemented by `MemoryVfs`, `SqlVfs`, and `R2Vfs`. |
| WebAssembly (Wasm) | A portable compilation target (`wasm32-unknown-unknown`) verified alongside native macOS and Linux builds. |

## Context

This feature specifies both parts of Story 13 in full detail:
- Part A adds a native trigger gate on promises and tasks, a signed `trigger_promise` operation, builder and `TaskContext` helpers, and a Valtron-driven durable trigger stream inbox reader.
- Part B adds operational failure metrics and paginated Dead-Letter Queue (DLQ) queries across all stores, transports, and network surfaces.

```mermaid
sequenceDiagram
    participant Caller as External Caller / TriggerStreamReader
    participant Server as PromiseServer
    participant Store as PromiseStore
    participant Worker as DurableWorker

    Caller->>Server: trigger_promise(SignedRequest<TriggerPromiseRequest>)
    Server->>Store: trigger_promise(req)
    Store-->>Server: TriggerOutcome::Triggered(promise)
    Server->>Worker: WorkerNotifier::notify_task_ready (when claimable now)
    Worker->>Server: lock_task(promise_id)
    Server-->>Worker: Promise (with trigger_payload and triggered_at)
    Worker->>Worker: TaskContext::trigger_payload() -> Some(&payload)
```
*Caption: Triggering a gated promise stores the trigger payload, records an audit event, wakes a matching worker, and exposes the payload on `TaskContext`.*

---

### 1. Part A — Core types and store contract (`foundation_core`)

Update `backends/foundation_core/src/durable/promises/shared/{types.rs, error.rs, store.rs, client.rs, worker.rs, memory.rs}`.

#### 1.1 New error variants (`error.rs`)

Add three typed variants to `PromiseStoreError`:

```rust
/// Task cannot be locked because it is still awaiting an external trigger.
#[display("task is awaiting an external trigger")]
AwaitingTrigger {
    /// Optional fallback Coordinated Universal Time (UTC) unix millisecond start timestamp.
    start_at: Option<u64>,
},

/// Caller attempted to trigger a promise that is not awaiting an external trigger.
#[display("promise is not awaiting an external trigger")]
NotAwaitingTrigger,

/// Caller supplied an invalid metrics or dead-letter query filter or cursor.
#[display("invalid query: {reason}")]
InvalidQuery {
    /// Explanation of the query validation failure.
    reason: String,
},
```

#### 1.2 Promise, handle, request, and audit extensions (`types.rs`)

1. Add fields to `Promise`:
   - `#[serde(default)] pub awaiting_trigger: bool`
   - `#[serde(default)] pub trigger_payload: Option<PromisePayload>`
   - `#[serde(default)] pub triggered_at: Option<u64>`
2. Add field to `PromiseHandle` (populated in `PromiseHandle::from_promise`):
   - `#[serde(default)] pub awaiting_trigger: bool`
3. Add field to `CreatePromiseRequest` and `CreateTaskRequest`:
   - `#[serde(default)] pub awaiting_trigger: bool`
   - Append `out.push(u8::from(self.awaiting_trigger));` at the end of `CanonicalSigningPayload::signing_bytes` for both structs.
   - Include `awaiting_trigger` in idempotency conflict checks (`existing.awaiting_trigger != req.awaiting_trigger` returns `PromiseStoreError::ParameterConflict`).
4. Add variant to `AuditEventType`:
   - `PromiseTriggered` with canonical string `"promise_triggered"`.
5. Add configurable list cap to `PromiseConfig`:
   - `pub max_list_limit: usize` (defaults to `100`, matching `max_audit_page_size` and `max_schedule_page_size`).
   - Add builder `pub const fn with_max_list_limit(mut self, limit: usize) -> Self`.

#### 1.3 Trigger request and outcome types (`types.rs`)

```rust
/// Target selector for `trigger_promise`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum TriggerTarget {
    /// Identifies the target promise by deterministic [`PromiseId`].
    ById(PromiseId),
    /// Identifies the target promise by `unique_name` (matched case-insensitively).
    ByName(String),
}

/// Signed request payload for `trigger_promise`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TriggerPromiseRequest {
    /// Target promise identifier or unique name.
    pub target: TriggerTarget,
    /// Optional typed payload delivered by the external trigger.
    #[serde(default)]
    pub trigger_payload: Option<PromisePayload>,
    /// Optional caller-supplied idempotency key recorded in audit details.
    #[serde(default)]
    pub idempotency_key: Option<String>,
}

/// Result of `trigger_promise` distinguishing a fresh trigger from an idempotent replay.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TriggerOutcome {
    /// Trigger flipped `awaiting_trigger` from `true` to `false`.
    Triggered(Promise),
    /// Promise was already triggered earlier with an identical `trigger_payload`.
    AlreadyTriggered(Promise),
}
```

Helper methods on `TriggerOutcome`:
- `is_triggered(&self) -> bool`
- `is_already_triggered(&self) -> bool`
- `promise(&self) -> &Promise`
- `into_promise(self) -> Promise`

`CanonicalSigningPayload` for `TriggerPromiseRequest`:
- Domain tag: `push_str(&mut out, "trigger_promise:v1");`
- Target: tag byte `0` + 16 UUID bytes for `TriggerTarget::ById(id)`, or tag byte `1` + `push_str(&mut out, name)` for `TriggerTarget::ByName(name)`.
- Payload: `push_opt_payload(&mut out, self.trigger_payload.as_ref());`
- Idempotency key: `push_opt_str(&mut out, self.idempotency_key.as_deref());`

#### 1.4 Trigger gate claim rules and `trigger_promise` semantics

Claim predicate for `poll_pending_task` and `lock_task` at server timestamp `now`:
- `promise.status == PromiseStatus::Pending`
- `promise.task` exists with `task.status` in `{TaskStatus::Pending, TaskStatus::Unlocked}`
- Gate condition:
  `(!promise.awaiting_trigger && (promise.start_at.is_none() || promise.start_at <= Some(now))) || (promise.awaiting_trigger && promise.start_at.is_some() && promise.start_at <= Some(now))`
- When `lock_task` targets a pending task that fails the gate condition:
  - If `promise.awaiting_trigger` is `true` and (`promise.start_at.is_none()` or `promise.start_at > Some(now)`): return `PromiseStoreError::AwaitingTrigger { start_at: promise.start_at }`.
  - If `promise.awaiting_trigger` is `false` and `promise.start_at` is `Some(ts)` with `ts > now`: return `PromiseStoreError::NotReadyYet { start_at: ts }`.
- When `promise.awaiting_trigger` is `true` and `promise.start_at == Some(ts)` with `now >= ts`:
  - The fallback start time has arrived.
  - The task is claimable without an external trigger; `triggered_at` stays `None` and `trigger_payload` stays `None`.
  - When `lock_task` claims this fallback-ready task (`start_at <= Some(now)`), it clears `awaiting_trigger = false` and leaves `triggered_at = None` and `trigger_payload = None`.
- `tick_schedules` includes pending tasks with `awaiting_trigger = true` and `start_at = Some(ts)` when computing `ready_delayed_promises` and `next_wake_at`.

`trigger_promise(req: SignedRequest<TriggerPromiseRequest>)` state transition rules:
1. Verify actor signature (`req.verify(verifier)`).
2. If `req.payload.trigger_payload` is `Some(ref payload)` and `payload.encoded_byte_len() > config.max_data_bytes`, return `PromiseStoreError::LimitExceeded`.
3. Resolve the target promise by `PromiseId` or normalized lowercase `unique_name`; return `PromiseStoreError::NotFound` if missing.
4. If `promise.status.is_terminal()`, return `PromiseStoreError::AlreadySettled(Box::new(promise))`.
5. If `now >= promise.deadline`, expire the promise to `RejectedTimeout` (recording `AuditEventType::Expired` and waking settlement waiters) and return `PromiseStoreError::DeadlineExpired`.
6. If `promise.task` exists and `task.status` is `TaskStatus::Locked` or `TaskStatus::Blocked`, return `PromiseStoreError::NotAwaitingTrigger`.
7. If `promise.awaiting_trigger`:
   - Set `promise.awaiting_trigger = false`, `promise.trigger_payload = req.payload.trigger_payload`, and `promise.triggered_at = Some(now)`.
   - Append `AuditEventType::PromiseTriggered` with `actor_identity = Some(req.actor)`, `from_status = Some("pending")`, `to_status = "pending"`, and details JSON `{"triggered_at": now, "idempotency_key": ..., "has_payload": bool}`.
   - Return `Ok(TriggerOutcome::Triggered(updated))`.
8. If `!promise.awaiting_trigger` and `promise.triggered_at.is_some()`:
   - If `promise.trigger_payload == req.payload.trigger_payload`, return `Ok(TriggerOutcome::AlreadyTriggered(promise))` with no new audit event.
   - Otherwise return `Err(PromiseStoreError::ParameterConflict)`.
9. If `!promise.awaiting_trigger` and `promise.triggered_at.is_none()` (never gated or already claimed by fallback start):
   - Return `Err(PromiseStoreError::NotAwaitingTrigger)`.

#### 1.5 Builders and `TaskContext` (`client.rs`, `worker.rs`)

- Add `#[must_use] pub const fn await_external_trigger(mut self) -> Self` to:
  - `ExecutionBuilder` (`client.rs`)
  - `RemoteScheduleBuilder` (`client.rs`)
  - `ChildExecutionBuilder` (`worker.rs`)
  - `ChildTaskBuilder` (`worker.rs`)
  - `ChildScheduleBuilder` (`worker.rs`)
- Calling immediate `.execute()` with `awaiting_trigger == true` fails immediately:
  - `ExecutionBuilder::execute` returns `ClientError::InvalidConfig`.
  - `ChildExecutionBuilder::execute` and `ChildTaskBuilder::execute` return `WorkerError::InvalidConfig`.
  - Only `.schedule()` accepts `awaiting_trigger == true`.
- Add `trigger_promise(&self, req: TriggerPromiseRequest) -> ClientFuture<'_, TriggerOutcome>` on `DurableTaskClient`.
- Add convenience methods `trigger_by_id(&self, id: PromiseId, payload: Option<PromisePayload>) -> ClientFuture<'_, TriggerOutcome>` and `trigger_by_name(&self, unique_name: impl Into<String>, payload: Option<PromisePayload>) -> ClientFuture<'_, TriggerOutcome>` on `DurableTaskClient`.
- On `TaskContext` (`worker.rs`):
  - Store `trigger_payload: Option<PromisePayload>` and `triggered_at: Option<u64>`.
  - Add builder `with_trigger_info(mut self, payload: Option<PromisePayload>, triggered_at: Option<u64>) -> Self`.
  - Add `pub const fn trigger_payload(&self) -> Option<&PromisePayload>` and `pub const fn triggered_at(&self) -> Option<u64>`.
  - Populate both from the locked `Promise` inside `DurableWorker` before invoking `task.run_task(...)`.

---

### 2. Part A — Durable Trigger Stream Inbox Reader (`foundation_durables`)

Add `backends/foundation_durables/src/promises/core/trigger_inbox.rs` and re-export from `foundation_durables::promises`.

```rust
/// JSON-serialized inbox message carrying a signed trigger request.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TriggerStreamMessage {
    /// Signed trigger request authenticated by [`PromiseServer::trigger_promise`].
    pub request: SignedRequest<TriggerPromiseRequest>,
}

/// Configurable batching and idle-fallback limits for [`TriggerStreamReader`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TriggerInboxConfig {
    /// Maximum stream chunks read per batch (defaults to `64`).
    pub max_batch_chunks: usize,
    /// Maximum stream bytes read per batch (defaults to `1_048_576`, 1 MiB).
    pub max_batch_bytes: usize,
    /// Fallback poll delay when the VFS has no [`Notifier`] (defaults to `1_000` ms).
    pub fallback_poll_interval: Duration,
}

/// Summary emitted by [`TriggerStreamReader`] after processing one non-empty batch.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TriggerInboxBatchReport {
    /// Number of promises newly triggered in this batch.
    pub triggered: usize,
    /// Number of duplicate idempotent triggers in this batch.
    pub already_triggered: usize,
    /// Number of messages skipped due to malformed JSON or rejected trigger calls.
    pub rejected: usize,
    /// Next stream offset after this batch.
    pub next_offset: StreamOffset,
}
```

`TriggerStreamReader<S: PromiseStore + 'static>`:
- Constructed with `DurableStream` (over any `Arc<dyn DurableStreamVfs>`: `MemoryVfs`, `SqlVfs`, or `R2Vfs`), `StreamName`, `ReadFrom`, `Arc<PromiseServer<S>>`, `TriggerInboxConfig`, and `Arc<AtomicBool>` stop flag (or `stop()` handle).
- Exposes a `stop()` handle (`TriggerStreamHandle` or `stop(&self)`) that sets `stop_flag` to `true` and calls `signal.set(true)` to wake a parked reader.
- Drives async `stream.read(...)`, `stream.head(...)`, and `server.trigger_promise(...)` via a Valtron `#[task] async fn` or pinned-future `TaskIterator<Ready = TriggerInboxBatchReport, Pending = ()>` (such as wrapping an `async fn` future with `from_future`).
  It never calls `.await` inside synchronous `next_status`.
- Reads bounded pages using `ReadLimit::new(Some(config.max_batch_bytes), Some(config.max_batch_chunks))`.
- For each chunk in `page.chunks`:
  - Parses `TriggerStreamMessage` from JSON.
  - Calls `server.trigger_promise(msg.request).await`.
  - Counts `Triggered`, `AlreadyTriggered`, or `rejected` (never halts the inbox on one bad message).
- Advances its resume offset to `page.cursor.next` after processing the batch.
- When `page.chunks.is_empty()` and `page.cursor.closed`: returns `None` (stops cleanly).
- Zero-race readiness parking when `page.chunks.is_empty()` and `page.cursor.up_to_date`:
  - Checks `stream.notifier(&name)`.
  - If a `NotifierRef` exists:
    1. Creates `let signal = ResumeSignal::new(false);` (and stores/shares a clone for `stop()`).
    2. Registers `notifier.register(Box::new(move || signal.set(true)))` BEFORE re-checking `stream.read` or `stream.head`.
    3. Re-checks `stream.read` (or `stream.head` offset advance) after registering the callback so appends between the empty read and registration cannot cause a lost wakeup.
    4. If still empty (and not closed or stopped), returns `Some(TaskStatus::Depends(share_readiness(signal)))` so both `multi` and single-threaded WebAssembly (Wasm) builds compile cleanly.
  - If no `NotifierRef` exists, returns `Some(TaskStatus::Delayed(config.fallback_poll_interval))`.
  - Never returns `TaskStatus::Wait` in a tight loop and never busy-spins.

---

### 3. Part B — Operational Metrics and Dead-Letter Queue (`foundation_core`)

Add these types to `backends/foundation_core/src/durable/promises/shared/types.rs`:

```rust
/// Time window filter for operational metrics and dead-letter queries.
///
/// All ranges use half-open `[start_ms, end_ms)` UTC unix millisecond bounds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum MetricsTimeFilter {
    /// No time restriction.
    #[default]
    All,
    /// Single UTC calendar date (`YYYY-MM-DD`), covering `[00:00:00.000Z, next day 00:00:00.000Z)`.
    Date(CalendarDate),
    /// Explicit half-open UTC unix millisecond range `[start_ms, end_ms)` where `start_ms < end_ms`.
    DateRange {
        /// Inclusive start timestamp in UTC unix milliseconds.
        start_ms: u64,
        /// Exclusive end timestamp in UTC unix milliseconds.
        end_ms: u64,
    },
}

/// Filter parameters for `get_operational_metrics`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OperationalMetricsQuery {
    /// Time window filter.
    #[serde(default)]
    pub time_filter: MetricsTimeFilter,
    /// Optional exact action name filter.
    #[serde(default)]
    pub action_name: Option<String>,
    /// Optional root workflow scope filter (matched case-insensitively).
    #[serde(default)]
    pub root_scope: Option<String>,
    /// Optional flat ancestry group identifier filter (normalized to lowercase).
    #[serde(default)]
    pub ancestry_group_id: Option<String>,
}

/// Per-action terminal failure breakdown inside [`OperationalMetrics`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActionFailureCount {
    /// Action name.
    pub action_name: String,
    /// Count of `RejectedFailed` promises.
    pub failed: u64,
    /// Count of `RejectedTimeout` promises.
    pub timeout: u64,
    /// Count of `RejectedCancelled` promises.
    pub cancelled: u64,
}

/// Operational health and failure counts returned by `get_operational_metrics`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OperationalMetrics {
    /// Count of `Pending` promises (includes `awaiting_trigger` and `locked`).
    pub pending: u64,
    /// Count of `Pending` promises with `awaiting_trigger == true`.
    pub awaiting_trigger: u64,
    /// Count of `Pending` promises whose linked task is `Locked` or `Blocked`.
    pub locked: u64,
    /// Count of `Resolved` promises.
    pub resolved: u64,
    /// Count of `RejectedFailed` promises.
    pub rejected_failed: u64,
    /// Count of `RejectedTimeout` promises.
    pub rejected_timeout: u64,
    /// Count of `RejectedCancelled` promises.
    pub rejected_cancelled: u64,
    /// Live count of `QuarantineStatus::Quarantined` records matching `action_name` and `root_scope`.
    pub active_quarantines: u64,
    /// Sum of `rejected_failed + rejected_timeout`.
    pub total_dead_letters: u64,
    /// Per-action failure breakdown sorted by `action_name ASC` (only actions with non-zero failures).
    pub by_action: Vec<ActionFailureCount>,
}

/// Filter and pagination parameters for `list_dead_letters`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeadLetterQuery {
    /// Time window filter applied to `settled_at`.
    #[serde(default)]
    pub time_filter: MetricsTimeFilter,
    /// Optional exact action name filter.
    #[serde(default)]
    pub action_name: Option<String>,
    /// Optional root workflow scope filter (matched case-insensitively).
    #[serde(default)]
    pub root_scope: Option<String>,
    /// Optional flat ancestry group identifier filter (normalized to lowercase).
    #[serde(default)]
    pub ancestry_group_id: Option<String>,
    /// Include `RejectedFailed` promises (defaults to `true`).
    #[serde(default = "default_true")]
    pub include_failed: bool,
    /// Include `RejectedTimeout` promises (defaults to `true`).
    #[serde(default = "default_true")]
    pub include_timeout: bool,
    /// Include `RejectedCancelled` promises (defaults to `false`).
    #[serde(default)]
    pub include_cancelled: bool,
    /// Maximum items requested; clamped by `PromiseConfig::max_list_limit`.
    pub limit: usize,
    /// Opaque keyset cursor (`"{settled_at}_{promise_id}"`) from a previous [`DeadLetterPage`].
    #[serde(default)]
    pub cursor: Option<String>,
}

/// Paginated list of dead-letter promises ordered by `(settled_at DESC, id DESC)`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeadLetterPage {
    /// Matching dead-letter promises in deterministic `(settled_at DESC, id DESC)` order.
    pub items: Vec<Promise>,
    /// Opaque cursor for the next page, or `None` when no further items exist.
    pub next_cursor: Option<String>,
}
```

Time window validation and resolution:
- Add `pub fn utc_day_bounds_ms(&self) -> Result<(u64, u64), CronError>` on `CalendarDate` in `backends/foundation_compact/src/cron/calendar.rs`.
  - Validates `self` via `self.validate()?` (`jiff::civil::Date`).
  - Rejects pre-1970 dates (`date < Date::constant(1970, 1, 1)`) with `CronError::InvalidCalendar`.
  - Converts `date.at(0, 0, 0, 0)` in `TimeZone::UTC` to unix milliseconds `start_ms` and computes `end_ms = start_ms + 86_400_000`, so leap years and `9999-12-31` resolve cleanly without adding `jiff` to `foundation_core`.
- `MetricsTimeFilter::resolve_bounds(&self) -> Result<Option<(u64, u64)>, PromiseStoreError>` in `foundation_core`:
  - `MetricsTimeFilter::All` returns `Ok(None)`.
  - `MetricsTimeFilter::Date(date)` calls `date.utc_day_bounds_ms()` and maps any `CronError` to `PromiseStoreError::InvalidQuery { reason }`.
  - `MetricsTimeFilter::DateRange { start_ms, end_ms }` rejects `start_ms >= end_ms` with `PromiseStoreError::InvalidQuery` and returns `Ok(Some((start_ms, end_ms)))`.

Operational metrics timestamp rule:
- Non-terminal statuses (`pending`, `awaiting_trigger`, `locked`) match `created_at` in `[start_ms, end_ms)`.
- Terminal statuses (`resolved`, `rejected_failed`, `rejected_timeout`, `rejected_cancelled`, `total_dead_letters`, `by_action`) match `settled_at` in `[start_ms, end_ms)`.
- `active_quarantines` counts live `QuarantineStatus::Quarantined` records filtered by `action_name` and `root_scope` (`scope_key`).

Dead-letter pagination rule:
- Filter `status` by the enabled flags (`include_failed`, `include_timeout`, `include_cancelled`).
  When all three flags are `false` or `limit == 0`, return an empty `DeadLetterPage`.
- Restrict rows to `settled_at IS NOT NULL`.
- Filter `settled_at` by `time_filter` (`settled_at >= start_ms && settled_at < end_ms`).
- Order deterministically by `(settled_at DESC, id DESC)` (`ORDER BY settled_at DESC NULLS LAST, id DESC` in PostgreSQL to match the partial index).
- Keyset cursor format is `"{settled_at}_{promise_id}"` (underscore separator, Uniform Resource Locator (URL) safe, no `:`).
  Invalid cursors return `PromiseStoreError::InvalidQuery`.
  A valid cursor `(c_settled_at, c_id)` restricts rows to `(settled_at < c_settled_at) || (settled_at == c_settled_at && id < c_id)`.
- Clamp `limit` to `config.max_list_limit` and fetch `effective_limit + 1` rows to compute `next_cursor` accurately.

#### 3.1 Trait methods (`store.rs`, `client.rs`)

Add three methods to `PromiseStore`, `PromiseTransport`, `LocalStoreTransport`, and `DurableTaskClient`:
- `trigger_promise(&self, req: SignedRequest<TriggerPromiseRequest>) -> PromiseFuture<'_, TriggerOutcome>`
- `get_operational_metrics(&self, query: OperationalMetricsQuery) -> PromiseFuture<'_, OperationalMetrics>`
- `list_dead_letters(&self, query: DeadLetterQuery) -> PromiseFuture<'_, DeadLetterPage>`

---

### 4. Database schemas and stores (`foundation_db`)

Update both `0001_setup_tables.sql` files in place. Keep zero SQL strings in `shared/helpers.rs`.

#### 4.1 SQLite DDL (`sqlite/migrations/durable_promises_sqlite/0001_setup_tables.sql`)

Add four columns and one constraint on `durable_promises`:
```sql
    awaiting_trigger     INTEGER NOT NULL DEFAULT 0,
    trigger_payload      TEXT,
    trigger_payload_blob BLOB,
    triggered_at         BIGINT,
    CHECK (trigger_payload_blob IS NULL OR trigger_payload IS NOT NULL)
```

Add two indexes:
```sql
CREATE INDEX IF NOT EXISTS idx_durable_promises_claim_gate
    ON durable_promises(status, awaiting_trigger, start_at);

CREATE INDEX IF NOT EXISTS idx_durable_promises_dead_letters
    ON durable_promises(status, settled_at DESC, id DESC)
    WHERE status IN ('rejected_failed', 'rejected_timeout', 'rejected_cancelled');
```

#### 4.2 PostgreSQL DDL (`postgres/migrations/durable_promises_postgres/0001_setup_tables.sql`)

Add four columns and one constraint on `durable_promises`:
```sql
    awaiting_trigger     INTEGER NOT NULL DEFAULT 0,
    trigger_payload      JSONB,
    trigger_payload_blob BYTEA,
    triggered_at         BIGINT,
    CHECK (trigger_payload_blob IS NULL OR trigger_payload IS NOT NULL)
```

Add two indexes:
```sql
CREATE INDEX IF NOT EXISTS idx_durable_promises_claim_gate
    ON durable_promises(status, awaiting_trigger, start_at);

CREATE INDEX IF NOT EXISTS idx_durable_promises_dead_letters
    ON durable_promises(status, settled_at DESC NULLS LAST, id DESC)
    WHERE status IN ('rejected_failed', 'rejected_timeout', 'rejected_cancelled');
```

#### 4.3 Store implementations (`sqlite/store.rs`, `postgres/store.rs`, `shared/helpers.rs`)

- Update `CreateSpec`, `decode_promise_row`, and `encode_create_promise_params` in `shared/helpers.rs` for `awaiting_trigger`, `trigger_payload`, `trigger_payload_blob`, and `triggered_at`.
- Add pure cursor encoding/decoding (`encode_dead_letter_cursor` formatting `"{settled_at}_{promise_id}"`, `decode_dead_letter_cursor` parsing `"{settled_at}_{promise_id}"`) and `MetricsTimeFilter` helper functions in `shared/helpers.rs`.
- Implement `trigger_promise`, `get_operational_metrics`, `list_dead_letters` (including `settled_at IS NOT NULL` in both SQLite and PostgreSQL, and `ORDER BY settled_at DESC NULLS LAST, id DESC` in PostgreSQL), and the updated `poll_pending_task` / `lock_task` (clearing `awaiting_trigger = 0` on fallback-ready claim) / `tick_schedules` SQL predicates separately in `sqlite/store.rs` and `postgres/store.rs`.

---

### 5. Protobuf, RPC, HTTP/JSON, and worker host (`foundation_durables`)

#### 5.1 Protobuf additions (`proto/ewe/promise/v1/promise.proto`)

All new tags are verified against existing field numbers in `promise.proto` for zero collisions:

- `enum AuditEventType`:
  - `AUDIT_EVENT_TYPE_PROMISE_TRIGGERED = 15;` (after `14`)
- `enum PromiseErrorKind`:
  - `PROMISE_ERROR_KIND_AWAITING_TRIGGER = 43;` (after `42`)
  - `PROMISE_ERROR_KIND_INVALID_QUERY = 44;`
  - `PROMISE_ERROR_KIND_NOT_AWAITING_TRIGGER = 45;`
- `message Promise`:
  - `bool awaiting_trigger = 23;` (after `22`)
  - `PromisePayload trigger_payload = 24;`
  - `optional uint64 triggered_at = 25;`
- `message PromiseHandle`:
  - `bool awaiting_trigger = 15;` (after `14`)
- `message CreatePromiseRequest`:
  - `bool awaiting_trigger = 16;` (after `15`)
- `message CreateTaskRequest`:
  - `bool awaiting_trigger = 17;` (after `16`)
- New messages:
  ```protobuf
  message TriggerPromiseRequest {
    SignedEnvelope envelope = 1;
    oneof target {
      string promise_id = 2;
      string unique_name = 3;
    }
    PromisePayload trigger_payload = 4;
    optional string idempotency_key = 5;
  }

  message TriggerPromiseResponse {
    bool triggered = 1;
    Promise promise = 2;
  }

  message MetricsDateRange {
    uint64 start_ms = 1;
    uint64 end_ms = 2;
  }

  message MetricsTimeFilter {
    oneof kind {
      bool all = 1;
      CalendarDate date = 2;
      MetricsDateRange range = 3;
    }
  }

  message GetOperationalMetricsRequest {
    MetricsTimeFilter time_filter = 1;
    optional string action_name = 2;
    optional string root_scope = 3;
    optional string ancestry_group_id = 4;
  }

  message ActionFailureCount {
    string action_name = 1;
    uint64 failed = 2;
    uint64 timeout = 3;
    uint64 cancelled = 4;
  }

  message OperationalMetrics {
    uint64 pending = 1;
    uint64 awaiting_trigger = 2;
    uint64 locked = 3;
    uint64 resolved = 4;
    uint64 rejected_failed = 5;
    uint64 rejected_timeout = 6;
    uint64 rejected_cancelled = 7;
    uint64 active_quarantines = 8;
    uint64 total_dead_letters = 9;
    repeated ActionFailureCount by_action = 10;
  }

  message GetOperationalMetricsResponse {
    OperationalMetrics metrics = 1;
  }

  message ListDeadLettersRequest {
    MetricsTimeFilter time_filter = 1;
    optional string action_name = 2;
    optional string root_scope = 3;
    optional string ancestry_group_id = 4;
    bool include_failed = 5;
    bool include_timeout = 6;
    bool include_cancelled = 7;
    optional uint64 limit = 8;
    optional string cursor = 9;
  }

  message ListDeadLettersResponse {
    repeated Promise items = 1;
    optional string next_cursor = 2;
  }
  ```
- `service PromiseService` RPCs:
  ```protobuf
  rpc TriggerPromise(TriggerPromiseRequest) returns (TriggerPromiseResponse);
  rpc GetOperationalMetrics(GetOperationalMetricsRequest) returns (GetOperationalMetricsResponse) {
    option idempotency_level = NO_SIDE_EFFECTS;
  }
  rpc ListDeadLetters(ListDeadLettersRequest) returns (ListDeadLettersResponse) {
    option idempotency_level = NO_SIDE_EFFECTS;
  }
  ```

#### 5.2 Codec, server, HTTP/JSON, and worker host wiring

- `codec.rs`:
  - Map `PromiseStoreError::AwaitingTrigger { start_at }` to `Code::FailedPrecondition`, `v1::PromiseErrorKind::AwaitingTrigger`, and `PromiseErrorDetail.not_ready_start_at = *start_at` (`optional uint64`, tag 6); decode `PromiseErrorKind::AwaitingTrigger` back using `detail.not_ready_start_at`.
  - Map `PromiseStoreError::NotAwaitingTrigger` to `Code::FailedPrecondition` and `v1::PromiseErrorKind::NotAwaitingTrigger`.
  - Map `PromiseStoreError::InvalidQuery { reason }` to `Code::InvalidArgument` and `v1::PromiseErrorKind::InvalidQuery` with `detail.message`.
- `PromiseServer`:
  - `create_task`: skip `WorkerNotifier` wakeup when `promise.awaiting_trigger && is_not_fallback_ready`.
  - `trigger_promise`: call `store.trigger_promise(req)`.
    When `outcome.is_triggered()`, `!is_delayed`, and `outcome.promise().task` has `status` in `{TaskStatus::Pending, TaskStatus::Unlocked}`, wake a matching worker via `WorkerNotifier::notify_task_ready`.
  - Add `get_operational_metrics` and `list_dead_letters`.
- `PromiseJsonRouter` (`http/mod.rs`):
  - Add routes to `HTTP_JSON_ROUTES`:
    - `POST /v1/promises/:id/trigger` (verifies `req.payload.target == TriggerTarget::ById(path_id)`, returning HTTP `400` `invalid_request` on mismatch)
    - `POST /v1/promises/by-name/:unique_name/trigger` (verifies `req.payload.target` is `TriggerTarget::ByName(name)` matching `path_unique_name` case-insensitively, returning HTTP `400` `invalid_request` on mismatch)
    - `GET /v1/metrics/operations`
    - `GET /v1/dead-letters`
  - Query parameter schema for `GET /v1/metrics/operations` and `GET /v1/dead-letters`:
    - `date`: optional ISO-8601 `YYYY-MM-DD` date (`MetricsTimeFilter::Date`).
    - `start_ms`: optional `u64` inclusive UTC millisecond bound.
    - `end_ms`: optional `u64` exclusive UTC millisecond bound (`MetricsTimeFilter::DateRange { start_ms, end_ms }`).
    - `action_name`: optional exact action name filter.
    - `root_scope`: optional root scope filter.
    - `ancestry_group_id`: optional ancestry group identifier filter.
    - `include_failed`: optional boolean (`dead-letters` only, defaults to `true`).
    - `include_timeout`: optional boolean (`dead-letters` only, defaults to `true`).
    - `include_cancelled`: optional boolean (`dead-letters` only, defaults to `false`).
    - `limit`: optional `usize` (`dead-letters` only).
    - `cursor`: optional URL-safe cursor string `"{settled_at}_{promise_id}"` (`dead-letters` only).
    - Reject supplying `date` together with `start_ms` or `end_ms` (or supplying only one of `start_ms` / `end_ms`) with HTTP `400` (`invalid_request`).
  - Map `PromiseStoreError::AwaitingTrigger { start_at }` to HTTP `412` (`"awaiting_trigger"`, detail `{"start_at": start_at}`), `PromiseStoreError::NotAwaitingTrigger` to HTTP `412` (`"not_awaiting_trigger"`, `null`), and `PromiseStoreError::InvalidQuery { .. }` to HTTP `400` (`"invalid_query"`, `null`).
- `PromiseNativeServer` (`native/mod.rs`) and `PromiseWorkerHost` (`worker/mod.rs`):
  - Register `procedure::TRIGGER_PROMISE`, `procedure::GET_OPERATIONAL_METRICS`, and `procedure::LIST_DEAD_LETTERS` in `PROMISE_PROCEDURES`.
  - Add `procedure::TRIGGER_PROMISE` and `/v1/promises/.../trigger` to `PromiseServerDo::should_sync_alarm`.

---

## Scenarios

```gherkin
Feature: External-trigger promises and operational failure metrics

  Scenario: Gated task waits until an external trigger arrives
    Given a task created with await_external_trigger and no start_at
    When a worker polls for pending tasks
    Then no task is returned
    And lock_task returns AwaitingTrigger
    When an authorized actor calls trigger_promise with a JSON trigger_payload
    Then trigger_promise returns Triggered with awaiting_trigger set to false
    And the audit log records PromiseTriggered
    When a worker polls and locks the task
    Then TaskContext::trigger_payload returns the delivered JSON payload

  Scenario: Gated task with fallback start_at runs automatically after start_at
    Given a task created with await_external_trigger and start_at equal to now plus 5000 ms
    When the clock advances by 2000 ms
    Then poll_pending_task returns None
    When the clock advances past start_at without an external trigger
    Then poll_pending_task returns the task
    And TaskContext::trigger_payload returns None

  Scenario: Duplicate trigger is idempotent and conflicting payload is rejected
    Given a gated promise that was already triggered with payload A
    When an actor calls trigger_promise again with payload A
    Then trigger_promise returns AlreadyTriggered with no new audit event
    When an actor calls trigger_promise with payload B
    Then trigger_promise returns ParameterConflict

  Scenario: TriggerStreamReader unblocks waiting promises from a durable stream
    Given a pending task awaiting an external trigger
    And a TriggerStreamReader attached to a MemoryVfs durable stream
    When a producer appends a JSON TriggerStreamMessage to the stream
    Then the TriggerStreamReader wakes from stream readiness with zero spinning
    And the waiting promise becomes claimable with the stream trigger payload

  Scenario: Operational metrics aggregate counts by UTC date and action
    Given promises in pending, awaiting_trigger, locked, resolved, rejected_failed, rejected_timeout, and rejected_cancelled states
    And an active quarantine record for action "charge"
    When an operator calls get_operational_metrics for today's UTC CalendarDate
    Then OperationalMetrics reports exact counts for every status
    And total_dead_letters equals rejected_failed plus rejected_timeout
    And by_action lists per-action failure counts in ascending action_name order

  Scenario: Dead-letter listing paginates deterministically with cursor and limits
    Given 5 failed and timed-out promises settled at distinct timestamps
    When an operator calls list_dead_letters with limit 2
    Then the first page returns the 2 most recently settled items in (settled_at DESC, id DESC) order
    And following next_cursor returns the remaining items with no duplicates or gaps
```

---

## Tasks

1. **Calendar day bounds helper (`foundation_compact`)**:
   - Add `CalendarDate::utc_day_bounds_ms` in `backends/foundation_compact/src/cron/calendar.rs` with unit tests in `backends/foundation_compact/tests/`.
2. **Core types, errors, traits, builders, and `MemoryPromiseStore` (`foundation_core`)**:
   - Update `error.rs`, `types.rs`, `store.rs`, `client.rs`, `worker.rs`, and `memory.rs`.
   - Add integration tests in `backends/foundation_core/tests/`.
3. **SQLite and PostgreSQL schemas and stores (`foundation_db`)**:
   - Update both `0001_setup_tables.sql` files in place.
   - Update `shared/helpers.rs`, `sqlite/store.rs`, and `postgres/store.rs`.
   - Add SQLite and PostgreSQL driver tests in `backends/foundation_db/tests/`.
4. **Protobuf, codec, server, RPC, HTTP/JSON, client, DO host, and `TriggerStreamReader` (`foundation_durables`)**:
   - Update `promise.proto` and regenerate Protobuf code.
   - Update `core/codec.rs`, `core/server.rs`, `core/rpc.rs`, `http/mod.rs`, `client/mod.rs`, `native/mod.rs`, and `worker/mod.rs`.
   - Implement `core/trigger_inbox.rs` (`TriggerStreamMessage`, `TriggerInboxConfig`, `TriggerStreamReader`).
   - Add end-to-end tests in `backends/foundation_durables/tests/`.
5. **Verification**:
   - Run `cargo test` across `foundation_compact`, `foundation_core`, `foundation_db`, and `foundation_durables`.
   - Verify `wasm32-unknown-unknown` builds and clippy checks with zero warnings.
