# Feature: Offscreen session and live variant loop

## Context

An **offscreen session** executes rule evaluation inside a browser extension offscreen context where WebAssembly (WASM) runs safely.
A **staged message protocol** suspends evaluation to ask a content script for hit tests or pixels and resumes on each reply.
A **live variant loop** generates, mounts, and cycles candidate interface variants inside a live development page.
A **preserved snapshot** stores immutable measurements from an earlier variant or original view so replay reproduces exact findings.
See [Story 03](../STORY.md).

## Domain models

- **Offscreen session**: Identified by `session_id` for one browser `tab_id`. Tracks loaded-snapshot exclusivity, pending callbacks, supersession flag, and lifecycle state from queued through evaluating and parked queries to completed, superseded, canceled, or failed.
- **Staged message**: Keyed by `(session_id, sequence_number)`. Carries one bounded protocol query, reply, stage result, completion, supersession, cancellation, or error. Immutable once sent.
- **Variant wrapper**: Identified by `wrapper_id` for one development page session. Tracks preserved original markup, expected and arrived variant counts, active variant index, and handled status (`open`, `accepted`, or `discarded`).
- **Variant snapshot pair**: Identified by `pair_id`. Links immutable original-view snapshot A and post-variant snapshot B under one explicit rule settings digest. Preserves snapshot A unchanged for replay.

See [Data models for offscreen session and live variant loop](../plans/data-models/04-offscreen-session-and-live-variant-loop.md).

## Scenarios

```gherkin
Feature: Offscreen session and live variant loop

  Rule: The offscreen session evaluates bounded snapshots through staged ask-and-answer messages

    Scenario: Evaluate deterministic findings and visual contrast across staged offscreen messages
      Given a content script captures a bounded snapshot and starts an offscreen scan session
      When the offscreen evaluator requests hit tests, image loads, and pixel reads from the content script
      Then each staged query pauses cleanly until the matching continue message supplies the answer
      And the session emits findings stage results, visual stage results, and a completion message

    Scenario: Reject malformed or oversized snapshots and serialize concurrent tab scans
      Given two browser tabs start offscreen scan sessions concurrently or submit an invalid snapshot
      When the offscreen coordinator schedules incoming scan requests
      Then malformed snapshots fail immediately with a clear parse error
      And valid scans execute sequentially so only one loaded snapshot occupies the evaluator at once

  Rule: Superseded or disconnected offscreen sessions cancel active work and clean up state

    Scenario: Supersede an active offscreen session when a newer scan starts for the same session
      Given an offscreen session is currently parked waiting on a content-script answer
      When a newer scan request arrives for the same session or tab
      Then the coordinator marks the earlier session superseded and replies with a superseded status
      And late answers for the earlier session are rejected without corrupting the new scan

    Scenario: Clean up session state and loaded snapshots on cancellation or disconnect
      Given an active offscreen session holds a loaded snapshot and a pending callback
      When the caller cancels the session or the tab disconnects
      Then the offscreen host clears the loaded snapshot, drops pending callbacks, and deletes the session entry
      And later continue messages for that session fail cleanly

  Rule: The live variant loop scaffolds, cycles, and applies variants without mutating original state

    Scenario: Cycle arrived variants within valid bounds and reject out-of-range jumps
      Given a live driver session scaffolds an original view alongside generated variants
      And two of three expected variants have arrived in the document
      When the user steps forward, steps backward, or requests variant three before arrival
      Then valid steps between variant one and arrived variant two update the visible variant stylesheet
      And out-of-range requests return without mutating state, saved sessions, or visible variants

    Scenario: Accept a variant cleanly or discard back to the original view
      Given a live session displays a selected variant while keeping the original wrapper intact
      When the user accepts that variant or discards the session
      Then accepting confirms the selection and writes changes cleanly while discarding restores the original view
      And the session records handled status so page reloads do not resurrect finished variants

  Rule: Before-and-after variant comparisons preserve original snapshots for deterministic replay

    Scenario: Compare before and after variants while preserving the original snapshot for replay
      Given a live page shows a failing original view and I capture snapshot A before variant generation
      When I switch to a passing generated variant, capture snapshot B, and evaluate both snapshots
      Then snapshot B clears the original finding while snapshot A stays immutable
      And replaying snapshot A with its original settings reproduces the exact original finding
```

## Verbs (actions)

| Verb | Kind | Trigger | Effect |
| --- | --- | --- | --- |
| Start offscreen session | Behaviour | A content script sends a bounded snapshot to the offscreen host. | Queues the scan, loads the snapshot, and begins staged evaluation. |
| Resume staged query | Behaviour | The content script replies to a parked hit-test or pixel request. | Delivers the answer and resumes offscreen evaluation until the next stage or completion. |
| Cancel or supersede session | Behaviour | A newer scan starts, a tab closes, or cancellation arrives. | Marks old sessions superseded, releases callbacks, and clears loaded snapshots. |
| Cycle and settle variants | Behaviour | A user navigates variants, accepts one, or discards the session. | Updates variant visibility via stylesheets, writes accepted changes, or restores original markup. |
| Compare and replay snapshots | Behaviour | A caller inspects before and after variants across a live change. | Evaluates the new state while preserving original snapshots for exact replay. |

## Scope

This feature owns the offscreen extension scan protocol, session queuing, disconnect and supersession cleanup, live variant cycling, and snapshot preservation across variants.
It relies on bounded snapshot payloads from Feature 01, live probe answers from Feature 02, and overlay isolation from Feature 03.
It excludes low-level Document Object Model (DOM) serialization details and host-specific desktop or mobile window drivers.

### Data models

| Model | Data and rules | Who controls it |
| --- | --- | --- |
| Offscreen session | Tracks session identity, tab identity, pending response callback, parked promise, and superseded flag. | Offscreen coordinator |
| Staged message | Carries one query (hit test, image load, or pixel read), stage output, completion flag, or error. | Offscreen protocol |
| Variant wrapper | Holds the preserved original markup alongside numbered generated variant blocks for one session. | Live driver |
| Variant snapshot pair | Holds immutable before-variant snapshot A and after-variant snapshot B with explicit rule settings. | Inspection evaluator |

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Ordering | The offscreen session evaluates bounded snapshots through staged ask-and-answer messages. |
| L2 | Atomicity | Superseded or disconnected offscreen sessions cancel active work and clean up state. |
| L3 | Freeze | The live variant loop scaffolds, cycles, and applies variants without mutating original state. |
| L4 | Conservation | Before-and-after variant comparisons preserve original snapshots for deterministic replay. |

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | At most one loaded snapshot occupies the offscreen evaluator at any instant. |
| I2 | Superseded or canceled offscreen sessions never emit stale stage results or leak pending callbacks. |
| I3 | Cycling variants never navigates outside the count of currently arrived variants. |
| I4 | Generating, cycling, or accepting variants never overwrites or mutates previously saved snapshots. |
