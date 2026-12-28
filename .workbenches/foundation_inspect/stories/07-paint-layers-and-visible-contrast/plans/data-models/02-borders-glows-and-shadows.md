# Data models for Borders, glows, and shadows

Feature: [Borders, glows, and shadows](../../features/02-borders-glows-and-shadows.md).

## Model inventory

| Model | Purpose | Owner and source of truth | Related law or scenario |
| --- | --- | --- | --- |
| BorderAccentBox | Holds element tag, four border widths and colors, corner radii, and tab/status/circle exemptions. | Surface observer | L1, L2 |
| ShadowLayerSample | Holds one parsed `box-shadow` or `text-shadow` layer with offsets, blur, spread, alpha, and lift data. | Surface observer | L3, L5 |
| HairlineHaloRowGroup | Aggregates comparable row boxes pairing two hairline sides with one 32 px outer halo. | Surface observer | L4 |
| BorderShadowOutcome | Holds final status, severity, findings, and `unknown` or `not-applicable` reasons. | Rule evaluator | L1, L2, L3, L4, L5, L6 |

## Model definition for BorderAccentBox

`BorderAccentBox` captures border and corner geometry for `side-tab` and `border-accent-on-rounded` (`snapshot_id` + `node_id`).
Created during browser, static HTML, or CSS rule extraction, immutable after creation.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| snapshot_id | Parent snapshot identity | Non-empty string | Yes | None | Reject unknown snapshot |
| node_id | Target box identity | Positive integer `>= 1` | Yes | None | Reject `0` or duplicate |
| widths_px | Border widths `[top, right, bottom, left]` in px | Four finite numbers `>= 0` | Yes | None | Reject negative values |
| colors_rgba | Border colors `[top, right, bottom, left]` | Four RGBA 4-tuples or `null` | Yes | None | Reject out-of-range channels |
| leading_radius_px | Leading `border-radius` in px | Finite number `>= 0` | Yes | `0.0` | Reject negative radius |
| corner_radii_px | Four corner radii `[tl, tr, br, bl]` in px or `null` | Four numbers `>= 0` or `null` | No | `null` | `null` keeps far-corner stripe findings |
| status_context | Whether inside a live-region status role | Boolean | Yes | `false` | Reject non-boolean |
| tab_context | Whether inside a tab or navigation context | Boolean | Yes | `false` | Reject non-boolean |
| is_circle | Whether aspect `<= 1.1` and corners round half short side | Boolean | Yes | `false` | Reject non-boolean |

Valid example: `{"snapshot_id": "snap-07-02", "node_id": 11, "widths_px": [0.0, 0.0, 0.0, 4.0], "colors_rgba": [null, null, null, [99, 102, 241, 255]], "leading_radius_px": 12.0, "corner_radii_px": [12.0, 12.0, 12.0, 12.0], "status_context": false, "tab_context": false, "is_circle": false}`.
Rejected example: `{"snapshot_id": "snap-07-02", "node_id": 11, "widths_px": [0.0, -2.0, 0.0, 4.0], "leading_radius_px": -1.0}` fails with `InvalidBorderGeometry` (negative border width and negative radius); box is not stored.

## Model definition for ShadowLayerSample

`ShadowLayerSample` records one shadow layer from a valid shadow list (`snapshot_id` + `node_id` + `layer_index`).
Created when every layer in a declaration parses cleanly, read by `dark-glow` and `hard-offset-shadow`, immutable.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| snapshot_id | Parent snapshot identity | Non-empty string | Yes | None | Reject unknown snapshot |
| node_id | Shadow-casting element identity | Positive integer `>= 1` | Yes | None | Reject `0` |
| property_kind | Source shadow property | Choice of `box-shadow`, `text-shadow` | Yes | None | Reject unknown property |
| layer_index | Zero-based source layer order | Integer `>= 0` | Yes | None | Reject `< 0` or duplicate per `(node_id, property_kind)` |
| is_inset | Whether layer uses `inset` keyword | Boolean | Yes | `false` | Reject non-boolean |
| offset_x_px | Horizontal offset in px | Finite number | Yes | None | Reject NaN or infinity |
| offset_y_px | Vertical offset in px | Finite number | Yes | None | Reject NaN or infinity |
| blur_px | Blur radius in px | Finite number `>= 0` | Yes | `0.0` | Reject `< 0` |
| spread_px | Spread radius in px (`0.0` for `text-shadow`) | Finite number | Yes | `0.0` | Reject NaN or infinity |
| effective_alpha | Color alpha multiplied by element opacity (`0.0..1.0`) | Finite number `0.0..1.0` | Yes | None | Reject outside `0.0..1.0` |
| surface_is_dark | Whether resolved ground luminance `< 0.1` or `null` | Boolean or `null` | No | `null` | `null` allows zero-offset glow only |

Valid example: `{"snapshot_id": "snap-07-02", "node_id": 15, "property_kind": "box-shadow", "layer_index": 0, "is_inset": false, "offset_x_px": 4.0, "offset_y_px": 4.0, "blur_px": 0.0, "spread_px": 0.0, "effective_alpha": 1.0, "surface_is_dark": false}`.
Rejected example: `{"snapshot_id": "snap-07-02", "node_id": 15, "property_kind": "box-shadow", "layer_index": 0, "blur_px": -3.0, "effective_alpha": 1.2}` fails with `InvalidShadowLayer` (negative blur and alpha `> 1.0`); declaration is dropped cleanly.

## Model definition for HairlineHaloRowGroup

`HairlineHaloRowGroup` tracks one comparable row of hairline-and-halo cards (`snapshot_id` + `anchor_node_id`).
Created during row traversal for `gpt-thin-border-wide-shadow`, immutable after row traversal finishes.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| snapshot_id | Parent snapshot identity | Non-empty string | Yes | None | Reject unknown snapshot |
| anchor_node_id | First qualifying card element in row | Positive integer `>= 1` | Yes | None | Reject `0` |
| mate_node_ids | Comparable resting row mates matching 25 percent size tolerance | List of positive integers | Yes | `[]` | Reject duplicates or inclusion of `anchor_node_id` |
| row_size | Total count (`1 + mate_node_ids.len()`) | Integer `>= 1` | Yes | `1` | Must equal `1 + mate_node_ids.len()` |
| max_hairline_px | Widest hairline border width (`0 < w <= 1.5`) | Finite number `> 0` and `<= 1.5` | Yes | None | Reject `<= 0` or `> 1.5` |
| halo_blur_px | Adjusted halo blur `blur + min(spread, 0)` in px | Finite number `>= 32.0` | Yes | None | Reject `< 32.0` |

Valid example: `{"snapshot_id": "snap-07-02", "anchor_node_id": 30, "mate_node_ids": [34, 38], "row_size": 3, "max_hairline_px": 1.0, "halo_blur_px": 40.0}`.
Rejected example: `{"snapshot_id": "snap-07-02", "anchor_node_id": 30, "mate_node_ids": [34], "row_size": 3, "max_hairline_px": 2.0, "halo_blur_px": 24.0}` fails with `InvalidHairlineRowGroup` (`row_size` mismatch, hairline `> 1.5`, and halo blur `< 32.0`); group is not saved.

## Model definition for BorderShadowOutcome

`BorderShadowOutcome` holds the evaluation result for one `(snapshot_id, rule_id)` pair.
Created on evaluation completion, immutable, and reproducible under replay.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| snapshot_id | Evaluated snapshot identity | Non-empty string | Yes | None | Reject unknown snapshot |
| rule_id | Rule identifier | Choice of `side-tab`, `border-accent-on-rounded`, `dark-glow`, `gpt-thin-border-wide-shadow`, `hard-offset-shadow` | Yes | None | Reject unknown rule identifier |
| surface | Inspected surface kind | Choice of `browser`, `html`, `server`, `svg`, `native` | Yes | None | Reject unknown surface |
| status | Evaluation status | Choice of `pass`, `fail`, `advisory`, `unknown`, `not-applicable` | Yes | None | Reject null or unknown status |
| finding_count | Count of emitted findings | Integer `>= 0` | Yes | `0` | Must be `0` when `pass`, `unknown`, or `not-applicable` |
| reason | Mandatory explanation for `unknown` or `not-applicable` | Non-empty string or `null` | Conditional | `null` | Required non-empty when status is `unknown` or `not-applicable` |

Valid example: `{"snapshot_id": "snap-07-02", "rule_id": "hard-offset-shadow", "surface": "html", "status": "advisory", "finding_count": 4, "reason": null}`.
Rejected example: `{"snapshot_id": "snap-07-02", "rule_id": "side-tab", "surface": "native", "status": "not-applicable", "finding_count": 0, "reason": null}` fails with `MissingOutcomeReason` (`not-applicable` requires a non-empty reason); outcome is rejected.

## Relationships and model diagram

```mermaid
erDiagram
    BorderAccentBox }o--|| BorderShadowOutcome : feeds_border_rules
    ShadowLayerSample }o--|| BorderShadowOutcome : feeds_shadow_rules
    HairlineHaloRowGroup }o--|| BorderShadowOutcome : feeds_row_pair_rule
```

One snapshot owns zero or more `BorderAccentBox`, `ShadowLayerSample`, and `HairlineHaloRowGroup` records and one `BorderShadowOutcome` per rule.
A `HairlineHaloRowGroup` references distinct element IDs captured in the same snapshot.
Deleting a snapshot removes all border boxes, shadow layers, row groups, and outcomes atomically.

## State transitions

`BorderAccentBox`, `ShadowLayerSample`, `HairlineHaloRowGroup`, and `BorderShadowOutcome` are immutable after capture.
`ShadowLayerSample` parsing validates every layer in a `box-shadow` list before storing any layer for `hard-offset-shadow`.

```mermaid
stateDiagram-v2
    [*] --> ParsingLayers : Read shadow declaration
    ParsingLayers --> ParsingLayers : Valid layer parsed
    ParsingLayers --> DroppedInvalid : Any layer fails parse
    ParsingLayers --> ReadyForRules : All layers valid
    ReadyForRules --> Advisory : Unblurred outer layer >= 4 px offset
    ReadyForRules --> Clear : No qualifying layer
```

An unparseable layer moves the declaration to `DroppedInvalid`, preserves prior valid declarations, and prevents false findings.

## Compatibility requirements

- Adding new CSS stripe forms (such as additional row-stripe selectors) must preserve `BorderAccentBox` compatibility with existing saved snapshots.
- Any change to the 32 px halo blur floor, 3-card row minimum, 4 px hard-offset floor, or 4 px far-corner radius requires versioned rule settings so replay keeps exact historical verdicts.

## Owner approval

- Revision: Initial draft (23 December 2026)
- Decision: Pending owner review
- Evidence: Pending explicit owner approval before technical planning
