# Feature: Server hooks, durable event streams, and paginated store streaming

## Glossary

| Term | Definition |
| --- | --- |
| Coordinated Universal Time (UTC) | The global time standard used for all timestamps and calendar day boundaries. |
| Dead-Letter Queue (DLQ) | A queryable view of terminal failed, timed-out, or cancelled promises for operator inspection. |
| Event stream | A durable, offset-resumable append-only stream of typed server events (audit, quarantine, or prefix lifecycle). |
| Prefix subscription | A hook subscription targeting a named durable stream fed by promise lifecycle events whose normalized name matches a segment-delimited prefix. |
| Server hook | An operator-attached extension that consumes durable event streams or runs background maintenance tasks (such as audit log pruning) against a server handle. |

## Context

### Paginated store streaming and audit-log pruning

Operators and hooks need bounded, lazy iteration over stored promises and audit logs without loading full tables into memory:
- **Paginated promise streaming**: lists bounded pages of promises filtered by UTC time window (on creation time), optional status, optional action name, optional case-insensitive root scope, and optional normalized ancestry group identifier, ordered deterministically by creation time ascending and then identifier ascending with opaque keyset cursors.
- **Paginated audit streaming**: lists bounded pages of audit events filtered by optional promise identifier, optional case-insensitive root scope, optional normalized ancestry group identifier, optional event type, and UTC time window (on occurrence time), ordered by strictly ascending audit sequence number after an optional cursor sequence.
- **Audit-log pruning**: deletes audit entries matching all records, an explicit list of audit entry identifiers (deleted in bounded configured batches), or a filter predicate, returning the exact count of deleted rows.
- Deleting audit logs never resets the monotonic audit sequence counter: any new audit event recorded after pruning (including after deleting all entries) always receives a sequence number strictly greater than every previously assigned sequence number.

### Server hooks and durable event streams

A promise server supports attaching low-level server hooks (which own their background lifecycle) and high-level stream event hooks (which resume from a persisted offset and process bounded batches of typed server events).
Hooks attach at most once per server instance; calling attach a second time fails as already attached.

When no hooks are attached to a server, mutations and schedule ticks incur zero hook overhead: no event streams are created, no audit-tail reads run, no prefix matching runs, and no events are serialized or appended.

Each hook declares explicit subscriptions from four kinds:
- **Audit stream**: subscribes to the standard `"audit"` durable event stream receiving new persisted audit events in sequence order starting from the attach-time high-water mark.
- **Quarantine stream**: subscribes to the standard `"quarantine"` durable event stream receiving quarantine alerts (including alerts triggered when a create request is rejected as quarantined).
- **Prefix stream**: subscribes to a caller-named durable stream fed by promise lifecycle events whose normalized unique name matches a valid segment-delimited prefix (such as `"orders.*"`, `"orders"`, or `"orders.eu::*"`).
- **Background only**: runs background work (such as streaming and pruning old audit logs) with no event stream subscription. Background-only subscriptions are permitted for low-level server hooks and rejected for stream event hooks.

Prefix subscriptions enforce strict validation:
- Empty prefixes, embedded whitespace, bare wildcards (`"*"`), separator-only prefixes, and reserved `"task::"` prefixes (including `"task::*"`) are rejected.
- Prefix stream names cannot collide with `"audit"` or `"quarantine"`.
- Matching is segment-delimited so bare `"orders"` matches `"orders"` and `"orders.100"` but never `"orders2"`, and `"orders.eu::*"` matches `"orders.eu::123"` but never `"orders.eu2::123"`.
- Multiple hooks may share one `(stream_name, prefix)` pair and receive fanned-out notifications; conflicting prefixes targeting the same stream name or exceeding the configured maximum number of prefix streams are rejected.

Each server mutation and schedule tick serializes audit-tail pumping so concurrent operations never duplicate or reorder events across the audit stream and matching prefix streams.
Routing prefix lifecycle events from newly persisted audit rows guarantees uniform coverage for direct mutations, cascaded child cancellations, deadline expiries, task retries, external triggers, and scheduled ticks.
Stream event hooks load their last saved offset on startup, read bounded batches when woken by event-driven notifications (with zero busy-spinning), advance their offset only after batch handling succeeds, retry after a configured error backoff when batch handling fails, and exit cleanly on shutdown.

## Scope

### Entities

- **Promise page and audit page**: keyset-paginated views over stored promises and audit events.
- **Audit delete filter**: selector to prune all audit logs, specific audit entry identifiers, or entries matching a stream filter.
- **Server event**: a typed audit event, quarantine alert, or scoped promise lifecycle event persisted to a durable event stream.
- **Server hook and stream event hook**: operator extensions attached to a promise server with explicit subscriptions and a read/prune server handle.

### Verbs

- Stream promises and audit logs lazily page by page with filters and keyset cursors.
- Prune audit log entries without resetting the monotonic audit sequence counter.
- Validate hook subscriptions, attach hooks once per server, and route audit, quarantine, and prefix-matched lifecycle events to separate durable streams.
- Resume stream event hooks from saved offsets, handle batches with retry backoff on failure, and stop hooks cleanly on shutdown.

## Laws

### Invariants

- Deleting audit log entries never resets or decreases the monotonic audit sequence number assigned to future audit events.
- When no hooks are attached to a server, mutations and schedule ticks create no event streams and perform zero hook event routing.
- Calling attach hooks more than once on the same server instance fails as already attached.
- A stream event hook advances its read offset if and only if its batch handler succeeds.

### Must have

- Notification queue capacity, maximum prefix stream count, default batch chunk and byte limits, error backoff duration, and audit deletion batch size must come from configuration rather than hard-coded constants.
- Prefix subscriptions must be explicit, non-empty, segment-delimited, and reject root wildcards and reserved `"task::"` prefixes.

### Must do

- Serialize audit-tail pumping across concurrent mutations and schedule ticks so events never duplicate or reorder.
- Deliver quarantine alerts to the quarantine event stream even when a create request fails as quarantined.
- Wake parked stream event hooks through event-driven queue readiness without busy-spinning or polling loops.

### Must not

- Buffer entire promise or audit tables in memory during lazy store streaming.
- Allow a prefix stream to reuse the reserved `"audit"` or `"quarantine"` stream names or bind conflicting prefixes to one stream name.
- Advance a hook's stream offset when its batch handler returns an error.

## Scenarios

```gherkin
Feature: Server hooks, durable event streams, and paginated store streaming

  Rule: Store streaming paginates promises and audit logs lazily and prunes audit logs without resetting sequence numbers

    Scenario: Stream promises page by page with date and status filters
      Given a durable store with 25 promises across two UTC dates and two statuses
      When a caller streams promises filtered by one UTC date, resolved status, and page size 4
      Then the stream yields only matching promises in ascending creation time and identifier order
      And each underlying store query fetches at most 4 items per page

    Scenario: Stream and prune audit logs without resetting sequence numbers
      Given a durable store with audit events across two root scopes and two ancestry groups
      When a caller streams audit logs filtered by ancestry group and settled event type
      Then only matching audit events are yielded in ascending sequence order
      When the caller deletes two specific audit entry identifiers
      Then deletion returns 2 and those two events no longer appear
      When the caller deletes audit logs matching one root scope
      Then only audit events for that root scope are removed and other scopes remain intact
      When the caller deletes all audit logs and creates a new promise
      Then the new audit event receives a sequence number strictly greater than all deleted sequence numbers

  Rule: Hook attachment validates subscriptions strictly and rejects duplicate attachment

    Scenario: Reject invalid prefix subscriptions and duplicate hook attachment
      Given a promise server with a hook subscribing to prefix "*", "task::*", or a prefix with embedded whitespace
      When hooks are attached
      Then attachment fails as an invalid subscription
      Given a promise server whose hooks already attached successfully
      When hooks are attached a second time
      Then attachment fails as already attached

  Rule: Attached hooks route audit, quarantine, and prefix lifecycle events to separate durable streams with offset resume

    Scenario: Route prefix, audit, and quarantine events to separate durable streams
      Given a quarantine alert bridge wired to both store and server
      And a promise server configured with separate durable streams for audit, quarantine, and prefix stream "orders-events" with prefix "orders.*"
      And stream event hooks attached to the audit stream, quarantine stream, and "orders-events" prefix stream
      When promises named "orders.100", "orders.eu::123", and "billing.200" are created, ticked, and settled or quarantined
      Then the "orders-events" hook receives lifecycle events only for "orders.100" and "orders.eu::123"
      And the "audit" hook receives new audit events in sequence order starting after the attach watermark
      And the "quarantine" hook receives quarantine alerts even when task creation fails as quarantined
      And the "orders-events" hook resumes from its saved offset without re-reading earlier events after re-attachment

    Scenario: Zero overhead when no hooks are attached
      Given a promise server with no registered hooks
      When promises are created, locked, ticked, and settled
      Then no durable event streams are created or appended to

    Scenario: Background-only hook streams and prunes old audit logs
      Given a low-level server hook subscribing as background-only
      When hooks are attached
      Then the hook receives a valid server handle
      And the hook streams old audit events and prunes them through audit deletion
```
