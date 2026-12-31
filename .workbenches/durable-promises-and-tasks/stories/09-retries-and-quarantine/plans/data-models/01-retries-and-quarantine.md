# Data models for Automatic task retries and scope quarantine

Feature: [01-retries-and-quarantine.md](../../features/01-retries-and-quarantine.md).

## Model inventory

| Model | Purpose | Owner and source of truth | Related law or scenario |
| --- | --- | --- | --- |
| `ErrorTrace<C>` (extended with `retryable: bool`) | First-class retryable error flag preserved across `change_context` | `foundation_errstacks` | Error trace context-change invariant |
| `RetryableError<E>` / `TaskFailure` | Wire-ready error classification (`Retryable` vs `Permanent`) | `foundation_core` | Permanent default law |
| `BackoffStrategy` / `RetryPolicy` | Deterministic fixed or exponential backoff and jitter bounds | `foundation_core` | Deterministic backoff law |
| `Task` (extended) | Adds `attempt`, `max_attempts`, `retry_policy`, `last_error` | `PromiseStore` | Attempt counter invariant |
| `QuarantinePolicy` | Adaptive circuit breaker thresholds and probe parameters | `foundation_core` | Scope isolation and probing |
| `QuarantineStatus` / `QuarantineRecord` | Durable state keyed by `(action_name, version, scope_key)` | `PromiseStore` | Depth-status and single-probe invariants |
| `QuarantineAlertKind` / `QuarantineAlert` | Structured alert delivered to `QuarantineAlertSink` | `foundation_core` | Quarantine lifecycle alerts |
| `QuarantineListQuery` / `QuarantinePage` / `ClearQuarantineRequest` | Inspection and signed clear operations | `foundation_core` | Operator inspection and clear scenario |
| `PromiseConfig` (extended) | Adds `max_retry_attempts`, `default_quarantine_policy`, `max_quarantine_page_size` | Host / caller configuration | Configurable bounds |
| `PromiseStoreError` / `AuditEventType` (extended) | Adds retry/quarantine error and audit variants | `foundation_core` | All failure and audit scenarios |

## Model definition for `RetryableError<E>`, `TaskFailure`, and `SettleTaskRequest`

- `RetryableError<E>`: `Retryable(E)` | `Permanent(E)`.
- `TaskFailure`: `Retryable(PromisePayload)` | `Permanent(PromisePayload)`.
- Methods on `TaskFailure`: `is_retryable(&self) -> bool`, `payload(&self) -> &PromisePayload`, `into_payload(self) -> PromisePayload`, `from_error_trace<C>(err: &ErrorTrace<C>) -> Self`.
- `SettleTaskRequest`: adds `pub retryable: bool` (default `false`), appended as `[u8::from(self.retryable)]` to `canonical_signing_bytes()`. Keep `retryable == false` for `TaskStatus::Fulfilled`.

## Model definition for `BackoffStrategy` and `RetryPolicy`

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| `max_attempts` | Maximum total execution attempts (`1` = no retries) | `u32` | Yes | `1` in `Default` | `1 <= max_attempts <= config.max_retry_attempts`; else `InvalidRetryPolicy` |
| `backoff` | Delay calculation strategy | `Fixed { delay_ms: u64 }` or `Exponential { initial_delay_ms: u64, multiplier_bps: u32, max_delay_ms: u64 }` | Yes | `Exponential { 1_000, 20_000, 60_000 }` | `Exponential.multiplier_bps >= 10_000`; else `InvalidRetryPolicy` |
| `jitter_bps` | Deterministic jitter range in basis points | `u32` (`0..=10_000`) | No | `0` | `jitter_bps <= 10_000`; else `InvalidRetryPolicy` |

Deterministic integer delay formula (`RetryPolicy::compute_delay_ms(&self, completed_attempt: u32, rng: &mut dyn rand::RngCore) -> u64`):
- Uses pure `u128` saturating arithmetic with zero floating-point operations.
- `Fixed`: `base = delay_ms`.
- `Exponential`: start with `min(initial_delay_ms, max_delay_ms)`; for each step `1..completed_attempt`, compute `min(delay * multiplier_bps / 10_000, max_delay_ms)`.
- Jitter (`jitter_bps > 0`): read `entropy_u64 = rng.next_u64()` from `ctx.rng()`, compute `max_jitter = base * jitter_bps / 10_000`, `jitter = entropy_u64 % (max_jitter + 1)`, return `min(base + jitter, u64::MAX)` (clamped to `max_delay_ms` for `Exponential` when `max_delay_ms > 0`).

## Model definition for `Task` retry extensions

| Field | Meaning | Type | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| `attempt` | Current attempt number | `u32` | Derived | `1` | Increments by `1` only on `AuditEventType::RetryScheduled`; unchanged on `expire_lease` |
| `max_attempts` | Maximum allowed attempts | `u32` | Derived | `1` | Copied from `retry_policy.max_attempts` |
| `retry_policy` | Configured retry policy | `Option<RetryPolicy>` | No | `None` | Included in `CreateTaskRequest` signing and idempotency (`ParameterConflict` on mismatch) |
| `last_error` | Failure payload from most recent retryable failure | `Option<PromisePayload>` | Derived | `None` | Updated on each `RetryScheduled` transition |

## Model definition for `QuarantinePolicy` and `QuarantineRecord`

`QuarantinePolicy` fields:
- `failure_threshold: u32` (`>= 1`)
- `probe_every_n: u32` (`>= 1`)
- `recovery_successes: u32` (`>= 1`)
- `window_ms: Option<u64>` (`None` or `Some(ms >= 1)`)

Invalid policy returns `Err(PromiseStoreError::InvalidQuarantinePolicy { reason })`.

`QuarantineRecord` identity: composite key `(action_name, version, scope_key)` where `scope_key == promise.root_scope`.

| Field | Meaning | Type | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| `action_name` | Protected action name | `String` | Yes | None | Part of composite key |
| `version` | Protected action version | `String` | Yes | None | Part of composite key |
| `scope_key` | Isolated `promise.root_scope` | `String` | Yes | None | Part of composite key |
| `status` | Lifecycle status | `QuarantineStatus` (`Active`, `Quarantined`) | Derived | `Active` | `Active` iff `quarantine_level == 0` |
| `policy` | Active policy for this key | `QuarantinePolicy` | Yes | None | Validated on create |
| `consecutive_failures` | Consecutive terminal failures in `window_ms` | `u32` | Derived | `0` | Reset on `Resolved` in `Active` or expired `window_ms` |
| `quarantine_level` | Current quarantine depth | `u32` (`0..=recovery_successes`) | Derived | `0` | `0` when `Active`; `1..=recovery_successes` when `Quarantined` |
| `requests_since_probe` | Requests skipped since last allowed probe | `u32` | Derived | `0` | Reset to `0` when probe admitted or relapsed |
| `requests_rejected` | Total requests rejected in current episode | `u64` | Derived | `0` | Incremented on `Err(Quarantined)` |
| `probe_in_flight` | Whether one probe promise is active | `bool` | Derived | `false` | At most one in-flight probe per key |
| `probe_promise_id` | Active probe identifier | `Option<PromiseId>` | Derived | `None` | Present iff `probe_in_flight == true` |
| `last_failure_at` | Most recent terminal failure UTC ms | `Option<u64>` | Derived | `None` | Used for `window_ms` decay |
| `quarantined_at` | Quarantine entry UTC ms | `Option<u64>` | Derived | `None` | `None` when `Active` |
| `updated_at` | Last update UTC ms | `u64` | Derived | `now` | Updated on every transition |

## Model definition for `PromiseConfig` additions, alerts, errors, and audit events

`PromiseConfig` additions:
- `max_retry_attempts: u32` (default `10`; builder `with_max_retry_attempts`)
- `default_quarantine_policy: Option<QuarantinePolicy>` (default `None`; builder `with_default_quarantine_policy`)
- `max_quarantine_page_size: usize` (default `100`; builder `with_max_quarantine_page_size`)

`PromiseStoreError` additions:
- `InvalidRetryPolicy { reason: String }`
- `InvalidQuarantinePolicy { reason: String }`
- `Quarantined { action_name: String, version: String, scope_key: String, quarantine_level: u32, requests_rejected: u64 }`

`AuditEventType` additions:
- `RetryScheduled` (`"retry_scheduled"`)
- `QuarantineEntered` (`"quarantine_entered"`)
- `QuarantineRelapsed` (`"quarantine_relapsed"`)
- `QuarantineCleared` (`"quarantine_cleared"`)

Alert and query types:
- `QuarantineAlertKind`: `Entered`, `Rejected`, `Relapsed`, `Cleared`.
- `QuarantineAlert`: `{ kind, action_name, version, scope_key, quarantine_level, consecutive_failures, requests_rejected, occurred_at }`.
- `QuarantineListQuery`: `{ status, action_name, scope_key, limit }`.
- `QuarantinePage`: `{ records: Vec<QuarantineRecord> }`.
- `ClearQuarantineRequest`: `{ action_name, version, scope_key }` (canonical signing tag `"clear_quarantine:v1"`).

## Relationships and model diagram

```mermaid
erDiagram
    Promise ||--o| Task : "tracks attempt, retry_policy, last_error"
    QuarantineRecord ||--o| Promise : "optional probe_promise_id"
```

## State transitions

### Task retry transitions

```mermaid
stateDiagram-v2
    [*] --> Locked: "lock_task (attempt = 1)"
    Locked --> UnlockedLease: "expire_lease (attempt unchanged)"
    UnlockedLease --> Locked: "lock_task (same attempt)"
    Locked --> RetryWait: "settle_task(Failed, retryable=true, attempt < max_attempts, now + delay < deadline)"
    RetryWait --> Locked: "clock reaches start_at (attempt = attempt + 1)"
    Locked --> RejectedFailed: "settle_task(Failed, permanent OR exhausted OR exceeds deadline)"
    Locked --> Resolved: "settle_task(Fulfilled)"
```

### Quarantine transitions

```mermaid
stateDiagram-v2
    [*] --> Active: "quarantine_level = 0"
    Active --> Active: "terminal failure < failure_threshold"
    Active --> Quarantined: "terminal failures >= failure_threshold (level = recovery_successes)"
    Quarantined --> Quarantined: "non-probe request -> Err(Quarantined)"
    Quarantined --> Quarantined: "probe fails -> level = recovery_successes (Relapsed)"
    Quarantined --> Quarantined: "probe resolves & level > 1 -> level -= 1"
    Quarantined --> Active: "probe resolves & level == 1 -> level = 0 (Cleared)"
    Quarantined --> Active: "clear_quarantine -> level = 0 (Cleared)"
```

## Compatibility requirements

- `default_quarantine_policy` defaults to `None` and `RetryPolicy` defaults to `max_attempts = 1` so existing callers see zero behavior change unless configured.
- `DurableTask::run` stays intact; `DurableTask::run_task` defaults to wrapping `Err(err)` as `TaskFailure::Permanent(err)`.

## Owner approval

- Status: Approved (migrated from Story 09 approved specification).
