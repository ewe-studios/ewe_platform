# Data models for Palette, text color, and contrast

Feature: [Palette, text color, and contrast](../../features/01-palette-text-color-and-contrast.md).

## Model inventory

| Model | Purpose | Owner and source of truth | Related law or scenario |
| --- | --- | --- | --- |
| TextContrastSample | Holds foreground ink, visible ink, resolved backdrop or gradient stops, typography metrics, and text clip status. | Surface observer | L1, L2, L6 |
| PaletteHueTally | Tracks page-level purple and cyan tell votes, held neon-ink hits, and design-token waivers. | Rule evaluator | L3 |
| RootCreamSample | Holds body or root color, browser covering ground, cream band status, and utility tokens. | Surface observer | L4 |
| GradientTextDecl | Holds background-clip layers, gradient stop colors, and utility clip pairs. | Surface observer | L5 |
| ContrastPaletteOutcome | Holds final status, severity, findings, and `unknown` or `not-applicable` reasons. | Rule evaluator | L1, L2, L3, L4, L5, L6 |

## Model definition for TextContrastSample

`TextContrastSample` captures one text-bearing element's color and contrast inputs (`snapshot_id` + `node_id`).
Created during surface extraction or visual-contrast sampling, read by `gray-on-color` and `low-contrast`, immutable.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| snapshot_id | Parent snapshot identity | Non-empty string | Yes | None | Reject unknown snapshot |
| node_id | Target text element identity | Positive integer `>= 1` | Yes | None | Reject `0` or duplicate |
| text_rgba | Declared or computed ink color | Four integers `0..255` (`r`, `g`, `b`, `a`) | Yes | None | Reject out-of-range channels |
| visible_text_rgba | Optional adapter-resolved visible ink | Four integers `0..255` or `null` | No | `null` | Composite only when present and `a < 255` |
| effective_bg_rgb | Resolved opaque background color | Three integers `0..255` or `null` | No | `null` | Null falls back to `effective_bg_stops` |
| effective_bg_stops | Gradient stops when `effective_bg_rgb` is null | List of RGBA 4-tuples | Yes | `[]` | Both null `effective_bg_rgb` and empty list yield `unknown` |
| font_size_px | Element font size in px | Finite number `> 0` or `null` | No | `null` | Reject `<= 0` |
| font_weight | Numeric font weight (`100..1000`) | Finite number `100..1000` | Yes | `400.0` | Reject outside `100..1000` |
| heavy_face_name | Whether first font family names a bold/heavy face | Boolean | Yes | `false` | Reject non-boolean |
| clips_gradient_to_text | Whether `background-clip: text` paints gradient glyphs | Boolean | Yes | `false` | Selects best-stop scoring when true |

Valid example: `{"snapshot_id": "snap-07-01", "node_id": 7, "text_rgba": [169, 169, 169, 255], "visible_text_rgba": null, "effective_bg_rgb": [255, 255, 255], "effective_bg_stops": [], "font_size_px": 16.0, "font_weight": 400.0, "heavy_face_name": false, "clips_gradient_to_text": false}`.
Rejected example: `{"snapshot_id": "snap-07-01", "node_id": 7, "text_rgba": [300, 0, 0, 255], "font_size_px": -12.0}` fails with `InvalidColorSample` (channel `300 > 255` and negative font size); no sample is stored.

## Model definition for PaletteHueTally

`PaletteHueTally` accumulates `ai-color-palette` evidence and held dark-ground neon hits across one snapshot (`snapshot_id`).
Created at scan start, updated per painted non-ignored element, and finalized at scan end before releasing held hits.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| snapshot_id | Parent snapshot identity | Non-empty string | Yes | None | Reject unknown snapshot |
| design_purple_waived | Whether design-system tokens declare a purple color | Boolean | Yes | `false` | Reject non-boolean |
| has_purple_tell | Whether at least one non-waived painted purple tell voted | Boolean | Yes | `false` | Must stay `false` when `design_purple_waived` is `true` |
| has_cyan_tell | Whether at least one painted cyan tell voted | Boolean | Yes | `false` | Reject non-boolean |
| held_neon_node_ids | Element IDs with held dark-ground neon ink hits | List of positive integers | Yes | `[]` | Reject duplicates or `0` |
| released_neon_count | Count of held neon hits released at scan end | Integer `>= 0` | Yes | `0` | Must be `0` unless both `has_purple_tell` and `has_cyan_tell` are `true` |

Valid example: `{"snapshot_id": "snap-07-01", "design_purple_waived": false, "has_purple_tell": true, "has_cyan_tell": true, "held_neon_node_ids": [18], "released_neon_count": 1}`.
Rejected example: `{"snapshot_id": "snap-07-01", "design_purple_waived": true, "has_purple_tell": true, "has_cyan_tell": true, "held_neon_node_ids": [18], "released_neon_count": 1}` fails with `InconsistentWaiverState` (`has_purple_tell` cannot be true when purple is waived); tally stays unchanged.

## Model definition for RootCreamSample

`RootCreamSample` stores the root page background evidence for `cream-palette` (`snapshot_id`).
Created once per snapshot, read during evaluation, immutable.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| snapshot_id | Parent snapshot identity | Non-empty string | Yes | None | Reject unknown snapshot |
| root_bg_rgb | Effective `body` or fallback `html` RGB channels | Three integers `0..255` or `null` | No | `null` | Reject out-of-range channels |
| covering_ground_rgb | Browser dominant covering color or `null` when static | Three integers `0..255` or `null` | No | `null` | Always `null` on static HTML or server surfaces |
| cream_band_visible | Whether a cream band still shows over non-cream ground | Boolean | Yes | `false` | Reject non-boolean |
| matched_cream_class | Matching Tailwind cream token or arbitrary class | String or `null` | No | `null` | Must match known cream token or valid arbitrary cream class |

Valid example: `{"snapshot_id": "snap-07-01", "root_bg_rgb": [245, 239, 226], "covering_ground_rgb": null, "cream_band_visible": false, "matched_cream_class": null}`.
Rejected example: `{"snapshot_id": "snap-07-01", "root_bg_rgb": [260, 239, 226]}` fails with `InvalidRgbChannel` (`260 > 255`); no root sample is stored.

## Model definition for GradientTextDecl

`GradientTextDecl` captures one candidate for `gradient-text` (`snapshot_id` + `entry_id`).
Created per element or stylesheet rule, read during evaluation, immutable.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| snapshot_id | Parent snapshot identity | Non-empty string | Yes | None | Reject unknown snapshot |
| entry_id | Element or stylesheet declaration identity | Positive integer `>= 1` | Yes | None | Reject `0` or duplicate |
| clip_layers | Comma-split trimmed `background-clip` layer tokens | Non-empty list of strings or empty when class-only | Yes | `[]` | Reject null |
| all_layers_text | Whether every layer in `clip_layers` equals `text` | Boolean | Yes | `false` | Must match `clip_layers` contents |
| distinct_stop_count | Count of distinct parsed colors in gradient stops | Integer `>= 0` | Yes | `0` | Reject `< 0` |
| has_tailwind_pair | Whether both `bg-clip-text` and `bg-gradient-to-` exist | Boolean | Yes | `false` | Reject non-boolean |

Valid example: `{"snapshot_id": "snap-07-01", "entry_id": 4, "clip_layers": ["text"], "all_layers_text": true, "distinct_stop_count": 2, "has_tailwind_pair": false}`.
Rejected example: `{"snapshot_id": "snap-07-01", "entry_id": 4, "clip_layers": ["text", "border-box"], "all_layers_text": true}` fails with `InconsistentClipLayers` (`all_layers_text` must be `false` when `border-box` is present); declaration is rejected.

## Model definition for ContrastPaletteOutcome

`ContrastPaletteOutcome` holds the evaluation outcome for one `(snapshot_id, rule_id)` pair.
Created on evaluation completion, immutable, and deterministically replayable.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| snapshot_id | Evaluated snapshot identity | Non-empty string | Yes | None | Reject unknown snapshot |
| rule_id | Rule identifier | Choice of `gray-on-color`, `low-contrast`, `ai-color-palette`, `cream-palette`, `gradient-text` | Yes | None | Reject unknown rule identifier |
| surface | Inspected surface kind | Choice of `browser`, `html`, `server`, `svg`, `native` | Yes | None | Reject unknown surface |
| status | Evaluation status | Choice of `pass`, `fail`, `advisory`, `unknown`, `not-applicable` | Yes | None | Reject null or unknown status |
| finding_count | Count of emitted findings | Integer `>= 0` | Yes | `0` | Must be `0` when `pass`, `unknown`, or `not-applicable` |
| reason | Mandatory explanation for `unknown` or `not-applicable` | Non-empty string or `null` | Conditional | `null` | Required non-empty when status is `unknown` or `not-applicable` |

Valid example: `{"snapshot_id": "snap-07-01", "rule_id": "low-contrast", "surface": "browser", "status": "advisory", "finding_count": 1, "reason": null}`.
Rejected example: `{"snapshot_id": "snap-07-01", "rule_id": "low-contrast", "surface": "browser", "status": "unknown", "finding_count": 0, "reason": null}` fails with `MissingOutcomeReason` (`unknown` requires a non-empty reason); existing outcome remains unchanged.

## Relationships and model diagram

```mermaid
erDiagram
    TextContrastSample }o--|| ContrastPaletteOutcome : scores_ink_and_contrast
    PaletteHueTally ||--|| ContrastPaletteOutcome : resolves_palette_tells
    RootCreamSample ||--|| ContrastPaletteOutcome : resolves_cream_ground
    GradientTextDecl }o--|| ContrastPaletteOutcome : resolves_gradient_clip
```

Each snapshot owns zero or more `TextContrastSample` and `GradientTextDecl` entries, plus at most one `PaletteHueTally` and one `RootCreamSample`.
Deleting a snapshot removes all contrast samples, hue tallies, root samples, gradient declarations, and outcomes atomically.

## State transitions

`TextContrastSample`, `RootCreamSample`, and `GradientTextDecl` are immutable after capture.
`PaletteHueTally` collects votes across one page scan before releasing or suppressing held dark-ground neon hits.

```mermaid
stateDiagram-v2
    [*] --> Tallying : Start page pass
    Tallying --> Tallying : Record purple or cyan vote and hold neon ink
    Tallying --> Released : Scan ends with purple and cyan tells
    Tallying --> Suppressed : Scan ends with fewer than two tell hues
```

Adding a purple vote when `design_purple_waived` is true leaves `has_purple_tell` false and never transitions a cyan-only page into `Released`.
Replaying a finalized snapshot reproduces the exact `Released` or `Suppressed` result.

## Compatibility requirements

- Adding new Tailwind cream or palette tokens must preserve existing `RootCreamSample` and `PaletteHueTally` field semantics for older snapshots.
- Any adjustment to the 4.5:1 or 3.0:1 bars, near-bar advisory bands (`4.2..4.5`, `2.8..3.0`), or design-token tolerance (`6` RGB units) requires versioned rule settings so historical replay stays exact.

## Owner approval

- Revision: Initial draft (23 December 2026)
- Decision: Pending owner review
- Evidence: Pending explicit owner approval before technical planning
