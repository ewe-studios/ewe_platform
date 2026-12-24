# Data models for live probe and visual contrast

This document defines the domain data models for [Live probe and visual contrast](../../features/02-live-probe-and-visual-contrast.md).
Owner approval is pending before technical exploration begins.
After owner approval, link this document from `plans/technicals/02-live-probe-and-visual-contrast/core.md`.

## Model inventory

| Model | Purpose | Owner and source of truth | Related law or scenario |
| --- | --- | --- | --- |
| Handle registry | Maps live elements to positive integer handles per scan | Live probe | L1, I1 |
| Hit-test record | Resolves viewport hit stacks and stylesheet checks across rounds | Live probe | L2, I2 |
| Visual sample | Captures real Red Green Blue Alpha (RGBA) pixels or explicit `unknown` reason | Visual-contrast adapter | L3, I3 |
| Cross-origin refusal | Records blocked cross-origin frame, stylesheet, or image reads | Live probe | L4, I4 |

## Model definition for Handle registry

A handle registry uses a unique `registry_id` per active scan on a loaded page.
It lives for one scan cycle and clears all handles and cached styles when reset before the next scan.
The live probe creates it, assigns deterministic handles >= 1 on query, returns an error sentinel on invalid selectors, and clears it on reset.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| registry_id | Unique registry instance identity | Nonempty string | Yes | None | Reject duplicates, empty, or null values |
| scan_id | Owning scan identity | Nonempty string | Yes | None | Reject empty or null values |
| null_handle | Reserved constant representing null | Integer (always `0`) | Yes | `0` | Reject any value other than `0` |
| error_sentinel | Dedicated sentinel for invalid selectors | Integer (always `-1`) | Yes | `-1` | Reject collision with `0` or positive handles |
| entry_count | Count of interned non-null elements | Integer >= 0 | No | `0` | Reject negative or explicit null values |
| state | Registry lifecycle state | Choice of `active` or `cleared` | No on creation | `active` | Reject lookups when `cleared` |

Handle `0` always means null, and handle `-1` always means selector error.
An invalid selector returns `-1` while keeping all existing positive handles and cached computed styles intact.

- **Valid example**: `registry_id = "reg-3"`, `scan_id = "scan-9"`, `null_handle = 0`, `error_sentinel = -1`, `entry_count = 42`, `state = "active"`.
- **Rejected example**: Assigning handle `0` to a non-null element, or clearing existing handles when an invalid selector arrives. Validation fails with handle-invariant error, and valid entries remain unchanged.

## Model definition for Hit-test record

A hit-test record uses the composite key `(scan_id, round_index, viewport_x, viewport_y)` during fixpoint evaluation.
Each record is immutable once answered in a probe round and maps hit targets back to snapshot element indices.
The live probe creates it on follow-up evaluator queries without mutating page layout, and removes any temporary stylesheet check properties immediately.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| query_id | Unique hit-test query identity | Nonempty string | Yes | None | Reject duplicates, empty, or null values |
| scan_id | Owning scan identity | Nonempty string | Yes | None | Reject empty or null values |
| round_index | Fixpoint round number | Integer >= 1 | Yes | None | Reject zero, negative, or unbounded loops |
| viewport_x | Target horizontal viewport coordinate | Finite number | Yes | None | Reject non-finite or null values |
| viewport_y | Target vertical viewport coordinate | Finite number | Yes | None | Reject non-finite or null values |
| top_element_index | Snapshot index of topmost hit element | Integer >= 0 or null | Conditional | `null` | Reject negative indices |
| hit_stack_indices | Ordered snapshot indices from front to back | List of integers >= 0 | No | `[]` | Reject negative indices or explicit null |
| status | Resolution verdict | Choice of `resolved`, `cross_origin_blocked`, or `unresolved` | Yes | None | Reject unknown or null status |

Units: `viewport_x` and `viewport_y` use Cascading Style Sheets (CSS) viewport pixels.
Follow-up queries terminate within a bounded fixpoint round limit.

- **Valid example**: `query_id = "ht-1"`, `scan_id = "scan-9"`, `round_index = 1`, `viewport_x = 120.5`, `viewport_y = 64.0`, `top_element_index = 14`, `hit_stack_indices = [14, 5, 1]`, `status = "resolved"`.
- **Rejected example**: `viewport_x = null`, `round_index = 0`. Probe query fails with invalid-hit-test-query error, leaving page layout and cached handles untouched.

## Model definition for Visual sample

A visual sample uses the composite key `(scan_id, candidate_point_id)` per visual-contrast measurement point.
It is immutable once the pixel adapter finishes sampling or records an unresolved reason.
The visual-contrast adapter creates it from real image and canvas pixels or composites translucent layers; rule evaluation reads it.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| sample_id | Unique visual sample identity | Nonempty string | Yes | None | Reject duplicates, empty, or null values |
| scan_id | Owning scan identity | Nonempty string | Yes | None | Reject empty or null values |
| candidate_point_id | Candidate sample point identity | Nonempty string | Yes | None | Reject empty or null values |
| rgba_red | Red channel value (`0..255`) | Integer `0..255` when `resolved`; null when `unknown` | Conditional | `null` | Reject out-of-range integers or guessed color on `unknown` |
| rgba_green | Green channel value (`0..255`) | Integer `0..255` when `resolved`; null when `unknown` | Conditional | `null` | Reject out-of-range integers or guessed color on `unknown` |
| rgba_blue | Blue channel value (`0..255`) | Integer `0..255` when `resolved`; null when `unknown` | Conditional | `null` | Reject out-of-range integers or guessed color on `unknown` |
| rgba_alpha | Alpha channel value (`0..255`) | Integer `0..255` when `resolved`; null when `unknown` | Conditional | `null` | Reject out-of-range integers |
| is_opaque_composite | Whether stack reached full opacity | Boolean (`true` or `false`) | Yes | None | Reject explicit null values |
| source_kind | Sampled background paint source | Choice of `solid_background`, `gradient`, `image`, `canvas`, `translucent_stack`, or `unreadable` | Yes | None | Reject null or unknown source kinds |
| status | Measurement outcome | Choice of `resolved` or `unknown` | Yes | None | Reject `resolved` when channels are null |
| unresolved_reason | Why pixel evidence is missing | Nonempty string when `unknown`; null when `resolved` | Conditional | `null` | Reject `unknown` without explicit reason |

Channel precision: each Red Green Blue Alpha (RGBA) component is an 8-bit integer (`0` to `255`).
Missing canvas contexts, unrasterizable vector artwork, and tainted canvases always record `status = "unknown"` without guessing a fallback color.

- **Valid example**: `sample_id = "vs-8"`, `scan_id = "scan-9"`, `candidate_point_id = "pt-1"`, `rgba_red = 24`, `rgba_green = 30`, `rgba_blue = 42`, `rgba_alpha = 255`, `is_opaque_composite = true`, `source_kind = "gradient"`, `status = "resolved"`, `unresolved_reason = null`.
- **Rejected example**: `source_kind = "unreadable"`, `status = "resolved"`, `rgba_red = 255` (guessed white). Validation fails with guessed-contrast-color error, and the contrast rule reports `unknown`.

## Model definition for Cross-origin refusal

A cross-origin refusal uses a unique `refusal_id` for each blocked cross-origin frame, stylesheet, or image read during a scan.
It is immutable once recorded.
The live probe creates it when encountering an unpermitted Cross-Origin Resource Sharing (CORS) boundary or cross-origin frame, and rule evaluation reads its `unknown` reason.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| refusal_id | Unique refusal record identity | Nonempty string | Yes | None | Reject duplicates, empty, or null values |
| scan_id | Owning scan identity | Nonempty string | Yes | None | Reject empty or null values |
| boundary_kind | Kind of cross-origin resource blocked | Choice of `frame`, `stylesheet`, or `image` | Yes | None | Reject null or unknown boundary kinds |
| target_origin | Blocked origin string | Nonempty string | Yes | None | Reject empty or null origins |
| unknown_reason | Explicit explanation for `unknown` finding | Nonempty string | Yes | None | Reject empty or null reasons |
| traversal_stopped | Whether probe stopped without bypass | Boolean (always `true`) | Yes | None | Reject `false` |

All fields are required with zero defaults and zero null values.

- **Valid example**: `refusal_id = "cor-2"`, `scan_id = "scan-9"`, `boundary_kind = "frame"`, `target_origin = "https://other.example"`, `unknown_reason = "Cross-origin frame boundary blocks child DOM inspection"`, `traversal_stopped = true`.
- **Rejected example**: `boundary_kind = "image"`, `unknown_reason = ""`, `traversal_stopped = false`. Refusal creation fails with invalid-refusal error, and cross-origin access remains blocked.

## Relationships and model diagram

```mermaid
erDiagram
    HandleRegistry ||--o{ HitTestRecord : resolves
    HandleRegistry ||--o{ VisualSample : samples
    HandleRegistry ||--o{ CrossOriginRefusal : records
```

One active handle registry scopes zero or more hit-test records, visual samples, and cross-origin refusals for the same `scan_id`.
Each child record references `scan_id`.
Resetting the handle registry clears live handles for the next scan while preserving finished sample and refusal findings.

## State transitions

`Hit-test record`, `Visual sample`, and `Cross-origin refusal` are immutable once created.

```mermaid
stateDiagram-v2
    [*] --> Active : Start scan and create registry
    Active --> Active : Intern handle >= 1 or return -1 on invalid selector
    Active --> Cleared : Reset registry between scans
    Cleared --> Active : Start next scan cleanly
```

An invalid selector query during `Active` returns `-1` without transitioning to `Cleared` or dropping cached entries.
Resetting the registry transitions `Active` to `Cleared` so zero prior handles leak into the next scan.

## Compatibility requirements

Handle `0` for null and `-1` for selector error must stay constant across all future browser probe adapters.
Adding new readable background types must preserve `status = "unknown"` with explicit reasons whenever CORS or missing canvas contexts block pixel reads.
Changing fixpoint round limits requires explicit owner clarification before changing convergence guarantees.

## Owner approval

- **Reviewed revision**: Initial draft
- **Decision**: Pending owner review
- **Date**: Pending
- **Evidence**: Pending explicit owner approval before technical plan authoring
