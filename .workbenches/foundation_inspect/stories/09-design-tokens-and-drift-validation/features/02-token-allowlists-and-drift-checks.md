# Feature: Token allowlists and drift validation

## Context

**Token allowlists** collect permitted fonts, font sizes, palette and shadow colors, and border radii from `DESIGN.md` and `design.json`.
**Design-system font** (`design-system-font`) warns when a primary font family outside `typography.*.fontFamily` appears on server, HyperText Markup Language (HTML), or browser surfaces.
**Design-system font size** (`design-system-font-size`) advises on literal source-scan font sizes outside `typography.*.fontSize` and `typography.scale` beyond `0.5` pixels (px).
**Design-system color** (`design-system-color`) advises on literal or computed colors differing by more than `6.0` of `255` in any Red, Green, and Blue (RGB) channel, or shadow colors also differing by more than `0.02` alpha.
**Design-system radius** (`design-system-radius`) advises on border radii differing by more than `0.5` px from `rounded.*` and `roundedMeta`, while permitting `99` px or more when a pill radius exists.
**Scan mode** extracts reused tokens from existing stylesheets, configurations, and rendered styles; **seed mode** creates a provisional `DESIGN.md` after `PRODUCT.md` exists.
**Drift loop** compares source-scan findings against live browser findings to resolve Cascading Style Sheets (CSS) `var()` blind spots and update either code or approved tokens.
**Standard Red Green Blue (sRGB)** defines the target 8-bit color space used for tolerance comparisons.
See [Story 09](../STORY.md).

## Domain models

| Model | Data and rules | Who controls it |
| --- | --- | --- |
| Font allowlist entry | Stores normalized primary font family names extracted from `typography.*.fontFamily` after stripping `!important`, quotes, `+` spaces, and 17 generic fonts. | Token normalizer |
| Font-size ramp step | Stores literal `px` or `rem` sizes resolved at a 16 px root, plus fluid `clamp()` endpoint flags. | Token normalizer |
| Color allowlist entry | Holds parsed 8-bit sRGB channels, alpha value, source label, and whether the color belongs to general palette or sidecar shadow rules. | Token normalizer |
| Radius allowlist entry | Stores pixel length resolved at a 16 px root from `rounded` and `roundedMeta`, plus system pill-radius flag. | Token normalizer |
| Drift comparison finding | Pairs rule identifier, surface (`server`, `html`, `browser`), measured value, tolerance breach, and remediation disposition (code defect, approved token, or exception). | Drift evaluator |

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Bound | Design-system-font builds an exact primary-font allowlist from `typography.*.fontFamily`, ignoring generic families and unresolvable source stacks, and returns `not-applicable` when empty. |
| L2 | Bound | Design-system-font-size runs on source scans only, checking literal `px` and `rem` sizes and `clamp()` endpoints within 0.5 pixels of the non-fluid type ramp. |
| L3 | Bound | Design-system-color converts supported color syntaxes to sRGB channels and compares literals within 6.0 channel units, applying a 0.02 alpha check for sidecar shadow colors. |
| L4 | Bound | Design-system-radius compares resolved pixel radii within 0.5 pixels of the combined `rounded` and `roundedMeta` scale while permitting declared pill radii at or above 99 pixels. |
| L5 | Conservation | Token extraction follows scan mode or seed mode precedence and preserves seed placeholders without widening tolerances on drift. |
| L6 | Linkage | Drift validation compares source-scan and live-browser findings to resolve `var()` blind spots and update either code or `DESIGN.md` with owner approval. |

## Scenarios

```gherkin
Feature: Token allowlists and drift validation

  Rule: Design-system-font builds an exact primary-font allowlist from `typography.*.fontFamily`, ignoring generic families and unresolvable source stacks, and returns `not-applicable` when empty

    Scenario: Normalize font stacks, skip generic families, and flag unlisted primary fonts
      Given DESIGN.md declares typography body and display fontFamily stacks
      And inspected CSS, JS, Google Fonts links, static HTML, or browser computed styles include both allowed families and an unlisted primary family
      When I evaluate design-system-font across server, HTML, and browser surfaces
      Then the evaluator normalizes names by stripping quotes, !important, and plus signs and dropping the 17 generic families
      And unlisted primary families produce warning findings while generic-only or listed primary families pass

    Scenario: Pass var() stacks on source scans while resolving them in the browser, and return not-applicable when no fonts exist
      Given a CSS rule sets font-family using var(--font-body) resolving to an unlisted font in the browser
      And a second DESIGN.md omits all typography fontFamily entries
      When I evaluate design-system-font on source and browser targets
      Then the source scan passes the var() stack as unresolvable while the browser flags the resolved unlisted family
      And the record with no fontFamily entries returns not-applicable

  Rule: Design-system-font-size runs on source scans only, checking literal px and rem sizes and clamp() endpoints within 0.5 pixels of the non-fluid type ramp

    Scenario: Validate literal px, rem, and clamp() endpoints against the 16-pixel-root ramp within 0.5 pixels
      Given DESIGN.md declares a non-fluid typography scale in px and rem alongside a fluid clamp() role
      And source files contain font-size declarations, fontSize properties, Tailwind text-[...] classes, and clamp() values
      When I evaluate design-system-font-size on the server source surface
      Then values within 0.5 px of any allowed step pass and values beyond 0.5 px produce advisory findings
      And clamp() values fail with advisory only when their first or third endpoint falls off the ramp

    Scenario: Return not-applicable on browser, HTML, and SVG surfaces or when no non-fluid size step exists
      Given a live browser page, static HTML file, static SVG file, or a DESIGN.md whose fontSize entries are all clamp() or absent
      When I evaluate design-system-font-size
      Then the evaluator returns not-applicable stating that source-scan evaluation and at least one non-fluid step are required

  Rule: Design-system-color converts supported color syntaxes to sRGB channels and compares literals within 6.0 channel units, applying a 0.02 alpha check for sidecar shadow colors

    Scenario: Compare palette and tonal-ramp colors within 6.0 RGB channel units and filter source contexts safely
      Given DESIGN.md colors and sidecar colorMeta tonal ramps define allowed hex, rgb, hsl, and oklch colors
      And source lines contain commented colors, attribute selectors, entity codes, alpha <= 0.05 colors, var(), and real off-palette declarations
      When I evaluate design-system-color across server, HTML, and browser surfaces
      Then commented lines, attribute selectors, low-alpha colors, keywords, and valid matches within 6.0 RGB channel units pass
      And off-palette colors beyond 6.0 channel units produce advisory findings while browser surfaces also resolve var() colors

    Scenario: Check box-shadow and text-shadow literals against sidecar shadows with 0.02 alpha tolerance and return not-applicable when empty
      Given sidecar extensions.shadows declares allowed shadow colors with explicit alpha values
      And a source or style line declares a shadow color matching RGB channels within 6.0 but differing in alpha by 0.05
      When I evaluate design-system-color on shadow contexts and on a record with no declared colors
      Then the shadow alpha mismatch produces an advisory finding under the 0.02 alpha rule
      And a DESIGN.md with no colors and no colorMeta returns not-applicable

  Rule: Design-system-radius compares resolved pixel radii within 0.5 pixels of the combined rounded and roundedMeta scale while permitting declared pill radii at or above 99 pixels

    Scenario: Check resolved radii within 0.5 pixels, skip functions and percentages, and allow pill radii at or above 99 pixels
      Given DESIGN.md rounded and sidecar roundedMeta declare scale steps and a pill radius token
      And inspected styles contain 0, none, calc(), percentages, 0.5 px differences, 999 px pills, and an off-scale 18 px radius
      When I evaluate design-system-radius across server, HTML, and browser surfaces
      Then 0, none, percentages, calc(), 0.5 px matches, and >= 99 px pills pass
      And the 18 px radius produces an advisory finding

    Scenario: Return not-applicable when no radii exist in frontmatter or sidecar
      Given a DESIGN.md and sidecar with no rounded and no roundedMeta entries
      When I evaluate design-system-radius
      Then the evaluator returns not-applicable instead of pass

  Rule: Token extraction follows scan mode or seed mode precedence and preserves seed placeholders without widening tolerances on drift

    Scenario: Choose scan mode for existing code or seed mode after PRODUCT.md without widening tolerances
      Given a project with PRODUCT.md either already has CSS tokens and components or has no implementation yet
      When I establish the design record
      Then scan mode reads custom properties, Tailwind config, token files, components, stylesheets, and rendered styles in order, keeping only reused values
      And seed mode creates a SEED-marked DESIGN.md with placeholder markers for unresolved values without widening check tolerances

  Rule: Drift validation compares source-scan and live-browser findings to resolve var() blind spots and update either code or DESIGN.md with owner approval

    Scenario: Close the drift loop when browser resolution uncovers an off-system var() value
      Given a source scan passes a var(--accent) color declaration while the live browser scan flags its resolved sRGB value
      When I compare source-scan and browser findings in the drift loop
      Then the drift report identifies the resolved off-system value as a code defect, an owner-approved token addition, or an explicit exception
      And after fixing code or updating DESIGN.md and regenerating derived artifacts, re-running both scans passes cleanly
```

## Verbs (actions)

| Verb | Kind | Trigger | Effect |
| --- | --- | --- | --- |
| Build token allowlists | Behaviour | A valid `DESIGN.md` and optional sidecar are loaded. | Populates normalized font, font-size, color, shadow-color, and radius allowlists with presence flags. |
| Validate token drift | Behaviour | A caller runs any of the four design-system checks on source or browser targets. | Applies exact font, 0.5-px size, 6.0-channel / 0.02-alpha color, and 0.5-px radius tolerances. |
| Establish and close drift loop | Behaviour | A project establishes a design system or reconciles source and browser differences. | Runs scan or seed workflow, classifies findings, regenerates derived files, and re-verifies parity. |

## Scope

This feature owns allowlist construction and evaluation for `design-system-font`, `design-system-font-size`, `design-system-color`, and `design-system-radius`.
It owns sRGB conversion rules, color-literal context filtering, pill-radius matching, `clamp()` endpoint checking, scan vs seed extraction, and the source-vs-browser drift loop.
It excludes upward `DESIGN.md` file discovery, YAML frontmatter parsing, and sidecar staleness detection (owned by Feature 01).

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | An empty allowlist for fonts, colors, radii, or non-fluid font sizes always returns `not-applicable` and never returns `pass`. |
| I2 | Check tolerances (`6.0` RGB channel, `0.02` shadow alpha, `0.5` px radius, `0.5` px font size) are never widened to silence drift findings. |
| I3 | `design-system-font-size` never executes on browser, static HTML, SVG, or native surfaces and always returns `not-applicable` there. |
| I4 | Source-scan passes on `var()` values never suppress browser validation of the resolved computed values. |
