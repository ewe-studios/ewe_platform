# Data models for in-page scan and presentation overlay

This document defines the domain data models for [In-page scan and presentation overlay](../../features/03-in-page-scan-and-overlay.md).
Owner approval is pending before technical exploration begins.
After owner approval, link this document from `plans/technicals/03-in-page-scan-and-overlay/core.md`.

## Model inventory

| Model | Purpose | Owner and source of truth | Related law or scenario |
| --- | --- | --- | --- |
| Scan generation | Tracks scan mode, state, and monotonic fencing counter | Scan coordinator | L1, I2 |
| Finding group | Pairs one target element with its ordered findings and active label | Scan coordinator | L1, I4 |
| Overlay marker | Renders isolated outline, cycling label, or page banner nodes | Presentation overlay | L2, L3, L4, I1, I3, I4 |
| Spotlight cutout | Renders even-odd viewport spotlight around one selected element | Presentation overlay | L2, L3, L4, I1, I3 |

## Model definition for Scan generation

A scan generation uses the composite key `(scan_key, generation_number)` for one active browser document.
Each new scan increments `generation_number` monotonically so stale asynchronous visual-contrast updates never apply to a newer scan.
The scan coordinator creates it when a scan starts, updates it on async completion or supersession, and deletes old generations when superseded.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| scan_key | Coordinator identity per document | Nonempty string | Yes | None | Reject empty or null values |
| generation_number | Monotonic scan counter | Integer >= 1, strictly increasing per `scan_key` | Yes | None | Reject stale or decreasing generation numbers |
| scan_mode | Execution timing mode | Choice of `synchronous` or `asynchronous` | Yes | None | Reject null or unknown scan modes |
| state | Scan lifecycle stage | Choice of `running`, `awaiting_visual`, `completed`, `superseded`, or `policy_blocked` | No on creation | `running` | Reject stale updates when `superseded` |
| policy_error | Error message when strict policy blocks scan | Nonempty string when `policy_blocked`; null otherwise | Conditional | `null` | Reject `policy_blocked` without explicit message |
| page_findings | Page-level serialized findings | List of serialized finding entries | No | `[]` | Reject explicit null values |

Strict Content Security Policy (CSP) blocks transition immediately to `policy_blocked` without mutating the Document Object Model (DOM).

- **Valid example**: `scan_key = "doc-1"`, `generation_number = 4`, `scan_mode = "asynchronous"`, `state = "awaiting_visual"`, `policy_error = null`, `page_findings = ["skipped-heading"]`.
- **Rejected example**: An async visual result for `generation_number = 3` arrives while `generation_number = 4` is active. The coordinator rejects the update as stale, leaving generation 4 overlays and findings unchanged.

## Model definition for Finding group

A finding group uses the composite key `(generation_number, target_element_key)` within one scan generation.
It exists for the lifetime of that generation and keeps findings preserved even when the presentation overlay is toggled off.
The scan coordinator creates it for elements with findings, merges async visual findings into it, and drops it when superseded or cleared.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| group_id | Unique finding group identity | Nonempty string | Yes | None | Reject duplicates, empty, or null values |
| generation_number | Owning scan generation number | Integer >= 1 matching `ScanGeneration` | Yes | None | Reject stale or unknown generation numbers |
| target_element_key | Key identifying the flagged element | Nonempty string | Yes | None | Reject empty or null keys |
| findings | Ordered rule findings on this element | Nonempty list of serialized finding entries | Yes | None | Reject empty or null lists |
| includes_visual_contrast | Whether async contrast findings merged | Boolean (`true` or `false`) | No | `false` | Reject explicit null values |
| active_label_index | Currently displayed cycling label index | Integer `0 <= i < findings.length` | No | `0` | Reject negative or out-of-range indices |

Toggling overlay visibility off never deletes or filters `findings`; it hides visual markers only.

- **Valid example**: `group_id = "fg-2"`, `generation_number = 4`, `target_element_key = "el-19"`, `findings = ["low-contrast", "small-target"]`, `includes_visual_contrast = true`, `active_label_index = 0`.
- **Rejected example**: `group_id = "fg-3"`, `active_label_index = 5` when `findings` has length `2`. Update fails with invalid-label-index error, keeping `active_label_index` unchanged.

## Model definition for Overlay marker

An overlay marker uses a unique `marker_id` and carries a mandatory dedicated exclusion prefix on its DOM attributes or classes.
It lives from overlay render until full removal, or toggles between `visible` and `hidden` without changing rule measurements.
The presentation overlay creates, repositions, toggles, and removes it; snapshot extraction strictly excludes every node carrying the exclusion prefix.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| marker_id | Unique overlay node identity | Nonempty string | Yes | None | Reject duplicates, empty, or null values |
| generation_number | Owning scan generation number | Integer >= 1 | Yes | None | Reject markers from `superseded` generations |
| marker_kind | Visual element category | Choice of `element_outline`, `cycling_label`, or `page_banner` | Yes | None | Reject unknown or null marker kinds |
| exclusion_prefix | Dedicated prefix marking overlay nodes | Fixed nonempty prefix string | Yes | None | Reject missing, empty, or non-matching prefix |
| mount_host_kind | Host container where marker mounts | Choice of `document_root` or `modal_top_layer` | Yes | None | Reject unknown or null host kinds |
| viewport_bounds | Viewport rectangle (`x`, `y`, `width`, `height`) | Four finite numbers (`width >= 0`, `height >= 0`) | Yes | None | Reject negative dimensions or null |
| visibility | Display state of the marker | Choice of `visible`, `hidden`, or `removed` | No on creation | `visible` | Reject updates after `removed` |

Units: `viewport_bounds` uses Cascading Style Sheets (CSS) viewport pixels so fixed ancestors and open modal dialogs position accurately.
Full removal deletes all marker nodes, injected stylesheets, hidden classes, and event listeners.

- **Valid example**: `marker_id = "ov-10"`, `generation_number = 4`, `marker_kind = "element_outline"`, `exclusion_prefix = "ewe-inspect-overlay-"`, `mount_host_kind = "modal_top_layer"`, `visibility = "visible"`.
- **Rejected example**: Creating a marker without `exclusion_prefix` or allowing it into raw HyperText Markup Language (HTML) capture. Validation fails with overlay-leak-violation error, aborting overlay mount.

## Model definition for Spotlight cutout

A spotlight cutout uses a unique `cutout_id` with at most one active spotlight per `ScanGeneration`.
It follows the visibility and full-removal lifecycle of the presentation overlay and stays excluded from snapshots and pattern checks.
The presentation overlay creates it on target hover or selection, updates bounds on scroll/modal change, and removes it on clear.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| cutout_id | Unique spotlight cutout identity | Nonempty string | Yes | None | Reject duplicates, empty, or null values |
| generation_number | Owning scan generation number | Integer >= 1 | Yes | None | Reject superseded generations |
| target_element_key | Highlighted element key | Nonempty string matching a `FindingGroup` | Yes | None | Reject unknown target element |
| exclusion_prefix | Dedicated prefix marking overlay backdrop | Fixed nonempty prefix string | Yes | None | Reject missing or empty prefix |
| clip_rule | Polygon fill rule for backdrop cutout | Choice of `evenodd` (always `evenodd`) | No | `evenodd` | Reject any value other than `evenodd` |
| cutout_bounds | Rounded viewport cutout (`x`, `y`, `width`, `height`, `radius`) | Five finite numbers (`width >= 0`, `height >= 0`, `radius >= 0`) | Yes | None | Reject negative dimensions or null |
| visibility | Display state of the spotlight | Choice of `visible`, `hidden`, or `removed` | No on creation | `visible` | Reject updates after `removed` |

Units: `cutout_bounds` dimensions and corner radius use CSS viewport pixels.

- **Valid example**: `cutout_id = "spot-1"`, `generation_number = 4`, `target_element_key = "el-19"`, `exclusion_prefix = "ewe-inspect-overlay-"`, `clip_rule = "evenodd"`, `visibility = "visible"`.
- **Rejected example**: `clip_rule = "nonzero"`, `cutout_bounds.radius = -4`. Spotlight creation fails with invalid-cutout error, leaving existing page visuals untouched.

## Relationships and model diagram

```mermaid
erDiagram
    ScanGeneration ||--o{ FindingGroup : produces
    ScanGeneration ||--o| SpotlightCutout : highlights
    FindingGroup ||--o{ OverlayMarker : renders
```

One scan generation owns zero or more finding groups and zero or one active spotlight cutout.
Each finding group renders zero or more overlay markers (outline and cycling labels), while page-level findings render a banner marker for the generation.
Advancing to a newer scan generation supersedes the previous generation and removes all its overlay markers and spotlight cutout.

## State transitions

```mermaid
stateDiagram-v2
    [*] --> Running : Start scan at generation N
    Running --> PolicyBlocked : Strict CSP blocks startup
    Running --> Completed : Synchronous scan finishes
    Running --> AwaitingVisual : Async scan awaits pixel samples
    AwaitingVisual --> Completed : Generation matches and visual results merge
    Running --> Superseded : Newer scan starts at N+1
    AwaitingVisual --> Superseded : Newer scan starts at N+1
```

```mermaid
stateDiagram-v2
    [*] --> Visible : Render overlay markers and spotlight
    Visible --> Hidden : Toggle visibility off
    Hidden --> Visible : Toggle visibility on immediately
    Visible --> Removed : Run full overlay removal
    Hidden --> Removed : Run full overlay removal
```

Stale async completions arriving for `Superseded` fail silently without rendering or posting results.
`Removed` deletes all DOM nodes, stylesheets, hidden classes, and listeners; toggling visibility between `Visible` and `Hidden` preserves all `FindingGroup` records intact.

## Compatibility requirements

Adding new overlay marker kinds must use the same `exclusion_prefix` filter in snapshot extraction and raw HTML cloning.
Future overlay styles or modal top-layer positioning updates must preserve identical rule thresholds and finding counts with or without the overlay mounted.
Changing how CSP block errors surface requires explicit owner review.

## Owner approval

- **Reviewed revision**: Initial draft
- **Decision**: Pending owner review
- **Date**: Pending
- **Evidence**: Pending explicit owner approval before technical plan authoring
