# Data models for offscreen session and live variant loop

This document defines the domain data models for [Offscreen session and live variant loop](../../features/04-offscreen-session-and-live-variant-loop.md).
Owner approval is pending before technical exploration begins.
After owner approval, link this document from `plans/technicals/04-offscreen-session-and-live-variant-loop/core.md`.

## Model inventory

| Model | Purpose | Owner and source of truth | Related law or scenario |
| --- | --- | --- | --- |
| Offscreen session | Coordinates sequential WebAssembly (WASM) scan state per browser tab | Offscreen coordinator | L1, L2, I1, I2 |
| Staged message | Carries bounded query, reply, stage result, or cancellation | Offscreen protocol | L1, L2 |
| Variant wrapper | Manages preserved original view and arrived generated variants | Live driver | L3, I3 |
| Variant snapshot pair | Links immutable pre-variant snapshot A and post-variant snapshot B | Inspection evaluator | L4, I4 |

## Model definition for Offscreen session

An offscreen session uses a unique `session_id` per scan request from a browser `tab_id`.
Only one offscreen session globally holds `snapshot_loaded = true` in the WASM evaluator at any instant.
The offscreen coordinator creates it on scan start, queues it sequentially, and parks on content-script queries.
It deletes the session on completion, supersession, cancellation, or tab disconnect.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| session_id | Unique offscreen session identity | Nonempty string | Yes | None | Reject duplicates, empty, or null values |
| tab_id | Browser tab identity | Nonempty string or integer | Yes | None | Reject empty or null values |
| snapshot_loaded | Whether this session occupies the evaluator | Boolean (`true` or `false`) | No on creation | `false` | Enforce at most one `true` session globally |
| has_pending_callback | Whether a parked reply callback is active | Boolean (`true` or `false`) | No on creation | `false` | Must become `false` on cleanup |
| superseded | Whether a newer scan replaced this session | Boolean (`true` or `false`) | No on creation | `false` | Reject late replies when `true` |
| state | Session lifecycle state | Choice of `queued`, `evaluating`, `parked_for_query`, `completed`, `superseded`, `canceled`, or `failed` | No on creation | `queued` | Reject malformed snapshots immediately to `failed` |
| error_code | Error code on parse failure or disconnect | Nonempty string when `failed`; null otherwise | Conditional | `null` | Reject `failed` without `error_code` |

Missing optional flags default to `false` (and `state` to `queued`), while explicit null values fail validation.

- **Valid example**: `session_id = "off-5"`, `tab_id = 12`, `snapshot_loaded = true`, `has_pending_callback = true`, `superseded = false`, `state = "parked_for_query"`, `error_code = null`.
- **Rejected example**: Two concurrent sessions both hold `snapshot_loaded = true`, or a malformed snapshot enters `evaluating`. Coordinator enforces sequential queue and rejects malformed input immediately with `parse_error`, leaving the evaluator clean.

## Model definition for Staged message

A staged message uses the composite key `(session_id, sequence_number)` on the offscreen extension channel.
It is immutable once sent across the protocol boundary.
The offscreen coordinator and content script create staged messages in alternating ask-and-answer steps, and reject messages for closed or superseded sessions.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| message_id | Unique message identity | Nonempty string | Yes | None | Reject duplicates, empty, or null values |
| session_id | Owning offscreen session identity | Nonempty string | Yes | None | Reject unknown or deleted sessions cleanly |
| sequence_number | Per-session message order number | Integer >= 1, strictly increasing | Yes | None | Reject zero, negative, or out-of-order numbers |
| direction | Message travel direction | Choice of `host_to_content` or `content_to_host` | Yes | None | Reject unknown or null directions |
| message_kind | Protocol operation type | Choice of `start_scan`, `query_hit_test`, `query_image_load`, `query_pixel_read`, `continue_reply`, `stage_findings`, `stage_visual`, `complete`, `superseded`, `cancel`, or `error` | Yes | None | Reject unknown or null kinds |
| payload_bytes | Serialized message size in bytes | Integer >= 0 within configured cap | Yes | None | Reject oversized payloads before evaluator load |
| payload | Structured body matching `message_kind` | Valid structured payload | Yes | None | Reject malformed payloads with parse error |

Units: `payload_bytes` uses bytes bounded by the configured snapshot/message byte cap.
A `continue_reply` arriving for a `superseded` or deleted session fails cleanly without mutating any active scan.

- **Valid example**: `message_id = "msg-9"`, `session_id = "off-5"`, `sequence_number = 3`, `direction = "content_to_host"`, `message_kind = "continue_reply"`, `payload_bytes = 256`.
- **Rejected example**: `message_kind = "start_scan"` with oversized `payload_bytes` or `continue_reply` targeting a canceled `session_id`. Host rejects the message immediately and leaves active sessions untouched.

## Model definition for Variant wrapper

A variant wrapper uses a unique `wrapper_id` for one live development page session.
It preserves the original view markup alongside generated variants until the user accepts one variant or discards back to original.
The live driver creates it, updates `arrived_variant_count` and `active_variant_index` within arrived bounds, and records final `handled_status`.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| wrapper_id | Unique variant wrapper identity | Nonempty string | Yes | None | Reject duplicates, empty, or null values |
| session_id | Owning driver session identity | Nonempty string | Yes | None | Reject empty or null values |
| original_markup_preserved | Whether original view stays intact | Boolean (always `true` while `open`) | Yes | `true` | Reject `false` while `open` |
| expected_variant_count | Total expected candidate variants | Integer >= 1 | Yes | None | Reject zero, negative, or null values |
| arrived_variant_count | Count of variants currently mounted | Integer `0 <= n <= expected_variant_count` | No on creation | `0` | Reject values > `expected_variant_count` |
| active_variant_index | Currently visible variant (`0` = original) | Integer `0 <= i <= arrived_variant_count` | No on creation | `0` | Reject out-of-range step requests without mutating state |
| handled_status | Session settlement outcome | Choice of `open`, `accepted`, or `discarded` | No on creation | `open` | Prevent resurrection on reload once `accepted` or `discarded` |
| accepted_variant_index | Chosen variant when `accepted` | Integer `1 <= i <= arrived_variant_count` or null | Conditional | `null` | Reject `accepted` without valid index |

Stepping forward or backward outside `1..arrived_variant_count` fails cleanly without modifying `active_variant_index`, saved sessions, or visible stylesheets.

- **Valid example**: `wrapper_id = "vw-1"`, `session_id = "drv-2"`, `original_markup_preserved = true`, `expected_variant_count = 3`, `arrived_variant_count = 2`, `active_variant_index = 2`, `handled_status = "open"`, `accepted_variant_index = null`.
- **Rejected example**: Requesting `active_variant_index = 3` while `arrived_variant_count = 2`. Driver rejects the step, leaving `active_variant_index = 2` and visible stylesheet unchanged.

## Model definition for Variant snapshot pair

A variant snapshot pair uses a unique `pair_id` per before-and-after variant inspection comparison.
Snapshot A stays immutable forever; switching variants, accepting, or discarding never modifies snapshot A.
The inspection evaluator creates the pair on snapshot A capture, attaches snapshot B on variant capture, and verifies deterministic replay of snapshot A.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| pair_id | Unique comparison pair identity | Nonempty string | Yes | None | Reject duplicates, empty, or null values |
| wrapper_id | Reference to owning variant wrapper | Nonempty string matching a `VariantWrapper` | Yes | None | Reject unknown wrapper |
| snapshot_a_id | Immutable original-view snapshot reference | Nonempty string | Yes | None | Reject empty, null, or mutation of snapshot A |
| snapshot_b_id | Immutable variant-view snapshot reference | Nonempty string or null until switched | No at creation | `null` | Reject overwriting non-null `snapshot_b_id` |
| rule_settings_digest | Digest of explicit rule settings | Nonempty string | Yes | None | Reject empty or null digests |
| outcome_a_status | Original view evaluation verdict | Choice of `fail` or `advisory` | Yes | None | Reject `pass` on failing original baseline |
| outcome_b_status | Variant view evaluation verdict | Choice of `pass` or null before switch | No at creation | `null` | Reject invalid verdict values |
| replay_a_reproduced | Whether replay of snapshot A matched | Boolean (`true` or `false`) | No at creation | `false` | Must become `true` on deterministic replay check |

- **Valid example**: `pair_id = "vp-4"`, `wrapper_id = "vw-1"`, `snapshot_a_id = "orig-1"`, `snapshot_b_id = "var2-1"`, `rule_settings_digest = "cfg-1"`, `outcome_a_status = "fail"`, `outcome_b_status = "pass"`, `replay_a_reproduced = true`.
- **Rejected example**: Accepting variant 2 mutates `snapshot_a_id` so replay yields `pass`. Verification fails with snapshot-immutability error, invalidating comparison proof.

## Relationships and model diagram

```mermaid
erDiagram
    OffscreenSession ||--o{ StagedMessage : exchanges
    VariantWrapper ||--o{ VariantSnapshotPair : compares
```

One offscreen session exchanges one or more ordered staged messages with the content script.
One variant wrapper produces zero or more variant snapshot pairs comparing original snapshot A against selected variants.
Deleting an offscreen session on completion or disconnect frees its loaded snapshot and pending callback while keeping preserved snapshot pairs immutable.

## State transitions

`Staged message` is immutable once sent, and `Variant snapshot pair` keeps snapshot A immutable forever.

```mermaid
stateDiagram-v2
    [*] --> Queued : Receive valid bounded snapshot
    Queued --> Evaluating : Evaluator becomes free and loads snapshot
    Evaluating --> ParkedForQuery : Emit hit-test or pixel query
    ParkedForQuery --> Evaluating : Receive matching continue reply
    Evaluating --> Completed : Emit findings, visual stage, and complete
    Queued --> Superseded : Newer scan arrives for tab or session
    Evaluating --> Superseded : Newer scan arrives for tab or session
    ParkedForQuery --> Superseded : Newer scan arrives for tab or session
    Queued --> Canceled : Cancel or tab disconnect
    Evaluating --> Canceled : Cancel or tab disconnect
    ParkedForQuery --> Canceled : Cancel or tab disconnect
```

```mermaid
stateDiagram-v2
    [*] --> Open : Scaffold original wrapper and variants
    Open --> Open : Step within 1..arrived_variant_count
    Open --> Accepted : User accepts visible variant
    Open --> Discarded : User discards back to original view
```

Any transition to `Superseded`, `Canceled`, or `Completed` immediately clears `snapshot_loaded`, drops `has_pending_callback`, and removes the session entry.
Once a variant wrapper reaches `Accepted` or `Discarded`, page reloads read `handled_status` and do not resurrect the finished variant loop.

## Compatibility requirements

Extending the staged message protocol with new query types must preserve sequential single-snapshot occupancy in the offscreen evaluator.
Future variant generation changes must keep `handled_status` persistence and immutable original snapshot A replay intact.
Changing message size limits or queue timeouts requires explicit owner review.

## Owner approval

- **Reviewed revision**: Initial draft
- **Decision**: Pending owner review
- **Date**: Pending
- **Evidence**: Pending explicit owner approval before technical plan authoring
