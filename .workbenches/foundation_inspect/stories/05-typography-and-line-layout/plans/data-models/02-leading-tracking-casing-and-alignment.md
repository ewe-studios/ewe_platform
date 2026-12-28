# Data models for leading, tracking, casing, and alignment checks

Feature reference: [Leading, tracking, casing, and alignment checks](../../features/02-leading-tracking-casing-and-alignment.md).
Obtain explicit owner confirmation of the feature and these models before writing the technical plan.

## Model inventory

| Model | Purpose | Owner and source of truth | Related law or scenario |
| --- | --- | --- | --- |
| Tracking measurement | Captures letter spacing, font size, CJK ratio, and label flags | Surface extractor | L1, L2, L6 |
| Leading measurement | Captures line height ratio, wrap state, and exemptions | Surface extractor | L3, L6 |
| Casing run record | Captures `text-transform` and own UTF-16 character length | Surface extractor | L4, L6 |
| Justification column record | Captures alignment, hyphenation, measure, and line count | Surface extractor | L5, L6 |
| Spacing and alignment outcome | Stores immutable rule status, severity, and reason | Typography evaluator | L1, L2, L3, L4, L5, L6 |

## Model definition for Tracking measurement

Identity is `(snapshot_id, element_index)`. Immutable once captured; deleted with parent snapshot.
Operations: create during element capture, read during evaluation and replay, never mutated in place, remove with snapshot.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| snapshot_id | Parent snapshot identifier | Nonempty string | Yes | None | Reject empty identifier |
| element_index | Document-order element index | Non-negative integer | Yes | None | Reject duplicate index |
| font_size_px | Resolved or computed font size in px | Positive number | Yes | None | Reject zero or negative |
| letter_spacing_px | Signed resolved letter spacing in px | Finite number or null | Conditional | `null` | Require `null` when length unresolved |
| tracking_em | Ratio `letter_spacing_px / font_size_px` | Finite number or null | Conditional | `null` | Require equal to ratio when spacing present |
| has_direct_text_gt_10 | Trimmed direct text node longer than 10 UTF-16 units | Boolean | Yes | None | Reject explicit null |
| total_text_utf16_len | Trimmed subtree text length in UTF-16 units | Non-negative integer | Yes | None | Reject negative value |
| is_mostly_cjk | True when `cjk > 0` and `cjk * 2 >= scripted` in first 256 chars | Boolean | Yes | None | Reject explicit null |
| is_caps_or_control_label | True for exempt uppercase label or one-line control label | Boolean | Yes | None | Reject explicit null |

Valid example: `font_size_px = 16.0`, `letter_spacing_px = -1.28`, `tracking_em = -0.08`, `has_direct_text_gt_10 = true`, `total_text_utf16_len = 30`, `is_mostly_cjk = false`, `is_caps_or_control_label = false`.
Rejected example: `font_size_px = 16.0`, `letter_spacing_px = -1.28`, `tracking_em = 0.08`; fails with `TrackingRatioMismatch`.

## Model definition for Leading measurement

Identity is `(snapshot_id, element_index)`. Immutable once captured; deleted with parent snapshot.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| snapshot_id | Parent snapshot identifier | Nonempty string | Yes | None | Reject empty identifier |
| element_index | Document-order element index | Non-negative integer | Yes | None | Reject duplicate index |
| is_heading | True for `h1`..`h6` or heading role | Boolean | Yes | None | Reject explicit null |
| font_size_px | Resolved or computed font size in px | Positive number | Yes | None | Reject zero or negative |
| line_pitch_px | Effective line pitch in px | Positive number or null | Conditional | `null` | Require `null` when line height unresolvable |
| rounded_ratio | `round((line_pitch_px / font_size_px) * 100) / 100` | Positive number or null | Conditional | `null` | Must match two-decimal rounded ratio |
| total_text_utf16_len | Rendered or collapsed text length in UTF-16 units | Non-negative integer | Yes | None | Reject negative value |
| wraps_multiline | True when text box height >= `1.5 * line_pitch_px` | Boolean or null | Conditional | `null` | Require non-null on `browser` surface |
| exemption_kind | Active exemption if any | `none`, `lead_text`, `caps`, `code`, `bold_title`, or `hidden` | Yes | `none` | Reject unknown exemption |
| is_fine_print | Demotes warning to advisory | Boolean | Yes | `false` | Reject explicit null |

Valid example: `is_heading = false`, `font_size_px = 16.0`, `line_pitch_px = 18.24`, `rounded_ratio = 1.14`, `total_text_utf16_len = 90`, `wraps_multiline = true`, `exemption_kind = "none"`, `is_fine_print = false`.
Rejected example: `font_size_px = 16.0`, `line_pitch_px = 0.0`; fails with `NonPositiveLinePitch`.

## Model definition for Casing run record

Identity is `(snapshot_id, element_index)`. Immutable once captured; deleted with parent snapshot.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| snapshot_id | Parent snapshot identifier | Nonempty string | Yes | None | Reject empty identifier |
| element_index | Document-order element index | Non-negative integer | Yes | None | Reject duplicate index |
| is_heading | True for `h1`..`h6` | Boolean | Yes | None | Reject explicit null |
| text_transform | Computed or declared `text-transform` | Nonempty string | Yes | None | Reject explicit null |
| own_text_utf16_len | Collapsed trimmed direct text length in UTF-16 units | Non-negative integer | Yes | None | Reject negative value |

Valid example: `is_heading = false`, `text_transform = "uppercase"`, `own_text_utf16_len = 162`.
Rejected example: `own_text_utf16_len = -5`; fails with `NegativeTextLength`.

## Model definition for Justification column record

Identity is `(snapshot_id, element_index)`. Immutable once captured; deleted with parent snapshot.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| snapshot_id | Parent snapshot identifier | Nonempty string | Yes | None | Reject empty identifier |
| element_index | Document-order element index | Non-negative integer | Yes | None | Reject duplicate index |
| text_align | Computed or declared `text-align` | Nonempty string | Yes | None | Reject explicit null |
| effective_hyphens | `hyphens` or fallback `-webkit-hyphens` | Nonempty string | Yes | `"none"` | Reject explicit null |
| measure_px | Column width in px | Positive number or null | Conditional | `null` | `null` when static width unresolved |
| font_size_px | Font size in px | Positive number | Yes | None | Reject zero or negative |
| chars_per_line | `measure_px / (font_size_px * 0.5)` | Positive number or null | Conditional | `null` | Require when `measure_px` present |
| renders_two_lines | Browser line count >= 2 or static length > `chars_per_line` | Boolean or null | Conditional | `null` | Require when `chars_per_line` present |
| word_space_free_script | True for CJK, Thai, or Arabic script | Boolean | Yes | None | Reject explicit null |

Valid example: `text_align = "justify"`, `effective_hyphens = "none"`, `measure_px = 256.0`, `font_size_px = 16.0`, `chars_per_line = 32.0`, `renders_two_lines = true`, `word_space_free_script = false`.
Rejected example: `measure_px = 256.0` with `chars_per_line = null`; fails with `MissingCharsPerLine`.

## Model definition for Spacing and alignment outcome

Identity is `(snapshot_id, rule_id, config_hash)`. Immutable once evaluated; deleted with snapshot.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| snapshot_id | Parent snapshot identifier | Nonempty string | Yes | None | Reject unknown snapshot |
| rule_id | Rule identifier | `extreme-negative-tracking`, `wide-tracking`, `tight-leading`, `all-caps-body`, or `justified-text` | Yes | None | Reject unlisted rule identifier |
| status | Evaluation result | `pass`, `fail`, `advisory`, `unknown`, or `not-applicable` | Yes | None | Reject unknown status |
| severity | Catalog or fine-print severity | `warning` or `advisory` | Yes | None | Reject invalid severity |
| status_reason | Explanation for `unknown` or `not-applicable` | Nonempty string or null | Conditional | `null` | Require for `unknown` or `not-applicable` |
| findings_count | Number of recorded findings | Non-negative integer | Yes | None | Require `0` for `pass`/`unknown`/`not-applicable` |

Valid example: `rule_id = "justified-text"`, `status = "unknown"`, `severity = "warning"`, `status_reason = "Declared percentage width cannot resolve static column measure"`, `findings_count = 0`.
Rejected example: `status = "fail"` with `findings_count = 0`; fails with `EmptyFailureFindings`.

## Relationships and model diagram

```mermaid
erDiagram
    TrackingMeasurement ||--|{ SpacingAndAlignmentOutcome : informs
    LeadingMeasurement ||--|{ SpacingAndAlignmentOutcome : informs
    CasingRunRecord ||--|{ SpacingAndAlignmentOutcome : informs
    JustificationColumnRecord ||--|{ SpacingAndAlignmentOutcome : informs
```

Each measurement model is keyed by `(snapshot_id, element_index)` and feeds `SpacingAndAlignmentOutcome`.
Deleting a snapshot removes all element records and derived outcomes together.

## State transitions

Captured typography metrics and outcomes are immutable records.
Evaluation transitions from capture check through surface and resolution verification to the terminal outcome.

```mermaid
stateDiagram-v2
    [*] --> Captured : Extractor collects style metrics
    Captured --> NotApplicable : Surface lacks rule support
    Captured --> UnresolvedMetric : Relative width or line height unresolved
    Captured --> Evaluated : All required metrics resolved
    NotApplicable --> TerminalOutcome : Emit not-applicable with reason
    UnresolvedMetric --> TerminalOutcome : Emit unknown with reason
    Evaluated --> TerminalOutcome : Emit pass, fail, or advisory
```

Missing optional `letter_spacing` (`normal` / `0`) evaluates as zero rather than failing; missing required measure on a justified block emits `unknown`.

## Compatibility requirements

- `tight-leading` must preserve two-decimal rounding (`round(ratio * 100) / 100 < 1.3`) so `1.30` always passes on replay.
- `extreme-negative-tracking` and `wide-tracking` must preserve CJK range definitions across the 256-character sample window.
- `justified-text` must retain the `45.0` character-per-line threshold and CJK/Thai/Arabic exemptions.

## Owner approval

- **Reviewed revision**: Pending initial owner review
- **Decision**: Pending owner review
- **Date**: Pending
- **Evidence**: Owner must approve these model definitions, state transitions, and compatibility rules before technical planning begins.
