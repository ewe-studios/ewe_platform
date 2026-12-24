# Data models for Backgrounds, masks, and raster layers

Feature: [Backgrounds, masks, and raster layers](../../features/03-backgrounds-masks-and-raster-layers.md).

## Model inventory

| Model | Purpose | Owner and source of truth | Related law or scenario |
| --- | --- | --- | --- |
| RadialGradientLayer | Holds radial gradient stops, box size, effective opacity, covering media share, backdrop contrast, and dark-page context. | Surface observer | L1, L2, L8 |
| PatternGridBlock | Holds repeating-gradient tiling status, hairline layer count, pixel cell flag, and live selector standing status. | Surface observer | L3, L4 |
| InlineSvgScene | Holds resolved SVG size, primitive and drawn counts, distinct fill count, text count, and bar-series flag. | Source observer | L5 |
| ClipContourSample | Holds `clip-path` kind, point count, off-grid count, curve count, and geometric exclusion flags. | Surface observer | L6 |
| RasterLayerSample | Holds wash gradient stop alphas, blend-mode waiver, element opacity, SVG flag, and state-layer exclusion flags. | Surface observer | L7 |
| LayerMaskOutcome | Holds final status, severity, findings, and `unknown` or `not-applicable` reasons. | Rule evaluator | L1, L2, L3, L4, L5, L6, L7, L8 |

## Model definition for RadialGradientLayer

`RadialGradientLayer` represents one `radial-gradient` declaration or computed element layer (`snapshot_id` + `entry_id`).
Created during CSS, static HTML, or browser extraction, read by `radial-halo` and `radial-spotlight-glow`, immutable.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| snapshot_id | Parent snapshot identity | Non-empty string | Yes | None | Reject unknown snapshot |
| entry_id | Element or stylesheet entry identity | Positive integer `>= 1` | Yes | None | Reject `0` or duplicate |
| dark_page | Whether page root luminance `< 0.1` or dark root matches | Boolean or `null` | No | `null` | `null` yields `unknown` if dark state is undecidable |
| width_px | Element box width in px or `null` when unmeasured | Finite number `>= 0` or `null` | No | `null` | Reject `< 0` |
| height_px | Element box height in px or `null` when unmeasured | Finite number `>= 0` or `null` | No | `null` | Reject `< 0` |
| effective_alpha | Strongest chromatic stop alpha scaled by element and media share | Finite number `0.0..1.0` | Yes | None | Reject outside `0.0..1.0` |
| backdrop_contrast | Contrast ratio over resolved backdrop, or `null` if backdrop unreadable | Finite number `>= 1.0` or `null` | No | `null` | Reject `< 1.0` |
| behind_text | Whether copy paints over the radial box | Boolean | Yes | `false` | Reject non-boolean |
| has_ring_px_stop | Whether any stop has `|px| <= 24` | Boolean | Yes | `false` | Reject non-boolean |

Valid example: `{"snapshot_id": "snap-07-03", "entry_id": 3, "dark_page": true, "width_px": 360.0, "height_px": 560.0, "effective_alpha": 0.26, "backdrop_contrast": 1.65, "behind_text": true, "has_ring_px_stop": false}`.
Rejected example: `{"snapshot_id": "snap-07-03", "entry_id": 3, "effective_alpha": 1.4, "backdrop_contrast": 0.8}` fails with `InvalidRadialLayer` (`effective_alpha > 1.0` and `backdrop_contrast < 1.0`); layer is not stored.

## Model definition for PatternGridBlock

`PatternGridBlock` records one repeating-gradient or hairline-grid candidate block (`snapshot_id` + `block_id`).
Created during CSS and DOM scan, read by `repeating-stripes-gradient` and `codex-grid-background`, immutable.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| snapshot_id | Parent snapshot identity | Non-empty string | Yes | None | Reject unknown snapshot |
| block_id | Stylesheet rule or inline block identity | Positive integer `>= 1` | Yes | None | Reject `0` or duplicate |
| repeating_tiles | Whether a repeating gradient tiles rather than drawing zero to full | Boolean | Yes | `false` | Reject non-boolean |
| browser_stands | Whether live selector paints and retains `repeating-` | Boolean | Yes | `true` | False drops candidate on browser surface |
| hairline_count | Count of matching hairline gradient layers in block | Integer `>= 0` | Yes | `0` | Reject `< 0` |
| has_pixel_cell | Whether `background-size` or shorthand declares a 1-to-3 digit px cell | Boolean | Yes | `false` | Reject non-boolean |

Valid example: `{"snapshot_id": "snap-07-03", "block_id": 6, "repeating_tiles": false, "browser_stands": true, "hairline_count": 2, "has_pixel_cell": true}`.
Rejected example: `{"snapshot_id": "snap-07-03", "block_id": 0, "hairline_count": -1}` fails with `InvalidPatternBlock` (`block_id` must be `>= 1` and `hairline_count >= 0`); snapshot stays unchanged.

## Model definition for InlineSvgScene

`InlineSvgScene` captures one inline `<svg>` block (`snapshot_id` + `svg_index`).
Created during HTML or SVG source inspection, read by `shape-assembled-illustration`, immutable.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| snapshot_id | Parent snapshot identity | Non-empty string | Yes | None | Reject unknown snapshot |
| svg_index | Zero-based document index of inline `<svg>` | Integer `>= 0` | Yes | None | Reject `< 0` or duplicate |
| width_px | Resolved width in px (`em`/`rem` at 16 px or `viewBox`) | Finite number `>= 0` or `null` | No | `null` | Reject `< 0` |
| height_px | Resolved height in px (`em`/`rem` at 16 px or `viewBox`) | Finite number `>= 0` or `null` | No | `null` | Reject `< 0` |
| primitive_count | Count of rendered `rect`, `circle`, `ellipse`, and `polygon` shapes | Integer `>= 0` | Yes | `0` | Reject `< 0` |
| drawn_count | Total drawn shape count including `use` references | Integer `>= 0` | Yes | `0` | Must be `>= primitive_count` |
| distinct_fill_count | Count of distinct painted fill colors | Integer `>= 0` | Yes | `0` | Reject `< 0` |
| text_node_count | Count of `<text>` and `<tspan>` descendants | Integer `>= 0` | Yes | `0` | Reject `< 0` |
| is_bar_series | Whether rects form a variable-bar chart series | Boolean | Yes | `false` | Reject non-boolean |

Valid example: `{"snapshot_id": "snap-07-03", "svg_index": 0, "width_px": 320.0, "height_px": 240.0, "primitive_count": 8, "drawn_count": 8, "distinct_fill_count": 5, "text_node_count": 0, "is_bar_series": false}`.
Rejected example: `{"snapshot_id": "snap-07-03", "svg_index": 0, "primitive_count": 10, "drawn_count": 4}` fails with `InvalidSvgScene` (`drawn_count` cannot be less than `primitive_count`); scene is not recorded.

## Model definition for ClipContourSample

`ClipContourSample` records one CSS `clip-path` declaration (`snapshot_id` + `entry_id`).
Created during CSS or browser inspection, read by `organic-clip-path`, immutable.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| snapshot_id | Parent snapshot identity | Non-empty string | Yes | None | Reject unknown snapshot |
| entry_id | Declaration or element identity | Positive integer `>= 1` | Yes | None | Reject `0` or duplicate |
| contour_kind | Clip function kind | Choice of `polygon`, `path` | Yes | None | Reject other clip functions |
| vertex_count | Comma-separated polygon vertex count | Integer `>= 0` | Conditional | `0` | Required `>= 0` for `polygon` |
| off_grid_count | Coordinates more than 0.5 away from 25 percent grid | Integer `>= 0` | Yes | `0` | Reject `< 0` |
| curve_command_count | Count of `C`, `S`, `Q`, `T`, `A` commands in path | Integer `>= 0` | Conditional | `0` | Required `>= 0` for `path` |
| geometric_exclusion | Whether rectilinear, regular zigzag, or rounded rectangle | Boolean | Yes | `false` | Reject non-boolean |

Valid example: `{"snapshot_id": "snap-07-03", "entry_id": 12, "contour_kind": "polygon", "vertex_count": 14, "off_grid_count": 22, "curve_command_count": 0, "geometric_exclusion": false}`.
Rejected example: `{"snapshot_id": "snap-07-03", "entry_id": 12, "contour_kind": "circle", "vertex_count": -2}` fails with `InvalidClipContour` (`circle` is excluded and `vertex_count < 0`); contour is rejected.

## Model definition for RasterLayerSample

`RasterLayerSample` captures wash and opacity evidence for `buried-raster` (`snapshot_id` + `entry_id`).
Created during CSS, static HTML, or browser inspection, immutable after capture.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| snapshot_id | Parent snapshot identity | Non-empty string | Yes | None | Reject unknown snapshot |
| entry_id | Element or background rule identity | Positive integer `>= 1` | Yes | None | Reject `0` or duplicate |
| form_kind | Buried-raster check form | Choice of `wash`, `opacity` | Yes | None | Reject unknown form |
| pre_url_min_alpha | Lowest stop alpha across a gradient before first `url()` | Finite number `0.0..1.0` or `null` | Conditional | `null` | Required for `wash` |
| blend_mode_waived | Whether enclosing rule declares a non-normal blend mode | Boolean | Yes | `false` | Reject non-boolean |
| element_opacity | Computed or declared element opacity (`0.0..1.0`) | Finite number `0.0..1.0` or `null` | Conditional | `null` | Required for `opacity` |
| is_svg_source | Whether image source or every URL is `.svg` or `svg+xml` | Boolean | Yes | `false` | Reject non-boolean |
| is_state_layer | Whether icon <= 48 px, blur >= 4 px, or covered crossfade | Boolean | Yes | `false` | Reject non-boolean |

Valid example: `{"snapshot_id": "snap-07-03", "entry_id": 19, "form_kind": "wash", "pre_url_min_alpha": 0.96, "blend_mode_waived": false, "element_opacity": null, "is_svg_source": false, "is_state_layer": false}`.
Rejected example: `{"snapshot_id": "snap-07-03", "entry_id": 19, "form_kind": "wash", "pre_url_min_alpha": null}` fails with `MissingWashAlpha` (`pre_url_min_alpha` is required for `wash` form); sample is not saved.

## Model definition for LayerMaskOutcome

`LayerMaskOutcome` holds the evaluation outcome for one `(snapshot_id, rule_id)` pair.
Created on evaluation completion, immutable, and deterministically replayable.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| snapshot_id | Evaluated snapshot identity | Non-empty string | Yes | None | Reject unknown snapshot |
| rule_id | Rule identifier | Choice of `radial-halo`, `radial-spotlight-glow`, `repeating-stripes-gradient`, `codex-grid-background`, `shape-assembled-illustration`, `organic-clip-path`, `buried-raster` | Yes | None | Reject unknown rule identifier |
| surface | Inspected surface kind | Choice of `browser`, `html`, `server`, `svg`, `native` | Yes | None | Reject unknown surface |
| status | Evaluation status | Choice of `pass`, `fail`, `advisory`, `unknown`, `not-applicable` | Yes | None | Reject null or unknown status |
| finding_count | Count of reported findings | Integer `>= 0` | Yes | `0` | Must be `0` when `pass`, `unknown`, or `not-applicable` |
| reason | Mandatory explanation for `unknown` or `not-applicable` | Non-empty string or `null` | Conditional | `null` | Required non-empty when status is `unknown` or `not-applicable` |

Valid example: `{"snapshot_id": "snap-07-03", "rule_id": "codex-grid-background", "surface": "server", "status": "advisory", "finding_count": 1, "reason": null}`.
Rejected example: `{"snapshot_id": "snap-07-03", "rule_id": "shape-assembled-illustration", "surface": "browser", "status": "not-applicable", "finding_count": 1, "reason": ""}` fails with `InvalidOutcome` (`finding_count` must be `0` and `reason` is required for `not-applicable`); existing outcomes remain untouched.

## Relationships and model diagram

```mermaid
erDiagram
    RadialGradientLayer }o--|| LayerMaskOutcome : feeds_radial_rules
    PatternGridBlock }o--|| LayerMaskOutcome : feeds_pattern_grid_rules
    InlineSvgScene }o--|| LayerMaskOutcome : feeds_svg_scene_rule
    ClipContourSample }o--|| LayerMaskOutcome : feeds_clip_rule
    RasterLayerSample }o--|| LayerMaskOutcome : feeds_raster_rule
```

One snapshot owns zero or more records of each layer model and one `LayerMaskOutcome` per rule.
`InlineSvgScene` is created only on source-bearing captures (`server`, `html`, or `svg`), while computed browser scans without source return `not-applicable`.
Deleting a snapshot clears all child layer records and outcomes atomically.

## State transitions

All models in this feature are immutable once extracted for a snapshot.
`PatternGridBlock` candidates for `repeating-stripes-gradient` follow a bounded candidate selection lifecycle (`<= 16` tiling candidates in source order).

```mermaid
stateDiagram-v2
    [*] --> ScanningCandidates : Scan up to 16 tiling candidates
    ScanningCandidates --> ScanningCandidates : Candidate fails live browser stands gate
    ScanningCandidates --> Advised : First candidate passes stands gate
    ScanningCandidates --> Cleared : Exhausted candidates with none standing
```

A candidate rejected by `browser_stands` leaves no partial finding and advances to the next candidate until `Advised` or `Cleared`.
Replaying a saved snapshot reproduces the exact `Advised` or `Cleared` outcome.

## Compatibility requirements

- Adding new shape exclusions (such as additional chart patterns or geometric clips) must keep existing `InlineSvgScene` and `ClipContourSample` schemas valid for saved snapshots.
- Any change to the 240 by 160 px spotlight floor, 0.14 alpha floor, 1.30 contrast bar, 200 px SVG floor, 10-vertex polygon floor, or 0.9 wash alpha floor requires versioned rule settings for faithful replay.

## Owner approval

- Revision: Initial draft (23 December 2026)
- Decision: Pending owner review
- Evidence: Pending explicit owner approval before technical planning
