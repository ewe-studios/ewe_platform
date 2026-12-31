# Server hooks, durable event streams, and paginated store streaming

## Glossary

| Term | Definition |
| --- | --- |
| Application Programming Interface (API) | A set of Rust traits, structs, and methods that callers use to interact with a subsystem. |
| Continuous Integration (CI) | The automated build, lint, and test pipeline configured in `ci/packages.toml`. |
| Coordinated Universal Time (UTC) | The global time standard used for all Unix millisecond timestamps and calendar day boundaries. |
| Dead-Letter Queue (DLQ) | A queryable view of terminal failed, timed-out, or cancelled promises for operator inspection. |
| Event queue | Valtron's `EventQueue<T>`, a concurrent queue that wakes parked tasks automatically on push, pop, or close. |
| Hook | An application extension attached to `PromiseServer` to consume durable event streams or run background work. |
| JavaScript Object Notation (JSON) | A text data format used to encode `ServerEvent` chunks stored in durable streams. |
| Prefix trie | An in-memory tree index that matches a normalized promise name against registered prefix streams in linear time. |
| Structured Query Language (SQL) | The relational database language used separately by `SqlitePromiseStore` and `PostgresPromiseStore`. |
| Universally Unique Identifier version 8 (UUIDv8) | A deterministic 128-bit identifier derived from BLAKE3 hashes for audit events (`AuditEntryId`). |
| Virtual File System (VFS) | The pluggable durable stream storage trait (`DurableStreamVfs`) implemented by `MemoryVfs`, `FileVfs`, `SqlVfs`, and `R2Vfs`. |
| WebAssembly (Wasm) | A portable compilation target (`wasm32-unknown-unknown`) verified in CI and run by browsers and Cloudflare Workers. |

## Product goals

- `../../GOAL.md`

## Context

Stories 1 through 13 built durable promises, tasks, audit logs, quarantines, schedules, external triggers, and operational metrics.
Today, operators and services cannot stream promises or audit logs page by page without manual cursor loops.
Operators also cannot prune archived audit log rows from storage.
In addition, `PromiseServer` has no built-in hook system to react to audit events, quarantine alerts, or scoped promise lifecycle events through durable streams.

Story 14 adds two connected capabilities across `foundation_core`, `foundation_db`, and `foundation_durables`.
First, it adds paginated promise listing, filtered audit listing, and audit log deletion to `PromiseStore` across memory, SQLite, and PostgreSQL.
Second, it adds a `PromiseServer` hook system backed by per-stream `DurableStreamVfs` storage, a fast in-memory prefix trie, and Valtron's `EventQueue` readiness wakeups.

```mermaid
flowchart LR
    Mutations["PromiseServer mutations and tick_schedules"] -->|"Zero-cost check when no hooks"| TailPump["Serialized audit-tail pump"]
    TailPump -->|"Audit events"| AuditStream["audit DurableStream"]
    TailPump -->|"Resolve promise_id -> unique_name"| Router["PrefixRouter"]
    Router -->|"Matching prefix events"| PrefixStream["prefix DurableStream"]
    StoreAlerts["PromiseStore QuarantineAlert"] -->|"QuarantineAlertBridge (EventQueue)"| DrainAlerts["Async alert drainer"]
    DrainAlerts -->|"Quarantine alerts"| QuarStream["quarantine DurableStream"]
    AuditStream -->|"let _ = force_push"| Signal["HookSignal (Valtron QueueReadiness)"]
    QuarStream -->|"let _ = force_push"| Signal
    PrefixStream -->|"let _ = force_push"| Signal
    Signal -->|"TaskStatus::Depends wakeup"| Driver["StreamEventHookDriver / ServerHook"]
    Driver -->|"Read, stream, prune"| Handle["PromiseServerHandle"]
    Handle -->|"Paginated futures::Stream & delete"| Store["PromiseStore (Memory / SQLite / Postgres)"]
```
*Caption: `PromiseServer` pumps persisted audit events, routes prefix events, drains `QuarantineAlertBridge`, and wakes subscribed hooks through Valtron `EventQueue` readiness.*

## Rust runtime

Valtron (`#[valtron_test]`) drives native tests and runs `StreamEventHookDriver` through `TaskIterator` with zero busy-spinning.
Library code never calls `valtron::initialize_pool`.
The `wasm32-unknown-unknown` target verifies pure-Rust WebAssembly (Wasm) compilation with zero global clock reads.

## Owner's outcome

As a platform operator and application developer, I want to stream promises and audit logs page by page, prune archived audit rows, and attach low-level or stream-driven hooks to `PromiseServer` with per-stream durable storage and zero overhead when no hooks attach.

## Start

`foundation_core` provides `PromiseStore`, `MemoryPromiseStore`, `PromiseAuditEvent`, `QuarantineAlert`, `QuarantineAlertSink`, `MetricsTimeFilter`, `DurableStreamVfs`, `DurableService`, `MemoryVfs`, and Valtron's `EventQueue<T>`, `QueueReadiness<T>`, and `share_readiness`.
`foundation_db` provides separate `SqlitePromiseStore` and `PostgresPromiseStore` backends with in-place `0001_setup_tables.sql` schemas and zero Structured Query Language (SQL) in `shared/helpers.rs`.
`foundation_durables` provides `PromiseServer`, `PromiseServerConfig`, `PromiseServerError`, and `TriggerStreamReader`.

## Behaviours

- B1: `PromiseStore` adds `list_promises_page`, `list_audit_page`, and `delete_audit_logs` across `MemoryPromiseStore`, `SqlitePromiseStore`, and `PostgresPromiseStore`.
  `PromiseStreamFilter` filters by Coordinated Universal Time (UTC) date or range, status, `action_name`, `root_scope`, `ancestry_group_id`, and `page_size`.
  `AuditStreamFilter` filters by `promise_id`, `root_scope`, `ancestry_group_id`, `event_type`, UTC date or range, and `page_size`.
  `AuditDeleteFilter` supports `All`, `ByIds(Vec<AuditEntryId>)`, and `Matching(AuditStreamFilter)`, and returns the deleted row count as `u64`.
- B2: `SqlitePromiseStore` and `PostgresPromiseStore` keep all SQL inside their own `store.rs` files with zero SQL in `shared/helpers.rs`.
  Both `0001_setup_tables.sql` files add a single-row `durable_promise_audit_seq` table so `delete_audit_logs` never resets `seq`.
  Both `0001_setup_tables.sql` files also add indexes for `(created_at, id)` on `durable_promises` and `(occurred_at, seq)` plus `(event_type, seq)` on `durable_promise_audit_events`.
  `AuditDeleteFilter::Matching` uses portable subquery deletion for `ancestry_group_id`, and `AuditDeleteFilter::ByIds` chunks by `PromiseConfig::audit_delete_batch_size` inside one transaction.
- B3: `PromiseServerHandle` exposes type-erased access to `get_by_id`, `get_by_name`, `get_quarantine`, `get_ancestry_latest`, `get_operational_metrics`, `list_dead_letters`, `stream_promises`, `stream_audit_logs`, and `delete_audit_logs`.
  `stream_promises` and `stream_audit_logs` implement `futures::Stream`, fetch one bounded page at a time, and never buffer whole tables.
- B4: `foundation_durables::promises::hooks` provides `ServerHookContext`, `HookSubscription`, `HookSignal`, `ServerEvent`, `ServerHook`, `StreamEventHook`, and `QuarantineAlertBridge`.
  `HookSubscription` accepts only explicit targets: `AuditStream`, `QuarantineStream`, `PrefixStream { stream_name, prefix }`, and `BackgroundOnly`.
  `PrefixStream` validation aligns with `PromiseName` grammar: it rejects empty strings, embedded whitespace, bare `*`, and the reserved `task::*` prefix.
  Multiple hooks may share one `(stream_name, prefix)` pair, while conflicting prefixes on the same `stream_name` or exceeding `HookConfig::max_prefix_streams` return `HookError::InvalidSubscription`.
- B5: `ServerHook::on_attach(self: Arc<Self>, ctx: ServerHookContext, signal: HookSignal) -> Result<(), HookError>` lets low-level hooks spawn their own Valtron tasks directly.
  `StreamEventHook` exposes `load_offset` and one `on_batch(ctx, batch, next_offset)` method with no separate `save_offset` method.
  The framework drives each `StreamEventHook` with a Valtron `TaskIterator` (`StreamEventHookDriver`) that parks on `TaskStatus::Depends(share_readiness(signal.readiness()))` backed by Valtron's `EventQueue`.
- B6: `PromiseServer` adds per-stream `DurableStreamVfs` builders (defaulting to `MemoryVfs`): `with_default_event_stream_vfs`, `with_audit_stream_vfs`, `with_quarantine_stream_vfs`, `with_prefix_stream_vfs`, `with_quarantine_alert_bridge`, `with_hook`, and `with_stream_hook`.
  `PromiseServer::attach_hooks(self: &Arc<Self>)` is an `async fn` that awaits idempotent `DurableService::create` (`application/json`) for every subscribed stream before starting hook drivers, and rejects a second call with `HookError::AlreadyAttached`.
  When no hooks attach, `PromiseServer` performs zero event serialization, zero trie lookup, and zero stream writes.
- B7: `attach_hooks` initializes `last_emitted_seq` to the store's current maximum audit `seq` so live hooks stream new events forward while `stream_audit_logs` reads history.
  A single async mutex serializes the audit-tail pump across all mutations and `tick_schedules`, emitting `Audit` events and resolving `promise_id` to `unique_name` to route `PromiseLifecycle` events uniformly through `PrefixRouter`.
  `QuarantineAlertBridge` implements `QuarantineAlertSink` over a bounded `EventQueue<QuarantineAlert>` and drains asynchronously into the `quarantine` stream after every mutation (including `Err(Quarantined)` paths) or via a Valtron drainer parked on `EventQueue::readiness()`.
- B8: Integration and acceptance tests live under `tests/` across `foundation_core`, `foundation_db`, and `foundation_durables` with zero inline `#[cfg(test)]` modules.

## Checks

| Order | Check | Trigger | Purpose |
| --- | --- | --- | --- |
| 01 | 01-hooks-and-event-streams | after-feature | Unit, store, and hook acceptance tests pass across `foundation_core`, `foundation_db`, and `foundation_durables`. |
| 02 | 02-story-verification | after-story | Full verification passes on macOS, Kiri Linux, and WebAssembly (Wasm) Continuous Integration (CI) targets. |

## Authority and boundaries

This story owns:
- `PromiseStreamFilter`, `PromisePage`, `AuditStreamFilter`, `AuditEntryId`, `AuditDeleteFilter`, `PromiseConfig::audit_delete_batch_size`, and `PromiseStore` methods in `backends/foundation_core/src/durable/promises/shared/`
- In-place `0001_setup_tables.sql` schemas (`durable_promise_audit_seq` and indexes), pure helpers in `shared/helpers.rs`, and separate SQLite and PostgreSQL queries in `backends/foundation_db/src/stores/durable_promises/`
- `PromiseServerHandle`, `PromisePageStream`, `AuditPageStream`, `QuarantineAlertBridge`, `ServerHookContext`, `DurableEventStreams`, `HookSubscription`, `HookSignal`, `ServerEvent`, `ServerHook`, `StreamEventHook`, `PrefixRouter`, `StreamEventHookDriver`, and `PromiseServer` builder integration in `backends/foundation_durables/src/promises/`
- Integration and acceptance tests in `tests/` across `foundation_core`, `foundation_db`, and `foundation_durables`

External network push sinks (such as Hypertext Transfer Protocol (HTTP) webhook delivery or object-store archive uploaders) remain outside this story; users implement them as `ServerHook` or `StreamEventHook` plugins.
