# Feature: Automatic task retries and scope quarantine

## Glossary

| Term | Definition |
| --- | --- |
| Basis points (bps) | Hundredths of one percent (`10_000` equals `1.0x` or `100%`), used for deterministic integer math. |
| Coordinated Universal Time (UTC) | The global time standard used for all timestamps read from the server clock. |
| Probe | One allowed request that tests whether a quarantined action, version, and root scope key has recovered. |
| Quarantine | An adaptive circuit breaker that limits new requests for one failing `(action name, action version, root scope)` key. |
| Retryable error | A failure explicitly marked as safe to run again after a backoff delay. |
| Terminal failure | A final promise settlement as failed or timed out with no further retries remaining. |

## Context

### Retryable error classification

Any task failure defaults to permanent so permanent bugs settle immediately with zero wasted retries.
Error traces carry a retryable flag that defaults to false and stays preserved when the error changes context to an outer domain error.
Workers pass the retryability flag when reporting a task failure so the durable store decides whether to schedule a retry or settle permanently.

### Task retry policies and deterministic backoff

A task or recurring schedule can carry a retry policy specifying:
- Maximum total execution attempts (at least `1` and at most the configured store cap).
- A backoff strategy: either a fixed delay in milliseconds or an exponential delay defined by an initial delay, a multiplier in basis points (at least `10_000`), and a maximum delay cap.
- Optional jitter in basis points (`0` to `10_000`).

The store computes every backoff delay with deterministic integer arithmetic and injected entropy, never floating-point math or global randomness.
Each task tracks its current attempt number (starting at `1`), maximum attempts, retry policy, and the payload of its most recent retryable failure.

When a worker reports a retryable failure while the current attempt is below maximum attempts and the computed next attempt timestamp is strictly before the promise deadline:
- The promise stays pending.
- The store sets the promise start time to the computed next attempt timestamp so claiming stays gated until backoff completes.
- The task unlocks, increments its fence, increments its attempt number by `1`, records the failure payload as its last error, and appends a retry-scheduled audit event.

When a worker reports a permanent failure, when attempts reach maximum attempts, or when the computed next attempt timestamp is at or after the promise deadline:
- The task and promise settle permanently as failed.
- Any waiting parent task unblocks according to parent-child rules.
- The store updates quarantine state for the promise's `(action name, action version, root scope)` key.

Lease expiry unlocks a task and increments its fence, but never increments the attempt counter and never counts as a retry or a quarantine failure.

### Per-scope adaptive quarantine

Quarantine tracks health independently for each `(action name, action version, root scope)` key so failures in one root scope never block another scope running the same action and version.
A quarantine policy defines:
- A failure threshold: consecutive terminal failures required to enter quarantine.
- A probe ratio: at full quarantine, admit 1 probe request out of every `N` requests.
- Recovery successes: the initial quarantine depth, decremented by `1` on each resolved probe until reaching zero.
- An optional sliding decay window in milliseconds for resetting stale consecutive failures.

Only terminal failures (failed or timed out) increment consecutive failures; intra-task retries and lease expiries never do.
A terminal resolved settlement in active state resets consecutive failures to zero.
When consecutive failures reach the threshold, the key enters quarantine at full depth, records a quarantine-entered audit event, and emits a quarantine-entered alert.

While a key is quarantined:
- Idempotent replays of an existing unique name still succeed and return the existing promise unchanged.
- For new creation requests, the store computes an effective probe interval proportional to the current quarantine depth relative to recovery successes.
- At most one probe promise runs in-flight for a quarantined key at any time.
- When no probe is in-flight and enough requests have arrived since the last probe, the store admits the request as the active probe.
- Otherwise, the store increments the rejection counters, emits a quarantine-rejected alert, and rejects the request as quarantined.

When the active probe settles:
- On resolved: quarantine depth decreases by `1` and consecutive failures reset to `0`. When depth reaches `0`, the key returns to active, records a quarantine-cleared audit event, and emits a quarantine-cleared alert.
- On failed or timed out: quarantine depth resets to full recovery successes, records a quarantine-relapsed audit event, and emits a quarantine-relapsed alert.
- On cancelled (including cascading descendant cancellation): the in-flight probe marker clears without changing quarantine depth so recovery does not stall.

Operators can inspect one quarantine record, list quarantine records with filters, and manually clear a quarantine via a signed request.
Manually clearing a quarantine resets the key to active with zero depth and emits a quarantine-cleared alert.

## Scope

### Entities

- **Retry policy**: the attempt cap, fixed or exponential backoff strategy, and jitter bounds attached to a task or schedule.
- **Quarantine policy**: the failure threshold, probe interval, recovery depth, and optional decay window protecting one `(action name, action version, root scope)` key.
- **Quarantine record**: the durable state, failure counter, quarantine depth, rejection counters, and active probe tracker for one key.
- **Quarantine alert**: an operational notification emitted when a key enters quarantine, rejects a request, relapses, or clears.

### Verbs

- Classify a task error as retryable or permanent and preserve that flag across context changes.
- Schedule a task retry through start-time backoff gating or settle permanently on exhaustion, permanent error, or deadline overflow.
- Track consecutive terminal failures per `(action name, action version, root scope)` key and transition between active and quarantined states.
- Gate new requests under quarantine with proportional 1-in-N probing while preserving idempotent replays.
- Inspect, list, and manually clear quarantine records.

## Laws

### Invariants

- Changing the context of an error trace always preserves its retryable flag.
- A task's attempt number starts at `1`, never exceeds its maximum attempts, and increments only when a retry is scheduled.
- A quarantine record has depth `0` if and only if its status is active.
- At most one probe promise runs in-flight for any quarantined `(action name, action version, root scope)` key at any time.

### Must have

- Every error not explicitly marked retryable must settle permanently with zero retries.
- Retry attempt caps, default quarantine policy, and quarantine list page sizes must come from configuration rather than hard-coded constants.

### Must do

- Compute backoff delays and jitter using deterministic integer basis-point math and injected entropy.
- Track quarantine independently by `(action name, action version, root scope)` so one failing scope never blocks another scope.
- Clear the in-flight probe marker on every terminal outcome including cancellation so a quarantined key never stalls.

### Must not

- Schedule a retry at or after the promise deadline; deadline overflow must settle permanently as failed.
- Increment task attempt counts or quarantine failure counts on lease expiry.
- Count intra-task retryable failures toward consecutive quarantine failures.

## Scenarios

```gherkin
Feature: Automatic task retries and scope quarantine

  Rule: Changing the context of an error trace always preserves its retryable flag

    Scenario: Error trace defaults to permanent and preserves retryable across context changes
      Given a plain domain error wrapped in an error trace
      When the caller checks whether the trace is retryable without marking it
      Then the trace reports permanent and its structured view reports retryable as false
      When the caller marks the error as retryable and changes its context to an outer error type
      Then the trace still reports retryable, its structured view reports retryable as true, and converting it to a task failure produces a retryable failure

  Rule: Every error not explicitly marked retryable must settle permanently with zero retries

    Scenario: Permanent failure settles immediately with zero retries even when max attempts is 3
      Given a task created with a retry policy of 3 maximum attempts and a 5-second fixed backoff
      When a worker locks the task and reports a permanent failure
      Then the promise settles immediately as failed on attempt 1 with zero retry-scheduled audit events

  Rule: Retryable failures reschedule through start-time gating with deterministic backoff while deadline overflow or exhaustion settles permanently

    Scenario: Retryable failure unlocks the task with exponential backoff, deterministic jitter, and a retry-scheduled audit event
      Given a durable store with server time at T0 and seeded entropy, and a task with 3 maximum attempts, exponential backoff (initial 1 second, 2x multiplier, 10-second cap), and 25% jitter
      When a worker reports a retryable failure on attempt 1
      Then the promise stays pending with start time equal to T0 plus the deterministic delay, the task unlocks with attempt 2 and incremented fence, last error holds the failure payload, and a retry-scheduled audit event is recorded
      When another worker attempts to lock the task before the start time
      Then the lock attempt fails as not ready yet
      When the clock advances to the start time and the worker locks and reports a retryable failure on attempt 2
      Then attempt becomes 3 with the second deterministic exponential delay

    Scenario: Retry exhaustion or deadline overflow settles permanently as failed
      Given a task on attempt 3 of 3 maximum attempts
      When a worker reports a retryable failure
      Then the promise settles permanently as failed and unblocks any waiting parent
      Given a task on attempt 1 of 3 maximum attempts whose next retry timestamp is at or after the promise deadline
      When a worker reports a retryable failure
      Then the promise settles permanently as failed instead of scheduling a retry past the deadline

    Scenario: Lease expiry does not increment attempt count
      Given a locked task on attempt 1 of 2 maximum attempts whose lease expires at T0 + 10 seconds
      When the clock advances to T0 + 10 seconds and lease expiry runs
      Then the task unlocks with incremented fence and attempt remains 1

  Rule: Quarantine tracks each action, version, and root scope independently and recovers gradually through probes

    Scenario: Quarantine enters after threshold terminal failures and ignores intra-task retries
      Given a quarantine policy with failure threshold 3, probe every 5 requests, and 3 recovery successes for action "charge" version "1.0.0"
      When 2 tasks in scope "tenant-a" each fail 2 retryable attempts before resolving on attempt 3
      Then quarantine remains active with 0 consecutive failures
      When 3 tasks in scope "tenant-a" reach terminal failure
      Then scope "tenant-a" enters quarantine at depth 3, records a quarantine-entered audit event, and emits an entered alert

    Scenario: Quarantine isolates only the failing root scope and preserves idempotent replays
      Given ("charge", "1.0.0", "tenant-a") is quarantined
      When a requester creates a new task for ("charge", "1.0.0", "tenant-b")
      Then the store creates the task without quarantine rejection
      When a requester replays an already-created unique name in ("charge", "1.0.0", "tenant-a")
      Then the store returns the existing promise unchanged

    Scenario: Quarantined key enforces proportional probing, relapses on probe failure, and clears after recovery successes
      Given ("charge", "1.0.0", "tenant-a") is quarantined with probe every 5 requests and 3 recovery successes
      When 4 new tasks arrive for ("charge", "1.0.0", "tenant-a")
      Then all 4 requests are rejected as quarantined and rejected alerts are emitted
      When the 5th request arrives
      Then the store admits it as the single in-flight probe
      When the probe settles as failed
      Then quarantine depth resets to 3, a quarantine-relapsed audit event is recorded, and a relapsed alert is emitted
      When subsequent probes resolve across 3 recovery steps
      Then the effective probe interval decreases proportionally as depth steps 3 -> 2 -> 1 -> 0, status returns to active, a quarantine-cleared audit event is recorded, and a cleared alert is emitted

    Scenario: Operator inspects, lists, and clears a quarantined scope
      Given ("charge", "1.0.0", "tenant-a") is quarantined
      When an operator queries the quarantine record and lists quarantined keys
      Then the store returns the active quarantine state and counters
      When an authorized operator submits a signed clear-quarantine request
      Then the key returns to active with depth 0 and emits a cleared alert
```
