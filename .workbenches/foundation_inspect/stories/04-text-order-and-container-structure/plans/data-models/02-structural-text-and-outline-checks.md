# Data models for structural text and outline checks

Feature reference: [Structural text and outline checks](../../features/02-structural-text-and-outline-checks.md).
Obtain explicit owner confirmation of the feature and these models before writing the technical plan.

## Model inventory

| Model | Purpose | Owner and source of truth | Related law or scenario |
| --- | --- | --- | --- |
| Container tree snapshot | Holds candidate card containers and capture completeness | Surface extractor | L1, L4 |
| Descendant text spot | Holds cleaned descendant text and structural signature | Surface extractor | L1, L2 |
| Heading outline entry | Holds ordered heading level, location, and footer identity | Surface extractor | L3, L4 |
| Structural rule outcome | Stores immutable rule status, severity, and reason | Structural evaluator | L1, L2, L3, L4 |

## Model definition for Container tree snapshot

Identity is `(snapshot_id, container_index)`. Each candidate container inside a document snapshot receives a zero-based sequential index.
Operations: create during HTML or browser extraction, read during evaluation and replay, never mutated in place, remove with parent snapshot.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| snapshot_id | Parent snapshot identifier | Nonempty string | Yes | None | Reject empty identifier |
| container_index | Document-order index of card container | Non-negative integer | Yes | None | Reject duplicate index in snapshot |
| container_tag | Lowercase HTML tag name | `div`, `section`, `article`, `aside`, `main`, `figure`, `form`, `fieldset`, `details`, or `li` | Yes | None | Reject unlisted container tag |
| selector_label | Short container selector for reporting | Nonempty string | Yes | None | Reject empty string |
| is_card_like | True when shadow or 3+ border sides and radius or alpha > 0.1 | Boolean | Yes | None | Reject explicit null |
| is_visible | Painted in browser or `display != none` in static | Boolean | Yes | None | Reject explicit null |
| under_skip_region | Inside navigation, table, select, menu, or `aria-hidden` | Boolean | Yes | None | Reject explicit null |
| descendant_count | Count of element descendants inside container | Non-negative integer | Yes | None | Reject negative value |
| capture_complete | True when whole document tree finished extraction | Boolean | Yes | None | Reject explicit null |
| incomplete_reason | Reason when `capture_complete` is false | Nonempty string or null | Conditional | `null` | Require when `capture_complete = false` |

Valid example: `container_tag = "div"`, `selector_label = ".card"`, `is_card_like = true`, `is_visible = true`, `under_skip_region = false`, `descendant_count = 12`, `capture_complete = true`.
Rejected example: `container_tag = "nav"`; fails with `DisallowedContainerTag` and adds no container record.

## Model definition for Descendant text spot

Identity is `(snapshot_id, container_index, spot_index)`. Immutable once captured; deleted with parent snapshot.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| snapshot_id | Parent snapshot identifier | Nonempty string | Yes | None | Reject empty identifier |
| container_index | Owning non-nested card container index | Non-negative integer | Yes | None | Reject unknown container |
| spot_index | Document-order index inside container | Non-negative integer | Yes | None | Reject duplicate index |
| direct_text | Cleaned inline text | String, 4 to 48 UTF-16 units | Yes | None | Reject outside `4..=48` UTF-16 units |
| has_ascii_letter | Contains at least one `a..=z` or `A..=Z` letter | Boolean (`true` required for candidate) | Yes | None | Reject false candidate spot |
| structural_signature | Normalized `tag.sortedClasses` hop path joined by `>` | Nonempty string | Yes | None | Reject empty signature |
| is_visible | Descendant visible at capture | Boolean | Yes | None | Reject explicit null |

Format: `structural_signature` strips generated hash tokens (four or more hex characters with at least one digit) before sorting class names by UTF-16 code unit.
Valid example: `direct_text = "Learn more"`, `has_ascii_letter = true`, `structural_signature = "div.footer>a.cta"`, `is_visible = true`.
Rejected example: `direct_text = "Go"` (2 UTF-16 units); fails length bounds with `TextLengthOutOfBounds`.

## Model definition for Heading outline entry

Identity is `(snapshot_id, heading_index)`. Immutable once captured; deleted with parent snapshot.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| snapshot_id | Parent snapshot identifier | Nonempty string | Yes | None | Reject empty identifier |
| heading_index | Document-order zero-based heading index | Non-negative integer | Yes | None | Reject duplicate index |
| level | Numbered heading level | Integer `1..=6` | Yes | None | Reject values outside `1..=6` |
| trimmed_text | Whitespace-collapsed text capped at 60 UTF-16 units | String (may be empty) | Yes | None | Truncate or reject above 60 UTF-16 units |
| source_offset | Byte offset in source document when static | Non-negative integer or null | Conditional | `null` | Require non-null on `html` or `server` surface |
| footer_identity | Nearest `footer`, `contentinfo`, or `#footer` identifier | Nonempty string or null | No | `null` | Reject empty string (use `null` when absent) |
| visible_in_outline | True unless mockup or unpainted in browser | Boolean | Yes | None | Reject explicit null |

Valid example: `heading_index = 1`, `level = 3`, `trimmed_text = "Site search"`, `source_offset = 412`, `footer_identity = null`, `visible_in_outline = true`.
Rejected example: `level = 7`; fails with `InvalidHeadingLevel` and discards entry.

## Model definition for Structural rule outcome

Identity is `(snapshot_id, rule_id, config_hash)`. Immutable once evaluated; deleted with snapshot.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| snapshot_id | Parent snapshot identifier | Nonempty string | Yes | None | Reject unknown snapshot |
| rule_id | Rule identifier | `repeated-container-text` or `skipped-heading` | Yes | None | Reject unlisted rule identifier |
| status | Evaluation result | `pass`, `fail`, `unknown`, or `not-applicable` | Yes | None | Reject unknown status |
| severity | Rule severity | `warning` | Yes | None | Must equal `warning` |
| status_reason | Explanation for `unknown` or `not-applicable` | Nonempty string or null | Conditional | `null` | Require for `unknown` or `not-applicable` |
| findings_count | Number of recorded findings | Non-negative integer | Yes | None | Require `0` unless `status = "fail"` |

Valid example: `rule_id = "skipped-heading"`, `status = "not-applicable"`, `severity = "warning"`, `status_reason = "SVG source lacks numbered heading levels h1 to h6"`, `findings_count = 0`.
Rejected example: `status = "not-applicable"` with `status_reason = null`; fails with `MissingStatusReason` and emits no outcome.

## Relationships and model diagram

```mermaid
erDiagram
    ContainerTreeSnapshot ||--o{ DescendantTextSpot : contains
    ContainerTreeSnapshot ||--|{ StructuralRuleOutcome : informs
    HeadingOutlineEntry ||--|{ StructuralRuleOutcome : informs
```

`ContainerTreeSnapshot` owns its `DescendantTextSpot` entries through `(snapshot_id, container_index)`.
`HeadingOutlineEntry` records belong directly to the parent snapshot in document order.
Deleting the parent snapshot removes all containers, spots, headings, and structural outcomes atomically.

## State transitions

Captured container trees, spots, headings, and outcomes are immutable once saved.
Evaluation transitions a snapshot from raw capture through applicability and completeness checks to a final outcome.

```mermaid
stateDiagram-v2
    [*] --> Captured : Extractor finishes document walk
    Captured --> NotApplicable : Surface lacks HTML cards or h1-h6
    Captured --> Incomplete : Document capture hit cap
    Captured --> Evaluated : Complete HTML or browser tree
    NotApplicable --> TerminalOutcome : Emit not-applicable with reason
    Incomplete --> TerminalOutcome : Emit unknown with reason
    Evaluated --> TerminalOutcome : Emit pass or fail findings
```

A missing footer identity does not block evaluation; it represents a heading outside any footer container.
An incomplete tree capture cannot reach `Evaluated` and must emit `unknown`.

## Compatibility requirements

- Existing live `skipped-heading` snapshots without `source_offset` must replay identically on browser and Wasm surfaces when `source_offset` is `null`.
- Static HTML `skipped-heading` captures must populate non-null `source_offset` values without altering live replay keys.
- `repeated-container-text` snapshots must preserve the `4..=48` UTF-16 text range, `250` descendant cap, and `3`-occurrence by `3`-signature threshold.

## Owner approval

- **Reviewed revision**: Pending initial owner review
- **Decision**: Pending owner review
- **Date**: Pending
- **Evidence**: Owner must approve these model definitions, state transitions, and compatibility rules before technical planning begins.
