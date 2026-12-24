# Data models for font face, size, and hierarchy checks

Feature reference: [Font face, size, and hierarchy checks](../../features/01-font-face-size-and-hierarchy.md).
Obtain explicit owner confirmation of the feature and these models before writing the technical plan.

## Model inventory

| Model | Purpose | Owner and source of truth | Related law or scenario |
| --- | --- | --- | --- |
| Font stack observation | Captures primary font usage, share, and face load state | Surface extractor | L1, L6 |
| Role size sample | Captures element role, rounded size, and weight | Surface extractor | L2, L6 |
| Display headline record | Captures hero heading style, size, length, and viewport dominance | Surface extractor | L3, L4, L6 |
| Micro-text sample | Captures small-text measurements, contexts, and fine-print tier | Surface extractor | L5, L6 |
| Font and size outcome | Stores immutable rule status, severity, and reason | Typography evaluator | L1, L2, L3, L4, L5, L6 |

## Model definition for Font stack observation

Identity is `(snapshot_id, normalized_primary_face)`. Immutable once captured; deleted with parent snapshot.
Operations: create during page extraction, read during evaluation and replay, never mutated in place, remove on snapshot expiry.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| snapshot_id | Parent snapshot identifier | Nonempty string | Yes | None | Reject empty identifier |
| normalized_primary_face | Lowercased primary face with quotes removed and separators collapsed | Nonempty string | Yes | None | Reject empty string or CSS generic |
| element_count | Number of qualifying text elements using this primary face | Positive integer | Yes | None | Reject zero or negative |
| total_text_elements | Total qualifying text elements on page | Positive integer | Yes | None | Reject if less than `element_count` |
| boxed_char_share | Share of boxed text characters set in this face | Number `0.0..=1.0` or null | Conditional | `null` | Require non-null on `browser` surface |
| hostname | Page hostname for brand-domain exemption | Nonempty string or null | No | `null` | Reject empty string (use `null`) |
| page_is_mostly_cjk | True when CJK letters exceed half of all letters | Boolean or null | Conditional | `null` | Require non-null on `browser` surface |
| latin_letter_share | Share of page letters set in Latin by this face | Number `0.0..=1.0` or null | Conditional | `null` | Require when `page_is_mostly_cjk = true` |
| face_proven_unloaded | True only when both font-face lists prove face never drew | Boolean or null | Conditional | `null` | Must be `null` or `false` if face lists absent |

Valid example: `normalized_primary_face = "inter"`, `element_count = 21`, `total_text_elements = 34`, `boxed_char_share = 0.62`, `face_proven_unloaded = false`.
Rejected example: `element_count = 40` with `total_text_elements = 34`; fails with `ElementCountExceedsTotal` and discards record.

## Model definition for Role size sample

Identity is `(snapshot_id, sample_index)`. Immutable once captured; deleted with parent snapshot.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| snapshot_id | Parent snapshot identifier | Nonempty string | Yes | None | Reject empty identifier |
| sample_index | Document-order index of sample | Non-negative integer | Yes | None | Reject duplicate index |
| role | Element role | `h1`..`h6` or `body` | Yes | None | Reject unknown role |
| font_size_px | Font size rounded to nearest tenth px | Number `8.0 <= x < 200.0` | Yes | None | Reject outside `[8.0, 200.0)` |
| font_weight | Numeric font weight | Number `100.0..=1000.0` or null | No | `null` | Reject negative or zero weight |

Units: `font_size_px` is in CSS pixels rounded to `0.1` px precision.
Valid example: `role = "h2"`, `font_size_px = 16.0`, `font_weight = 600.0`.
Rejected example: `font_size_px = 240.0`; fails with `FontSizeOutOfLadderBounds` and skips sample.

## Model definition for Display headline record

Identity is `(snapshot_id, element_index)`. Immutable once captured; deleted with parent snapshot.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| snapshot_id | Parent snapshot identifier | Nonempty string | Yes | None | Reject empty identifier |
| element_index | Document-order index of heading or italic descendant | Non-negative integer | Yes | None | Reject duplicate index |
| tag_name | Heading tag | `h1` or `h2` | Yes | None | Reject tags other than `h1`/`h2` |
| font_style | Resolved or computed font style | Nonempty string | Yes | None | Reject explicit null |
| primary_family | Resolved primary non-generic family or null | String or null | No | `null` | Reject empty string |
| stack_has_generic_serif | True when stack includes `serif` | Boolean | Yes | None | Reject explicit null |
| font_size_px | Computed or resolved size in px | Positive number | Yes | None | Reject zero or negative |
| text_utf16_len | Collapsed heading text length in UTF-16 units | Non-negative integer | Yes | None | Reject negative value |
| below_fold | True when `rect.top + scrollY >= viewportHeight` | Boolean or null | Conditional | `null` | Require non-null on `browser` surface |
| viewport_height_ratio | `rect.height / viewportHeight` | Non-negative number or null | Conditional | `null` | Require when box and viewport exist |
| viewport_area_ratio | `(rect.width * rect.height) / (vw * vh)` | Non-negative number or null | Conditional | `null` | Require when box and viewport exist |

Valid example: `tag_name = "h1"`, `font_style = "italic"`, `primary_family = "fraunces"`, `font_size_px = 88.0`, `text_utf16_len = 20`.
Rejected example: `font_size_px = 0.0`; fails with `NonPositiveFontSize` and rejects record.

## Model definition for Micro-text sample

Identity is `(snapshot_id, element_index)`. Immutable once captured; deleted with parent snapshot.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| snapshot_id | Parent snapshot identifier | Nonempty string | Yes | None | Reject empty identifier |
| element_index | Document-order element index | Non-negative integer | Yes | None | Reject duplicate index |
| tag_name | Lowercase element tag | Nonempty string | Yes | None | Reject empty tag |
| own_text_utf16_len | Trimmed direct text length in UTF-16 units | Non-negative integer | Yes | None | Reject negative value |
| total_text_utf16_len | Trimmed subtree text length in UTF-16 units | Non-negative integer | Yes | None | Reject if less than `own_text_utf16_len` |
| drawn_font_size_px | Computed size scaled by SVG viewBox ratio when SVG | Positive number or null | Conditional | `null` | Require `null` when SVG viewBox scale unavailable |
| role_kind | Classification for undersized UI rule | `interactive`, `furniture`, `button_box`, `short_own`, or `other` | Yes | None | Reject unknown role kind |
| smallprint_tier | Fine-print tier | `none`, `advisory`, or `exempt` | Yes | None | Reject unknown tier |
| is_micro_or_mock | Advisory flag for micro-label or mockup frame | Boolean | Yes | None | Reject explicit null |
| is_exempt_context | True for `sub`/`sup`/code/visually hidden/uppercase-body skip | Boolean | Yes | None | Reject explicit null |

Valid example: `tag_name = "a"`, `own_text_utf16_len = 13`, `total_text_utf16_len = 13`, `drawn_font_size_px = 8.0`, `role_kind = "interactive"`, `smallprint_tier = "none"`, `is_micro_or_mock = false`, `is_exempt_context = false`.
Rejected example: `own_text_utf16_len = 30` with `total_text_utf16_len = 20`; fails with `TextLengthInvariantViolation` and discards sample.

## Model definition for Font and size outcome

Identity is `(snapshot_id, rule_id, config_hash)`. Immutable once evaluated; deleted with snapshot.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| snapshot_id | Parent snapshot identifier | Nonempty string | Yes | None | Reject unknown snapshot |
| rule_id | Font or size rule identifier | `overused-font`, `flat-type-hierarchy`, `italic-serif-display`, `oversized-h1`, `tiny-text`, or `undersized-ui-text` | Yes | None | Reject unlisted rule identifier |
| status | Evaluation result | `pass`, `fail`, `advisory`, `unknown`, or `not-applicable` | Yes | None | Reject unknown status |
| severity | Catalog or demoted severity | `warning` or `advisory` | Yes | None | Must match catalog or documented demotion |
| status_reason | Explanation for `unknown` or `not-applicable` | Nonempty string or null | Conditional | `null` | Require when `status` is `unknown` or `not-applicable` |
| findings_count | Number of recorded findings | Non-negative integer | Yes | None | Require `0` for `pass`/`unknown`/`not-applicable` |

Valid example: `rule_id = "tiny-text"`, `status = "unknown"`, `severity = "warning"`, `status_reason = "Static HTML cannot scale SVG text by rendered viewBox ratio"`, `findings_count = 0`.
Rejected example: `status = "unknown"` with `status_reason = null`; fails with `MissingStatusReason`.

## Relationships and model diagram

```mermaid
erDiagram
    FontStackObservation ||--|{ FontAndSizeOutcome : informs
    RoleSizeSample ||--|{ FontAndSizeOutcome : informs
    DisplayHeadlineRecord ||--|{ FontAndSizeOutcome : informs
    MicroTextSample ||--|{ FontAndSizeOutcome : informs
```

All four measurement models belong to one parent `snapshot_id` and are read-only inputs to `FontAndSizeOutcome`.
Deleting the parent snapshot removes all four measurement sets and their derived outcomes together.

## State transitions

All captured measurements and outcomes are immutable records.
Evaluation transitions from capture verification to surface applicability and threshold evaluation.

```mermaid
stateDiagram-v2
    [*] --> Captured : Extractor records font and size facts
    Captured --> NotApplicable : Surface lacks HTML/browser typography
    Captured --> Incomplete : Cascade, face lists, or SVG scale missing
    Captured --> Evaluated : Complete metrics present
    NotApplicable --> TerminalOutcome : Emit not-applicable with reason
    Incomplete --> TerminalOutcome : Emit unknown with reason
    Evaluated --> TerminalOutcome : Emit pass, fail, or advisory
```

Missing optional `face_proven_unloaded` prevents exemption rather than emitting `unknown`; missing required cascade or SVG scale emits `unknown`.

## Compatibility requirements

- `overused-font` snapshots must retain the exact 17-face deny list and 3 brand-domain owner groups.
- `flat-type-hierarchy` must preserve `0.1` px rounding, `1.25` step ratio, and `200` weight-separation advisory behavior across replays.
- `undersized-ui-text` must compare floor differences in thousandths of a pixel (`0.1` px tolerance) so `10.9` px fails and `11.0` px passes.

## Owner approval

- **Reviewed revision**: Pending initial owner review
- **Decision**: Pending owner review
- **Date**: Pending
- **Evidence**: Owner must approve these model definitions, state transitions, and compatibility rules before technical planning begins.
