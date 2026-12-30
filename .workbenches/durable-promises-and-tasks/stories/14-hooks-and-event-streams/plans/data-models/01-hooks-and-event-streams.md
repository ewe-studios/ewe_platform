# Data models for Server hooks, durable event streams, and paginated store streaming

Feature: [01-hooks-and-event-streams.md](../../features/01-hooks-and-event-streams.md).

## Model inventory

| Model | Purpose | Owner and source of truth | Related law or scenario |
| --- | --- | --- | --- |
| `AuditEntryId` | Type alias `UuidV8` for deterministic `PromiseAuditEvent` identifier | `foundation_core::durable::promises::shared` | Audit deletion by IDs |
| `PromiseStreamFilter` / `PromisePage` | Filter and `(created_at ASC, id ASC)` paginated response (`"{created_at}_{promise_id}"` cursor) | `foundation_core::durable::promises::shared` | Lazy promise streaming |
| `AuditStreamFilter` / `AuditDeleteFilter` | Filtered audit streaming (`seq ASC`) and pruning (`All`, `ByIds`, `Matching`) | `foundation_core::durable::promises::shared` | Audit streaming and pruning |
| `PromiseConfig::audit_delete_batch_size` | SQL chunk size for `AuditDeleteFilter::ByIds` (default `500`) | `foundation_core::durable::promises::shared` | Configurable bounds |
| `HookError` | Typed hook errors (`InvalidSubscription`, `Stream`, `Server`, `Handler`, `Runtime`, `AlreadyAttached`) | `foundation_durables::promises::hooks` | Subscription and attach validation |
| `HookConfig` | Queue capacity, max prefix streams, batch chunk/byte defaults, error backoff | `foundation_durables::promises::hooks` | Configurable bounds |
| `HookSubscription` | `AuditStream`, `QuarantineStream`, `PrefixStream { stream_name, prefix }`, `BackgroundOnly` | `foundation_durables::promises::hooks` | Explicit subscription rules |
| `PromiseLifecycleEvent` / `ServerEvent` | JSON-serialized event enum (`Audit`, `Quarantine`, `PromiseLifecycle`) | `foundation_durables::promises::hooks` | Event stream payloads |
| `HookNotification` / `HookSignal` | Valtron `EventQueue`-backed wakeable notification signal | `foundation_durables::promises::hooks` | Event-driven wakeups |
| `QuarantineAlertBridge` | Standalone `QuarantineAlertSink` backed by bounded `EventQueue<QuarantineAlert>` | `foundation_durables::promises::hooks` | Quarantine alert capture |

## Model definitions (`foundation_core`)

- `PromiseConfig::audit_delete_batch_size: usize`: defaults to `500` (well below SQLite's bind parameter limit); builder `with_audit_delete_batch_size` clamped/validated to `>= 1`.
- `PromiseStreamFilter`: `time_filter: MetricsTimeFilter`, `status: Option<PromiseStatus>`, `action_name: Option<String>`, `root_scope: Option<String>` (case-insensitive), `ancestry_group_id: Option<String>` (lowercase normalized), `page_size: Option<usize>` (clamped to `1..=config.max_list_limit`).
- `PromisePage`: `{ items: Vec<Promise>, next_cursor: Option<String> }` (`"{created_at}_{promise_id}"`).
- `AuditStreamFilter`: `promise_id: Option<PromiseId>`, `root_scope: Option<String>`, `ancestry_group_id: Option<String>`, `event_type: Option<AuditEventType>`, `time_filter: MetricsTimeFilter`, `page_size: Option<usize>` (clamped to `1..=config.max_audit_page_size`).
- `AuditDeleteFilter` (`#[serde(tag = "kind", rename_all = "snake_case")]`): `All`, `ByIds(Vec<AuditEntryId>)`, `Matching(AuditStreamFilter)` (`page_size` ignored).

## Model definitions (`foundation_durables::promises::hooks`)

- `HookConfig` defaults:
  - `notification_queue_capacity: usize = 256`
  - `max_prefix_streams: usize = 256`
  - `default_batch_chunks: usize = 64`
  - `default_batch_bytes: usize = 1_048_576` (1 MiB, matching nginx `client_max_body_size`)
  - `error_backoff: Duration = Duration::from_millis(500)`
- `HookSubscription`:
  - `AuditStream` (stream `"audit"`)
  - `QuarantineStream` (stream `"quarantine"`)
  - `PrefixStream { stream_name: StreamName, prefix: String }` (rejects `"audit"`/`"quarantine"` stream names, `"task::*"`, bare `"*"`, empty/whitespace, separator-only, conflicting prefixes on one stream name, or `> max_prefix_streams`)
  - `BackgroundOnly` (valid for `ServerHook`, rejected for `StreamEventHook`)
- `PromiseLifecycleEvent`: `{ seq, event_type, promise_id, unique_name, root_scope, action_name, version, status, ancestry_group_id, occurred_at }`.
- `ServerEvent` (`#[serde(tag = "kind", rename_all = "snake_case")]`): `Audit(PromiseAuditEvent)` | `Quarantine(QuarantineAlert)` | `PromiseLifecycle(PromiseLifecycleEvent)`.
- `HookNotification`: `{ pub stream_name: StreamName }`.

## Relationships and model diagram

```mermaid
erDiagram
    PromiseServer ||--o{ ServerHook : "attaches 0..N"
    PromiseServer ||--o{ StreamEventHook : "attaches 0..N"
    PromiseServer ||--o| QuarantineAlertBridge : "drains alerts"
    PrefixRouter ||--o{ DurableStream : "routes audit, quarantine, prefix streams"
```

## State transitions

`StreamEventHookDriver` states:
1. `Init`: awaits `hook.load_offset()` (`Some(offset)` -> `ReadFrom::Offset`, `None` -> `ReadFrom::Start`).
2. `Reading`: drains `HookSignal`, reads bounded page, calls `hook.on_batch(&ctx, &events, &next_offset)`:
   - `Ok(())` -> advance `from = ReadFrom::Offset(next_offset)` and continue draining.
   - `Err(_)` -> keep `from` unchanged, return `TaskStatus::Delayed(config.error_backoff)`.
   - Empty + `signal.is_closed()` -> return `None`.
   - Empty + open -> return `TaskStatus::Depends(share_readiness(signal.readiness()))`.

## Compatibility requirements

- Existing `PromiseServer` callers that attach zero hooks observe zero behavioral or performance change.
- `PromiseStore` additions are additive and implemented across `MemoryPromiseStore`, `SqlitePromiseStore`, and `PostgresPromiseStore`.

## Owner approval

- Status: Approved (migrated from Story 14 approved specification).
