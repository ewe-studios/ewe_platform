# Data models for token allowlists and drift validation

Link to feature: [Token allowlists and drift validation](../../features/02-token-allowlists-and-drift-checks.md).

## Model inventory

| Model | Purpose | Owner and source of truth | Related law or scenario |
| --- | --- | --- | --- |
| Font allowlist entry | Stores normalized primary font family names allowed by `typography.*.fontFamily`. | Token normalizer | L1 |
| Font-size ramp step | Stores literal pixel steps and fluid `clamp()` endpoints resolved at a 16 px root. | Token normalizer | L2 |
| Color allowlist entry | Stores parsed 8-bit sRGB channels, alpha, and palette vs shadow classification. | Token normalizer | L3 |
| Radius allowlist entry | Stores resolved pixel radii and pill-radius declaration state. | Token normalizer | L4 |
| Drift comparison finding | Records rule verdict, surface, measured drift, tolerance, and resolution disposition. | Drift evaluator | L1, L2, L3, L4, L5, L6 |

## Model definition for Font allowlist entry

Identity: `(design_md_path, normalized_family)`. Deduplicated by normalized lowercase font name.
Lifetime: Derived from `DESIGN.md` frontmatter on load; immutable per revision.
Operations: `create`, `read`.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| normalized_family | Lowercase family after stripping `!important`, quotes, `+` -> space, collapsed whitespace | Nonempty lowercase string not in the 17 generic fonts | Yes | None | Reject generic font or empty string |
| source_role | Frontmatter `typography.<role>` key | Nonempty string | Yes | None | Reject missing role key |

Units and precision: Exact string comparison after normalization; zero fuzzy tolerance.
Permission rules: Read-only allowlist entry built from normative `DESIGN.md`.

- **Valid example**: `{ "normalized_family": "public sans", "source_role": "body" }`
- **Rejected example**: `{ "normalized_family": "sans-serif", "source_role": "body" }` -> Validation error `generic_font_excluded`: `sans-serif` is in the 17-entry generic font set and cannot enter the allowlist.

## Model definition for Font-size ramp step

Identity: `(design_md_path, resolved_px, fluid)`.
Lifetime: Derived from `typography.scale` and `typography.*.fontSize` on load; immutable per revision.
Operations: `create`, `read`.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| raw_literal | Lowercase trimmed literal matching `^-?[0-9.]+(?:px\|rem)$` | Nonempty string | Yes | None | Reject `em`, `%`, `vw`, `vh`, or unitless values |
| resolved_px | Pixel size at 16.0 px root | Finite float > 0.0 | Yes | None | Reject non-positive or non-finite values |
| fluid | Whether extracted as an endpoint of `clamp(a, b, c)` | Boolean | Yes | `false` | Require at least one `false` step for `has_font_sizes` |

Units and precision: `px` values kept as-is; `rem` values multiplied by `16.0`. Matching tolerance is `0.5` px.
Permission rules: Used exclusively on server source-scan checks; browser and static HTML/SVG return `not-applicable`.

- **Valid example**: `{ "raw_literal": "1.125rem", "resolved_px": 18.0, "fluid": false }`
- **Rejected example**: `{ "raw_literal": "1.2em", "resolved_px": 19.2, "fluid": false }` -> Validation error `unsupported_size_unit`: only `px` and `rem` literals join the font-size ramp; `em` is rejected.

## Model definition for Color allowlist entry

Identity: `(design_md_path, srgb_key, is_shadow_rule)`. General palette entries deduplicate by `"r,g,b"` triple; shadow entries preserve alpha.
Lifetime: Derived from frontmatter `colors.*`, sidecar `colorMeta`, and sidecar `shadows`; immutable per revision.
Operations: `create`, `read`.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| srgb_key | Rounded `"r,g,b"` key | Nonempty string of three integers | Yes | None | Reject unparseable color inputs |
| red | 8-bit sRGB red channel | Integer `0..=255` (rounded) | Yes | None | Clamp linear conversions before encoding |
| green | 8-bit sRGB green channel | Integer `0..=255` (rounded) | Yes | None | Clamp linear conversions before encoding |
| blue | 8-bit sRGB blue channel | Integer `0..=255` (rounded) | Yes | None | Clamp linear conversions before encoding |
| alpha | Opacity value | Float `0.0..=1.0` | Yes | `1.0` | Reject values outside `0.0..=1.0` |
| is_shadow_rule | Whether entry comes from sidecar `extensions.shadows` | Boolean | Yes | `false` | Enforces `0.02` alpha tolerance when `true` |
| labels | Source token paths (`colors.*` or `sidecar.*`) | List of nonempty strings | Yes | None | Require at least one source label |

Units and precision: Channel tolerance is `6.0` of `255` max absolute difference across red, green, and blue; shadow alpha tolerance is `0.02`.
Permission rules: Built only from normative frontmatter and sidecar entries.

- **Valid example**: `{ "srgb_key": "184,66,46", "red": 184, "green": 66, "blue": 46, "alpha": 1.0, "is_shadow_rule": false, "labels": ["colors.primary"] }`
- **Rejected example**: `{ "srgb_key": "12345", "red": -1, "green": 0, "blue": 0, "alpha": 1.0, "is_shadow_rule": false, "labels": [] }` -> Validation error `invalid_srgb_color`: negative channel and empty labels are rejected; 5-digit hex values cannot be parsed.

## Model definition for Radius allowlist entry

Identity: `(design_md_path, token_name, resolved_px)`.
Lifetime: Derived from frontmatter `rounded.*` and sidecar `roundedMeta`; immutable per revision.
Operations: `create`, `read`.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| token_name | Frontmatter key or `sidecar.<name>...` path | Nonempty string | Yes | None | Reject empty token name |
| raw_value | Trimmed string representation | Nonempty string without `var(` or `%` | Yes | None | Drop empty, `var(`, or `%` entries |
| resolved_px | Pixel value resolved at 16.0 px root | Finite float | Yes | None | Reject non-finite values |
| grants_pill | Whether key or sidecar `role` declares pill (`full`, `pill`, `round`, `rounded-full`) | Boolean | Yes | `false` | Sets system `has_pill_radius` when `true` |

Units and precision: Resolved at `16.0` px root; comparison tolerance is `0.5` px; values `>= 99.0` px pass when `has_pill_radius` is `true`.
Permission rules: Frontmatter `rounded` accepts scalar lengths only; `values`, `aliases`, and `role` belong solely in sidecar `roundedMeta`.

- **Valid example**: `{ "token_name": "sidecar.pill.canonical", "raw_value": "999px", "resolved_px": 999.0, "grants_pill": true }`
- **Rejected example**: `{ "token_name": "card", "raw_value": "var(--radius-md)", "resolved_px": 8.0, "grants_pill": false }` -> Validation error `unresolved_variable_token`: tokens containing `var(` cannot enter the static radius allowlist.

## Model definition for Drift comparison finding

Identity: `(check_id, surface, target_path, line_or_selector, sampled_value)`.
Lifetime: Created per check evaluation; compared across `server` and `browser` runs in the drift loop.
Operations: `create`, `read`, `resolve`.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| check_id | Design-system rule identifier | Choice of `design-system-font`, `design-system-font-size`, `design-system-color`, `design-system-radius` | Yes | None | Reject unknown check id |
| surface | Evaluation surface | Choice of `server`, `html`, `browser`, `native` | Yes | None | Reject `browser`/`html` for `design-system-font-size` unless `not-applicable` |
| status | Evaluation verdict | Choice of `pass`, `advisory`, `fail`, `unknown`, `not-applicable` | Yes | None | Require `not-applicable` when allowlist is absent |
| severity | Finding severity | Choice of `warning`, `advisory`, or `null` | No | `null` | `warning` for font fail; `advisory` for size/color/radius fail |
| sampled_value | Observed raw or computed token value | String or `null` | No | `null` | Required when `status` is `fail` or `advisory` |
| disposition | Drift loop resolution | Choice of `none`, `code_defect`, `approved_token`, `approved_exception` | Yes | `none` | Must never widen tolerance to silence finding |

Units and precision: Severity is `warning` for `design-system-font` and `advisory` for `design-system-font-size`, `design-system-color`, and `design-system-radius`.
Permission rules: Changing `disposition` to `approved_token` or `approved_exception` requires explicit owner confirmation before editing `DESIGN.md`.

- **Valid example**: `{ "check_id": "design-system-color", "surface": "browser", "status": "advisory", "severity": "advisory", "sampled_value": "rgb(255, 0, 0)", "disposition": "code_defect" }`
- **Rejected example**: `{ "check_id": "design-system-font-size", "surface": "browser", "status": "pass", "severity": null, "sampled_value": "19px", "disposition": "none" }` -> Validation error `invalid_surface_verdict`: `design-system-font-size` cannot return `pass` on `browser` surface; must return `not-applicable`.

## Relationships and model diagram

```mermaid
erDiagram
    FontAllowlistEntry }o--o{ DriftComparisonFinding : validates
    FontSizeRampStep }o--o{ DriftComparisonFinding : validates
    ColorAllowlistEntry }o--o{ DriftComparisonFinding : validates
    RadiusAllowlistEntry }o--o{ DriftComparisonFinding : validates
```

Each allowlist model independently feeds its corresponding `DriftComparisonFinding` check (`design-system-font`, `design-system-font-size`, `design-system-color`, `design-system-radius`).
When an allowlist set has zero valid entries (or zero non-fluid entries for font sizes), the check emits `not-applicable` rather than `pass`.
Rebuilding from a changed `DESIGN.md` or sidecar replaces all four allowlists atomically.

## State transitions

```mermaid
stateDiagram-v2
    [*] --> Unvalidated
    Unvalidated --> NotApplicable : No DESIGN.md or empty allowlist
    Unvalidated --> SourceChecked : Source scan completes
    SourceChecked --> BrowserChecked : Browser run resolves var() values
    BrowserChecked --> Clean : Source and browser match within tolerances
    BrowserChecked --> DriftDetected : Off-system value found
    DriftDetected --> SourceChecked : Code fixed or approved token regenerated
    NotApplicable --> [*]
    Clean --> [*]
```

Every allowlist entry is immutable once normalized from `DESIGN.md` and `design.json`.
A finding in `DriftDetected` cannot transition to `Clean` by widening `COLOR_CHANNEL_TOLERANCE`, `SHADOW_ALPHA_TOLERANCE`, `RADIUS_TOLERANCE_PX`, or `FONT_SIZE_TOLERANCE_PX`.
Rejected token additions or unapproved `DESIGN.md` edits leave the existing allowlists and normative files unchanged.

## Compatibility requirements

Existing tolerances (`6.0` RGB channel, `0.02` shadow alpha, `0.5` px radius, `0.5` px font size) and the 17-entry generic font list must stay stable across native, static HTML, and browser evaluations.
Support for future native checks (`SwiftUI`, `UIKit`, `Compose`, `Flutter`) must add a distinct `native` surface extraction path without altering server-only behavior for `design-system-font-size`.

## Owner approval

- **Reviewed revision**: Initial draft
- **Decision**: Pending owner review
- **Date**: 2026-12-23
- **Evidence**: Pending owner sign-off
