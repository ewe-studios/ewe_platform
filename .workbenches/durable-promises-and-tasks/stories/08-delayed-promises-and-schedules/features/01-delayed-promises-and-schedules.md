# Feature: Delayed promises and recurring cron schedules

## Glossary

| Term | Definition |
| --- | --- |
| Coordinated Universal Time (UTC) | The global time standard used for all timestamps read from the server clock. |
| Daylight Saving Time (DST) | Seasonal regional clock transitions that skip one hour in spring and repeat one hour in autumn. |
| Effective start | The scheduled start timestamp of a delayed promise, or the current server time when no start time is set. |
| Internet Assigned Numbers Authority (IANA) | The registry that defines named regional timezones such as `America/New_York` and `Europe/London`. |
| Misfire | One or more scheduled fire timestamps that are at or before the current server time when a schedule tick runs. |
| Overlap | A state where a recurring schedule reaches its next fire time while its previous spawned promise is still pending. |
| Schedule | A durable recurring rule that spawns deterministic root tasks at matching cron timestamps. |

## Context

### Delayed promises

A requester can schedule a promise or task to become eligible for work at a future start timestamp instead of immediately.
A requester can specify either an absolute Coordinated Universal Time (UTC) start timestamp or a relative delay measured from the current server clock.
When a promise has a future start time, the store measures the maximum allowed deadline duration from the effective start rather than from the creation time.
For a task-backed delayed promise, the deadline must be strictly after the effective start.
For an immediate task with no future start time, the deadline must be strictly after the current server time.
When a non-detached child expands a waiting ancestor's deadline, the expansion respects the maximum deadline ceiling measured from each ancestor's effective start.

The start time is part of the signed creation request and the idempotency check.
Replaying a creation request with the same unique name and the same start time returns the existing promise.
Replaying a creation request with the same unique name and a different start time fails as a parameter conflict.

While the current server time is before a task's start time, workers cannot claim the task.
Polling for pending tasks skips any task whose start time is in the future.
Attempting to lock a task before its start time fails as not ready yet, leaves the task unchanged, and writes zero audit records.
The host does not push an immediate worker wakeup for a task whose start time is in the future.
Once the server clock reaches or passes the start time, polling and locking treat the task as claimable.

### Recurring cron schedules

A requester can create a durable recurring schedule identified by a unique lowercase name and a deterministic schedule identifier.
Each schedule stores a cron expression, a timezone, an action name, an action version, input data, metadata, a promise timeout, an overlap policy, a misfire policy, and the owner identity.
The schedule engine evaluates 5-field cron expressions, 6-field second-precision cron expressions, and standard macros (`@hourly`, `@daily`, `@weekly`, `@monthly`) with wildcards, lists, ranges, steps, and named months or weekdays.
Timezones support UTC, fixed offsets within `[-23:59, +23:59]`, and Internet Assigned Numbers Authority (IANA) regional names.
In regional timezones, a non-existent Daylight Saving Time (DST) spring-forward wall time skips to the next valid matching occurrence.
An ambiguous fall-back wall time fires once at the earliest UTC instant and never duplicates during the repeated hour.

Each schedule exists in one of three states: active, paused, or deleted.
Only the schedule owner can pause, resume, or soft-delete a schedule.
Pausing an active schedule clears its next run time so it does not fire while paused; pausing an already paused schedule succeeds idempotently.
Resuming a paused schedule computes the next run time strictly after the current server clock and never fires missed slots from the paused period.
Soft-deleting a schedule marks it deleted, clears its next run time, preserves all previously spawned promises and audit records, and rejects later pause or resume attempts.

### Deterministic firing, overlap, misfire, and wakeup coordination

When a schedule tick runs, the store evaluates all active schedules whose next run time is at or before the current server time.
The misfire policy controls how missed slots are selected:
- **Fire once** (default): spawns only the latest missed slot at or before the current server time, then advances the next run time to the next future slot.
- **Skip missed**: spawns zero tasks for missed slots and advances the next run time to the next future slot.
- **Catch up**: spawns missed slots in strict chronological order up to the configured per-tick catch-up cap, then advances the next run time to the next future slot.

Before spawning a task for a selected slot, the overlap policy controls what happens if the schedule's previous promise is still pending:
- **Skip** (default): skips spawning a new task, records the schedule as skipped, and advances the next run time.
- **Allow**: spawns a new concurrent task while the previous promise stays pending.
- **Cancel previous**: cancels the pending previous promise and cascades cancellation to its pending descendants, recording the overlap cancellation reason in the audit log, before spawning the new task.

Each fired slot creates a deterministic root task named `sched-<schedule-name>-<fire-timestamp>` with no future start delay and a deadline equal to the fire timestamp plus the schedule's promise timeout.
Because task creation is idempotent by unique name, concurrent or repeated ticks for the same fire timestamp produce at most one task and zero duplicates.
Each tick also reports all pending delayed tasks that have reached their start time and computes the exact next wakeup timestamp as the earliest upcoming active schedule run time or pending future task start time.

## Scope

### Entities

- **Delayed promise**: a promise or task with an optional future start timestamp that gates claiming until the server clock reaches that time.
- **Schedule**: a durable recurring definition that spawns deterministic root tasks according to a cron expression, timezone, overlap policy, and misfire policy.
- **Tick report**: the summary of fired promises, skipped schedules, cancelled previous promises, newly claimable delayed promises, and the next wakeup timestamp.

### Verbs

- Create a delayed promise or delayed task with an absolute start time or relative delay.
- Poll or lock a task subject to start-time gating.
- Create, inspect, list, pause, resume, and soft-delete a recurring schedule.
- Tick schedules to evaluate misfires, apply overlap policies, spawn deterministic tasks, detect ready delayed tasks, and compute the next wakeup time.

## Laws

### Invariants

- Every schedule identifier is deterministic and derived from the schedule's normalized lowercase unique name without global randomness.
- Paused and deleted schedules never have a scheduled next run time and never fire during a tick.
- The next wakeup timestamp reported by a tick always equals the earliest upcoming active schedule run time or pending future task start time, or none when neither exists.

### Must have

- Every promise deadline must stay at or below the effective start plus the configured maximum deadline duration, and every delayed task deadline must be strictly after its start time.
- Catch-up burst counts, schedule page sizes, deadline ceilings, and idle scheduler intervals must come from configuration rather than hard-coded constants.

### Must do

- Read time exclusively from the injected server clock for cron evaluation, claim gating, and schedule ticking.
- Spawn every scheduled run with the deterministic root name `sched-<schedule-name>-<fire-timestamp>` so racing ticks or duplicate alarms never create duplicate tasks.
- Enforce owner authorization on pause, resume, and soft-delete operations while preserving all historical promises and audit records on soft delete.

### Must not

- Allow polling or locking to claim a task while its start time is strictly after the current server time.
- Write audit records when an early lock attempt fails because the task is not ready yet.
- Fire missed slots from a paused period when an owner resumes a paused schedule.

## Scenarios

```gherkin
Feature: Delayed promises and recurring cron schedules

  Rule: Every promise deadline must stay at or below the effective start plus the configured maximum deadline duration, and every delayed task deadline must be strictly after its start time

    Scenario: Delayed task allows a 24-hour deadline measured from a start time 48 hours in the future
      Given a durable store with a 24-hour maximum deadline duration and server time at T0
      When a requester creates task "delayed-ok" with start time at T0 + 48 hours and deadline at T0 + 48 hours + 24 hours
      Then the store creates the task with start time equal to T0 + 48 hours
      When a requester creates task "delayed-too-long" with start time at T0 + 48 hours and deadline at T0 + 48 hours + 24 hours + 1 ms
      Then the store rejects the request as an invalid deadline
      When a requester creates task "delayed-bad-window" with start time at T0 + 48 hours and deadline at T0 + 48 hours
      Then the store rejects the request as an invalid deadline

    Scenario: Replaying a delayed task checks start time and rejects mismatches as a parameter conflict
      Given a created delayed task "delayed-idem" with start time at T0 + 60 seconds
      When a requester replays "delayed-idem" with the same start time
      Then the store returns the existing task unchanged
      When a requester replays "delayed-idem" with a different start time
      Then the store rejects the replay as a parameter conflict

    Scenario: Callers can schedule root and child tasks with relative delays or absolute start times
      Given a durable client with server time at T0
      When the caller schedules a root task with a 30-second relative delay and a child task with an absolute start time at T0 + 45 seconds
      Then the stored root promise has start time T0 + 30 seconds and the child promise has start time T0 + 45 seconds

  Rule: Neither polling nor locking may claim a task while its start time is strictly after the current server time

    Scenario: Polling skips future tasks and locking rejects early claims until start time arrives
      Given a created delayed task "delayed-gate" with start time at T0 + 60 seconds and deadline at T0 + 120 seconds
      When a worker polls for a pending task at T0
      Then no task is returned
      When the worker attempts to lock "delayed-gate" at T0
      Then the lock attempt fails as not ready yet with start time T0 + 60 seconds and writes zero audit records
      When the server clock advances to T0 + 60 seconds
      Then polling returns "delayed-gate" and locking succeeds

  Rule: Cron evaluation computes deterministic UTC fire times across standard formats, fixed offsets, and regional timezones

    Scenario: 5-field, 6-field, and macro cron expressions compute exact next UTC fire timestamps
      Given the deterministic cron evaluator with no global clock access
      When evaluating "*/15 * * * *" in "UTC", "30 */5 * * * *" in "+02:00", and "@daily" in "UTC"
      Then the evaluator returns the exact matching UTC millisecond timestamps for every expression

    Scenario: Regional timezones handle Daylight Saving Time spring-forward gaps and fall-back overlaps deterministically
      Given schedules "30 2 * * *" in "America/New_York" across spring-forward and "30 1 * * *" in "America/New_York" across fall-back
      When the next fire time is evaluated immediately before the spring-forward gap
      Then the evaluator skips the non-existent 02:30 local wall time and returns the next valid 02:30 local day
      When the next fire time is evaluated immediately before the fall-back overlap
      Then the evaluator returns the earliest UTC instant for 01:30 EDT and advances past the repeated 01:30 EST hour without firing twice

  Rule: Overlap policy controls behavior when the previous scheduled promise is still pending

    Scenario: Skip overlap policy skips firing while the previous promise stays pending
      Given an active schedule "ov-skip" with the skip overlap policy whose first fired promise is still pending
      When the server clock advances to the second slot and a schedule tick runs
      Then the tick spawns zero new tasks, records the schedule as skipped, and advances the next run time

    Scenario: Allow overlap policy spawns a concurrent task while the previous promise stays pending
      Given an active schedule "ov-allow" with the allow overlap policy whose first fired promise is still pending
      When the server clock advances to the second slot and a schedule tick runs
      Then the tick spawns a second task while the first promise stays pending

    Scenario: Cancel-previous overlap policy cancels the pending previous promise before spawning the new run
      Given an active schedule "ov-cancel" with the cancel-previous overlap policy whose first fired promise is still pending
      When the server clock advances to the second slot and a schedule tick runs
      Then the first promise transitions to rejected-cancelled with audit reason "overlap_cancel_previous" and the tick spawns the second task

  Rule: Misfire policy controls how missed slots fire when the clock jumps across multiple intervals

    Scenario: Fire-once misfire policy fires only the latest missed slot and advances to the next future slot
      Given an active every-minute schedule "mf-once" created at T0 with the fire-once misfire policy
      When the server clock jumps forward by 5 minutes and a schedule tick runs
      Then the tick spawns exactly 1 task for the T0 + 5m slot and sets the next run time to T0 + 6m

    Scenario: Skip-missed misfire policy spawns zero tasks and advances to the next future slot
      Given an active every-minute schedule "mf-skip" created at T0 with the skip-missed misfire policy
      When the server clock jumps forward by 5 minutes and a schedule tick runs
      Then the tick spawns 0 tasks and sets the next run time to T0 + 6m

    Scenario: Catch-up misfire policy fires missed slots in chronological order bounded by the configured catch-up cap
      Given a store with a maximum catch-up cap of 3 runs and an active every-minute schedule "mf-catchup" with catch-up limit 10
      When the server clock jumps forward by 5 minutes and a schedule tick runs
      Then the tick spawns exactly 3 tasks in strict chronological order and sets the next run time to T0 + 6m

  Rule: Schedule management enforces owner authorization, soft delete, zero-duplicate firing, and exact wakeup calculation

    Scenario: Only the schedule owner can pause, resume, or soft-delete a schedule
      Given a schedule "auth-sched" created by Owner 1
      When Owner 2 attempts to pause, resume, or soft-delete "auth-sched"
      Then the store rejects the request as unauthorized
      When Owner 1 pauses "auth-sched" and resumes it after 3 minutes pass
      Then pausing clears the next run time and resuming recomputes the next run time strictly after the current clock without firing paused slots
      When Owner 1 soft-deletes "auth-sched"
      Then the schedule becomes deleted, its next run time becomes none, and further pause or resume calls are rejected

    Scenario: Racing schedule ticks never create duplicate promises for the same fire slot
      Given an active schedule "race-sched" due at fire_ts
      When two concurrent or back-to-back schedule ticks evaluate the same fire_ts
      Then the store contains exactly one promise named "sched-race-sched-{fire_ts}"

    Scenario: Next wakeup timestamp returns the minimum of active schedule run times and pending delayed task start times
      Given an active schedule due at T0 + 120 seconds and a pending delayed task with start time at T0 + 45 seconds
      When a schedule tick runs at T0
      Then the reported next wakeup time equals T0 + 45 seconds
      When the clock advances to T0 + 45 seconds and a schedule tick runs
      Then the tick reports the delayed task as ready and sets the next wakeup time to T0 + 120 seconds
```
