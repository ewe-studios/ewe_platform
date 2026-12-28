# Data models for line-box and wrapping geometry checks

Feature reference: [Line-box and wrapping geometry checks](../../features/03-line-box-and-wrapping-geometry.md).
Obtain explicit owner confirmation of the feature and these models before writing the technical plan.

## Model inventory

| Model | Purpose | Owner and source of truth | Related law or scenario |
| --- | --- | --- | --- |
| Prose line-box sample | Captures line widths, nested list exclusions, and `lineMax` | Live browser extractor | L1, L5 |
| Heading gap sample | Captures heading vertical gaps, eyebrow fold, and prose context | Live browser extractor | L2, L5 |
| Wrapping balance sample | Captures line widths, wrap CSS, and last-word rects | Live browser extractor | L3, L4, L5 |
| Geometry rule outcome | Stores immutable rule status, severity, and reason | Geometry evaluator | L1, L2, L3, L4, L5 |

## Model definition for Prose line-box sample

Identity is `(snapshot_id, element_index)`. Immutable once captured; deleted with parent snapshot.
Operations: create during live browser layout pass, read during evaluation and replay, never mutated in place, remove with snapshot.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| snapshot_id | Parent snapshot identifier | Nonempty string | Yes | None | Reject empty identifier |
| element_index | Document-order element index | Non-negative integer | Yes | None | Reject duplicate index |
| is_reading_block | Eligible quality tag or non-display prose block | Boolean | Yes | None | Reject explicit null |
| box_width_px | Rendered block width in px | Non-negative number | Yes | None | Reject negative width |
| own_line_widths_px | Rendered line widths excluding nested list boxes | Array of positive numbers or null | Conditional | `null` | `null` when line boxes unavailable |
| own_rendered_chars | Rendered text length minus nested list text | Non-negative integer | Yes | None | Reject negative count |
| configured_line_max | Active `lineLengthMax` setting | Positive number | No | `80.0` | Reject zero or negative limit |
| fine_print_tier | Legal fine-print classification | `none`, `advisory`, or `exempt` | Yes | `none` | Reject unknown tier |

Valid example: `is_reading_block = true`, `box_width_px = 1180.0`, `own_line_widths_px = [1150.0, 1140.0, 420.0]`, `own_rendered_chars = 240`, `configured_line_max = 80.0`, `fine_print_tier = "none"`.
Rejected example: `configured_line_max = 0.0`; fails with `InvalidLineMaxConfig` and rejects evaluation.

## Model definition for Heading gap sample

Identity is `(snapshot_id, element_index)`. Immutable once captured; deleted with parent snapshot.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| snapshot_id | Parent snapshot identifier | Nonempty string | Yes | None | Reject empty identifier |
| element_index | Document-order heading index | Non-negative integer | Yes | None | Reject duplicate index |
| heading_tag | Heading tag | `h2`, `h3`, or `h4` | Yes | None | Reject other tags |
| trimmed_text | Collapsed text up to 60 UTF-16 units | Nonempty string (>= 3 UTF-16 units) | Yes | None | Reject shorter than 3 units |
| above_gap_px | Gap from block above to eyebrow-folded cluster top | Non-negative number | Yes | None | Reject negative gap |
| below_gap_px | Gap from heading bottom to nearest block below | Number `6.0..=160.0` | Yes | None | Skip or reject outside `6.0..=160.0` |
| above_ends_in_prose | Above block ends with >= 80 chars, >= 2 lines, <= 1.25x size, >= 0.5 width | Boolean | Yes | None | Reject explicit null |
| above_separates | True if above block is rule, frame, media, or heading | Boolean | Yes | None | Reject explicit null |
| inside_small_card | True when inside card shorter than 200 px | Boolean | Yes | None | Reject explicit null |

Valid example: `heading_tag = "h2"`, `trimmed_text = "Pricing"`, `above_gap_px = 8.0`, `below_gap_px = 40.0`, `above_ends_in_prose = false`, `above_separates = false`, `inside_small_card = false`.
Rejected example: `below_gap_px = 4.0`; fails gap range validation (`BelowGapOutOfRange`) and skips candidate.

## Model definition for Wrapping balance sample

Identity is `(snapshot_id, element_index)`. Immutable once captured; deleted with parent snapshot.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| snapshot_id | Parent snapshot identifier | Nonempty string | Yes | None | Reject empty identifier |
| element_index | Document-order element index | Non-negative integer | Yes | None | Reject duplicate index |
| target_kind | Heading (`h1`..`h6`) or prose (`p`, `li`, `dd`, `blockquote`, `figcaption`) | `heading` or `prose` | Yes | None | Reject unknown kind |
| line_widths_px | Stacked line box widths top to bottom | Array of positive numbers or null | Conditional | `null` | `null` when line boxes missing |
| word_count | Word count of element text | Non-negative integer | Yes | None | Reject negative count |
| text_wrap_value | Computed `text-wrap-style` or `text-wrap` | String | Yes | `"wrap"` | Reject explicit null |
| authored_breaks | True when `<br>` or preformatted wrap controls breaks | Boolean | Yes | None | Reject explicit null |
| is_single_face | True when all characters use one primary font face | Boolean | Yes | None | Reject explicit null |
| is_cjk | True when text classifies as CJK | Boolean | Yes | None | Reject explicit null |
| is_painted | True when text passes paint visibility gate | Boolean | Yes | None | Reject explicit null |
| estimated_widest_chars | `widest_px * (rendered_chars / sum_widths)` | Non-negative number or null | Conditional | `null` | Require when `line_widths_px` non-empty |
| last_words_share_row | True when last two word rects vertically overlap > half shorter height | Boolean or null | Conditional | `null` | Require for `prose` when `line_widths_px` >= 2 |

Valid example: `target_kind = "heading"`, `line_widths_px = [290.0, 81.0]`, `word_count = 8`, `text_wrap_value = "wrap"`, `authored_breaks = false`, `is_single_face = true`, `is_cjk = false`, `is_painted = true`, `estimated_widest_chars = 28.0`.
Rejected example: `target_kind = "prose"`, `line_widths_px = [320.0, 310.0, 40.0]`, `last_words_share_row = null`; fails with `MissingLastWordRects` and emits `unknown`.

## Model definition for Geometry rule outcome

Identity is `(snapshot_id, rule_id, config_hash)`. Immutable once evaluated; deleted with snapshot.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| snapshot_id | Parent snapshot identifier | Nonempty string | Yes | None | Reject unknown snapshot |
| rule_id | Geometry rule identifier | `line-length`, `heading-rhythm`, `straggler`, or `unbalanced-heading` | Yes | None | Reject unlisted rule identifier |
| status | Evaluation result | `pass`, `fail`, `advisory`, or `unknown` | Yes | None | Reject unknown status |
| severity | Catalog or fine-print severity | `warning` or `advisory` | Yes | None | Reject invalid severity |
| status_reason | Explanation for `unknown` | Nonempty string or null | Conditional | `null` | Require when `status = "unknown"` |
| findings_count | Number of recorded findings | Non-negative integer | Yes | None | Require `0` for `pass`/`unknown` |

Valid example: `rule_id = "line-length"`, `status = "unknown"`, `severity = "warning"`, `status_reason = "Static HTML surface provides no rendered line boxes"`, `findings_count = 0`.
Rejected example: `rule_id = "straggler"`, `status = "fail"`, `severity = "advisory"`; fails with `AdvisoryRuleCannotFail` (advisory rules emit `advisory` or `pass` or `unknown`).

## Relationships and model diagram

```mermaid
erDiagram
    ProseLineBoxSample ||--|{ GeometryRuleOutcome : informs
    HeadingGapSample ||--|{ GeometryRuleOutcome : informs
    WrappingBalanceSample ||--|{ GeometryRuleOutcome : informs
```

Each geometry sample belongs to one browser snapshot (or an empty layout-absent placeholder for non-layout surfaces).
Deleting the parent snapshot cascades removal to all line-box, heading-gap, wrapping-balance, and outcome records.

## State transitions

Captured line-box geometry and outcomes are immutable once saved.
Evaluation transitions from surface layout availability and geometry completeness checks to the terminal outcome.

```mermaid
stateDiagram-v2
    [*] --> SurfaceChecked : Inspect surface capability
    SurfaceChecked --> UnknownLayout : Non-layout surface or missing line/word rects
    SurfaceChecked --> GeometryCaptured : Browser layout boxes present
    GeometryCaptured --> Evaluated : Apply thresholds and exemptions
    UnknownLayout --> TerminalOutcome : Emit unknown with layout reason
    Evaluated --> TerminalOutcome : Emit pass, warning fail, or advisory
```

A non-layout surface never transitions to `GeometryCaptured` and never returns a false pass.

## Compatibility requirements

- `line-length` replays must honor stored `configured_line_max` (`80.0` default, `+5.0` long-line overage, `>= 2` long lines) without re-reading page globals.
- `heading-rhythm` replays must keep `MIN_VIOLATIONS = 2`, `MIN_DEFICIT_PX = 12.0`, `0.75` ratio, and `RHYTHM_EVEN_SLACK_PX = 0.5`.
- `straggler` (`0.30` fill, `30.0` min column chars, `6` max balanced lines) and `unbalanced-heading` (`0.35` tail ratio, `2..=3` lines, `20.0` min column chars) must preserve exact ratios across replays.

## Owner approval

- **Reviewed revision**: Pending initial owner review
- **Decision**: Pending owner review
- **Date**: Pending
- **Evidence**: Owner must approve these model definitions, state transitions, and compatibility rules before technical planning begins.
