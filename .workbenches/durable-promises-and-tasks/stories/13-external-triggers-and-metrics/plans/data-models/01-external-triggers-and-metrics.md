# Data models for External-trigger promises and operational failure metrics

Feature: [01-external-triggers-and-metrics.md](../../features/01-external-triggers-and-metrics.md).

## Model inventory

| Model | Purpose | Owner and source of truth | Related law or scenario |
| --- | --- | --- | --- |
| `Promise` / `PromiseHandle` (extended) | Adds `awaiting_trigger`, `trigger_payload`, `triggered_at` | `foundation_core` | Trigger gate and fallback start |
| `TriggerTarget` / `TriggerPromiseRequest` / `TriggerOutcome` | Signed external trigger selector, request, and idempotent outcome | `foundation_core` | Trigger idempotency and signing |
| `TriggerStreamMessage` / `TriggerInboxConfig` / `TriggerInboxBatchReport` | Durable stream inbox payload, limits, and batch summary | `foundation_durables` | Trigger inbox reader |
| `MetricsTimeFilter` | `All`, `Date(CalendarDate)`, or half-open `DateRange { start_ms, end_ms }` | `foundation_core` + `foundation_compact` | UTC window filtering |
| `OperationalMetricsQuery` / `ActionFailureCount` / `OperationalMetrics` | Operational status, quarantine, and per-action failure counts | `foundation_core` | Operational metrics scenario |
| `DeadLetterQuery` / `DeadLetterPage` | Keyset-paginated dead-letter filter and page | `foundation_core` | Dead-letter pagination scenario |
| `PromiseConfig` / `PromiseStoreError` / `AuditEventType` (extended) | Adds `max_list_limit`, `AwaitingTrigger`, `NotAwaitingTrigger`, `InvalidQuery`, `PromiseTriggered` | `foundation_core` | Configurable limits and typed errors |

## Model definition for Trigger Gate and Trigger Request

- `Promise` additions (all `#[serde(default)]`): `awaiting_trigger: bool`, `trigger_payload: Option<PromisePayload>`, `triggered_at: Option<u64>`.
- `PromiseHandle`, `CreatePromiseRequest`, `CreateTaskRequest`: add `#[serde(default)] pub awaiting_trigger: bool`.
  - Append `out.push(u8::from(self.awaiting_trigger))` at the end of `CanonicalSigningPayload::signing_bytes` for `CreatePromiseRequest` and `CreateTaskRequest`.
  - Mismatched `awaiting_trigger` on replay returns `PromiseStoreError::ParameterConflict`.
- `AuditEventType::PromiseTriggered` (`"promise_triggered"`).
- `PromiseConfig::max_list_limit: usize` (default `100`; builder `with_max_list_limit`).
- `TriggerTarget`: `ById(PromiseId)` | `ByName(String)` (case-insensitive match).
- `TriggerPromiseRequest`: `target: TriggerTarget`, `trigger_payload: Option<PromisePayload>`, `idempotency_key: Option<String>`.
  - Canonical signing payload: tag `"trigger_promise:v1"`, target (`0` + 16 UUID bytes for `ById`; `1` + `push_str` for `ByName`), `push_opt_payload`, `push_opt_str`.
- `TriggerOutcome`: `Triggered(Promise)` | `AlreadyTriggered(Promise)` with `is_triggered`, `is_already_triggered`, `promise`, `into_promise`.
- `PromiseStoreError` additions:
  - `AwaitingTrigger { start_at: Option<u64> }`
  - `NotAwaitingTrigger`
  - `InvalidQuery { reason: String }`

## Model definition for Trigger Inbox

- `TriggerStreamMessage`: `{ pub request: SignedRequest<TriggerPromiseRequest> }`.
- `TriggerInboxConfig`:
  - `max_batch_chunks: usize` (default `64`)
  - `max_batch_bytes: usize` (default `1_048_576`, 1 MiB)
  - `fallback_poll_interval: Duration` (default `1_000` ms)
- `TriggerInboxBatchReport`: `{ triggered: usize, already_triggered: usize, rejected: usize, next_offset: StreamOffset }`.

## Model definition for Operational Metrics and Dead-Letter Queue

- `CalendarDate::utc_day_bounds_ms(&self) -> Result<(u64, u64), CronError>` (in `foundation_compact::cron::calendar`): validates date, rejects pre-1970 dates (`< 1970-01-01`), returns `(start_ms, start_ms + 86_400_000)`.
- `MetricsTimeFilter`: `#[default] All`, `Date(CalendarDate)`, `DateRange { start_ms: u64, end_ms: u64 }` (rejects `start_ms >= end_ms` with `InvalidQuery`).
- `OperationalMetricsQuery`: `time_filter`, `action_name: Option<String>`, `root_scope: Option<String>` (case-insensitive), `ancestry_group_id: Option<String>` (lowercase normalized).
- `ActionFailureCount`: `{ action_name, failed, timeout, cancelled }`.
- `OperationalMetrics`: `{ pending, awaiting_trigger, locked, resolved, rejected_failed, rejected_timeout, rejected_cancelled, active_quarantines, total_dead_letters, by_action }` (non-terminal counts filter `created_at`; terminal counts filter `settled_at`; `by_action` sorted by `action_name ASC` with non-zero failures only).
- `DeadLetterQuery`: `time_filter`, `action_name`, `root_scope`, `ancestry_group_id`, `include_failed` (default `true`), `include_timeout` (default `true`), `include_cancelled` (default `false`), `limit: usize`, `cursor: Option<String>` (`"{settled_at}_{promise_id}"`, URL-safe underscore separator).
- `DeadLetterPage`: `{ items: Vec<Promise>, next_cursor: Option<String> }`, ordered by `(settled_at DESC, id DESC)`.

## Relationships and model diagram

```mermaid
erDiagram
    TriggerStream ||--o{ TriggerStreamMessage : "carries signed TriggerPromiseRequest"
    TriggerStreamMessage }o--|| Promise : "targets ById or ByName"
    OperationalMetrics ||--o{ ActionFailureCount : "breaks down by action_name"
```

## State transitions

Claim gate predicate at `now`:
`(!awaiting_trigger && (start_at.is_none() || start_at <= Some(now))) || (awaiting_trigger && start_at.is_some() && start_at <= Some(now))`.
- `trigger_promise` transition order: verify signature -> check `trigger_payload` `<= max_data_bytes` -> resolve target (`NotFound`) -> terminal (`AlreadySettled`) -> `now >= deadline` (expire + `DeadlineExpired`) -> `Locked`/`Blocked` (`NotAwaitingTrigger`) -> `awaiting_trigger` (flip to `false`, store payload + `triggered_at`, append `PromiseTriggered`, return `Triggered`) -> already triggered (`AlreadyTriggered` if payload matches else `ParameterConflict`) -> never gated (`NotAwaitingTrigger`).

## Compatibility requirements

- All new `Promise`, `PromiseHandle`, and request fields use `#[serde(default)]` (`false` / `None`) so existing callers remain unaffected.

## Owner approval

- Status: Approved (migrated from Story 13 approved specification).
