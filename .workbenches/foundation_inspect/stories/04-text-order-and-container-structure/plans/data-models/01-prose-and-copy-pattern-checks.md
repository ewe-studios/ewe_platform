# Data models for prose and copy pattern checks

Feature reference: [Prose and copy pattern checks](../../features/01-prose-and-copy-pattern-checks.md).
Obtain explicit owner confirmation of the feature and these models before writing the technical plan.

## Model inventory

| Model | Purpose | Owner and source of truth | Related law or scenario |
| --- | --- | --- | --- |
| Prose copy capture | Stores normalized extracted copy and capture limits | Surface extractor | L1, L2, L3, L4, L5 |
| Buzzword scan ledger | Records closed-list match count and sample window | Copy rule evaluator | L1 |
| Aphorism match ledger | Records contrast and rebuttal counts and sample | Copy rule evaluator | L2 |
| Theater phrase match | Records the first matched closed head word and snippet | Copy rule evaluator | L3 |
| Em-dash measurement | Records decoded dashes, separators, and scan completeness | Surface extractor | L4, L5 |
| Prose rule outcome | Stores immutable evaluation status, severity, and reason | Copy rule evaluator | L1, L2, L3, L4, L5 |

## Model definition for Prose copy capture

Identity is the pair `(snapshot_id, surface_kind)`. Only one prose capture exists per snapshot and surface.
It is created once during extraction, read during rule evaluation and replay, never mutated in place, and removed only when its snapshot expires.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| snapshot_id | Parent snapshot identifier | Nonempty string | Yes | None | Reject empty or unknown snapshot |
| surface_kind | Inspected surface kind | `server`, `browser`, `html`, or `svg` | Yes | None | Reject unknown surface value |
| target_ref | File path or page Uniform Resource Locator (URL) | Nonempty string | Yes | None | Reject empty or explicit null |
| body_text | Stripped text after tag and script removal | String (UTF-8), empty allowed | Yes | None | Reject explicit null |
| utf16_length | Length of `body_text` in UTF-16 units | Non-negative integer | Yes | None | Reject mismatch with `body_text` |
| capture_complete | Whether extraction stayed under text caps | Boolean | Yes | None | Reject explicit null |
| incomplete_reason | Reason when `capture_complete` is false | Nonempty string or null | Conditional | `null` | Require nonempty string when incomplete |

Units: `utf16_length` is measured in UTF-16 code units.
Missing fields fail deserialization; explicit `null` on a required field fails validation.
Only the active capture session may write a capture; replay callers have read-only access.

Valid example: `snapshot_id = "snap-101"`, `surface_kind = "html"`, `target_ref = "index.html"`, `body_text = "Share a file with one link"`, `utf16_length = 26`, `capture_complete = true`, `incomplete_reason = null`.
Rejected example: `capture_complete = false` with `incomplete_reason = null`; fails with `MissingIncompleteReason` and writes no capture record.

## Model definition for Buzzword scan ledger

Identity is `(snapshot_id, "marketing-buzzword")`. It is derived once per evaluation and never mutated.
Operations: create during evaluation, read for report formatting, delete with snapshot.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| snapshot_id | Parent snapshot identifier | Nonempty string | Yes | None | Reject empty identifier |
| total_matches | Non-overlapping count across 29 closed phrases | Non-negative integer | Yes | None | Reject negative value |
| first_list_index | Zero-based index in closed phrase table | Integer `0..=28` or null | Conditional | `null` | Require non-null when `total_matches > 0` |
| first_sample | Trimmed 12-unit context window around earliest list match | String (UTF-8) or null | Conditional | `null` | Reject empty string when `total_matches > 0` |

Valid example: `total_matches = 2`, `first_list_index = 23`, `first_sample = "seamless experience"`.
Rejected example: `total_matches = 1`, `first_list_index = null`; fails with `MissingSampleMetadata` and records no finding.

## Model definition for Aphorism match ledger

Identity is `(snapshot_id, "aphoristic-cadence")`. Immutable once created; deleted with snapshot.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| snapshot_id | Parent snapshot identifier | Nonempty string | Yes | None | Reject empty identifier |
| contrast_count | Matches of "Not a/an X. Y." pattern | Non-negative integer | Yes | None | Reject negative value |
| rebuttal_count | Matches of "X. No/Just Y." pattern | Non-negative integer | Yes | None | Reject negative value |
| total_count | Sum of `contrast_count` and `rebuttal_count` | Non-negative integer | Yes | None | Reject if not equal to sum |
| first_sample | First match in scan order, trimmed, max 80 UTF-16 units | String or null | Conditional | `null` | Require when `total_count > 0`; max 80 UTF-16 units |

Valid example: `contrast_count = 1`, `rebuttal_count = 2`, `total_count = 3`, `first_sample = "Not a feature. A platform."`.
Rejected example: `contrast_count = 1`, `rebuttal_count = 2`, `total_count = 4`; fails with `CountSumMismatch` and emits no outcome.

## Model definition for Theater phrase match

Identity is `(snapshot_id, "theater-slop-phrase")`. Immutable once created; deleted with snapshot.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| snapshot_id | Parent snapshot identifier | Nonempty string | Yes | None | Reject empty identifier |
| matched | Whether a closed head word preceded `theater` | Boolean | Yes | None | Reject explicit null |
| head_word | Lowercased word from closed 27-word list | Closed 27-word enum or null | Conditional | `null` | Reject unlisted word when `matched = true` |
| phrase_snippet | Trimmed matched text inside quotes | Nonempty string or null | Conditional | `null` | Require when `matched = true` |

Valid example: `matched = true`, `head_word = "security"`, `phrase_snippet = "\"security theater\""`.
Rejected example: `matched = true`, `head_word = "official"`, `phrase_snippet = "\"official theater\""`; fails with `UnlistedTheaterHeadWord` and emits no advisory.

## Model definition for Em-dash measurement

Identity is `(snapshot_id, surface_kind)`. Immutable once captured; deleted with snapshot.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| snapshot_id | Parent snapshot identifier | Nonempty string | Yes | None | Reject empty identifier |
| raw_dash_count | Counted em-dash and valid hyphen runs | Non-negative integer | Yes | None | Reject negative value |
| removed_choice_lines | Removed rendered `<select>` option lines | Non-negative integer | No | `0` | Reject negative value |
| removed_lone_dash_cells | Removed lone-dash table or grid cells | Non-negative integer | No | `0` | Reject negative value |
| separator_dashes | Qualifying list-separator dashes subtracted | Non-negative integer | No | `0` | Reject if greater than `raw_dash_count` |
| separator_item_cap | Configured maximum list items scanned | Positive integer | No | `2000` | Reject zero or negative cap |
| separator_scan_complete | Whether list separator scan finished under cap | Boolean | Yes | None | Reject explicit null |
| scan_stop_reason | Limit description when scan is incomplete | Nonempty string or null | Conditional | `null` | Require when `separator_scan_complete = false` |
| normalized_utf16_length | Whitespace-collapsed body length in UTF-16 units | Non-negative integer | Yes | None | Reject negative value |

Valid example: `raw_dash_count = 10`, `separator_dashes = 2`, `separator_item_cap = 2000`, `separator_scan_complete = true`, `scan_stop_reason = null`, `normalized_utf16_length = 3400`.
Rejected example: `separator_dashes = 12` with `raw_dash_count = 10`; fails with `SeparatorExceedsRawDashCount` and rejects snapshot save.

## Model definition for Prose rule outcome

Identity is `(snapshot_id, rule_id, config_hash)`. Immutable once evaluated; deleted with snapshot.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| snapshot_id | Parent snapshot identifier | Nonempty string | Yes | None | Reject unknown snapshot |
| rule_id | Prose rule identifier | `marketing-buzzword`, `aphoristic-cadence`, `theater-slop-phrase`, or `em-dash-overuse` | Yes | None | Reject unlisted rule identifier |
| status | Evaluation result | `pass`, `fail`, `advisory`, `unknown`, or `not-applicable` | Yes | None | Reject unknown status |
| severity | Rule severity level | `warning` or `advisory` | Yes | None | Must match rule catalog |
| status_reason | Explanation for `unknown` or `not-applicable` | Nonempty string or null | Conditional | `null` | Require for `unknown` or `not-applicable` |
| finding_count | Number of findings in outcome | `0` or `1` | Yes | None | Require `0` for `pass`/`unknown`/`not-applicable`, `1` for `fail`/`advisory` |

Valid example: `rule_id = "em-dash-overuse"`, `status = "unknown"`, `severity = "advisory"`, `status_reason = "Separator scan stopped at 2000 list items"`, `finding_count = 0`.
Rejected example: `status = "pass"` with `finding_count = 1`; fails with `OutcomeFindingCountMismatch` and discards outcome.

## Relationships and model diagram

```mermaid
erDiagram
    ProseCopyCapture ||--o| BuzzwordScanLedger : informs
    ProseCopyCapture ||--o| AphorismMatchLedger : informs
    ProseCopyCapture ||--o| TheaterPhraseMatch : informs
    ProseCopyCapture ||--o| EmDashMeasurement : extends
    ProseCopyCapture ||--|{ ProseRuleOutcome : produces
```

`ProseCopyCapture` owns the parent snapshot binding for one surface.
Each ledger and `EmDashMeasurement` references `ProseCopyCapture` by `snapshot_id`.
Deleting a snapshot cascades removal to its capture, ledgers, measurements, and outcomes.

## State transitions

Captured snapshots, measurements, and outcomes are immutable records once written.
The evaluation lifecycle transitions from capture validation to rule evaluation or explicit `unknown` reporting.

```mermaid
stateDiagram-v2
    [*] --> Captured : Extractor records copy
    Captured --> Incomplete : Capture or separator cap hit
    Captured --> Evaluated : Complete evidence verified
    Incomplete --> UnknownOutcome : Emit unknown with reason
    Evaluated --> Passed : Threshold not met
    Evaluated --> Reported : Threshold met (fail or advisory)
```

An invalid or incomplete capture never transitions to `Passed`.
Replaying an existing capture with identical configuration always produces the same terminal outcome state.

## Compatibility requirements

- Existing live browser snapshots for `em-dash-overuse` without static source flags must remain replayable with default `separator_item_cap = 2000`.
- Adding explicit `capture_complete` and `separator_scan_complete` fields must require a non-null boolean rather than silently defaulting partial legacy records to `true`.
- Closed phrase lists (`marketing-buzzword` 29 phrases and `theater-slop-phrase` 27 head words) must remain backward-compatible with recorded golden snapshots.

## Owner approval

- **Reviewed revision**: Pending initial owner review
- **Decision**: Pending owner review
- **Date**: Pending
- **Evidence**: Owner must approve these model definitions, state transitions, and compatibility rules before technical planning begins.
