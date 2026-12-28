# Data models for Overflow, clipping, and hit occlusion

Feature: [Overflow, clipping, and hit occlusion](../../features/03-overflow-clipping-and-hit-occlusion.md).

## Model inventory

| Model | Purpose | Owner and source of truth | Related law or scenario |
| --- | --- | --- | --- |
| ScrollerTrackSnapshot | Records scroller clip box, scroll extents, page insets, and card row edges at rest. | Browser observer | L1 |
| HitOcclusionProbe | Records victim text bounds, line-rect sample denominator, hit-stack answers, and occluder classification. | Browser observer | L2 |
| TextSpillRecord | Records horizontal content width, scroll width, painted box spill, and harm flags. | Browser observer | L3 |
| PopoverClipTrap | Records clipping ancestor, positioned popover child, escape delta or inset flags, and deferral status. | Surface observer | L4 |
| ContainmentOutcome | Records rule status, severity, findings, and `unknown` or `not-applicable` reasons. | Rule evaluator | L1, L2, L3, L4, L5 |

## Model definition for ScrollerTrackSnapshot

`ScrollerTrackSnapshot` captures one horizontal scroller and its card row (`snapshot_id` + `scroller_node_id`).
Created during browser snapshot capture, read by `edge-flush-cards`, immutable after creation.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| snapshot_id | Parent snapshot identity | Non-empty string | Yes | None | Reject unknown snapshot |
| scroller_node_id | Scrolling container element identity | Positive integer `>= 1` | Yes | None | Reject `0` or duplicate |
| client_width_px | Scroller inner content width in px | Finite number `> 0` | Yes | None | Reject `<= 0` |
| scroll_width_px | Scroller total horizontal scroll width in px | Finite number `>= 0` | Yes | None | Reject `< 0` |
| scroll_left_px | Horizontal scroll offset at capture in px | Finite number `>= 0` | Yes | `0.0` | Reject `< 0` |
| card_count | Count of qualifying card-shaped descendants | Integer `>= 0` | Yes | `0` | Reject `< 0` |
| worst_edge | Side with smallest gap (`left`, `right`, or `null`) | Choice of `left`, `right`, or `null` | No | `null` | Required non-null when `worst_gap_px` is set |
| worst_gap_px | Smallest card gap to clip edge in px | Finite number or `null` | No | `null` | Reject NaN or infinity |
| opposite_gutter_px | Gutter on opposite clip edge in px | Finite number or `null` | No | `null` | Reject NaN or infinity |

Valid example: `{"snapshot_id": "snap-06-03", "scroller_node_id": 12, "client_width_px": 360.0, "scroll_width_px": 412.0, "scroll_left_px": 0.0, "card_count": 2, "worst_edge": "right", "worst_gap_px": 0.0, "opposite_gutter_px": 16.0}`.
Rejected example: `{"snapshot_id": "snap-06-03", "scroller_node_id": 0, "client_width_px": -10.0}` fails with `InvalidScrollerSnapshot` (`scroller_node_id` must be `>= 1` and `client_width_px > 0`); snapshot stays unchanged.

## Model definition for HitOcclusionProbe

`HitOcclusionProbe` captures occlusion evidence for one victim text run (`snapshot_id` + `victim_node_id`).
Created by live hit-test rounds until fixpoint, read by `text-occlusion`, immutable once settled.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| snapshot_id | Parent snapshot identity | Non-empty string | Yes | None | Reject unknown snapshot |
| victim_node_id | Victim text run element identity | Positive integer `>= 1` | Yes | None | Reject `0` or duplicate |
| shape_kind | Occlusion shape tested | Choice of `probe`, `headline_overhang`, `inline_leak` | Yes | None | Reject unknown shape |
| sample_total | Kept probe points on text line rects | Integer `>= 0` | Conditional | `0` | Required `> 0` when `shape_kind` is `probe` |
| occluded_count | Probe points answered by qualifying occluders | Integer `>= 0` | Yes | `0` | Reject `> sample_total` when `shape_kind` is `probe` |
| occluder_kind | Dominant occluder category | Choice of `box`, `border`, `text`, `graphic`, `card`, `inline_fill`, `none` | Yes | `none` | Must match `shape_kind` rules |
| overhang_px | Headline overlap or inline fill overhang in px | Finite number `>= 0` or `null` | No | `null` | Reject `< 0` |
| in_drawn_mockup | Whether victim sits inside a drawn product mockup | Boolean | Yes | `false` | Reject non-boolean |

Valid example: `{"snapshot_id": "snap-06-03", "victim_node_id": 29, "shape_kind": "probe", "sample_total": 18, "occluded_count": 7, "occluder_kind": "box", "overhang_px": null, "in_drawn_mockup": false}`.
Rejected example: `{"snapshot_id": "snap-06-03", "victim_node_id": 29, "shape_kind": "probe", "sample_total": 10, "occluded_count": 12, "occluder_kind": "box"}` fails with `InvalidOcclusionProbe` (`occluded_count` exceeds `sample_total`); prior probe cache stays untouched.

## Model definition for TextSpillRecord

`TextSpillRecord` records horizontal overflow measurements for one element with direct text (`snapshot_id` + `node_id`).
Created during browser inspection, read by `text-overflow`, immutable after creation.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| snapshot_id | Parent snapshot identity | Non-empty string | Yes | None | Reject unknown snapshot |
| node_id | Overflowing element identity | Positive integer `>= 1` | Yes | None | Reject `0` or duplicate |
| path_kind | Detection path used | Choice of `scroll`, `painted_box`, `zero_width` | Yes | None | Reject unknown path |
| spill_px | Measured horizontal spill beyond box or container in px | Finite number `>= 0` | Yes | None | Reject `< 0` |
| font_size_px | Element font size in px | Finite number `> 0` | Yes | None | Reject `<= 0` |
| harms_by_clip | Whether a non-code clipping ancestor cuts the spill | Boolean | Yes | `false` | Reject non-boolean |
| harms_by_neighbor | Whether spill meets another box within `0.25` em | Boolean | Yes | `false` | Reject non-boolean |
| harms_by_viewport | Whether spill reaches viewport edge within `0.25` em | Boolean | Yes | `false` | Reject non-boolean |

Valid example: `{"snapshot_id": "snap-06-03", "node_id": 41, "path_kind": "scroll", "spill_px": 24.0, "font_size_px": 36.0, "harms_by_clip": true, "harms_by_neighbor": false, "harms_by_viewport": false}`.
Rejected example: `{"snapshot_id": "snap-06-03", "node_id": 41, "path_kind": "scroll", "spill_px": -4.0, "font_size_px": 0.0}` fails with `InvalidSpillRecord` (negative spill and non-positive font size); nothing is recorded.

## Model definition for PopoverClipTrap

`PopoverClipTrap` links one clipping container (`container_node_id`) to one positioned popover descendant (`child_node_id`).
Created on browser or static HTML captures, read by `clipped-overflow-container`, immutable.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| snapshot_id | Parent snapshot identity | Non-empty string | Yes | None | Reject unknown snapshot |
| container_node_id | Clipping container element identity | Positive integer `>= 1` | Yes | None | Reject `0` |
| child_node_id | Escaping positioned popover child identity | Positive integer `>= 1` | Yes | None | Reject equal to `container_node_id` |
| child_position | Positioned mode (`absolute` or `fixed`) | Choice of `absolute`, `fixed` | Yes | None | Reject other positions |
| clipped_axes | Which axes clip (`x`, `y`, or `both`) | Choice of `x`, `y`, `both` | Yes | None | Reject empty or `none` |
| escape_px | Measured pixel escape past clipped container axis, or `null` when static | Finite number or `null` | No | `null` | `null` triggers inset-property escape check |
| inset_implies_escape | Whether negative or `100%` inset implies escape on clipped axis | Boolean | Yes | `false` | Reject non-boolean |
| deferred_to_nearer | Whether nearer clip or intervening scroller owns the child | Boolean | Yes | `false` | Reject non-boolean |

Valid example: `{"snapshot_id": "snap-06-03", "container_node_id": 50, "child_node_id": 53, "child_position": "absolute", "clipped_axes": "both", "escape_px": 8.0, "inset_implies_escape": true, "deferred_to_nearer": false}`.
Rejected example: `{"snapshot_id": "snap-06-03", "container_node_id": 50, "child_node_id": 50, "child_position": "sticky"}` fails with `InvalidPopoverTrap` (`child_node_id` equals container and `sticky` is unsupported); trap list stays unchanged.

## Model definition for ContainmentOutcome

`ContainmentOutcome` holds the evaluation outcome for one `(snapshot_id, rule_id)` pair.
Created on evaluation completion, immutable, and deterministically replayable.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| snapshot_id | Evaluated snapshot identity | Non-empty string | Yes | None | Reject unknown snapshot |
| rule_id | Rule identifier | Choice of `edge-flush-cards`, `text-occlusion`, `text-overflow`, `clipped-overflow-container` | Yes | None | Reject unknown rule identifier |
| surface | Inspected surface kind | Choice of `browser`, `html`, `server`, `native` | Yes | None | Reject unknown surface |
| status | Evaluation status | Choice of `pass`, `fail`, `advisory`, `unknown`, `not-applicable` | Yes | None | Reject null or unknown status |
| finding_count | Count of reported findings | Integer `>= 0` | Yes | `0` | Must be `0` when `pass`, `unknown`, or `not-applicable` |
| reason | Mandatory explanation for `unknown` or `not-applicable` | Non-empty string or `null` | Conditional | `null` | Required non-empty when status is `unknown` or `not-applicable` |

Valid example: `{"snapshot_id": "snap-06-03", "rule_id": "clipped-overflow-container", "surface": "browser", "status": "advisory", "finding_count": 1, "reason": null}`.
Rejected example: `{"snapshot_id": "snap-06-03", "rule_id": "text-overflow", "surface": "server", "status": "unknown", "finding_count": 0, "reason": ""}` fails with `MissingOutcomeReason` (`reason` cannot be empty for `unknown`); no outcome is saved.

## Relationships and model diagram

```mermaid
erDiagram
    ScrollerTrackSnapshot }o--|| ContainmentOutcome : informs_flush_cards
    HitOcclusionProbe }o--|| ContainmentOutcome : informs_occlusion
    TextSpillRecord }o--|| ContainmentOutcome : informs_spill
    PopoverClipTrap }o--|| ContainmentOutcome : informs_clipped_popover
```

One browser snapshot may hold multiple `ScrollerTrackSnapshot`, `HitOcclusionProbe`, `TextSpillRecord`, and `PopoverClipTrap` records.
A static HTML snapshot may hold `PopoverClipTrap` records (with `escape_px` set to `null`), while `edge-flush-cards`, `text-occlusion`, and `text-overflow` produce `ContainmentOutcome` records with `not-applicable` status.
Deleting a snapshot clears all associated records atomically.

## State transitions

All records in this feature are immutable once captured.
`HitOcclusionProbe` moves through probe rounds until the fixpoint loop resolves all hit stacks.

```mermaid
stateDiagram-v2
    [*] --> LineRectsReady : Build probe grid
    LineRectsReady --> ProbingHitStack : Request live hit test
    ProbingHitStack --> ProbingHitStack : Collect next point answer
    ProbingHitStack --> Settled : All points answered
    Settled --> MockupAdvisory : Covered and inside mockup
    Settled --> OcclusionFail : Covered >= threshold outside mockup
    Settled --> OcclusionClear : Below threshold or exempted
```

If a live probe session disconnects before `Settled`, the probe stops without emitting a pass and records `unknown` with the disconnect reason.
Replaying a `Settled` snapshot reproduces `MockupAdvisory`, `OcclusionFail`, or `OcclusionClear` identically.

## Compatibility requirements

- Adding new intentional-viewport ident tokens or scroller arrow exemptions must preserve existing `ScrollerTrackSnapshot` and `PopoverClipTrap` schemas without breaking saved snapshots.
- Any change to the 8 px flush threshold, 0.30/0.45 occlusion ratios, 16 px spill floor, or 2 px escape threshold requires explicit rule-setting versioning for deterministic replay.

## Owner approval

- Revision: Initial draft (23 December 2026)
- Decision: Pending owner review
- Evidence: Pending explicit owner approval before technical planning
