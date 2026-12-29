# Feature: Automatic task retries and scope quarantine

## Glossary

| Term | Definition |
| --- | --- |
| Application Programming Interface (API) | A set of Rust traits, structs, and methods that callers use to interact with a subsystem. |
| Basis points (bps) | Hundredths of one percent (`10_000` equals `1.0x` or `100%`), used for deterministic integer math. |
| Coordinated Universal Time (UTC) | The global time standard used for all millisecond timestamps read from the injected `Clock`. |
| Domain-Specific Language (DSL) | The structured `given_*`, `when_*`, `then_*`, and `and_*` helpers used in acceptance tests. |
| Durable Object (DO) | A stateful Cloudflare Workers actor backed by SQLite storage with a native `alarm()` wakeup timer. |
| Hypertext Transfer Protocol (HTTP) | The wire protocol for ConnectRPC and plain JSON endpoints. |
| JavaScript Object Notation (JSON) | A text data format used in HTTP routes, Connect JSON messages, structured error traces, and store metadata columns. |
| Probe | One allowed request that tests whether a quarantined `(action_name, version, root_scope)` key has recovered. |
| Protocol Buffers (Protobuf) | The schema language in `promise.proto` compiled by `buffa-build` and `foundation_connectrpc_codegen`. |
| Quarantine | An adaptive circuit breaker that limits new requests for one failing `(action_name, version, root_scope)` key. |
| Remote Procedure Call (RPC) | A typed network request and response exchange over Connect, gRPC, or gRPC-Web. |
| Retryable error | A failure marked as safe to run again after a backoff delay. |
| Structured Query Language (SQL) | The database language used separately by `SqlitePromiseStore` and `PostgresPromiseStore`. |
| Terminal failure | A final promise settlement in `RejectedFailed` or `RejectedTimeout` with no further retries remaining. |
| WebAssembly (Wasm) | A portable compilation target verified alongside native macOS and Linux builds. |

## Context

### 1. Part A: First-class retryable flag on `ErrorTrace<C>` and `TaskFailure`

#### 1.1 `foundation_errstacks::ErrorTrace<C>` retryability

Add `retryable: bool` (default `false`) to `ErrorTrace<C>` in `backends/foundation_errstacks/src/error_trace.rs`.
`ErrorTrace::new` initializes `retryable` to `false`.
`ErrorTrace::change_context` explicitly carries `retryable` when moving frames to a new context type `ErrorTrace<T>`.

Add three methods on `ErrorTrace<C>` (for all `C: ?Sized`):
- `#[must_use] pub fn mark_retryable(mut self) -> Self`: sets `self.retryable = true` and returns `self`.
- `#[must_use] pub fn with_retryable(mut self, retryable: bool) -> Self`: sets `self.retryable = retryable` and returns `self`.
- `#[must_use] pub fn is_retryable(&self) -> bool`: returns `self.retryable`.

Add two extension methods ONLY on `ErrorTraceResultExt<T, C>` (not `PlainResultExt`, avoiding method ambiguity) in `backends/foundation_errstacks/src/result_ext.rs`:
- `fn mark_retryable(self) -> Result<T, ErrorTrace<C>>`: calls `trace.mark_retryable()` on `Err`.
- `fn with_retryable(self, retryable: bool) -> Result<T, ErrorTrace<C>>`: calls `trace.with_retryable(retryable)` on `Err`.

Include `#[cfg_attr(feature = "serde", serde(default))] pub retryable: bool` in `StructuredErrorTrace` (behind feature `to_structured`) and update `ErrorTrace::serialize` (behind feature `serde`) to `serialize_map(Some(3))` with `"retryable"`.
Set `StructuredErrorTrace.retryable = self.retryable` inside `ErrorTrace::to_structured(&self)`.

#### 1.2 `RetryableError<E>`, `TaskFailure`, and `SettleTaskRequest`

Add two error classification enums to `backends/foundation_core/src/durable/promises/shared/types.rs` (and re-export from `durable::promises`):

```rust
/// Explicit retryability wrapper for typed task errors.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RetryableError<E> {
    /// Transient error that the store may retry according to the task retry policy.
    Retryable(E),
    /// Permanent error that settles the task immediately with zero retries.
    Permanent(E),
}

/// Wire-ready failure payload returned by a durable task handler.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TaskFailure {
    /// Transient failure payload eligible for retry.
    Retryable(PromisePayload),
    /// Permanent failure payload that settles the promise immediately.
    Permanent(PromisePayload),
}
```

Any error not marked retryable defaults to `Permanent`, so permanent bugs incur zero wasted retries.
Provide these methods and conversions on `TaskFailure`:
- `pub fn is_retryable(&self) -> bool`: returns `true` for `Retryable(_)`, `false` for `Permanent(_)`.
- `pub fn payload(&self) -> &PromisePayload` and `pub fn into_payload(self) -> PromisePayload`.
- `pub fn from_error_trace<C>(err: &ErrorTrace<C>) -> Self where C: core::error::Error + Send + Sync + 'static`: formats `err` into a UTF-8 text payload (`PromisePayload::text(err.to_string())`) and returns `TaskFailure::Retryable(payload)` when `err.is_retryable()` is `true` or `TaskFailure::Permanent(payload)` when `false`.
- `pub trait IntoTaskFailure`: converts handler error types into `TaskFailure`, implemented for `PromisePayload` (wrapping in `TaskFailure::Permanent`), `TaskFailure` (identity), `RetryableError<PromisePayload>`, and `ErrorTrace<C>` (delegating to `TaskFailure::from_error_trace(&err)`).
- `From<PromisePayload> for TaskFailure`, `From<ErrorTrace<C>> for TaskFailure`, and `From<RetryableError<PromisePayload>> for TaskFailure`.

Add `pub retryable: bool` (default `false`) to `SettleTaskRequest` in `backends/foundation_core/src/durable/promises/shared/types.rs`.
Include `retryable` in `SettleTaskRequest::canonical_signing_bytes()` (append `[u8::from(self.retryable)]`).
Keep `retryable == false` for `TaskStatus::Fulfilled`.

#### 1.3 `DurableTask` and `#[valtron::durable_task]` integration

Preserve `DurableTask::run` returning `TaskRunFuture<'_>` (`Result<PromisePayload, PromisePayload>`) for existing manual implementations.
Add defaulted methods on `DurableTask` in `backends/foundation_core/src/durable/promises/shared/worker.rs`:
- `fn run_task(&self, ctx: TaskContext, payload: PromisePayload) -> TaskFailureRunFuture<'_>`: defaults to calling `self.run(ctx, payload)` and mapping `Err(err)` into `TaskFailure::Permanent(err)`.
- `fn default_retry_policy(&self) -> Option<RetryPolicy>`: defaults to `None`.
- `fn default_quarantine_policy(&self) -> Option<QuarantinePolicy>`: defaults to `None`.

Update `DurableWorker::dispatch_inner` to call `task.run_task(ctx, payload).await`.
When `run_task` returns `Err(failure)`, `DurableWorker::dispatch_inner` sends `SettleTaskRequest` with `status: TaskStatus::Failed`, `retryable: failure.is_retryable()`, and `result: Some(failure.into_payload())`.
When `settle_task` reschedules a retry and returns a `Promise` with `PromiseStatus::Pending`, `DurableWorker::dispatch_inner` handles `Pending` cleanly and returns `Ok(promise)`.
Update `backends/foundation_macros/src/durable_task.rs` so a `#[valtron::durable_task]` function may return `Result<PromisePayload, E>` where `E: IntoTaskFailure` (including `PromisePayload`, `TaskFailure`, `RetryableError<PromisePayload>`, and `ErrorTrace<C>`).
The generated `DurableTask::run_task` implementation maps `Err(err)` via `IntoTaskFailure::into_task_failure(err)` so retryability flows automatically into `SettleTaskRequest`.

---

### 2. Part B: Task retry policies and deterministic backoff

#### 2.1 `BackoffStrategy`, `RetryPolicy`, and `PromiseConfig` limits

Define these types in `backends/foundation_core/src/durable/promises/shared/types.rs`:

```rust
/// Deterministic delay calculation strategy between retry attempts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum BackoffStrategy {
    /// Constant delay in milliseconds before each retry.
    Fixed {
        /// Delay duration in milliseconds.
        delay_ms: u64,
    },
    /// Exponential delay using integer basis points (`10_000` = `1.0x`, `20_000` = `2.0x`).
    Exponential {
        /// Base delay in milliseconds for retry after attempt 1.
        initial_delay_ms: u64,
        /// Multiplier in basis points (`>= 10_000`).
        multiplier_bps: u32,
        /// Upper cap on computed delay in milliseconds.
        max_delay_ms: u64,
    },
}

/// Retry behavior attached to a task-backed promise.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct RetryPolicy {
    /// Maximum total execution attempts (`1` means no retries).
    pub max_attempts: u32,
    /// Backoff delay strategy between attempts.
    pub backoff: BackoffStrategy,
    /// Deterministic jitter range in basis points (`0..=10_000`, default `0`).
    pub jitter_bps: u32,
}
```

Defaults:
- `RetryPolicy::default()`: `max_attempts: 1`, `backoff: BackoffStrategy::Exponential { initial_delay_ms: 1_000, multiplier_bps: 20_000, max_delay_ms: 60_000 }`, `jitter_bps: 0`.
- Add `pub max_retry_attempts: u32` to `PromiseConfig` (default `10`, matching conservative workflow retry caps; builder `pub const fn with_max_retry_attempts(mut self, max_attempts: u32) -> Self`).

Deterministic delay calculation (`RetryPolicy::compute_delay_ms(&self, completed_attempt: u32, rng: &mut dyn rand::RngCore) -> u64`):
- Use pure `u128` saturating integer arithmetic with zero floating-point operations.
- For `BackoffStrategy::Fixed { delay_ms }`: `base = delay_ms`.
- For `BackoffStrategy::Exponential { initial_delay_ms, multiplier_bps, max_delay_ms }`:
  - Start with `delay = u128::from(initial_delay_ms).min(u128::from(max_delay_ms))`.
  - For each step from `1` up to `completed_attempt.saturating_sub(1)`, compute `delay = (delay.saturating_mul(u128::from(multiplier_bps)) / 10_000).min(u128::from(max_delay_ms))`.
- Apply deterministic jitter when `jitter_bps > 0`:
  - Read `entropy_u64 = rng.next_u64()` from `ctx.rng()` (never `thread_rng()` or `getrandom`).
  - Compute `max_jitter = (base * u128::from(jitter_bps)) / 10_000`.
  - Compute `jitter = if max_jitter == 0 { 0 } else { u128::from(entropy_u64) % (max_jitter + 1) }`.
  - Return `base.saturating_add(jitter).min(u128::from(u64::MAX)) as u64` (and clamp to `max_delay_ms` for `Exponential` when `max_delay_ms > 0`).

Validation on task creation (`create_task` and `create_schedule`):
- `max_attempts` must satisfy `1 <= max_attempts <= config.max_retry_attempts`.
- `jitter_bps` must satisfy `jitter_bps <= 10_000`.
- For `Exponential`, `multiplier_bps` must satisfy `multiplier_bps >= 10_000`.
- Invalid retry policy parameters return `Err(PromiseStoreError::InvalidRetryPolicy { reason })`.

#### 2.2 `Task`, request, and builder fields

Extend `Task` in `backends/foundation_core/src/durable/promises/shared/types.rs` with four fields:
- `pub attempt: u32` (starts at `1`, increments by `1` on each scheduled retry).
- `pub max_attempts: u32` (default `1`).
- `pub retry_policy: Option<RetryPolicy>` (stored when configured).
- `pub last_error: Option<PromisePayload>` (stores the failure payload from the most recent retryable failure).

Add `pub retry_policy: Option<RetryPolicy>` (default `None`) to:
- `CreateTaskRequest` (included in `CanonicalSigningPayload` and idempotency parameter checks; mismatch returns `Err(PromiseStoreError::ParameterConflict)`).
- `CreateScheduleRequest` and `Schedule` (propagated to every spawned scheduled task).
- Builders: `ExecutionBuilder`, `RemoteScheduleBuilder`, `ChildExecutionBuilder`, `ChildScheduleBuilder`, and `ChildTaskBuilder` gain `pub fn with_retry_policy(mut self, policy: RetryPolicy) -> Self`.

#### 2.3 Retry execution semantics and `AuditEventType::RetryScheduled`

Add `RetryScheduled` (`"retry_scheduled"`) to `AuditEventType`.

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
*Caption: Retryable failures reschedule tasks via `start_at` and increment `attempt`, whereas lease expiry unlocks without incrementing `attempt`.*

Enforce these rules identically across `MemoryPromiseStore`, `SqlitePromiseStore`, and `PostgresPromiseStore`:
- **Lease expiry (`expire_lease`)**: unlocks the task (`fence += 1`), leaves `attempt` unchanged, and does not count as a retry or quarantine failure.
- **Retryable failure within budget and deadline**: when `settle_task` receives `TaskStatus::Failed` with `req.retryable == true`, `task.attempt < task.max_attempts`, and `next_attempt_at < promise.deadline` (where `next_attempt_at = now.saturating_add(delay_ms)`):
  1. Keep `promise.status == PromiseStatus::Pending` and `promise.settled_at == None`.
  2. Set `promise.start_at = Some(next_attempt_at)`.
  3. Update `task`: `status = TaskStatus::Unlocked`, `locked_by = None`, `lock_expires_at = None`, `fence += 1`, `attempt += 1`, `last_error = req.result`.
  4. Append `AuditEventType::RetryScheduled` with `actor_identity: Some(signer)`, `fence: Some(new_fence)`, `from_status: Some("locked")`, `to_status: "unlocked"`, and `details` containing `{ "attempt": new_attempt, "max_attempts": task.max_attempts, "next_attempt_at": next_attempt_at, "delay_ms": delay_ms }`.
  5. Return the updated `Promise`.
- **Automatic backoff gating**: because `promise.start_at` is set to `Some(next_attempt_at)`, `poll_pending_task`, `lock_task` (`Err(PromiseStoreError::NotReadyYet { start_at })`), `tick_schedules().next_wake_at`, `PromiseServerDo::alarm()`, and `PromiseSchedulerTask` automatically respect the backoff delay. `PromiseServerDo::should_sync_alarm` includes `SettleTask` so a retryable failure updates the Durable Object alarm immediately.
- **Permanent settlement**: when `req.retryable == false`, OR `task.attempt >= task.max_attempts`, OR `next_attempt_at >= promise.deadline`:
  1. Settle `task.status = TaskStatus::Failed`, `task.settled_by = Some(signer)`, `promise.status = PromiseStatus::RejectedFailed`, `promise.settled_by = Some(signer)`, `promise.settled_at = Some(now)`, `promise.result = req.result`.
  2. Unblock any waiting parent task according to Story 5 rules.
  3. Record `AuditEventType::Settled` and update quarantine state for `(promise.action_name, promise.version, promise.root_scope)`.

---

### 3. Part C: Per-`(action_name, version, root_scope)` quarantine

#### 3.1 `QuarantinePolicy`, `QuarantineRecord`, and configuration

Define these types in `backends/foundation_core/src/durable/promises/shared/types.rs`:

```rust
/// Adaptive circuit breaker policy scoped to `(action_name, version, root_scope)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct QuarantinePolicy {
    /// Consecutive terminal failures required to enter quarantine (`>= 1`).
    pub failure_threshold: u32,
    /// At full quarantine, allow 1 probe request out of every `N` requests (`>= 1`).
    pub probe_every_n: u32,
    /// Initial quarantine depth decremented by 1 on each resolved probe (`>= 1`).
    pub recovery_successes: u32,
    /// Optional sliding decay window in milliseconds for terminal failures.
    pub window_ms: Option<u64>,
}

/// Quarantine lifecycle state for one `(action_name, version, scope_key)` key.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QuarantineStatus {
    /// Healthy; requests proceed normally.
    Active,
    /// Quarantined; only proportional probe requests proceed.
    Quarantined,
}

/// Stored quarantine state for one `(action_name, version, scope_key)` key.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuarantineRecord {
    /// Action name protected by this quarantine record.
    pub action_name: String,
    /// Action version protected by this quarantine record.
    pub version: String,
    /// Isolated root scope key (`promise.root_scope`).
    pub scope_key: String,
    /// Current quarantine status (`Active` or `Quarantined`).
    pub status: QuarantineStatus,
    /// Policy active for this key.
    pub policy: QuarantinePolicy,
    /// Consecutive terminal failures observed within `policy.window_ms`.
    pub consecutive_failures: u32,
    /// Current quarantine depth (`0` when `Active`, `1..=recovery_successes` when `Quarantined`).
    pub quarantine_level: u32,
    /// Requests rejected or skipped since the last allowed probe.
    pub requests_since_probe: u32,
    /// Total requests rejected while in the current quarantine episode.
    pub requests_rejected: u64,
    /// `true` while one probe promise is currently running.
    pub probe_in_flight: bool,
    /// Identifier of the active probe promise when `probe_in_flight` is `true`.
    pub probe_promise_id: Option<PromiseId>,
    /// Timestamp of the most recent terminal failure in UTC unix milliseconds.
    pub last_failure_at: Option<u64>,
    /// Timestamp when this key entered quarantine in UTC unix milliseconds.
    pub quarantined_at: Option<u64>,
    /// Last update timestamp in UTC unix milliseconds.
    pub updated_at: u64,
}
```

Configuration points (highest precedence first):
1. Per-request `quarantine_policy: Option<QuarantinePolicy>` on `CreatePromiseRequest`, `CreateTaskRequest`, `CreateScheduleRequest`, and stored on `Promise::quarantine_policy` (included in `CanonicalSigningPayload` and settable via `.with_quarantine_policy(policy)` on `ExecutionBuilder`, `RemoteScheduleBuilder`, `ChildExecutionBuilder`, `ChildScheduleBuilder`, `ChildTaskBuilder`, or defaulted from `DurableTask::default_quarantine_policy()`).
2. `PromiseConfig::default_quarantine_policy: Option<QuarantinePolicy>` (defaults to `None` so existing tests stay unchanged unless configured; builder `pub fn with_default_quarantine_policy(mut self, policy: QuarantinePolicy) -> Self`).
3. Add `pub max_quarantine_page_size: usize` to `PromiseConfig` (defaults to `100`, matching `max_audit_page_size` and `max_schedule_page_size`; builder `pub const fn with_max_quarantine_page_size(mut self, max_page_size: usize) -> Self`).

`QuarantinePolicy::validate()` bounds (invalid policies return `Err(PromiseStoreError::InvalidQuarantinePolicy { reason })`):
- `failure_threshold >= 1`
- `probe_every_n >= 1`
- `recovery_successes >= 1`
- `window_ms` is `None` or `Some(ms)` where `ms >= 1`

Macro attributes in `backends/foundation_macros/src/durable_task.rs`:
- Support optional retry attributes: `max_attempts = <u32>`, `backoff_ms = <u64>`.
- Support optional quarantine attributes: `quarantine_after = <u32>`, `quarantine_probe_every = <u32>`, `quarantine_recovery_successes = <u32>`.
- Expose `fn default_retry_policy(&self) -> Option<RetryPolicy>` (default `None`) and `fn default_quarantine_policy(&self) -> Option<QuarantinePolicy>` (default `None`) on `DurableTask` so builders inherit macro defaults automatically unless overridden.

#### 3.2 Quarantine state machine and proportional probing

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
*Caption: Quarantine enters at `recovery_successes`, steps down on each resolved probe, relapses to full depth on probe failure, and clears at zero.*

State transition rules:
- **Scope isolation**: every counter and quarantine state is keyed strictly by `(action_name, version, root_scope)`. Failures in scope `"tenant-a"` never affect scope `"tenant-b"` running the same `(action_name, version)`.
- **Terminal-failure-only counting**:
  - Intra-task retries (`RetryScheduled`) and `expire_lease` never increment `consecutive_failures`.
  - Only terminal `RejectedFailed` (via `settle_task` or `settle_promise`) or `RejectedTimeout` (via `expire_deadline`) increments `consecutive_failures`.
  - When `policy.window_ms` is `Some(window)` and `last_failure_at.is_some_and(|t| now.saturating_sub(t) > window)`, reset `consecutive_failures = 0` before incrementing to `1`.
  - A terminal `Resolved` settlement in `Active` state resets `consecutive_failures = 0`.
- **Entering quarantine**: when `status == Active` and `consecutive_failures >= policy.failure_threshold`:
  - Set `status = QuarantineStatus::Quarantined`, `quarantine_level = policy.recovery_successes`, `requests_since_probe = 0`, `requests_rejected = 0`, `probe_in_flight = false`, `probe_promise_id = None`, `quarantined_at = Some(now)`.
  - Emit `AuditEventType::QuarantineEntered` and invoke `QuarantineAlertSink::on_alert(QuarantineAlert::Entered(...))`.
- **Request gating on `create_promise` and `create_task`**:
  1. Check idempotency by `unique_name` first. If an existing promise matches with identical parameters, return `Ok(CreateOutcome::Existing(promise))` even while the key is quarantined.
  2. Look up `QuarantineRecord` for `(action_name, version, root_scope)`.
  3. If `status == QuarantineStatus::Quarantined` (`quarantine_level > 0`):
     - Compute `effective_every`:
       ```rust
       let numerator = u64::from(policy.probe_every_n).saturating_mul(u64::from(record.quarantine_level));
       let denom = u64::from(policy.recovery_successes.max(1));
       let effective_every = numerator.div_ceil(denom).max(1) as u32;
       ```
     - If `!record.probe_in_flight && record.requests_since_probe.saturating_add(1) >= effective_every`:
       - Create the promise (and task) normally.
       - Set `record.probe_in_flight = true`, `record.probe_promise_id = Some(promise.id)`, `record.requests_since_probe = 0`, `record.updated_at = now`.
     - Otherwise:
       - Increment `record.requests_since_probe += 1`, `record.requests_rejected += 1`, `record.updated_at = now`.
       - Invoke `QuarantineAlertSink::on_alert(QuarantineAlert::Rejected(...))`.
       - Return `Err(PromiseStoreError::Quarantined { action_name, version, scope_key, quarantine_level: record.quarantine_level, requests_rejected: record.requests_rejected })`.
- **All low-level transition helpers**: invoke quarantine release and update hooks in every low-level terminal transition helper (`settle_task`, `settle_promise`, `expire_deadline`, and `cancel` including cascading descendant cancellations so a cancelled probe clears `probe_in_flight` cleanly).
- **Probe settlement**:
  - When the probe promise (`record.probe_promise_id == Some(promise.id)`) settles with `Resolved`:
    - Set `record.quarantine_level = record.quarantine_level.saturating_sub(1)`, `record.consecutive_failures = 0`, `record.probe_in_flight = false`, `record.probe_promise_id = None`, `record.updated_at = now`.
    - If `record.quarantine_level == 0`, set `record.status = QuarantineStatus::Active`, `record.quarantined_at = None`, emit `AuditEventType::QuarantineCleared`, and invoke `QuarantineAlertSink::on_alert(QuarantineAlert::Cleared(...))`.
  - When the probe promise settles with `RejectedFailed` or `RejectedTimeout`:
    - Reset `record.quarantine_level = record.policy.recovery_successes`, `record.requests_since_probe = 0`, `record.probe_in_flight = false`, `record.probe_promise_id = None`, `record.last_failure_at = Some(now)`, `record.updated_at = now`.
    - Emit `AuditEventType::QuarantineRelapsed` and invoke `QuarantineAlertSink::on_alert(QuarantineAlert::Relapsed(...))`.
  - When the probe promise settles with `RejectedCancelled`:
    - Clear `record.probe_in_flight = false`, `record.probe_promise_id = None`, `record.updated_at = now` without changing `quarantine_level`, so quarantine does not stall.

#### 3.3 Errors, Audit events, and `QuarantineAlertSink`

Add these `PromiseStoreError` variants in `backends/foundation_core/src/durable/promises/shared/error.rs`:
- `InvalidRetryPolicy { reason: String }`
- `InvalidQuarantinePolicy { reason: String }`
- `Quarantined { action_name: String, version: String, scope_key: String, quarantine_level: u32, requests_rejected: u64 }`

Add four `AuditEventType` variants in `backends/foundation_core/src/durable/promises/shared/types.rs`:
- `RetryScheduled` (`"retry_scheduled"`)
- `QuarantineEntered` (`"quarantine_entered"`)
- `QuarantineRelapsed` (`"quarantine_relapsed"`)
- `QuarantineCleared` (`"quarantine_cleared"`)

Define `QuarantineAlertKind`, `QuarantineAlert`, `QuarantineAlertSink`, and `NoopQuarantineAlertSink`:
- `QuarantineAlertKind`: `Entered`, `Rejected`, `Relapsed`, `Cleared`.
- `QuarantineAlert`: `{ pub kind: QuarantineAlertKind, pub action_name: String, pub version: String, pub scope_key: String, pub quarantine_level: u32, pub consecutive_failures: u32, pub requests_rejected: u64, pub occurred_at: u64 }`.
- `pub trait QuarantineAlertSink: Send + Sync { fn on_alert(&self, alert: QuarantineAlert); }`.
- `NoopQuarantineAlertSink`: default no-op implementation used when no alert sink is injected.
- Stores (`MemoryPromiseStore`, `SqlitePromiseStore`, `PostgresPromiseStore`) and `PromiseServer` accept an optional `Arc<dyn QuarantineAlertSink>` via `.with_quarantine_alert_sink(...)`.

#### 3.4 Inspection and clear API

Add request and query types in `backends/foundation_core/src/durable/promises/shared/types.rs`:
- `QuarantineListQuery`: `{ pub status: Option<QuarantineStatus>, pub action_name: Option<String>, pub scope_key: Option<String>, pub limit: Option<usize> }`.
- `QuarantinePage`: `{ pub records: Vec<QuarantineRecord> }`.
- `ClearQuarantineRequest`: `{ pub action_name: String, pub version: String, pub scope_key: String }`. Canonical signing tag: `"clear_quarantine:v1"`.

Add three methods to `PromiseStore`, `PromiseTransport`, `LocalStoreTransport`, `RemotePromiseTransport`, `DurableTaskClient`, and `PromiseServer`:
- `get_quarantine(&self, action_name: &str, version: &str, scope_key: &str) -> PromiseFuture<'_, Option<QuarantineRecord>>`
- `list_quarantines(&self, query: QuarantineListQuery) -> PromiseFuture<'_, QuarantinePage>`
- `clear_quarantine(&self, req: SignedRequest<ClearQuarantineRequest>) -> PromiseFuture<'_, Option<QuarantineRecord>>`

`clear_quarantine` verifies the request signature, resets `status = QuarantineStatus::Active`, `quarantine_level = 0`, `consecutive_failures = 0`, `requests_since_probe = 0`, `probe_in_flight = false`, `probe_promise_id = None`, `quarantined_at = None`, and emits `QuarantineAlert::Cleared` only (no promise-scoped `PromiseAuditEvent` row because `clear_quarantine` targets a quarantine key rather than a promise).

---

### 4. Structured Query Language (SQL) schema and backend separation

Update both `0001_setup_tables.sql` files in place. Do not create a `0002` migration file.
Keep `SqlitePromiseStore` (`backends/foundation_db/src/stores/durable_promises/sqlite/store.rs`) and `PostgresPromiseStore` (`backends/foundation_db/src/stores/durable_promises/postgres/store.rs`) strictly separate with zero SQL in `backends/foundation_db/src/stores/durable_promises/shared/helpers.rs`.

#### 4.1 SQLite (`sqlite/migrations/durable_promises_sqlite/0001_setup_tables.sql`)

Extend `durable_tasks` with:
- `attempt INTEGER NOT NULL DEFAULT 1`
- `max_attempts INTEGER NOT NULL DEFAULT 1`
- `retry_policy TEXT`
- `last_error TEXT`
- `last_error_blob BLOB`
- `CHECK (last_error_blob IS NULL OR last_error IS NOT NULL)`

Extend `durable_promises` with `quarantine_policy TEXT` and `durable_schedules` with `retry_policy TEXT` and `quarantine_policy TEXT`.

Add `durable_quarantines`:

```sql
CREATE TABLE IF NOT EXISTS durable_quarantines (
    action_name          TEXT NOT NULL,
    version              TEXT NOT NULL,
    scope_key            TEXT NOT NULL,
    status               TEXT NOT NULL,
    policy               TEXT NOT NULL,
    consecutive_failures INTEGER NOT NULL DEFAULT 0,
    quarantine_level     INTEGER NOT NULL DEFAULT 0,
    requests_since_probe INTEGER NOT NULL DEFAULT 0,
    requests_rejected    BIGINT NOT NULL DEFAULT 0,
    probe_in_flight      INTEGER NOT NULL DEFAULT 0,
    probe_promise_id     TEXT,
    last_failure_at      BIGINT,
    quarantined_at       BIGINT,
    updated_at           BIGINT NOT NULL,
    PRIMARY KEY (action_name, version, scope_key)
);

CREATE INDEX IF NOT EXISTS idx_durable_quarantines_status
    ON durable_quarantines(status, action_name, scope_key);
```

#### 4.2 PostgreSQL (`postgres/migrations/durable_promises_postgres/0001_setup_tables.sql`)

Extend `durable_tasks` with:
- `attempt INTEGER NOT NULL DEFAULT 1`
- `max_attempts INTEGER NOT NULL DEFAULT 1`
- `retry_policy JSONB`
- `last_error JSONB`
- `last_error_blob BYTEA`
- `CHECK (last_error_blob IS NULL OR last_error IS NOT NULL)`

Extend `durable_promises` with `quarantine_policy JSONB` and `durable_schedules` with `retry_policy JSONB` and `quarantine_policy JSONB`.

Add `durable_quarantines`:

```sql
CREATE TABLE IF NOT EXISTS durable_quarantines (
    action_name          TEXT NOT NULL,
    version              TEXT NOT NULL,
    scope_key            TEXT NOT NULL,
    status               TEXT NOT NULL,
    policy               JSONB NOT NULL,
    consecutive_failures INTEGER NOT NULL DEFAULT 0,
    quarantine_level     INTEGER NOT NULL DEFAULT 0,
    requests_since_probe INTEGER NOT NULL DEFAULT 0,
    requests_rejected    BIGINT NOT NULL DEFAULT 0,
    probe_in_flight      INTEGER NOT NULL DEFAULT 0,
    probe_promise_id     TEXT,
    last_failure_at      BIGINT,
    quarantined_at       BIGINT,
    updated_at           BIGINT NOT NULL,
    PRIMARY KEY (action_name, version, scope_key)
);

CREATE INDEX IF NOT EXISTS idx_durable_quarantines_status
    ON durable_quarantines(status, action_name, scope_key);
```

---

### 5. Protocol Buffers (Protobuf), ConnectRPC, and HTTP/JSON layers

#### 5.1 `proto/ewe/promise/v1/promise.proto` and `PromiseRpcService`

- Add `BackoffStrategy`, `RetryPolicy`, `QuarantinePolicy`, `QuarantineStatus`, and `QuarantineRecord` messages.
- Extend `Task` with `attempt`, `max_attempts`, `retry_policy`, and `last_error`.
- Extend `CreatePromiseRequest` with `optional QuarantinePolicy quarantine_policy`.
- Extend `CreateTaskRequest` and `CreateScheduleRequest` / `Schedule` with `optional RetryPolicy retry_policy` and `optional QuarantinePolicy quarantine_policy`.
- Extend `SettleTaskRequest` with `bool retryable`.
- Extend `PromiseErrorDetail` with optional quarantine fields (`action_name`, `version`, `scope_key`, `quarantine_level`, `requests_rejected`) for lossless `PromiseStoreError::Quarantined` round-tripping.
- Add three unary Remote Procedure Call (RPC) methods to `service PromiseService`:
  - `GetQuarantine` (`NO_SIDE_EFFECTS`)
  - `ListQuarantines` (`NO_SIDE_EFFECTS`)
  - `ClearQuarantine`

#### 5.2 Plain Hypertext Transfer Protocol (HTTP) JavaScript Object Notation (JSON) routes

Add these routes in `backends/foundation_promise/src/http/mod.rs`:
- `GET /v1/quarantines` -> `list_quarantines` (query params `status`, `action_name`, `scope_key`, `limit`)
- `GET /v1/quarantines/:action_name/:version/:scope_key` -> `get_quarantine`
- `POST /v1/quarantines/clear` -> `clear_quarantine`

---

## Scenarios

```gherkin
Feature: Automatic task retries and scope quarantine

  Rule: ErrorTrace carries a first-class retryable flag preserved across change_context

    Scenario: ErrorTrace defaults to permanent and preserves retryable across change_context
      Given a plain domain error wrapped in ErrorTrace::new
      When the caller checks is_retryable without marking it
      Then is_retryable returns false and to_structured reports retryable as false
      When the caller marks the error with mark_retryable and calls change_context to an outer error type
      Then is_retryable still returns true, to_structured reports retryable as true, and TaskFailure::from_error_trace produces TaskFailure::Retryable

  Rule: Retryable failures reschedule through start_at while permanent failures settle immediately

    Scenario: Permanent failure settles immediately with zero retries even when max_attempts is 3
      Given a task created with RetryPolicy max_attempts 3 and Fixed backoff 5_000 ms
      When a worker locks the task and settles with Failed and retryable false
      Then the promise transitions immediately to RejectedFailed on attempt 1 with zero RetryScheduled audit events

    Scenario: Retryable failure unlocks the task with exponential backoff, deterministic jitter, and RetryScheduled audit event
      Given a PromiseStore with an injected Clock at T0 and seeded entropy, and a task with max_attempts 3, Exponential backoff (initial 1_000 ms, multiplier_bps 20_000, max 10_000 ms), and jitter_bps 2_500
      When a worker settles attempt 1 with Failed and retryable true
      Then the promise stays Pending with start_at equal to T0 + deterministic delay, task status becomes Unlocked, attempt becomes 2, fence increments, last_error holds the failure payload, and AuditEventType::RetryScheduled is recorded
      When another worker attempts lock_task before start_at
      Then lock_task returns Err(NotReadyYet)
      When the Clock advances to start_at and the worker locks and settles attempt 2 with Failed and retryable true
      Then attempt becomes 3 with the second deterministic exponential delay

    Scenario: Retry exhaustion or deadline overflow settles permanently as RejectedFailed
      Given a task on attempt 3 of max_attempts 3
      When a worker settles with Failed and retryable true
      Then the promise settles permanently as RejectedFailed and unblocks any waiting parent
      Given a task on attempt 1 of max_attempts 3 whose computed next_attempt_at is at or after promise.deadline
      When a worker settles with Failed and retryable true
      Then the promise settles permanently as RejectedFailed instead of scheduling a retry past deadline

    Scenario: expire_lease does not increment attempt
      Given a locked task on attempt 1 of max_attempts 2 whose lease expires at T0 + 10_000 ms
      When the Clock advances to T0 + 10_000 ms and expire_lease runs
      Then task status becomes Unlocked, fence increments, and attempt remains 1

  Rule: Per-(action_name, version, root_scope) quarantine isolates failing scopes and recovers gradually through probes

    Scenario: Quarantine enters after failure_threshold terminal failures and ignores intra-task retries
      Given a QuarantinePolicy with failure_threshold 3, probe_every_n 5, and recovery_successes 3 for action "charge" version "1.0.0"
      When 2 tasks in scope "tenant-a" each fail 2 retryable attempts before resolving on attempt 3
      Then quarantine remains Active with consecutive_failures equal to 0
      When 3 tasks in scope "tenant-a" reach terminal RejectedFailed
      Then scope "tenant-a" transitions to Quarantined with quarantine_level 3, AuditEventType::QuarantineEntered is recorded, and QuarantineAlertSink receives Entered

    Scenario: Quarantine isolates only the failing root_scope and preserves idempotent Existing lookups
      Given ("charge", "1.0.0", "tenant-a") is Quarantined
      When a requester creates a new task for ("charge", "1.0.0", "tenant-b")
      Then the store returns Created without quarantine rejection
      When a requester replays an already-created unique_name in ("charge", "1.0.0", "tenant-a")
      Then the store returns Existing

    Scenario: Quarantined key enforces 1-in-N probe gating, relapses on probe failure, and recovers gradually to Active
      Given ("charge", "1.0.0", "tenant-a") is Quarantined with probe_every_n 5 and recovery_successes 3
      When 4 new tasks arrive for ("charge", "1.0.0", "tenant-a")
      Then all 4 return Err(Quarantined) and QuarantineAlertSink receives Rejected alerts
      When the 5th request arrives
      Then the store admits it as the active probe
      When the probe settles as RejectedFailed
      Then quarantine_level resets to 3, AuditEventType::QuarantineRelapsed is recorded, and QuarantineAlertSink receives Relapsed
      When subsequent probes settle as Resolved across 3 recovery steps
      Then effective_every decreases proportionally as quarantine_level steps 3 -> 2 -> 1 -> 0, status returns to Active, AuditEventType::QuarantineCleared is recorded, and QuarantineAlertSink receives Cleared

  Rule: Macro attributes, transports, and SQL drivers enforce identical retry and quarantine semantics

    Scenario: DurableTask macro attributes configure retries, quarantine, and ErrorTrace retryability
      Given an async fn annotated with #[valtron::durable_task(name = "sync_job", version = "1.0.0", max_attempts = 3, backoff_ms = 500, quarantine_after = 3, quarantine_probe_every = 5, quarantine_recovery_successes = 3)] returning Result<PromisePayload, ErrorTrace<MyError>>
      When the handler returns Err(err.mark_retryable()) through DurableWorker
      Then DurableWorker sends SettleTaskRequest with retryable true and triggers automatic retry scheduling

    Scenario: ConnectRPC, HTTP/JSON, SQLite, and PostgreSQL drivers pass full retry and quarantine verification
      Given SqlitePromiseStore and PostgresPromiseStore wired into define_driver_suite! and PromiseServer exposed over ConnectRPC and plain HTTP/JSON
      When clients run retry scheduling, quarantine gating, get_quarantine, list_quarantines, and signed clear_quarantine across all backends and transports
      Then every retry attempt, last_error, QuarantineRecord, Quarantined error detail, and audit event round-trips identically
```

## Scope

This feature owns:
- `retryable` flag, methods, `ErrorTraceResultExt` helpers, and structured output updates in `backends/foundation_errstacks/src/`
- Retry and quarantine macro attributes plus `Into<TaskFailure>` handler adaptation in `backends/foundation_macros/src/durable_task.rs`
- `RetryableError`, `TaskFailure`, `BackoffStrategy`, `RetryPolicy`, `QuarantinePolicy`, `QuarantineRecord`, `QuarantineAlert`, `QuarantineAlertSink`, `PromiseStoreError` variants, `AuditEventType` variants, `Task` fields, `SettleTaskRequest::retryable`, `PromiseStore`, `PromiseTransport`, `MemoryPromiseStore`, `DurableTaskClient`, and `DurableWorker` updates in `backends/foundation_core/src/durable/promises/shared/`
- In-place `0001_setup_tables.sql` updates and separate `SqlitePromiseStore` (`sqlite/store.rs`) and `PostgresPromiseStore` (`postgres/store.rs`) implementations in `backends/foundation_db/src/stores/durable_promises/`
- `promise.proto`, `PromiseServer`, `PromiseRpcService`, plain HTTP/JSON `/v1/quarantines` routes, and `RemotePromiseTransport` in `backends/foundation_promise/`
- Unit, acceptance, and driver tests under `tests/` in `foundation_errstacks`, `foundation_macros`, `foundation_core`, `foundation_db`, and `foundation_promise`

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Permanent Default | Any error not explicitly marked retryable settles permanently with zero retries. |
| L2 | Deterministic Backoff | Backoff and jitter use integer basis points and injected `Ctx` entropy, never floating-point math or global randomness. |
| L3 | Lease Immunity | `expire_lease` never increments `Task::attempt` and never increments quarantine failure counters. |
| L4 | Deadline Bound | A retry never schedules at or after `promise.deadline`; deadline overflow settles permanently into `RejectedFailed`. |
| L5 | Scope Isolation | Quarantine tracks `(action_name, version, root_scope)` independently so one failing scope never blocks another scope. |
| L6 | Terminal-Only Counting | Intra-task retries never increment `consecutive_failures`; only terminal `RejectedFailed` and `RejectedTimeout` do. |
| L7 | Backend Separation | `SqlitePromiseStore` and `PostgresPromiseStore` own their own native SQL separately; `shared/helpers.rs` contains zero SQL. |

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | `ErrorTrace::change_context` always preserves the `retryable` boolean value from the source trace. |
| I2 | `Task::attempt` starts at `1`, never exceeds `Task::max_attempts`, and increments only on `AuditEventType::RetryScheduled`. |
| I3 | `QuarantineRecord::quarantine_level` is `0` if and only if `status == QuarantineStatus::Active`. |
| I4 | At most one probe promise runs in-flight per quarantined `(action_name, version, scope_key)` at any time. |
| I5 | Every test lives under `tests/` with zero inline `#[cfg(test)]` modules in source files. |
