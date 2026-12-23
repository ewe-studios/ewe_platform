# Data models for asset loading, rest visibility, and runtime errors

Link to feature: [Asset loading, rest visibility, and runtime errors](../../features/02-asset-loading-rest-visibility-and-errors.md).

## Model inventory

| Model | Purpose | Owner and source of truth | Related law or scenario |
| --- | --- | --- | --- |
| Image source candidate | Captures one static `<img>` tag window, attribute values, and dynamic binding flags. | Static observer | L1, L4 |
| Page script error event | Stores one deduplicated load-time uncaught exception with source location, vendor, and class. | Browser load listener | L2, L4 |
| Reveal visibility tally | Aggregates direct UTF-16 visible, invisible, excluded, and unstarted-slider character counts. | Browser DOM observer | L3, L4 |
| Hidden root scroll probe | Tracks one scroll-tested hidden root element and whether scrolling revealed it. | Browser scroll prober | L3 |
| Runtime check verdict | Represents the final outcome, severity, findings, and surface applicability reason. | Rule evaluator | L1, L2, L3, L4 |

## Model definition for Image source candidate

Identity: `(snapshot_id, file_path, byte_offset)`. Unique per `<img>` start tag in a static source document.
Lifetime: Created during static HTML, SVG, or server markup scanning; immutable once stored.
Operations: `create`, `read`.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| file_extension | Target file extension for framework syntax | Nonempty string (for example `.html`, `.vue`, `.svelte`, `.astro`, `.jsx`, `.tsx`, `.js`) | Yes | `.html` | Reject empty extension without leading dot |
| tag_window_bytes | Scanned byte length of `<img` tag | Integer `1..=8192` | Yes | None | Stop scanning past 8192 bytes |
| has_dynamic_binding | Template expression, spread, or directive binds source | Boolean | Yes | `false` | When `true`, tag passes static check |
| has_usable_source | Any recognized source attribute (`src`, `srcset`, `ngSrc`, `data-src`, etc.) has non-empty non-`#` value | Boolean | Yes | `false` | Reject `true` if value is empty or `#` |
| src_present | Whether literal `src` attribute exists | Boolean | Yes | `false` | Drives `missing` flag in finding |
| src_value | Literal `src` attribute value if present | String or `null` | No | `null` | Must be `null` when `src_present` is `false` |

Units and precision: `tag_window_bytes` counts bytes up to `8192` (8 kilobytes).
Permission rules: Read-only to evaluator; created only by static observer.

- **Valid example**: `{ "file_extension": ".html", "tag_window_bytes": 14, "has_dynamic_binding": false, "has_usable_source": false, "src_present": true, "src_value": "#" }`
- **Rejected example**: `{ "file_extension": ".html", "tag_window_bytes": 14, "src_present": false, "src_value": "#" }` -> Validation error `inconsistent_src_state`: `src_value` must be `null` when `src_present` is `false`; candidate is rejected.

## Model definition for Page script error event

Identity: `(session_id, normalized_error_key)`. Deduplicated per session by normalized message key (`Uncaught (in promise)` treated equal to `Uncaught`).
Lifetime: Collected during browser load until cap (`50` unique errors); live-only origin, non-replayable as fresh execution.
Operations: `create`, `read`.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| arrival_index | Zero-based capture order | Integer `0..=49` | Yes | None | Reject arrivals at index >= 50 |
| message | First line trimmed, cut at 160 chars, with decoded React invariant suffix appended | Nonempty string | Yes | None | Reject empty message |
| source_frame | Top stack frame `at <fn>, <url>:<line>:<col>` or `at <url>:<line>:<col>` with URL <= 160 chars | String or `null` | No | `null` | Line and column must be >= 1 |
| error_class | Ordered classification bucket | Choice of `ad_tech`, `hydration_or_media`, `counted` | Yes | None | Reject unknown class |
| vendor_name | Matched ad-tech vendor name when `error_class` is `ad_tech` | Nonempty string or `null` | No | `null` | Required when `error_class` is `ad_tech` |
| replayable | Whether live error can be re-executed from static snapshot | Boolean | Yes | `false` | Must always be `false` |

Units and precision: Message cut and script Uniform Resource Locator (URL) cut are both `160` characters before React invariant decoding appends the explanation. Line and column numbers are one-based integers.
Permission rules: Only the pre-navigation browser session listener appends error events.

- **Valid example**: `{ "arrival_index": 0, "message": "Uncaught ReferenceError: missingAnalyticsQueue is not defined", "source_frame": "at eval, <anonymous>:3:1", "error_class": "counted", "vendor_name": null, "replayable": false }`
- **Rejected example**: `{ "arrival_index": 50, "message": "Uncaught Error: overflow", "error_class": "counted", "replayable": true }` -> Validation error `error_cap_and_replay_violation`: arrival index exceeds `50`-error cap and `replayable` cannot be `true`; event is not stored.

## Model definition for Reveal visibility tally

Identity: `(snapshot_id, viewport_width_px, viewport_height_px)`. Unique per post-reveal browser visibility pass.
Lifetime: Created once after reveal handlers run and optional scroll probing completes; immutable once stored.
Operations: `create`, `read`.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| total_chars | Counted UTF-16 characters across visible and invisible subtrees | Integer >= 0 | Yes | `0` | Must satisfy `total_chars >= hidden_chars` |
| hidden_chars | Counted UTF-16 characters remaining invisible after scroll probes | Integer >= 0 | Yes | `0` | Must be <= `total_chars` |
| excluded_chars | Characters skipped in excluded tags, closed containers, or parked clips | Integer >= 0 | Yes | `0` | Reject negative counts |
| unstarted_slider_chars | Characters inside unstarted slider containers | Integer >= 0 | Yes | `0` | Left out of `total_chars` and `hidden_chars` |
| hidden_samples | Up to 3 trimmed hidden text excerpts, max 40 UTF-16 units each | List of 0 to 3 strings | Yes | Empty list | Reject > 3 items or item > 40 UTF-16 units |
| unstarted_slider_samples | Up to 3 trimmed unstarted slider excerpts, max 40 UTF-16 units each | List of 0 to 3 strings | Yes | Empty list | Reject > 3 items or item > 40 UTF-16 units |

Units and precision: Character counts use 16-bit Unicode Transformation Format (UTF-16) code units after whitespace collapsing and trimming.
Permission rules: Produced by browser Document Object Model (DOM) observer; updated only by completed scroll probes before snapshot freeze.

- **Valid example**: `{ "total_chars": 300, "hidden_chars": 180, "excluded_chars": 45, "unstarted_slider_chars": 0, "hidden_samples": ["Sign up now and start reading"], "unstarted_slider_samples": [] }`
- **Rejected example**: `{ "total_chars": 120, "hidden_chars": 180, "hidden_samples": [] }` -> Validation error `hidden_exceeds_total`: `hidden_chars` cannot exceed `total_chars`; tally is rejected.

## Model definition for Hidden root scroll probe

Identity: `(snapshot_id, root_element_id)`. Unique per probed invisible root within a visibility pass (maximum `8` probes).
Lifetime: Created only when initial hidden share exceeds thresholds; finalized before page scrolls back to top.
Operations: `create`, `read`.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| root_element_id | Identifier of the largest invisible subtree root | Positive integer | Yes | None | Reject non-positive id |
| probe_rank | Rank by hidden character count | Integer `1..=8` | Yes | None | Reject rank > 8 |
| subtree_hidden_chars | Hidden UTF-16 characters under this root before probe | Integer >= 1 | Yes | None | Reject zero or negative count |
| elapsed_ms | Cumulative probe budget consumed at completion | Integer `0..=5000` | Yes | None | Stop probing past 5000 ms |
| revealed_on_scroll | Whether scrolling to center raised opacity above 0.02 and cleared hidden visibility | Boolean | Yes | `false` | Unreached or timed-out probes remain `false` |

Units and precision: `elapsed_ms` is integer milliseconds bounded by `5000`; maximum probes per pass is `8`.
Permission rules: Created and settled only by the browser scroll prober during live capture.

- **Valid example**: `{ "root_element_id": 88, "probe_rank": 1, "subtree_hidden_chars": 190, "elapsed_ms": 640, "revealed_on_scroll": true }`
- **Rejected example**: `{ "root_element_id": 99, "probe_rank": 9, "subtree_hidden_chars": 40, "elapsed_ms": 5120, "revealed_on_scroll": false }` -> Validation error `probe_limit_exceeded`: exceeds max `8` probes and `5000` ms budget; probe is not recorded.

## Model definition for Runtime check verdict

Identity: `(snapshot_id, check_id)`.
Lifetime: Created by rule evaluator; immutable once emitted.
Operations: `create`, `read`.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| check_id | Rule identifier | Choice of `broken-image`, `script-error`, `content-hidden-at-rest` | Yes | None | Reject unknown identifier |
| status | Evaluation status | Choice of `pass`, `advisory`, `fail`, `unknown`, `not-applicable` | Yes | None | Reject invalid status |
| severity | Outcome severity | Choice of `warning`, `error`, `advisory`, or `null` | No | `null` | Require `error` on `content-hidden-at-rest` fail or counted `script-error` |
| findings_count | Number of reported findings | Integer >= 0 | Yes | `0` | Max 3 per class for `script-error` |
| reason | Explanation for `unknown` or `not-applicable` | Nonempty string or `null` | No | `null` | Required when `status` is `unknown` or `not-applicable` |

Units and precision: Thresholds for `content-hidden-at-rest` require `total_chars >= 200`, `hidden_chars >= 150`, and `hidden_chars / total_chars > 0.3`.
Permission rules: Immutable output of rule evaluation.

- **Valid example**: `{ "check_id": "content-hidden-at-rest", "status": "fail", "severity": "error", "findings_count": 1, "reason": null }`
- **Rejected example**: `{ "check_id": "content-hidden-at-rest", "status": "fail", "severity": "warning", "findings_count": 1 }` -> Validation error `invalid_severity`: `content-hidden-at-rest` failures must have `error` severity; verdict is rejected.

## Relationships and model diagram

```mermaid
erDiagram
    ImageSourceCandidate }o--|| RuntimeCheckVerdict : feeds
    PageScriptErrorEvent }o--|| RuntimeCheckVerdict : feeds
    RevealVisibilityTally ||--o{ HiddenRootScrollProbe : refines
    RevealVisibilityTally ||--|| RuntimeCheckVerdict : feeds
```

`ImageSourceCandidate` records feed `broken-image` verdicts on static surfaces.
`PageScriptErrorEvent` records feed `script-error` verdicts on live browser sessions.
One `RevealVisibilityTally` owns zero to eight `HiddenRootScrollProbe` records and feeds one `content-hidden-at-rest` `RuntimeCheckVerdict`.
Removing a snapshot deletes all associated candidates, error events, visibility tallies, scroll probes, and verdicts.

## State transitions

```mermaid
stateDiagram-v2
    [*] --> Capturing
    Capturing --> Settled : Static scan or browser reveal finishes
    Capturing --> MissingEvidence : Listener absent or static surface for browser rule
    Settled --> Probing : Hidden share exceeds thresholds on browser
    Settled --> Evaluated : Thresholds pass or non-visibility rule
    Probing --> Evaluated : Up to 8 roots or 5000 ms reached
    MissingEvidence --> Evaluated : Unknown or not-applicable with reason
    Evaluated --> [*]
```

`PageScriptErrorEvent` records are live-only and remain immutable once the page load completes.
Replaying a saved snapshot reads stored events and tallies without triggering `Capturing` or `Probing` again.
Any validation failure during `Probing` or `Capturing` leaves the tally unmodified and records `unknown` with the failure reason.

## Compatibility requirements

Changes to ad-tech vendor tables, React recoverable hydration codes, or excluded container classes must preserve the per-class cap of `3` on `script-error` and the `200`/`150`/`0.3` character gates on `content-hidden-at-rest`.
Static `broken-image` findings must remain distinct from future live browser image-load checks so historical static snapshots keep identical results.

## Owner approval

- **Reviewed revision**: Initial draft
- **Decision**: Pending owner review
- **Date**: 2026-12-23
- **Evidence**: Pending owner sign-off
