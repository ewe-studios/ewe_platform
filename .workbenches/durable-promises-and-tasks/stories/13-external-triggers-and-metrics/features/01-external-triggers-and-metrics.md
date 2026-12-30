# Feature: External-trigger promises and operational failure metrics

## Glossary

| Term | Definition |
| --- | --- |
| Coordinated Universal Time (UTC) | The global time standard used for all timestamps and calendar day boundaries. |
| Dead-Letter Queue (DLQ) | A queryable paginated view of terminal failed, timed-out, or cancelled promises for operator inspection. |
| International Organization for Standardization (ISO) | The standards body that defines the `YYYY-MM-DD` calendar date format (ISO-8601). |
| Trigger gate | A boolean flag on a pending promise that holds execution until an external trigger arrives or an optional fallback start time elapses. |
| Trigger inbox | A durable stream whose messages carry signed external trigger requests for waiting promises. |

## Context

### External-trigger promises and trigger inbox

A requester can schedule a promise or task with an external trigger gate enabled (`awaiting_trigger`).
Only scheduled (non-immediate) creation accepts a trigger gate; immediate execution rejects it as invalid configuration.
The trigger gate flag is part of the signed creation request and idempotency check so replaying the same unique name with a different trigger gate flag fails as a parameter conflict.

While a pending task is awaiting an external trigger and its optional fallback start time is absent or in the future:
- Worker polling skips the task.
- Attempting to lock the task fails as awaiting trigger (reporting the optional fallback start time).
- Schedule ticks include gated tasks with a fallback start time when reporting newly claimable delayed promises and computing the next wakeup time.

If a gated task has a fallback start time and the server clock reaches or passes it without an external trigger, the task becomes claimable automatically; claiming it clears the trigger gate while leaving the trigger timestamp and trigger payload absent.

An authorized actor can wake a gated promise by submitting a signed trigger request targeting the promise by identifier or case-insensitive unique name, with an optional typed trigger payload and an optional idempotency key:
- Triggering a waiting pending promise before its deadline clears the trigger gate, records the trigger payload and trigger timestamp, appends a promise-triggered audit event, wakes a matching worker when the task is immediately claimable, and exposes the trigger payload and trigger timestamp on the worker's task context.
- Replaying a trigger on an already-triggered promise with an identical payload succeeds idempotently as already triggered with no new audit event.
- Replaying a trigger on an already-triggered promise with a different payload fails as a parameter conflict.
- Triggering a promise that is not awaiting a trigger (never gated, already locked or blocked, or already claimed via fallback start) fails as not awaiting trigger.
- Triggering an already-settled promise fails as already settled; triggering a promise past its deadline expires it to timed out and fails as deadline expired.

A durable trigger inbox reader can tail a durable stream of signed trigger messages, deliver each trigger to the server in bounded batches, count newly triggered, duplicate, and rejected messages without halting on a single bad message, stop cleanly when the stream closes or stops, and park on event-driven stream readiness without busy-spinning.

### Operational metrics and Dead-Letter Queue

Operators can query operational health and failure metrics filtered by a Coordinated Universal Time (UTC) time window (all time, one UTC calendar date `YYYY-MM-DD`, or an explicit half-open `[start, end)` timestamp range), optional action name, optional root scope, and optional ancestry group identifier:
- Non-terminal counts (`pending`, `awaiting_trigger`, `locked`) filter by creation time.
- Terminal counts (`resolved`, `rejected_failed`, `rejected_timeout`, `rejected_cancelled`, `total_dead_letters`, and per-action failure breakdowns sorted ascending by action name) filter by settlement time.
- `total_dead_letters` equals `rejected_failed + rejected_timeout`.
- `active_quarantines` reports the live count of quarantined records matching the optional action name and root scope.

Operators can also list Dead-Letter Queue (DLQ) promises filtered by the same time window, action name, root scope, ancestry group identifier, and status inclusion flags (failed and timed-out included by default; cancelled excluded by default):
- Results include only settled promises and order deterministically by settlement time descending, then promise identifier descending.
- Page size is clamped by the configured store list limit, and opaque URL-safe keyset cursors paginate across pages with zero duplicates or gaps.
- Invalid dates (including pre-1970 dates), reversed ranges (`start >= end`), or malformed cursors fail as an invalid query.

## Scope

### Entities

- **Trigger gate**: the `awaiting_trigger` flag, optional `trigger_payload`, and optional `triggered_at` timestamp on a promise.
- **Trigger inbox**: a durable stream of signed trigger requests processed in bounded batches by a readiness-driven reader.
- **Operational metrics**: aggregated status counts, live active quarantine counts, total dead letters, and per-action failure counts.
- **Dead-letter page**: a keyset-paginated list of terminal failed, timed-out, or cancelled promises.

### Verbs

- Schedule a promise or task with an external trigger gate and optional fallback start time.
- Deliver a signed external trigger by promise identifier or unique name.
- Consume signed trigger messages from a durable trigger stream inbox without busy-spinning.
- Query operational health metrics by UTC date, time range, action name, root scope, or ancestry group.
- Paginate dead-letter promises deterministically by settlement time and identifier.

## Laws

### Invariants

- A gated task without an elapsed fallback start time is never returned by worker polling and always fails lock attempts as awaiting trigger.
- Replaying a trigger with an identical payload never appends a duplicate audit event and never alters the stored trigger timestamp.
- Operational metrics `total_dead_letters` always equals `rejected_failed + rejected_timeout`.
- Dead-letter pages always return settled promises in strict descending `(settled_at, id)` order with no duplicates or gaps across cursor pages.

### Must have

- Dead-letter page limits, trigger payload byte caps, inbox batch sizes, and fallback poll intervals must come from configuration rather than hard-coded constants.
- Every trigger request must be cryptographically signed and verified before mutating promise state.

### Must do

- Clear `awaiting_trigger` and leave `triggered_at` and `trigger_payload` absent when a worker claims a gated task after its fallback start time elapses.
- Register stream readiness callbacks before re-checking for empty pages so trigger inbox readers never suffer lost wakeups.
- Apply UTC time windows to creation time for non-terminal metrics and to settlement time for terminal metrics and dead-letter queries.

### Must not

- Allow immediate task execution with an external trigger gate enabled.
- Halt a trigger inbox reader when one message contains malformed JSON or a rejected trigger request.
- Busy-spin when waiting for new trigger inbox messages.

## Scenarios

```gherkin
Feature: External-trigger promises and operational failure metrics

  Rule: A gated task without an elapsed fallback start time waits until an authorized external trigger arrives

    Scenario: Gated task waits until an external trigger arrives
      Given a task scheduled with an external trigger gate and no fallback start time
      When a worker polls for pending tasks
      Then no task is returned
      And locking the task fails as awaiting trigger
      When an authorized actor triggers the promise with a JSON trigger payload
      Then the trigger succeeds and clears the trigger gate
      And the audit log records a promise-triggered event
      When a worker polls and locks the task
      Then the worker's task context exposes the delivered JSON trigger payload

    Scenario: Gated task with fallback start time runs automatically after start time elapses
      Given a task scheduled with an external trigger gate and a fallback start time 5 seconds in the future
      When the server clock advances by 2 seconds
      Then worker polling returns no task
      When the server clock advances past the fallback start time without an external trigger
      Then worker polling returns the task
      And the worker's task context reports no trigger payload

    Scenario: Duplicate trigger is idempotent and conflicting payload is rejected
      Given a gated promise that was already triggered with payload A
      When an actor triggers the promise again with payload A
      Then the store returns already triggered with no new audit event
      When an actor triggers the promise with payload B
      Then the store rejects the request as a parameter conflict

  Rule: A durable trigger inbox wakes waiting promises without busy-spinning

    Scenario: Trigger inbox reader unblocks waiting promises from a durable stream
      Given a pending task awaiting an external trigger
      And a trigger inbox reader attached to a durable stream
      When a producer appends a signed trigger message to the stream
      Then the reader wakes from stream readiness with zero spinning
      And the waiting promise becomes claimable with the stream trigger payload

  Rule: Operational metrics and dead-letter queries filter and paginate deterministically

    Scenario: Operational metrics aggregate counts by UTC date and action
      Given promises in pending, awaiting trigger, locked, resolved, failed, timed-out, and cancelled states
      And an active quarantine record for action "charge"
      When an operator queries operational metrics for today's UTC calendar date
      Then operational metrics report exact counts for every status
      And total dead letters equals failed plus timed-out
      And per-action failure counts appear in ascending action name order

    Scenario: Dead-letter listing paginates deterministically with cursors and limits
      Given 5 failed and timed-out promises settled at distinct timestamps
      When an operator lists dead letters with a limit of 2
      Then the first page returns the 2 most recently settled items in descending settlement time and identifier order
      And following the next cursor returns the remaining items with no duplicates or gaps
```
