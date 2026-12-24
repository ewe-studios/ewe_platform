# Data models for animation easing and timed sampling

Link to feature: [Animation easing and timed sampling](../../features/01-animation-easing-and-timed-sampling.md).

## Model inventory

| Model | Purpose | Owner and source of truth | Related law or scenario |
| --- | --- | --- | --- |
| Motion sample | Captures declared or computed animation, timing, size, radius, and position facts per element or selector. | Surface observer | L1, L2, L4, L5 |
| Keyframe behavior summary | Stores parsed `@keyframes` flags for pulse-only motion, visibility toggling, and horizontal travel. | Style analyzer | L1, L2, L3, L4 |
| Caret candidate | Holds browser-only caret geometry, glyph text, border or fill state, editable ancestry, and hero position. | Browser observer | L3, L5 |
| Marquee loop candidate | Records `<marquee>` or infinite horizontal translation selector, travel percentage, and content presence. | Style and browser analyzer | L4 |
| Motion rule finding | Represents the immutable outcome and findings for one motion rule evaluation. | Rule evaluator | L1, L2, L3, L4, L5 |

## Model definition for Motion sample

Identity: `(surface, target_path, selector_or_element_id)`. Unique per surface snapshot and target element or rule selector.
Lifetime: Created during source or browser extraction; immutable after snapshot freeze; discarded when session ends.
Operations: `create`, `read`.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| surface | Inspected target surface | Choice of `server`, `html`, `svg`, `browser`, `native` | Yes | None | Reject unknown surface |
| tag_name | Lowercase element tag | Nonempty string or `null` for rule-only CSS scans | No | `null` | Reject uppercase tags |
| class_list | Space-separated class tokens | String | No | Empty string | Reject null when attribute exists |
| animation_names | Active or declared animation names | List of nonempty strings | No | Empty list | Ignore literal `none` entries |
| timing_functions | Animation and transition timing curves | List of strings | No | Empty list | Skip unreadable `var()` on static surfaces |
| iteration_counts | Declared or computed iteration counts | List of strings | No | Empty list | Empty list cannot satisfy `infinite` |
| width_px | Resolved width in pixels | Finite float >= 0 or `null` | No | `null` | Reject negative or NaN values |
| height_px | Resolved height in pixels | Finite float >= 0 or `null` | No | `null` | Reject negative or NaN values |
| border_radius_raw | Resolved radius string or percentage | String or `null` | No | `null` | Reject invalid syntax on numeric parse |
| page_top_px | Document Y offset in pixels | Finite float or `null` | No | `null` | Browser-only; null on static surfaces |
| in_landmark | Inside `header` or `nav` landmark | Boolean | Yes | `false` | Must be boolean |

Units and precision: Lengths use CSS pixels (px) as finite floating-point numbers. Percentages remain raw strings with `%` suffix.
Permission rules: Read-only to rule evaluators; only the active observer creates records.

- **Valid example**: `{ "surface": "browser", "tag_name": "span", "class_list": "live-dot", "animation_names": ["pulse"], "timing_functions": ["ease-out"], "iteration_counts": ["infinite"], "width_px": 7.0, "height_px": 7.0, "border_radius_raw": "50%", "page_top_px": 120.0, "in_landmark": true }`
- **Rejected example**: `{ "surface": "browser", "tag_name": "SPAN", "width_px": -4.0 }` -> Validation error `invalid_motion_sample`: non-lowercase tag and negative width; no sample is stored.

## Model definition for Keyframe behavior summary

Identity: `(snapshot_id, keyframe_name)`. Unique per normalized keyframe name within a snapshot.
Lifetime: Created during CSS and stylesheet collection; immutable once attached to snapshot.
Operations: `create`, `read`.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| keyframe_name | Authored `@keyframes` identifier | Nonempty string | Yes | None | Reject empty name |
| readable | Whether keyframe rules were accessible | Boolean | Yes | None | Cross-origin sheets set `false` |
| only_pulses | Scales between 0 and 1 or fades without moving | Boolean | Yes | `false` | Must be `false` when `readable` is `false` |
| toggles_visibility | Declares `opacity <= 0.15` or `visibility: hidden` only | Boolean | Yes | `false` | False if other layout properties exist |
| translate_x_travel_pct | Max horizontal travel percentage across frames | Finite float >= 0.0 | Yes | `0.0` | Reject negative or NaN |
| single_pct_with_scale_or_opacity | Single translate percentage paired with `scale()` or `opacity` | Boolean | Yes | `false` | Excludes block from marquee travel |

Units and precision: Horizontal travel is percentage (`%`) of element width; minimum qualifying marquee travel is `20.0`.
Permission rules: Only the style analyzer writes keyframe summaries; evaluators read them without mutation.

- **Valid example**: `{ "keyframe_name": "fixture-crawl", "readable": true, "only_pulses": false, "toggles_visibility": false, "translate_x_travel_pct": 50.0, "single_pct_with_scale_or_opacity": false }`
- **Rejected example**: `{ "keyframe_name": "cross-origin-spring", "readable": false, "only_pulses": true }` -> Validation error `unreadable_keyframe_exemption`: `only_pulses` cannot be `true` when `readable` is `false`; summary is rejected.

## Model definition for Caret candidate

Identity: `(snapshot_id, element_id)`. Unique per live browser element evaluated for `blinking-cursor`.
Lifetime: Created during browser DOM inspection; immutable after capture.
Operations: `create`, `read`.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| element_id | Live element reference inside snapshot | Positive integer | Yes | None | Reject zero or negative id |
| blink_animation_name | Matched blink, caret, cursor, or toggle keyframe name | Nonempty string | Yes | None | Reject empty string |
| editable_context | Element or ancestor is editable or textbox | Boolean | Yes | `false` | Must skip finding when `true` |
| glyph_text | Trimmed single-character caret glyph if present | String of 0 or 1 UTF-16 code unit | No | Empty string | Reject multi-character glyph match |
| has_fill_or_border | Background alpha > 0.2 or left/right/bottom border >= 1 px | Boolean | Yes | `false` | Required for block carets |
| box_width_px | Rendered box width in px | Finite float > 0 | Yes | None | Reject non-positive width |
| box_height_px | Rendered box height in px | Finite float > 0 | Yes | None | Reject non-positive height |
| border_radius_px | Computed border radius in px | Finite float >= 0 | Yes | `0.0` | Reject negative radius |
| page_top_px | `rect.top + scrollY` in px | Finite float <= 1200.0 | Yes | None | Reject candidates above 1200.0 px |
| in_hero_region | `page_top_px <= 900.0` or inside `header`, `nav`, `banner`, `navigation` | Boolean | Yes | `false` | Drives `warning` vs `advisory` severity |

Units and precision: All spatial fields use CSS pixels (px); `glyph_text` uses 16-bit Unicode Transformation Format (UTF-16) length `1` matching `^[_|▀-▟■▮❙❚｜]$`.
Permission rules: Browser observer creates caret candidates only on `browser` surfaces.

- **Valid example**: `{ "element_id": 42, "blink_animation_name": "blink-anim", "editable_context": false, "glyph_text": "", "has_fill_or_border": true, "box_width_px": 10.0, "box_height_px": 18.0, "border_radius_px": 0.0, "page_top_px": 240.0, "in_hero_region": true }`
- **Rejected example**: `{ "element_id": 43, "blink_animation_name": "blink-anim", "editable_context": false, "box_width_px": 10.0, "box_height_px": 18.0, "page_top_px": 1450.0 }` -> Validation error `out_of_first_viewport`: `page_top_px` exceeds `1200.0`; candidate is not admitted.

## Model definition for Marquee loop candidate

Identity: `(snapshot_id, selector, animation_name)`. Deduplicated by `(selector, animation_name)` pair.
Lifetime: Created during CSS or browser marquee scan; immutable after capture.
Operations: `create`, `read`.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| selector | CSS selector or literal `marquee` | Nonempty string | Yes | None | Reject empty selector |
| animation_name | Matched infinite marquee keyframe name or `null` for `<marquee>` tag | String or `null` | No | `null` | Non-null only for keyframe loops |
| travel_pct | Horizontal translation travel percentage | Finite float >= 20.0 or `null` for `<marquee>` | No | `null` | Reject `< 20.0` for keyframe loops |
| carries_content | Holds text, image, video, canvas, frame, SVG logo, `url()` background, or generated text | Boolean or `null` on static surfaces | No | `null` | Browser must supply boolean; static leaves `null` |

Units and precision: `travel_pct` is percentage (`%`); threshold is `20.0`.
Permission rules: Style analyzer sets static fields; browser analyzer supplies `carries_content`.

- **Valid example**: `{ "selector": ".flag-words", "animation_name": "fixture-crawl", "travel_pct": 50.0, "carries_content": true }`
- **Rejected example**: `{ "selector": ".slow-drift", "animation_name": "drift", "travel_pct": 12.0, "carries_content": true }` -> Validation error `below_marquee_threshold`: `travel_pct` is below `20.0`; no candidate is recorded.

## Model definition for Motion rule finding

Identity: `(snapshot_id, check_id, selector, finding_kind)`.
Lifetime: Created per rule evaluation; immutable once returned; reproducible from immutable snapshot settings.
Operations: `create`, `read`.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| check_id | Rule identifier | Choice of `bounce-easing`, `pulsing-dot`, `blinking-cursor`, `marquee` | Yes | None | Reject unknown rule identifier |
| status | Evaluation outcome | Choice of `pass`, `advisory`, `fail`, `unknown`, `not-applicable` | Yes | None | Reject invalid status |
| severity | Finding severity | Choice of `advisory`, `warning`, `error`, or `null` when passing/unknown/not-applicable | No | `null` | Require non-null when `status` is `advisory` or `fail` |
| selector | Matched CSS selector or element locator | String or `null` | No | `null` | Empty string rejected; use `null` |
| reason | Explanation when `status` is `unknown` or `not-applicable` | Nonempty string or `null` | No | `null` | Required when `status` is `unknown` or `not-applicable` |
| snippet | Measured declaration or box summary | Nonempty string or `null` | No | `null` | Required on `advisory` or `fail` |

Units and precision: Severity reflects surface rules (`pulsing-dot` upgrades to `error` in landmark or `page_top <= 900.0`; `blinking-cursor` upgrades to `warning` in hero region).
Permission rules: Produced only by rule evaluator; immutable once emitted.

- **Valid example**: `{ "check_id": "pulsing-dot", "status": "fail", "severity": "error", "selector": ".rec-mark", "reason": null, "snippet": ".rec-mark — 10x10px dot with infinite \"pulse\" animation in header/nav" }`
- **Rejected example**: `{ "check_id": "blinking-cursor", "status": "unknown", "severity": null, "reason": null }` -> Validation error `missing_unknown_reason`: `unknown` outcome requires a non-empty `reason`; verdict is rejected.

## Relationships and model diagram

```mermaid
erDiagram
    MotionSample }o--|| MotionRuleFinding : produces
    MotionSample }o--o| KeyframeBehaviorSummary : references
    MotionSample ||--o| CaretCandidate : specializes
    MotionSample ||--o| MarqueeLoopCandidate : specializes
    KeyframeBehaviorSummary ||--o{ MarqueeLoopCandidate : qualifies
```

Each `MotionSample` can reference zero or one `KeyframeBehaviorSummary` by `animation_names`.
A `CaretCandidate` and a `MarqueeLoopCandidate` each specialize a `MotionSample` with rule-specific geometry or travel fields.
One or more `MotionSample` records feed each `MotionRuleFinding` for a snapshot.
Deleting a snapshot removes all child samples, summaries, candidates, and findings together.

## State transitions

```mermaid
stateDiagram-v2
    [*] --> Captured
    Captured --> Exempted : Pulse or editable or ornament filter matches
    Captured --> Flagged : Rule gates match
    Captured --> Indeterminate : Missing browser layout or native surface
    Exempted --> [*] : Pass
    Flagged --> [*] : Advisory, warning, or error
    Indeterminate --> [*] : Unknown or not-applicable with reason
```

Captured samples and keyframe summaries are immutable after snapshot creation.
Re-evaluating an immutable snapshot with identical settings always traverses the same transition and yields the identical `MotionRuleFinding`.
An invalid transition or missing `reason` on `Indeterminate` leaves the stored snapshot unchanged.

## Compatibility requirements

Adding future native motion checks must preserve existing `server`, `html`, `svg`, and `browser` surface contracts and `unknown` / `not-applicable` distinctions.
Existing tolerances (`cubic-bezier` `y1`/`y2` bounds `[-0.1, 1.1]`, pulsing-dot size `2` to `16` px and `1.5` aspect, cursor `1200` px viewport limit and `900` px hero cutoff, marquee `20` percent travel floor) must remain unchanged unless explicitly versioned by the owner.

## Owner approval

- **Reviewed revision**: Initial draft
- **Decision**: Pending owner review
- **Date**: 2026-12-23
- **Evidence**: Pending owner sign-off
