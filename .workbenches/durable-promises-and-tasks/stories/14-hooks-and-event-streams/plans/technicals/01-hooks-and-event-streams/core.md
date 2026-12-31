# Plan for Server hooks, durable event streams, and paginated store streaming

Feature: [01-hooks-and-event-streams.md](../../../features/01-hooks-and-event-streams.md).
Data model plan: [01-hooks-and-event-streams.md](../../data-models/01-hooks-and-event-streams.md).
Database plan: [01-hooks-and-event-streams.md](../../db/01-hooks-and-event-streams.md).

## Scope

This plan covers Story 14 (`14-hooks-and-event-streams`), Feature 01 (`01-hooks-and-event-streams`) across `foundation_core`, `foundation_db`, and `foundation_durables`.

Affected crates:
- `backends/foundation_core`: `AuditEntryId`, `PromiseStreamFilter`, `PromisePage`, `AuditStreamFilter`, `AuditDeleteFilter`, `PromiseConfig::audit_delete_batch_size`, and `PromiseStore::{list_promises_page, list_audit_page, delete_audit_logs}` with `MemoryPromiseStore`.
- `backends/foundation_db`: `durable_promise_audit_seq` and indexes in both `0001_setup_tables.sql` files, plus separate SQLite and PostgreSQL implementations.
- `backends/foundation_durables`: `promises/hooks/{mod.rs, types.rs, bridge.rs, handle.rs, streams.rs, router.rs, driver.rs}` and `PromiseServer` integration in `promises/core/server.rs`.

## Outcomes

- `PromiseStore` supports lazy paginated promise streaming, filtered audit streaming, and audit deletion without resetting monotonic `seq` across memory, SQLite, and PostgreSQL.
- `PromiseServerHandle` exposes type-erased queries, `futures::Stream` page iterators (`PromisePageStream`, `AuditPageStream`), and `delete_audit_logs`.
- `PromiseServer` supports per-stream `DurableStreamVfs`, `QuarantineAlertBridge`, `ServerHook`, `StreamEventHook`, $O(L)$ `PrefixRouter`, serialized audit-tail pumping, Valtron `EventQueue` wakeups (`TaskStatus::Depends(share_readiness(...))`), and zero overhead when no hooks attach.

## Models and database

- Data model plan: [01-hooks-and-event-streams.md](../../data-models/01-hooks-and-event-streams.md).
- Database plan: [01-hooks-and-event-streams.md](../../db/01-hooks-and-event-streams.md).

## Agreed technical direction and governing rules

| Outcome | Decision and governing rule | Responsibility and dependency | Prohibited choice and reason | Evidence |
| --- | --- | --- | --- | --- |
| Valtron queue and `#[must_use]` hygiene | Use `foundation_core::valtron::EventQueue<T>` + `share_readiness(queue.readiness())`; explicitly bind `let _ = queue.force_push(...)` and `let _ = queue.close()`. | `hooks::{types.rs, bridge.rs, driver.rs}` | Raw `ConcurrentQueue` or polling timers waste CPU; ignoring `#[must_use]` fails `-D warnings`. | Story 14 settled design |
| Standalone `QuarantineAlertBridge` | Pass the same `Arc<QuarantineAlertBridge>` to `store.with_quarantine_alert_sink(...)` and `PromiseServer::with_quarantine_alert_bridge(...)`; short-circuit when `active == false`. | `hooks/bridge.rs`, `core/server.rs` | Store is constructed before `PromiseServer`, so `PromiseServer` cannot be the sink directly. | Story 14 settled design |
| Serialized audit-tail pump | Guard `last_emitted_seq` with `futures::lock::Mutex<u64>`, pump `list_audit_page(seq > last_emitted_seq)` after every mutation and `tick_schedules`, and resolve `unique_name` for `PrefixStream`. | `core/server.rs`, `hooks/router.rs` | Parallel unsynchronized appends reorder or duplicate events; skipping `tick_schedules` misses scheduled runs. | Story 14 settled design |
| Zero-overhead fast path | When `!self.has_active_hooks()`, skip all event construction, audit-tail queries, prefix lookup, JSON encoding, and stream appends. | `core/server.rs` | Unattached servers must pay zero hook cost. | Story 14 settled design |
| Lost-wakeup prevention | `StreamEventHookDriver` calls `signal.drain()` BEFORE `ctx.streams.read(...)`, so concurrent pushes leave `QueueReadiness::is_ready() == true`. | `hooks/driver.rs` | Draining after `read()` can miss concurrent appends. | Story 14 settled design |

## Design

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

### 1. `PromiseStore` additions (`foundation_core`)

- `list_promises_page(&self, filter: PromiseStreamFilter, cursor: Option<String>) -> PromiseFuture<'_, PromisePage>`
- `list_audit_page(&self, filter: AuditStreamFilter, after_seq: Option<u64>) -> PromiseFuture<'_, AuditEventPage>`
- `delete_audit_logs(&self, filter: AuditDeleteFilter) -> PromiseFuture<'_, u64>`

### 2. `PromiseServerHandle`, `PromisePageStream`, and `AuditPageStream` (`hooks/handle.rs`)

- Type-erased `PromiseServerHandle` backed by `Arc<dyn PromiseServerHandleBackend>` exposing `get_by_id`, `get_by_name`, `get_quarantine`, `get_ancestry_latest`, `get_operational_metrics`, `list_dead_letters`, `stream_promises`, `stream_audit_logs`, and `delete_audit_logs`.
- `PromisePageStream` and `AuditPageStream` implement `futures::Stream<Item = Result<..., PromiseServerError>> + Send + Unpin` buffering only one `VecDeque` page at a time.

### 3. `PrefixRouter`, `DurableEventStreams`, `ServerHook`, `StreamEventHook`, and `PromiseServer`

- `normalize_and_validate_prefix`: trims, lowercases, rejects empty / embedded whitespace / `"task::"` prefix / bare `"*"` / separator-only / remaining `'*'` after stripping at most one trailing `'*'`; enforces segment boundaries (`"orders"` matches `"orders"` or `"orders."`; `"orders.eu"` matches `"orders.eu"` or `"orders.eu::"`).
- `PrefixRouter`: byte-indexed trie with $O(L)$ lookup; appends once per matching distinct `StreamName` and fans out `let _ = queue.force_push(...)` to subscribers.
- `PromiseServer<S>` builders: `with_default_event_stream_vfs`, `with_audit_stream_vfs`, `with_quarantine_stream_vfs`, `with_prefix_stream_vfs`, `with_quarantine_alert_bridge`, `with_hook_config`, `with_hook`, `with_stream_hook`, `handle`, and `async fn attach_hooks(&Arc<Self>) -> Result<HookRuntimeHandle, HookError>`.
- `attach_hooks`: checks `AlreadyAttached`, validates subscriptions, runs idempotent `DurableService::create(stream_name, CreateSpec::new(ContentType::json()))` for subscribed streams only, initializes `last_emitted_seq` to current tail `seq`, enables `QuarantineAlertBridge::set_active(true)` when `"quarantine"` is subscribed, attaches `ServerHook` instances, and schedules `StreamEventHookDriver` and `QuarantineAlertDrainer` tasks under `#[cfg(feature = "multi")]` without ever calling `valtron::initialize_pool`.
- `HookRuntimeHandle::stop()` closes every `EventQueue` (`let _ = queue.close();`) and clears `QuarantineAlertBridge::set_active(false)`.

## Trait Shapes and Public Signatures

This section defines the public interface shapes for `foundation_durables::promises::hooks` and `PromiseServer`.

### Context, handle, subscriptions, and signals

```rust
#[derive(Clone)]
pub struct ServerHookContext {
    pub server: PromiseServerHandle,
    pub streams: DurableEventStreams,
}

#[derive(Clone)]
pub struct PromiseServerHandle { /* Arc<dyn PromiseServerHandleBackend> */ }

impl PromiseServerHandle {
    pub fn get_by_id(&self, id: PromiseId) -> BoxFuture<'_, Result<Option<Promise>, PromiseServerError>>;
    pub fn get_by_name<'a>(&'a self, unique_name: &'a str) -> BoxFuture<'a, Result<Option<Promise>, PromiseServerError>>;
    pub fn get_quarantine<'a>(&'a self, action_name: &'a str, version: &'a str, scope_key: &'a str) -> BoxFuture<'a, Result<Option<QuarantineRecord>, PromiseServerError>>;
    pub fn get_ancestry_latest<'a>(&'a self, ancestry_group_id: &'a str, exclude_promise_id: Option<PromiseId>) -> BoxFuture<'a, Result<AncestrySnapshot, PromiseServerError>>;
    pub fn get_operational_metrics(&self, query: OperationalMetricsQuery) -> BoxFuture<'_, Result<OperationalMetrics, PromiseServerError>>;
    pub fn list_dead_letters(&self, query: DeadLetterQuery) -> BoxFuture<'_, Result<DeadLetterPage, PromiseServerError>>;
    pub fn stream_promises(&self, filter: PromiseStreamFilter) -> PromisePageStream;
    pub fn stream_audit_logs(&self, filter: AuditStreamFilter) -> AuditPageStream;
    pub fn delete_audit_logs(&self, filter: AuditDeleteFilter) -> BoxFuture<'_, Result<u64, PromiseServerError>>;
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum HookSubscription {
    AuditStream,
    QuarantineStream,
    PrefixStream { stream_name: StreamName, prefix: String },
    BackgroundOnly,
}

#[derive(Clone, Debug)]
pub struct HookSignal {
    queue: EventQueue<HookNotification>,
}

impl HookSignal {
    pub fn bounded(capacity: usize) -> Self;
    pub const fn from_queue(queue: EventQueue<HookNotification>) -> Self;
    pub fn try_recv(&self) -> Option<HookNotification>;
    pub fn drain(&self) -> usize;
    pub fn readiness(&self) -> QueueReadiness<HookNotification>;
    pub fn is_closed(&self) -> bool;
    pub fn notify(&self, stream_name: StreamName);
    pub fn close(&self);
}
```

### Quarantine bridge and hook traits

```rust
pub struct QuarantineAlertBridge {
    queue: EventQueue<QuarantineAlert>,
    active: AtomicBool,
}

impl QuarantineAlertBridge {
    pub fn new(config: &HookConfig) -> Self;
    pub fn is_active(&self) -> bool;
    pub fn set_active(&self, active: bool);
    pub fn try_pop(&self) -> Option<QuarantineAlert>;
    pub fn readiness(&self) -> QueueReadiness<QuarantineAlert>;
    pub fn is_closed(&self) -> bool;
    pub fn close(&self);
}

impl QuarantineAlertSink for QuarantineAlertBridge {
    fn on_alert(&self, alert: QuarantineAlert);
}

pub trait ServerHook: Send + Sync + 'static {
    fn name(&self) -> &str;
    fn subscriptions(&self) -> Vec<HookSubscription>;
    fn on_attach(
        self: Arc<Self>,
        ctx: ServerHookContext,
        signal: HookSignal,
    ) -> Result<(), HookError>;
}

pub trait StreamEventHook: Send + Sync + 'static {
    fn name(&self) -> &str;
    fn subscription(&self) -> HookSubscription;
    fn read_limit(&self) -> ReadLimit;
    fn load_offset(
        &self,
    ) -> Pin<Box<dyn Future<Output = Result<Option<StreamOffset>, HookError>> + Send + '_>>;
    fn on_batch<'a>(
        &'a self,
        ctx: &'a ServerHookContext,
        batch: &'a [ServerEvent],
        next_offset: &'a StreamOffset,
    ) -> Pin<Box<dyn Future<Output = Result<(), HookError>> + Send + 'a>>;
}
```

### `PromiseServer` builder wiring

```rust
impl<S: PromiseStore> PromiseServer<S> {
    pub fn with_default_event_stream_vfs(self, vfs: Arc<dyn DurableStreamVfs>) -> Self;
    pub fn with_audit_stream_vfs(self, vfs: Arc<dyn DurableStreamVfs>) -> Self;
    pub fn with_quarantine_stream_vfs(self, vfs: Arc<dyn DurableStreamVfs>) -> Self;
    pub fn with_prefix_stream_vfs(self, stream_name: StreamName, vfs: Arc<dyn DurableStreamVfs>) -> Self;
    pub fn with_quarantine_alert_bridge(self, bridge: Arc<QuarantineAlertBridge>) -> Self;
    pub fn with_hook(self, hook: Arc<dyn ServerHook>) -> Self;
    pub fn with_stream_hook(self, hook: Arc<dyn StreamEventHook>) -> Self;
    pub fn handle(self: &Arc<Self>) -> PromiseServerHandle;
    pub async fn attach_hooks(self: &Arc<Self>) -> Result<HookRuntimeHandle, HookError>;
}
```

## Code layout

- `backends/foundation_core/src/durable/promises/shared/{types.rs, store.rs, memory.rs, mod.rs}`
- `backends/foundation_db/src/stores/durable_promises/{shared/helpers.rs, sqlite/..., postgres/...}`
- `backends/foundation_durables/src/promises/hooks/{mod.rs, types.rs, bridge.rs, handle.rs, streams.rs, router.rs, driver.rs}`
- `backends/foundation_durables/src/promises/{mod.rs, core/server.rs}`
- Tests under `tests/` in `foundation_core`, `foundation_db`, and `foundation_durables`

## Implementation steps

| Task | Crate | Files | Acceptance criteria |
| --- | --- | --- | --- |
| T1 | `foundation_core` | `durable/promises/shared/{types.rs, store.rs, memory.rs, mod.rs}` | Add `AuditEntryId`, `PromiseStreamFilter`, `PromisePage`, `AuditStreamFilter`, `AuditDeleteFilter`, `PromiseConfig::audit_delete_batch_size`, and `PromiseStore::{list_promises_page, list_audit_page, delete_audit_logs}` with `MemoryPromiseStore` and `tests/` coverage. |
| T2 | `foundation_db` | `stores/durable_promises/{shared/helpers.rs, sqlite/..., postgres/...}` | Add `durable_promise_audit_seq` and indexes to both `0001_setup_tables.sql` files, implement `list_promises_page`, `list_audit_page`, and `delete_audit_logs` (portable subquery and chunked `ByIds`) separately in `sqlite/store.rs` and `postgres/store.rs` with zero SQL in `shared/helpers.rs`, and add `tests/` parity tests. |
| T3 | `foundation_durables` | `promises/hooks/{mod.rs, types.rs, bridge.rs, handle.rs, streams.rs, router.rs, driver.rs}` | Implement `QuarantineAlertBridge`, `PromiseServerHandle`, lazy `PromisePageStream` and `AuditPageStream`, `HookSubscription` validation, `PrefixRouter`, `DurableEventStreams`, `HookSignal` over Valtron `EventQueue` with `let _ = ...` hygiene, `ServerHook`, `StreamEventHook`, `QuarantineAlertDrainer`, and `StreamEventHookDriver`. |
| T4 | `foundation_durables` | `promises/core/server.rs`, `promises/mod.rs` | Wire per-stream VFS builders, `with_quarantine_alert_bridge`, `with_hook`, `with_stream_hook`, `handle`, `attach_hooks`, serialized audit-tail pump covering all mutations and `tick_schedules`, async `QuarantineAlertBridge` drain (including `Err(Quarantined)`), and zero-overhead skip. |
| T5 | `foundation_core`, `foundation_db`, `foundation_durables` | `tests/` | Add integration and acceptance tests across memory, SQLite, PostgreSQL, monotonic `durable_promise_audit_seq`, hook streaming, `QuarantineAlertBridge`, offset resume, prefix trie, `tick_schedules`, zero-overhead, and background audit pruning; verify `cargo test`, `clippy -D warnings`, and `wasm32-unknown-unknown`. |

## Executable specification

```text
acceptance-source: backends/foundation_durables/tests/promise_server/main.rs
acceptance-package: foundation_durables
acceptance-target: promise_server
```

## Tests and evidence

- `cargo test -p foundation_core --test promises`
- `cargo test -p foundation_db --test sql_promise_store_tests`
- `cargo test -p foundation_durables --test promise_server`
- `cargo clippy --all-targets -- -D warnings`
- `cargo check -p foundation_durables --target wasm32-unknown-unknown --no-default-features --features worker`

## Risks and rollback

- Risk: Concurrent mutations could duplicate audit-tail events. Mitigation: serialize pumping behind `futures::lock::Mutex<u64>`.
- Rollback: hooks are opt-in and additive; omitting `attach_hooks` preserves exact prior server behavior.

## Owner approval

- Status: Approved (migrated from Story 14 approved specification).
