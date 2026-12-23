# Data models for static source observation

This document defines the domain data models for [Static source observation](../../features/03-static-source-observation.md).
Owner approval is pending before technical exploration begins.
After owner approval, link this document from `plans/technicals/03-static-source-observation/core.md`.

## Model inventory

| Model | Purpose | Owner and source of truth | Related law or scenario |
| --- | --- | --- | --- |
| Source snapshot | Immutable static source capture for HyperText Markup Language (HTML) or Scalable Vector Graphics (SVG) | Static observer | L1, L2, I1, I4 |
| Heading entry | Ordered heading with source location and footer ancestry | Static observer | L2, L3 |
| Copy measurement | Text normalization and em-dash plus separator metrics | Static observer | L4, L5, I2 |
| Rule outcome | Evaluation result with status, severity, counts, and reason | Rule evaluator | L3, L4, L5, I2, I3, I4 |

## Model definition for Source snapshot

A source snapshot uses a unique `snapshot_id` per static file observation.
It is completely immutable once parsed from disk without launching a browser.
The static observer creates and saves it; the rule evaluator reads it repeatedly for evaluation and deterministic replay; callers never modify it.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| snapshot_id | Unique static snapshot identity | Nonempty string | Yes | None | Reject duplicates, empty, or null values |
| source_surface | Static markup format | Choice of `html` or `svg` | Yes | None | Reject browser or unknown surfaces, or null |
| target_path | Path to static file on disk | Nonempty file path string | Yes | None | Reject empty, unreadable, or null paths |
| text_length_limit | Configured body text cap in characters | Integer > 0 | Yes | None | Reject zero, negative, or null values |
| separator_scan_limit | Configured separator scan iteration cap | Integer > 0 | Yes | None | Reject zero, negative, or null values |
| browser_launched | Whether any browser process started | Boolean (always `false`) | Yes | None | Reject `true` |

All fields are required on creation with no missing-value defaults and no null values allowed.
Read and replay operations preserve the snapshot unchanged.

- **Valid example**: `snapshot_id = "src-10"`, `source_surface = "html"`, `target_path = "fixtures/article.html"`, `text_length_limit = 100000`, `separator_scan_limit = 2000`, `browser_launched = false`.
- **Rejected example**: `snapshot_id = "src-11"`, `source_surface = "html"`, `separator_scan_limit = 0`. Observation fails with invalid-limit error, and no snapshot is stored.

## Model definition for Heading entry

A heading entry uses the composite key `(snapshot_id, document_order_index)` inside one source snapshot.
It is an immutable child record ordered strictly as headings appear in the static document.
The static observer creates heading entries while parsing `html` files (`svg` snapshots have zero heading entries), and the evaluator reads them.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| snapshot_id | Owning source snapshot identity | Nonempty string matching a `SourceSnapshot` | Yes | None | Reject unknown snapshot |
| document_order_index | Zero-based position in document | Integer >= 0, strictly increasing per snapshot | Yes | None | Reject duplicates or out-of-order indices |
| level | Heading hierarchy level | Integer from `1` through `6` | Yes | None | Reject values < 1, > 6, or null |
| trimmed_text | Trimmed heading text content | String (may be empty) | Yes | None | Reject explicit null values |
| source_location | Exact file line and column or byte offset | Nonempty string (format `line:col` or byte offset) | Yes | None | Reject empty or null locations |
| footer_identity | Nearest enclosing footer container identity | Nonempty string (`footer`, `contentinfo`, or `#footer`) or null | No | `null` | Reject empty non-null strings |

A missing `footer_identity` defaults to `null` (heading is outside a footer), while an empty non-null string fails validation.

- **Valid example**: `snapshot_id = "src-10"`, `document_order_index = 2`, `level = 3`, `trimmed_text = "Support"`, `source_location = "42:5"`, `footer_identity = "footer#site-footer"`.
- **Rejected example**: `snapshot_id = "src-10"`, `document_order_index = 2`, `level = 7`, `source_location = ""`. Entry creation fails with invalid-heading error, and snapshot creation aborts without partial data.

## Model definition for Copy measurement

A copy measurement uses `snapshot_id` as its 1-to-1 key with its owning source snapshot.
It is immutable after static observation completes.
The static observer creates it after stripping script, style, and tag markup, and the rule evaluator reads it for `em-dash-overuse`.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| snapshot_id | Owning source snapshot identity | Nonempty string matching a `SourceSnapshot` | Yes | None | Reject duplicates or unknown snapshots |
| normalized_body_text | Extracted prose after stripping tags, script, and style | String (may be empty) | Yes | None | Reject explicit null values |
| normalized_text_units | Length of normalized body text in characters | Integer >= 0 | Yes | None | Reject negative values or mismatch |
| decoded_em_dash_count | Count of decoded em-dash entities and hyphen pairs | Integer >= 0 | Yes | None | Reject negative or null values |
| chinese_double_dash_count | Count of Chinese double-dash forms | Integer >= 0 | Yes | None | Reject negative or null values |
| qualifying_separator_count | Count of qualifying list-separator dashes | Integer >= 0 | Yes | None | Reject negative or null values |
| separator_scan_complete | Whether separator collection finished within limit | Boolean (`true` or `false`) | Yes | None | Reject explicit null values |
| stopped_by_limit | Name of scan limit when incomplete | Nonempty string when `separator_scan_complete` is `false`; null when `true` | Conditional | `null` | Reject incomplete scan without limit name |

Unit rules: `normalized_text_units` counts Unicode scalar text units; horizontal hyphen rules longer than valid em-dash patterns are excluded from `decoded_em_dash_count`.

- **Valid example**: `snapshot_id = "src-10"`, `normalized_text_units = 4200`, `decoded_em_dash_count = 9`, `chinese_double_dash_count = 0`, `qualifying_separator_count = 3`, `separator_scan_complete = true`, `stopped_by_limit = null`.
- **Rejected example**: `snapshot_id = "src-12"`, `separator_scan_complete = false`, `stopped_by_limit = null`. Measurement validation fails with missing-limit-reason error, preventing silent pass evaluation.

## Model definition for Rule outcome

A rule outcome uses the composite key `(snapshot_id, rule_id, settings_digest)` per evaluation or replay.
It is immutable once produced from a source snapshot and explicit rule settings.
The rule evaluator creates it; callers read it and compare replay runs against original runs.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| outcome_id | Unique rule outcome identity | Nonempty string | Yes | None | Reject duplicates, empty, or null values |
| snapshot_id | Evaluated source snapshot identity | Nonempty string matching a `SourceSnapshot` | Yes | None | Reject unknown snapshot |
| rule_id | Evaluated rule name | Choice of `skipped-heading` or `em-dash-overuse` | Yes | None | Reject unknown or null rule names |
| settings_digest | Digest of explicit rule configuration settings | Nonempty string | Yes | None | Reject empty or null digests |
| severity | Severity assigned to the finding | Choice of `error`, `warning`, `advisory`, or `none` | Yes | None | Reject null or unknown severity |
| status | Evaluation verdict | Choice of `pass`, `fail`, `advisory`, `unknown`, or `not-applicable` | Yes | None | Reject `pass` when separator scan is incomplete |
| reason | Human-readable explanation of verdict | Nonempty string when status is not `pass`; null or string on `pass` | Conditional | `null` | Reject `fail`, `advisory`, `unknown`, or `not-applicable` without reason |
| is_replay | Whether outcome came from replay | Boolean (`true` or `false`) | No | `false` | Reject explicit null values |

Rule logic: `skipped-heading` on `svg` always produces `status = "not-applicable"` with a reason explaining missing numbered heading levels.
An incomplete `separator_scan_complete = false` always produces `status = "unknown"` naming the limit that stopped collection.

- **Valid example**: `outcome_id = "out-5"`, `snapshot_id = "src-10"`, `rule_id = "skipped-heading"`, `settings_digest = "cfg-1"`, `severity = "warning"`, `status = "fail"`, `reason = "Heading jumps from level 1 at 10:1 to level 3 at 22:1"`, `is_replay = false`.
- **Rejected example**: `snapshot_id = "src-13"` (with `separator_scan_complete = false`), `rule_id = "em-dash-overuse"`, `status = "pass"`. Outcome validation fails with incomplete-evidence-pass error, preserving the snapshot untouched.

## Relationships and model diagram

```mermaid
erDiagram
    SourceSnapshot ||--o{ HeadingEntry : contains
    SourceSnapshot ||--|| CopyMeasurement : records
    SourceSnapshot ||--o{ RuleOutcome : produces
```

One source snapshot owns zero or more ordered heading entries, one copy measurement, and zero or more rule outcomes.
Each child record holds the `snapshot_id` reference to its owning source snapshot.
Because a source snapshot is immutable, deleting or modifying a heading entry or copy measurement independently is rejected.

## State transitions

All four models in this feature (`Source snapshot`, `Heading entry`, `Copy measurement`, and `Rule outcome`) are immutable once created.
They have no state transitions after creation.
Replaying a saved source snapshot with identical explicit settings always reads the immutable snapshot and creates an identical rule outcome without modifying prior records.

## Compatibility requirements

Replaying archived source snapshots must keep producing identical rule outcomes when default thresholds change for new runs.
Adding new footer container selectors or new static source rules must preserve existing `html` and `svg` snapshot schemas.
Changing entity-decoding or separator-subtraction rules requires owner confirmation before changing existing outcomes.

## Owner approval

- **Reviewed revision**: Initial draft
- **Decision**: Pending owner review
- **Date**: Pending
- **Evidence**: Pending explicit owner approval before technical plan authoring
