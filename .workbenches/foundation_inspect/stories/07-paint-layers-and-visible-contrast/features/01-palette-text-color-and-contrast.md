# Feature: Palette, text color, and contrast

## Context

**Ink** is the foreground text color painted on an element.
**Resolved backdrop** is the composited opaque surface color or ordered gradient stops beneath text.
**Relative luminance** measures perceived brightness from zero to one after Red, Green, and Blue (RGB) linearization.
**Contrast ratio** compares ink luminance against backdrop luminance under Web Content Accessibility Guidelines (WCAG) AA bars.
**Hue, Saturation, and Lightness (HSL)** and **Oklab Lightness-Chroma-Hue (OKLCH)** measure perceptual saturation, chroma, hue angle, and lightness.
**Design-system tokens** list approved brand palette colors that waive purple palette tells when declared.
**HyperText Markup Language (HTML)**, **Cascading Style Sheets (CSS)**, and **Scalable Vector Graphics (SVG)** name web source formats.
An **`unknown` result** reports unresolved backdrops or missing contrast evidence, and **`not-applicable`** reports unsupported surface models.
See [Story 07](../STORY.md).

## Domain models

| Model | Data and rules | Who controls it |
| --- | --- | --- |
| Text color sample | Holds raw ink color, visible ink alpha, resolved opaque backdrop or stop list, font size, weight, and family face tokens. | Surface observer |
| Palette hue vote | Records element purple or cyan gradient stops, neon dark-ground hits, design-token matches, and page-level two-hue tallies. | Rule evaluator |
| Root ground sample | Holds body and root background colors, browser covering ground color, and cream utility classes. | Surface observer |
| Text clip gradient | Holds per-layer background-clip settings, gradient stop colors, and utility clip tokens. | Surface observer |
| Rule outcome | Reports rule identity, severity (`warning` or `advisory`), status (`pass`, `fail`, `advisory`, `unknown`, `not-applicable`), and evidence. | Rule evaluator |

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Conservation | Gray on color reports gray ink paired with colored backgrounds across computed layers, gradient stops, and resting utility classes. |
| L2 | Bound | Low contrast reports text below 4.5 to 1 for body copy or 3.0 to 1 for large text, using advisory status inside the near-bar band. |
| L3 | Ordering | AI color palette reports purple headings or purple and cyan gradients, holds dark-ground neon ink until both tell hues appear, and honors design-system purple waivers. |
| L4 | Bound | Cream palette reports root warm off-white backgrounds and cream utility classes unless a non-cream browser ground covers the page. |
| L5 | Conservation | Gradient text reports multi-color gradients clipped to text glyphs and passes single-color gradient fills. |
| L6 | Bound | Unresolved backdrops or unsupported surface models return unknown or not-applicable with an explicit reason. |

## Scenarios

```gherkin
Feature: Palette, text color, and contrast

  Rule: Gray on color reports gray ink paired with colored backgrounds across computed layers, gradient stops, and resting utility classes

    Scenario: Flag gray ink on a colored panel and pass near-white, near-black, or state-variant classes
      Given an element pairs gray ink with Hue, Saturation, and Lightness (HSL) saturation below 0.2 and lightness between 0.3 and 0.85 on a colored panel
      And a second element uses near-white or near-black ink or puts its gray utility behind a hover state variant
      When I evaluate gray-on-color on both elements
      Then the resting gray-on-color element fails with a warning naming the ink and background colors
      And the neutral-ink and hover-variant elements return clear pass results

    Scenario: Enforce the luminance-scaled channel spread and Oklab Lightness-Chroma-Hue (OKLCH) pale-tint boundaries
      Given a background panel has pale lightness at or above 0.9 with OKLCH chroma below 0.09
      And a second colored background clears both the scaled channel spread and OKLCH chroma or lightness gates across all gradient stops
      When I evaluate gray-on-color on both backgrounds
      Then the pale panel returns a clear pass result
      And the colored background with gray ink fails with a warning

  Rule: Low contrast reports text below 4.5 to 1 for body copy or 3.0 to 1 for large text, using advisory status inside the near-bar band

    Scenario: Flag failing body text, advise in the near-bar band, and pass compliant pairs
      Given 16 px body text has a 2.4 to 1 contrast ratio against a white background
      And a second 16 px text sample measures 4.3 to 1 inside the 4.2 to 4.5 advisory band
      And a third 16 px sample measures 4.5 to 1
      When I evaluate low-contrast across all three samples
      Then the 2.4 to 1 sample fails with a warning
      And the 4.3 to 1 sample returns advisory while the 4.5 to 1 sample passes

    Scenario: Apply the 3.0 to 1 large-text threshold and best-stop scoring for gradient-clipped text
      Given 24 px text or 18.67 px bold text measures 2.9 to 1 inside the 2.8 to 3.0 advisory band
      And multi-stop gradient-clipped text has its brightest stop pass 4.5 to 1 over a solid ground
      When I evaluate low-contrast on both elements
      Then the large near-bar text returns advisory and the gradient-clipped text returns a clear pass

  Rule: AI color palette reports purple headings or purple and cyan gradients, holds dark-ground neon ink until both tell hues appear, and honors design-system purple waivers

    Scenario: Flag purple gradients, waive declared design-system purples, and keep cyan rules active
      Given a page renders a purple gradient card and a cyan gradient card without design-system tokens
      And a second inspection supplies design-system tokens matching the purple color within 6 RGB units
      When I evaluate ai-color-palette under both configurations
      Then both gradients produce warning findings without design-system tokens
      And with declared purple tokens only the cyan gradient produces a warning

    Scenario: Hold dark-ground neon ink unless both purple and cyan tell hues appear on painted elements
      Given one page paints only cyan neon text on a dark parent background
      And a second page paints both cyan neon text and a purple heading on painted elements
      When I evaluate ai-color-palette on both pages
      Then the single-hue page holds back the neon-ink finding and returns pass
      And the two-hue page releases the neon-ink warning alongside the purple finding

  Rule: Cream palette reports root warm off-white backgrounds and cream utility classes unless a non-cream browser ground covers the page

    Scenario: Flag a cream root background or Tailwind cream class and drop covered non-cream grounds
      Given a page sets body background to a cream color with minimum channel at least 209 and warmth 19
      And a second browser page sets the same body background under a white covering ground with no cream band
      When I evaluate cream-palette on both pages
      Then the exposed cream page fails with a warning
      And the covered non-cream browser page returns a clear pass result

    Scenario: Enforce the 6 to 48 warmth band and cool off-white exclusion
      Given a page sets a cool off-white background where red is lower than blue
      And another page sets a warm background with red minus blue equal to 5
      When I evaluate cream-palette on both pages
      Then both pages return clear pass results

  Rule: Gradient text reports multi-color gradients clipped to text glyphs and passes single-color gradient fills

    Scenario: Flag multi-color gradient-clipped text and pass single-color gradient fills
      Given a heading uses background-clip text with a two-color linear gradient
      And a second heading uses background-clip text with a gradient whose stops share one color
      When I evaluate gradient-text on both headings
      Then the multi-color gradient heading fails with a warning
      And the single-color gradient heading returns a clear pass result

    Scenario: Enforce full-layer text clipping and utility token pairing
      Given an element sets layered background-clip values to text and border-box on a multi-color gradient
      And another element pairs bg-clip-text with a bg-gradient-to utility class
      When I evaluate gradient-text on both elements
      Then the partial border-box clip returns a clear pass result
      And the paired utility class fails with a warning

  Rule: Unresolved backdrops or unsupported surface models return unknown or not-applicable with an explicit reason

    Scenario: Return unknown when text contrast or gray-on-color lacks a resolved backdrop
      Given a browser or static capture leaves both effective background and gradient stops unresolved behind text
      When I evaluate gray-on-color and low-contrast on that capture
      Then both rules return unknown explaining that no opaque or gradient backdrop resolved

    Scenario: Return not-applicable when SVG or native formats lack CSS text-clip or document-body semantics
      Given an SVG graphic defines vector text fill without CSS background-clip or HTML body rules
      When I evaluate low-contrast, cream-palette, and gradient-text on that standalone SVG
      Then each rule returns not-applicable stating that SVG glyphs lack the required HTML or CSS model
```

## Verbs (actions)

| Verb | Kind | Trigger | Effect |
| --- | --- | --- | --- |
| Resolve color stacks | Behaviour | Inspection reads element foregrounds, effective backgrounds, and covering grounds. | Composites translucent layers and captures gradient stops or unresolved reasons. |
| Score contrast and ink | Behaviour | Evaluator checks `gray-on-color` and `low-contrast`. | Computes HSL, OKLCH, relative luminance, contrast ratios, and near-bar advisories. |
| Evaluate palette and clip tells | Behaviour | Evaluator checks `ai-color-palette`, `cream-palette`, and `gradient-text`. | Tallies tell hues, applies design-system purple waivers, checks warmth bands, and verifies multi-stop text clips. |

## Scope

This feature owns evaluation of `gray-on-color`, `low-contrast`, `ai-color-palette`, `cream-palette`, and `gradient-text`.
It consumes resolved foreground and background colors, gradient stops, typography metrics, and optional design-system tokens.
It excludes card borders, shadows, radial spotlights, and raster washes.

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | Unresolved backgrounds never produce a silent pass for `gray-on-color` or `low-contrast`; they return `unknown`. |
| I2 | A failing contrast ratio never rounds its displayed value up to the passing threshold. |
| I3 | Dark-ground neon ink under `ai-color-palette` never fires on a page with only one tell hue. |
| I4 | `gradient-text` never flags a gradient whose stops all resolve to the same color. |
