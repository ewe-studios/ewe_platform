# Data models for Spacing, padding, and viewport fit

Feature: [Spacing, padding, and viewport fit](../../features/02-spacing-padding-and-viewport-fit.md).

## Model inventory

| Model | Purpose | Owner and source of truth | Related law or scenario |
| --- | --- | --- | --- |
| SpacingSampleSet | Holds raw and 4 px rounded spacing values, dominant share, and unique positive count. | Source observer | L1 |
| PaddingBoundaryProbe | Holds font metrics, declared padding, measured glyph insets, visible edges, and insulation state. | Surface observer | L2 |
| ProseEdgeSpan | Holds paragraph rendered left and right edges, viewport width, floor, and exemption flags. | Browser observer | L3 |
| OpeningColumnMetric | Holds one column's bounding rect, visible content height, and exclusion classification. | Browser observer | L4 |
| ViewportFitOutcome | Holds evaluation status, severity, findings, and `unknown` or `not-applicable` reasons. | Rule evaluator | L1, L2, L3, L4, L5 |

## Model definition for SpacingSampleSet

`SpacingSampleSet` summarizes authored spacing tokens for one captured source (`snapshot_id` + `target_path`).
Created once per static HTML or server capture, read by `monotonous-spacing`, and immutable after creation.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| snapshot_id | Parent snapshot identity | Non-empty string | Yes | None | Reject unknown snapshot |
| target_path | Source document or stylesheet path | Non-empty string | Yes | None | Reject empty or null |
| rounded_px | Spacing samples rounded to nearest 4 px | List of numbers `>= 0` | Yes | `[]` | Reject negative or non-finite values |
| sample_count | Total collected spacing samples | Integer `>= 0` | Yes | `0` | Must equal `rounded_px` length |
| dominant_value_px | Most frequent rounded value in px | Number `>= 0` or `null` | No | `null` | Required when `sample_count > 0` |
| dominant_share | Share of `dominant_value_px` (`0.0..1.0`) | Finite number `0.0..1.0` | Yes | `0.0` | Reject outside `0.0..1.0` |
| distinct_positive_count | Count of distinct values `> 0` | Integer `>= 0` | Yes | `0` | Reject negative integer |

Valid example: `{"snapshot_id": "snap-06-02", "target_path": "src/page.css", "rounded_px": [16, 16, 16, 16, 16, 16, 16, 16, 16, 16], "sample_count": 10, "dominant_value_px": 16, "dominant_share": 1.0, "distinct_positive_count": 1}`.
Rejected example: `{"snapshot_id": "snap-06-02", "target_path": "src/page.css", "rounded_px": [16], "sample_count": 10, "dominant_share": 1.2}` fails with `InvalidSampleSet` (`sample_count` mismatches list length and `dominant_share` exceeds `1.0`); no record is saved.

## Model definition for PaddingBoundaryProbe

`PaddingBoundaryProbe` represents one candidate container or wrapper inspected for `cramped-padding` (`snapshot_id` + `node_id`).
Created during surface extraction, read during rule evaluation, immutable after capture.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| snapshot_id | Parent snapshot identity | Non-empty string | Yes | None | Reject unknown snapshot |
| node_id | Target container element identity | Positive integer `>= 1` | Yes | None | Reject `0` or duplicate |
| shape_kind | Measured box or flush wrapper | Choice of `measured`, `flush` | Yes | None | Reject unknown kind |
| font_size_px | Computed or declared font size in px | Finite number `> 0` or `null` | Conditional | `null` | Required `> 0` when `shape_kind` is `measured` |
| declared_padding_px | Declared paddings `[top, right, bottom, left]` in px | Four finite numbers `>= 0` | Yes | None | Reject negative values |
| measured_inset_px | Measured glyph insets `[top, right, bottom, left]` in px | Four numbers or `null` when static | No | `null` | Must be `null` on static HTML; non-null on browser `measured` |
| bounded_sides | Sides with visible border, outline, or distinct fill | Four booleans `[top, right, bottom, left]` | Yes | None | Reject wrong length or null |
| insulated_sides | Sides insulated by child gap `>= 4` px or margin | Four booleans `[top, right, bottom, left]` | Yes | `[false, false, false, false]` | Reject wrong length |
| in_drawn_mockup | Whether box sits inside a drawn product mockup | Boolean | Yes | `false` | Reject non-boolean |

Missing `measured_inset_px` on static HTML restricts evaluation to the flush shape; explicit `null` in a browser `measured` probe invalidates measurement.

Valid example: `{"snapshot_id": "snap-06-02", "node_id": 8, "shape_kind": "measured", "font_size_px": 16.0, "declared_padding_px": [8.0, 4.0, 8.0, 4.0], "measured_inset_px": [7.5, 3.0, 7.5, 3.0], "bounded_sides": [true, true, true, true], "insulated_sides": [false, false, false, false], "in_drawn_mockup": false}`.
Rejected example: `{"snapshot_id": "snap-06-02", "node_id": 8, "shape_kind": "measured", "font_size_px": 0.0, "measured_inset_px": null}` fails with `InvalidPaddingProbe` (`font_size_px` must be `> 0` and `measured_inset_px` is required for `measured`); probe pool remains unchanged.

## Model definition for ProseEdgeSpan

`ProseEdgeSpan` captures one prose paragraph's horizontal position relative to the viewport (`snapshot_id` + `node_id`).
Created only on live browser captures, read by `body-text-viewport-edge`, immutable once recorded.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| snapshot_id | Parent snapshot identity | Non-empty string | Yes | None | Reject unknown snapshot |
| node_id | Prose block or paragraph identity | Positive integer `>= 1` | Yes | None | Reject `0` or duplicate |
| viewport_width_px | Active viewport width in px | Finite number `> 0` | Yes | None | Reject `<= 0` |
| span_left_px | Effective left text edge in px | Finite number | Yes | None | Reject NaN or infinity |
| span_right_px | Effective right text edge in px | Finite number | Yes | None | Reject `< span_left_px` |
| gutter_floor_px | Active gutter floor (`12.0` or `16.0` px) | `12.0` or `16.0` | Yes | None | Must be `12.0` when `viewport_width_px <= 480.0`, else `16.0` |
| exempted | Whether nav, header, track, fill, or clip exemption applies | Boolean | Yes | `false` | Reject non-boolean |

Valid example: `{"snapshot_id": "snap-06-02", "node_id": 22, "viewport_width_px": 480.0, "span_left_px": 11.0, "span_right_px": 468.0, "gutter_floor_px": 12.0, "exempted": false}`.
Rejected example: `{"snapshot_id": "snap-06-02", "node_id": 22, "viewport_width_px": 480.0, "span_left_px": 200.0, "span_right_px": 100.0, "gutter_floor_px": 16.0}` fails with `InvalidProseSpan` (`span_right_px < span_left_px` and wrong `gutter_floor_px` for `480.0` px); snapshot remains unchanged.

## Model definition for OpeningColumnMetric

`OpeningColumnMetric` represents one in-flow column inside an opening multi-column container (`snapshot_id` + `section_node_id` + `column_node_id`).
Created during browser opening-section inspection, read by `first-viewport-column-overflow`, immutable.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| snapshot_id | Parent snapshot identity | Non-empty string | Yes | None | Reject unknown snapshot |
| section_node_id | Enclosing grid or flex section identity | Positive integer `>= 1` | Yes | None | Reject `0` |
| column_node_id | Direct in-flow column child identity | Positive integer `>= 1` | Yes | None | Reject equal to `section_node_id` |
| viewport_height_px | Active viewport height in px (`800.0` default if unmeasured) | Finite number `> 0` | Yes | `800.0` | Reject `<= 0` |
| rect_height_px | Child's own bounding rect height in px | Finite number `>= 0` | Yes | None | Reject `< 0` |
| visible_content_height_px | Height from column top to lowest visible descendant after clips | Finite number `>= 0` | Yes | None | Reject `< 0` |
| width_share | Column width divided by section width | Finite number `0.0..1.0` | Yes | None | Reject outside `0.0..1.0` |
| excluded_rail | Whether sticky, nav, tablist, link-list rail, or wrapped rail | Boolean | Yes | `false` | Reject non-boolean |

Valid example: `{"snapshot_id": "snap-06-02", "section_node_id": 5, "column_node_id": 9, "viewport_height_px": 800.0, "rect_height_px": 1520.0, "visible_content_height_px": 1520.0, "width_share": 0.42, "excluded_rail": false}`.
Rejected example: `{"snapshot_id": "snap-06-02", "section_node_id": 5, "column_node_id": 5, "width_share": 1.25}` fails with `InvalidColumnMetric` (`column_node_id` equals `section_node_id` and `width_share > 1.0`); nothing is stored.

## Model definition for ViewportFitOutcome

`ViewportFitOutcome` records the evaluation outcome for one `(snapshot_id, rule_id)` pair.
Created once evaluation finishes, immutable, and replayed deterministically.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| snapshot_id | Evaluated snapshot identity | Non-empty string | Yes | None | Reject unknown snapshot |
| rule_id | Rule identifier | Choice of `monotonous-spacing`, `cramped-padding`, `body-text-viewport-edge`, `first-viewport-column-overflow` | Yes | None | Reject unknown rule identifier |
| surface | Inspected surface kind | Choice of `browser`, `html`, `server`, `native` | Yes | None | Reject unknown surface |
| status | Evaluation status | Choice of `pass`, `fail`, `advisory`, `unknown`, `not-applicable` | Yes | None | Reject null or unknown status |
| finding_count | Count of reported findings | Integer `>= 0` | Yes | `0` | Must be `0` for `pass`, `unknown`, `not-applicable` |
| reason | Mandatory explanation for `unknown` or `not-applicable` | Non-empty string or `null` | Conditional | `null` | Required non-empty when status is `unknown` or `not-applicable` |

Valid example: `{"snapshot_id": "snap-06-02", "rule_id": "body-text-viewport-edge", "surface": "html", "status": "not-applicable", "finding_count": 0, "reason": "Static HTML lacks rendered text spans and viewport layout."}`.
Rejected example: `{"snapshot_id": "snap-06-02", "rule_id": "first-viewport-column-overflow", "surface": "browser", "status": "unknown", "finding_count": 1, "reason": null}` fails with `InvalidOutcome` (`finding_count` must be `0` and `reason` is required for `unknown`); existing outcomes remain untouched.

## Relationships and model diagram

```mermaid
erDiagram
    SpacingSampleSet }o--|| ViewportFitOutcome : feeds_spacing_rule
    PaddingBoundaryProbe }o--|| ViewportFitOutcome : feeds_padding_rule
    ProseEdgeSpan }o--|| ViewportFitOutcome : feeds_edge_rule
    OpeningColumnMetric }o--|| ViewportFitOutcome : feeds_column_rule
```

Each snapshot owns one `SpacingSampleSet` per target stylesheet or document and zero or more `PaddingBoundaryProbe`, `ProseEdgeSpan`, and `OpeningColumnMetric` records.
Browser-only models (`ProseEdgeSpan` and `OpeningColumnMetric`) never exist on static HTML or server snapshots.
Deleting a snapshot removes all child spacing sets, probes, spans, column metrics, and outcomes together.

## State transitions

All models in this feature are captured as immutable records for one snapshot and evaluated deterministically.
`ViewportFitOutcome` follows one write-once resolution lifecycle per `(snapshot_id, rule_id)`.

```mermaid
stateDiagram-v2
    [*] --> Pending : Start rule evaluation
    Pending --> NotApplicable : Surface lacks layout mechanism
    Pending --> Unknown : Required viewport or box metrics absent
    Pending --> Evaluated : Complete evidence present
    Evaluated --> Clear : All gates pass
    Evaluated --> Advisory : Only mockup findings remain
    Evaluated --> Failing : One or more non-mockup gates fail
```

An attempt to record `Clear` when viewport metrics are missing fails validation and leaves the outcome in `Unknown` or `Pending`.
Replay reads an already resolved snapshot and reproduces the identical final state.

## Compatibility requirements

- Changing the 480 px breakpoint, 12 px or 16 px gutter floors, or 1.4 viewport height ratio requires explicit rule-setting versioning so historical snapshot replays preserve original thresholds.
- Supporting native declared-padding or native row-column rules in future stories must keep web-only `not-applicable` responses unchanged when web layout metrics are requested.

## Owner approval

- Revision: Initial draft (23 December 2026)
- Decision: Pending owner review
- Evidence: Pending explicit owner approval before technical planning
