# Feature: Flat ancestry group identifiers and ancestry snapshots

## Glossary

| Term | Definition |
| --- | --- |
| American Standard Code for Information Interchange (ASCII) | The 7-bit character set defining the allowed characters (`a-z`, `0-9`, `-`, `_`) for normalized ancestry group identifiers. |
| Ancestry group | A flat logical sequence of unique promises that share one normalized ancestry group identifier. |
| Ancestry snapshot | A pair of optional promises (`latest` and `latest_resolved`) representing the head of one ancestry group. |
| Coordinated Universal Time (UTC) | The global time standard used for all timestamps read from the server clock. |

## Context

### Flat ancestry group identifiers

A requester can attach an optional ancestry group identifier to a promise, task, or recurring schedule to group independent promises into a flat logical sequence (such as partition checkpoints or nightly rollups).
An ancestry group identifier is strictly flat with no hierarchy or nesting semantics.
Before storing or querying an ancestry group identifier, the store normalizes and validates it:
- Trim leading and trailing whitespace.
- Convert American Standard Code for Information Interchange (ASCII) letters to lowercase.
- Reject empty strings and strings exceeding the configured maximum byte length.
- Allow only lowercase ASCII letters, digits, hyphens, and underscores (`[a-z0-9_-]`), rejecting dots, slashes, colons, backslashes, spaces, and control characters.

Validation runs before quarantine checks so an invalid ancestry group identifier fails as invalid without incrementing quarantine rejection counters.
When a requester replays an existing unique name, the normalized ancestry group identifier must match the stored promise; a mismatch fails as a parameter conflict.
A recurring schedule with an ancestry group identifier copies that identifier onto every task it spawns.

### Ancestry snapshots, deterministic ordering, and self-exclusion

An ancestry snapshot reports two optional promises for a group:
- **Latest**: the most recently created promise in the group regardless of status (pending, resolved, or rejected), ordered by creation time descending and then canonical promise identifier descending.
- **Latest resolved**: the most recently settled resolved promise in the group, ordered by settlement time descending, then creation time descending, and then canonical promise identifier descending.

Ancestry snapshots are strictly read-only and never mutate expired pending promises.
When a promise or task is created with an ancestry group identifier, the creation outcome includes an ancestry snapshot excluding the returned promise itself:
- On fresh creation, the snapshot reports the latest prior promise and latest prior resolved promise in the group.
- On idempotent replay of an existing promise, the snapshot reports the current group head excluding the replayed promise itself (not a historical snapshot frozen at creation time).
- When no ancestry group identifier is set, the creation outcome carries no ancestry snapshot.

A running worker can also read the ancestry group identifier of its current task and query the current group head excluding its own promise identifier.
Any caller can query the current ancestry snapshot for a group, optionally excluding one promise identifier.

## Scope

### Entities

- **Ancestry group identifier**: a flat, trimmed, lowercase, URL-safe string tagging related promises and schedules.
- **Ancestry snapshot**: a read-only pair of optional promises (`latest` and `latest_resolved`) representing the head of an ancestry group.

### Verbs

- Normalize and validate an ancestry group identifier on creation and lookup.
- Attach an ancestry group identifier to a promise, task, or recurring schedule.
- Return a self-excluding ancestry snapshot on promise or task creation and replay.
- Query the current ancestry snapshot directly or from inside a running worker's task context.

## Laws

### Invariants

- A creation outcome includes an ancestry snapshot if and only if the promise has an ancestry group identifier.
- The `latest_resolved` entry in an ancestry snapshot is always absent or a promise in resolved status.
- Every stored ancestry group identifier is trimmed, lowercase, non-empty, within the configured maximum byte length, and restricted to `[a-z0-9_-]`.
- A running worker's ancestry lookup never returns its own promise in `latest` or `latest_resolved`.

### Must have

- The maximum byte length for an ancestry group identifier must come from configuration rather than a hard-coded constant.
- Replaying an existing unique name with a different normalized ancestry group identifier must fail as a parameter conflict.

### Must do

- Order `latest` deterministically by creation time descending then canonical identifier descending, and order `latest_resolved` by settlement time descending then creation time descending then canonical identifier descending.
- Exclude the returned or running promise from create-time snapshots and worker ancestry lookups.
- Propagate a recurring schedule's ancestry group identifier onto every task it spawns.

### Must not

- Mutate expired pending promises while computing an ancestry snapshot.
- Increment quarantine rejection counters when a creation request fails ancestry group identifier validation.
- Allow hierarchy separators (`.`, `/`, `:`, `\`) or whitespace inside a normalized ancestry group identifier.

## Scenarios

```gherkin
Feature: Flat ancestry group identifiers and ancestry snapshots

  Rule: Every stored ancestry group identifier is trimmed, lowercase, non-empty, within the configured maximum byte length, and restricted to [a-z0-9_-]

    Scenario: Ancestry group identifier trims whitespace and normalizes to lowercase
      Given a durable store with default configuration
      When a requester creates a promise with ancestry group identifier "  Stream-Orders_01  "
      Then the stored promise has ancestry group identifier "stream-orders_01"
      And querying the ancestry snapshot for "STREAM-ORDERS_01" returns that promise as latest

    Scenario: Invalid or nested ancestry group identifiers are rejected
      Given a durable store with a 64-byte ancestry group identifier limit
      When a requester creates a promise or queries a snapshot with "", "   ", "a/b", "a.b", "a:b", or a 65-byte identifier
      Then the store rejects the request as an invalid ancestry group identifier

    Scenario: Idempotent create rejects a mismatched ancestry group identifier as a parameter conflict
      Given an existing promise "commit-001" with ancestry group identifier "stream-a"
      When a requester replays creation of "commit-001" with ancestry group identifier "stream-b" or none
      Then the store rejects the replay as a parameter conflict

  Rule: Create-time ancestry snapshots exclude the returned promise and track both latest and latest resolved

    Scenario: First promise in an ancestry group receives an empty ancestry snapshot
      Given an empty durable store
      When a requester creates promise "offset-1" with ancestry group identifier "orders-p0"
      Then the creation outcome includes an ancestry snapshot with no latest and no latest resolved promise

    Scenario: Subsequent promises see the latest prior promise and the last resolved checkpoint
      Given promise "offset-1" in "orders-p0" created at T1 and resolved at T2 with offset 100
      And promise "offset-2" in "orders-p0" created at T3 and settled as failed at T4
      When a requester creates promise "offset-3" in "orders-p0" at T5
      Then the creation outcome reports latest as "offset-2" and latest resolved as "offset-1"
      And "offset-3" does not appear in its own create-time ancestry snapshot

    Scenario: Idempotent replay returns the current group head excluding the replayed promise itself
      Given promise "offset-1" in "orders-p0" resolved at T2
      And promise "offset-2" in "orders-p0" created at T3
      And promise "offset-3" in "orders-p0" created at T4 and resolved at T5
      When the requester replays creation of "offset-2" with identical parameters
      Then the replay returns the existing promise with latest equal to "offset-3" and latest resolved equal to "offset-3"
      And "offset-2" does not appear in the returned ancestry snapshot

    Scenario: Invalid ancestry group identifier fails before quarantine rejection and snapshots stay read-only
      Given a durable store with an active quarantine record and an expired pending promise in "orders-p0"
      When a requester creates a task with invalid ancestry group identifier "bad/group"
      Then the store rejects the request as an invalid ancestry group identifier without incrementing quarantine rejection counters
      And querying the ancestry snapshot for "orders-p0" does not mutate the expired pending promise

    Scenario: Same-millisecond promises break ties deterministically by canonical identifier
      Given two promises in "orders-p0" created at the exact same clock timestamp T1
      When a caller queries the ancestry snapshot for "orders-p0"
      Then latest equals the promise with the greater canonical identifier
      And when both resolve at the same timestamp T2, latest resolved equals the promise with the greater creation time then identifier

  Rule: Workers and recurring schedules expose the same ancestry grouping and self-excluding snapshot rules

    Scenario: Running worker reads prior checkpoint through its task context
      Given a resolved task "sync-1" in "ledger-sync" with result offset 42 and a pending task "sync-2" in "ledger-sync"
      When a worker executes "sync-2" and queries its ancestry snapshot
      Then the snapshot returns latest "sync-1" and latest resolved "sync-1" excluding "sync-2"

    Scenario: Recurring schedule propagates its ancestry group identifier to every spawned task
      Given an active recurring schedule with ancestry group identifier "nightly-rollup"
      When schedule ticks fire two consecutive scheduled runs
      Then each spawned task carries ancestry group identifier "nightly-rollup" and sees the prior run in that group
```
