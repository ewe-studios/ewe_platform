# Data models for Card, label, and composition patterns

Feature: [Card, label, and composition patterns](../../features/01-card-label-and-composition-patterns.md).

## Model inventory

| Model | Purpose | Owner and source of truth | Related law or scenario |
| --- | --- | --- | --- |
| CompositionNode | Stores one inspected element's tag, box geometry, style properties, and ancestry links. | Surface observer | L1, L2, L3, L4, L5 |
| CardSurfaceProbe | Stores resolved opaque background color and text sanity check beneath a candidate box. | Surface observer | L1 |
| LabelTypographySample | Stores resolved heading and preceding-label metrics for eyebrow, kicker, and index checks. | Surface observer | L2, L3, L4, L5 |
| PageSectionIndexTally | Aggregates valid numeric section-label candidates and distinct parsed indexes for one page. | Rule evaluator | L5 |
| CompositionRuleOutcome | Records final rule status, severity, findings, and missing-evidence reasons. | Rule evaluator | L1, L2, L3, L4, L5, L6 |

## Model definition for CompositionNode

`CompositionNode` identifies one captured element within a single immutable snapshot (`snapshot_id` + `node_id`).
Created once during snapshot capture, read during evaluation, never mutated, and discarded when the snapshot is released.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| snapshot_id | Parent snapshot identity | Non-empty string | Yes | None | Reject empty or unknown snapshot |
| node_id | Element identity within snapshot | Positive integer `>= 1` | Yes | None | Reject `0` or duplicate `node_id` |
| tag_name | Lowercased element tag | Non-empty ASCII string | Yes | None | Reject empty or null |
| bounds_px | Border-box rectangle (`x`, `y`, `width`, `height` in px) | Finite 4-tuple or `null` when static | No | `null` | Reject negative width or height; missing means unmeasured |
| corner_radii_px | Four corner radii `[tl, tr, br, bl]` in px | Four numbers `>= 0` or `null` | No | `null` | Reject negative radii; `null` keeps far-corner checks unknown-safe |
| border_widths_px | Four border widths `[top, right, bottom, left]` in px | Four finite numbers `>= 0` | Yes | None | Reject negative or non-finite values |
| shadow_count | Count of shadow layers with alpha `>= 0.05` and nonzero geometry | Integer `>= 0` | Yes | `0` | Reject negative integer |
| direct_text_units | Length of direct text in UTF-16 code units | Integer `>= 0` | Yes | `0` | Reject negative integer |
| in_drawn_mockup | Whether structural mockup detectors match an ancestor or self | Boolean | Yes | `false` | Reject non-boolean or null |

Missing `bounds_px` means the capture came from a static surface; explicit `null` means layout failed to measure a box.
Only the snapshot observer creates `CompositionNode` records; evaluators have read-only access.

Valid example: `{"snapshot_id": "snap-06-01", "node_id": 14, "tag_name": "div", "bounds_px": [40.0, 120.0, 320.0, 180.0], "corner_radii_px": [12.0, 12.0, 12.0, 12.0], "border_widths_px": [1.0, 1.0, 1.0, 1.0], "shadow_count": 1, "direct_text_units": 42, "in_drawn_mockup": false}`.
Rejected example: `{"snapshot_id": "snap-06-01", "node_id": 0, "tag_name": "div", "bounds_px": [0, 0, -10.0, 40.0]}` fails with `InvalidNodeGeometry` (`node_id` must be `>= 1` and width `>= 0`); the snapshot remains unchanged.

## Model definition for CardSurfaceProbe

`CardSurfaceProbe` identifies the resolved surface color behind a candidate `CompositionNode` (`snapshot_id` + `node_id`).
Created on demand during card evaluation, cached per snapshot node, never mutated after creation, and cleared with the snapshot.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| snapshot_id | Parent snapshot identity | Non-empty string | Yes | None | Reject unknown snapshot |
| node_id | Target candidate element | Positive integer `>= 1` | Yes | None | Reject unknown `node_id` |
| surface_rgba | Resolved opaque surface behind box | Four integers `0..255` (`r`, `g`, `b`, `a=255`) or `null` | No | `null` | Reject out-of-range channels; `null` indicates gradient or image ancestor |
| text_sanity_ok | Whether sampled text reads at `>= 3.0` contrast on `surface_rgba` | Boolean | Yes | `false` | Must be `false` when `surface_rgba` is `null` |
| fill_channel_delta | Maximum channel delta between own composited fill and `surface_rgba` | Finite number `>= 0` or `null` | No | `null` | Reject negative value |

`null` `surface_rgba` signals an unreadable surface (gradient, image, or dark default scheme) rather than transparent black.

Valid example: `{"snapshot_id": "snap-06-01", "node_id": 14, "surface_rgba": [248, 250, 252, 255], "text_sanity_ok": true, "fill_channel_delta": 7.0}`.
Rejected example: `{"snapshot_id": "snap-06-01", "node_id": 14, "surface_rgba": null, "text_sanity_ok": true}` fails with `InconsistentSurfaceProbe` (`text_sanity_ok` cannot be `true` when `surface_rgba` is `null`); prior cached probe stays unchanged.

## Model definition for LabelTypographySample

`LabelTypographySample` binds one heading element (`heading_node_id`) to its preceding candidate label (`label_node_id`) within a snapshot.
Created during sibling/wrapper traversal, read by `icon-tile-stack`, `hero-eyebrow-chip`, `kicker-above-heading`, and `numbered-section-labels`, never modified once built.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| snapshot_id | Parent snapshot identity | Non-empty string | Yes | None | Reject unknown snapshot |
| heading_node_id | Target heading or card-title element | Positive integer `>= 1` | Yes | None | Reject unknown node |
| heading_level | Heading level or `null` for card title | Integer `1..6` or `null` | No | `null` | Reject integers outside `1..6` |
| heading_font_px | Computed or declared heading font size in px | Finite number `> 0` or `null` | No | `null` | Reject `<= 0`; `null` yields `unknown` on size-gated rules |
| label_node_id | Preceding sibling or wrapper-resolved label | Positive integer `>= 1` | Yes | None | Reject equal to `heading_node_id` |
| label_font_px | Label font size in px | Finite number `> 0` or `null` | No | `null` | Reject `<= 0` |
| letter_spacing_px | Resolved label letter spacing in px | Finite number or `null` | No | `null` | `null` prevents tracked-caps proof |
| font_weight | Numeric weight (`100..1000`) | Finite number `100..1000` | Yes | `400.0` | Reject values outside `100..1000` |
| uppercase_or_small_caps | Whether case is uppercase, all-caps, or small-caps | Boolean | Yes | `false` | Reject non-boolean |
| has_accent_color | Whether label color passes accent chroma threshold | Boolean | Yes | `false` | Reject non-boolean |
| has_accent_dash_pseudo | Whether `::before` or `::after` paints a chromatic dash | Boolean | Yes | `false` | Reject non-boolean |
| wrapper_climb_depth | Wrapper levels climbed (`0..4`) | Integer `0..4` | Yes | `0` | Reject `< 0` or `> 4` |

Valid example: `{"snapshot_id": "snap-06-01", "heading_node_id": 20, "heading_level": 1, "heading_font_px": 64.0, "label_node_id": 19, "label_font_px": 12.0, "letter_spacing_px": 1.8, "font_weight": 600.0, "uppercase_or_small_caps": true, "has_accent_color": false, "has_accent_dash_pseudo": false, "wrapper_climb_depth": 0}`.
Rejected example: `{"snapshot_id": "snap-06-01", "heading_node_id": 20, "heading_level": 7, "label_node_id": 20}` fails with `InvalidHeadingSample` (`heading_level` out of `1..6` and `label_node_id` equals `heading_node_id`); no sample is stored.

## Model definition for PageSectionIndexTally

`PageSectionIndexTally` aggregates qualifying `numbered-section-labels` candidates per snapshot (`snapshot_id`).
Created once per snapshot scan, updated monotonically while collecting candidates, and finalized before emitting findings.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| snapshot_id | Parent snapshot identity | Non-empty string | Yes | None | Reject unknown snapshot |
| candidate_node_ids | Ordered qualifying label node IDs | List of positive integers | Yes | `[]` | Reject duplicates |
| parsed_indexes | Parsed numeric index (`0..40`) per candidate | List of integers `0..40` | Yes | `[]` | Length must equal `candidate_node_ids`; reject `> 40` |
| distinct_index_count | Count of distinct values in `parsed_indexes` | Integer `>= 0` | Yes | `0` | Must equal unique count of `parsed_indexes` |
| hash_ranked_dropped | Whether uniform `#N Word` ranked candidates were removed | Boolean | Yes | `false` | Reject non-boolean |

Valid example: `{"snapshot_id": "snap-06-01", "candidate_node_ids": [31, 45], "parsed_indexes": [1, 2], "distinct_index_count": 2, "hash_ranked_dropped": false}`.
Rejected example: `{"snapshot_id": "snap-06-01", "candidate_node_ids": [31, 45], "parsed_indexes": [1, 41], "distinct_index_count": 2}` fails with `IndexOutOfRange` (index `41` exceeds cap `40`); tally stays unmodified.

## Model definition for CompositionRuleOutcome

`CompositionRuleOutcome` holds the evaluation result for one `(snapshot_id, rule_id)` pair.
Created on evaluation completion, immutable thereafter, and reproducible under replay.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| snapshot_id | Evaluated snapshot identity | Non-empty string | Yes | None | Reject unknown snapshot |
| rule_id | Rule identifier | Choice of `nested-cards`, `icon-tile-stack`, `hero-eyebrow-chip`, `kicker-above-heading`, `numbered-section-labels` | Yes | None | Reject unknown rule identifier |
| surface | Inspected surface kind | Choice of `browser`, `html`, `server`, `native` | Yes | None | Reject unknown surface |
| status | Evaluation status | Choice of `pass`, `fail`, `advisory`, `unknown`, `not-applicable` | Yes | None | Reject null or unknown status |
| finding_count | Count of reported findings | Integer `>= 0` | Yes | `0` | Must be `0` when status is `pass`, `unknown`, or `not-applicable` |
| reason | Mandatory explanation for `unknown` or `not-applicable` | Non-empty string or `null` | Conditional | `null` | Required non-empty when status is `unknown` or `not-applicable` |

Valid example: `{"snapshot_id": "snap-06-01", "rule_id": "numbered-section-labels", "surface": "browser", "status": "advisory", "finding_count": 2, "reason": null}`.
Rejected example: `{"snapshot_id": "snap-06-01", "rule_id": "nested-cards", "surface": "server", "status": "unknown", "finding_count": 0, "reason": null}` fails with `MissingOutcomeReason` (`unknown` requires a non-empty `reason`); no outcome is persisted.

## Relationships and model diagram

```mermaid
erDiagram
    CompositionNode ||--o| CardSurfaceProbe : resolves_surface
    CompositionNode ||--o{ LabelTypographySample : anchors_heading
    CompositionNode ||--o{ LabelTypographySample : provides_label
    PageSectionIndexTally ||--o{ CompositionNode : collects_candidates
    CompositionRuleOutcome }o--|| CompositionNode : evaluates_within_snapshot
```

One snapshot owns every `CompositionNode`, `CardSurfaceProbe`, `LabelTypographySample`, `PageSectionIndexTally`, and `CompositionRuleOutcome`.
Each `CardSurfaceProbe` maps to at most one `CompositionNode`.
Each `LabelTypographySample` links one heading node to one distinct label node within the same snapshot.
Deleting a snapshot removes all dependent probes, samples, tallies, and outcomes atomically.

## State transitions

All captured snapshot records (`CompositionNode`, `CardSurfaceProbe`, `LabelTypographySample`, and `CompositionRuleOutcome`) are immutable after creation.
`PageSectionIndexTally` transitions monotonically across one scan before freezing.

```mermaid
stateDiagram-v2
    [*] --> Collecting : Start page walk
    Collecting --> Collecting : Add candidate index <= 40
    Collecting --> Filtered : Drop ranked hash group
    Collecting --> Finalized : End page walk
    Filtered --> Finalized : Count distinct indexes
    Finalized --> Advisory : Distinct indexes >= 2
    Finalized --> Cleared : Distinct indexes < 2
```

A candidate with index above `40` fails validation during `Collecting` and leaves the tally unchanged.
Once `Finalized`, replaying the same snapshot reproduces `Advisory` or `Cleared` deterministically without mutating the tally.

## Compatibility requirements

- Adding a new structural mockup detector must keep `in_drawn_mockup` boolean compatibility and preserve `advisory` downgrade semantics for existing snapshots.
- Extending `LabelTypographySample` with optional fields must default safely without invalidating saved snapshots missing those fields.
- Any change to hero handoff thresholds (`48` px, `1.6` px, `0.08` em) or index cap (`40`) requires owner review and a versioned rule-setting bump so replay of historical snapshots keeps original settings.

## Owner approval

- Revision: Initial draft (23 December 2026)
- Decision: Pending owner review
- Evidence: Pending explicit owner approval before technical planning
