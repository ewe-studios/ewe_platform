# Feature: Backgrounds, masks, and raster layers

## Context

A **radial halo** is a saturated `radial-gradient` fading to transparent on a dark page.
A **radial spotlight glow** is a large translucent chromatic radial gradient sitting over a surface behind rendered text.
**Repeating gradient stripes** are tiling repeating linear, radial, or conic gradients rather than single zero-to-full ramps.
A **grid-line background** combines at least two hairline gradient layers with a fixed pixel cell size.
A **shape-assembled illustration** is a large inline Scalable Vector Graphics (SVG) scene built from many primitive shapes and fill colors.
An **organic clip path** is a CSS `clip-path` polygon with off-grid vertices or curved path outside rectilinear, zigzag, or rounded-rectangle shapes.
A **buried raster** is an image obscured behind a near-opaque gradient wash or painted below 0.15 opacity outside active state layers.
**Pixels (px)** measure sizes and positions, and **HyperText Markup Language (HTML)** and **Cascading Style Sheets (CSS)** name web formats.
An **`unknown` result** reports unresolved backdrops or missing page context, and **`not-applicable`** reports unsupported surface mechanisms.
See [Story 07](../STORY.md).

## Domain models

| Model | Data and rules | Who controls it |
| --- | --- | --- |
| Radial background layer | Holds gradient stops, pixel-stop ring flags, box dimensions, effective opacity, covering media share, backdrop contrast, and text overlap flag. | Surface observer |
| Pattern tile declaration | Tracks repeating-gradient ramp span, hairline layer counts, pixel cell size, and browser live-element standing flag. | Surface observer |
| Inline vector drawing | Records resolved SVG width and height, primitive shape counts, drawn shape totals, distinct fill colors, text nodes, and bar-series flags. | Source observer |
| Organic clip shape | Holds `clip-path` function kind (`polygon` or `path`), point count, off-grid coordinate count, curve command count, and rectilinear, zigzag, or rounded-rectangle flags. | Surface observer |
| Raster occlusion layer | Holds stacked pre-image gradient stop alphas, blend-mode waivers, element opacity, SVG source flag, and state-layer exclusions. | Surface observer |
| Rule outcome | Reports rule identity, severity (`warning` or `advisory`), status (`pass`, `fail`, `advisory`, `unknown`, `not-applicable`), and evidence. | Rule evaluator |

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Bound | Radial halo reports saturated radial gradients fading to transparent on dark pages outside pixel-stop rings and dark vignettes. |
| L2 | Geometry | Radial spotlight glow reports 240 by 160 px translucent chromatic radial gradients behind text with at least 0.14 effective alpha and 1.30 backdrop contrast. |
| L3 | Conservation | Repeating stripes gradient advises when a repeating gradient tiles rather than drawing once from zero to full length on a painted selector. |
| L4 | Geometry | Codex grid background advises when one rule block combines at least two hairline gradient layers with a pixel cell size. |
| L5 | Bound | Shape assembled illustration advises on inline SVGs at least 200 px square with at least 8 primitives, one quarter primitive share, and 3 fills outside bar series. |
| L6 | Geometry | Organic clip path reports polygons with at least 10 off-grid points outside rectilinear and zigzag shapes, and paths with at least 3 curves outside rounded rectangles. |
| L7 | Conservation | Buried raster reports images under near-opaque non-blended gradient washes or rasters below 0.15 opacity outside SVG and state layers. |
| L8 | Bound | Unresolved contexts or unsupported surface mechanisms return unknown or not-applicable with an explicit reason. |

## Scenarios

```gherkin
Feature: Backgrounds, masks, and raster layers

  Rule: Radial halo reports saturated radial gradients fading to transparent on dark pages outside pixel-stop rings and dark vignettes

    Scenario: Flag a saturated radial halo on a dark page and pass light pages, opaque gradients, or 24 px rings
      Given a dark page declares a radial-gradient with alpha 0.7 or more and RGB spread 24 or more fading to transparent
      And a second identical gradient sits on a light page, ends in an opaque color, or places a stop at 24 px
      When I evaluate radial-halo on both pages
      Then the dark-page radial halo fails with a warning naming first and last stops
      And the light page, opaque gradient, and 24 px ring return clear pass results

  Rule: Radial spotlight glow reports 240 by 160 px translucent chromatic radial gradients behind text with at least 0.14 effective alpha and 1.30 backdrop contrast

    Scenario: Flag a bright radial spotlight behind text and pass faint washes, small badges, or uncovered text
      Given a 360 by 560 px box behind copy paints a radial-gradient with 0.26 alpha, 1.30 or higher contrast, and chroma 24 or more
      And a second box has width 239 px, effective alpha 0.13, or no text painting over the glowing box
      When I evaluate radial-spotlight-glow on both boxes
      Then the bright 360 by 560 px spotlight fails with a warning naming the strongest stop
      And the small, faint, and text-free boxes return clear pass results

    Scenario: Honor covering media reduction and drop spotlights with center alpha at or above 0.45
      Given a 360 by 560 px radial gradient has a colored stop at alpha 0.45
      And a second spotlight box is covered by a later sibling opaque image reducing effective alpha below 0.14
      When I evaluate radial-spotlight-glow on both boxes
      Then both boxes return clear pass results

  Rule: Repeating stripes gradient advises when a repeating gradient tiles rather than drawing once from zero to full length on a painted selector

    Scenario: Advise on a tiling repeating gradient and pass a single zero-to-full ramp
      Given a stylesheet rule on a painted element uses a repeating linear gradient with 0 px to 10 px and 10 px to 20 px stops
      And a second rule uses a repeating linear gradient from 0 percent to 100 percent
      When I evaluate repeating-stripes-gradient on both rules
      Then the tiling rule returns an advisory finding
      And the single-pass zero-to-100 percent ramp returns a clear pass result

  Rule: Codex grid background advises when one rule block combines at least two hairline gradient layers with a pixel cell size

    Scenario: Advise on a two-axis pixel-cell hairline grid and pass a single hairline rail
      Given a rule block declares two hairline linear-gradient layers paired with a 40 px background-size cell
      And a second rule declares one hairline gradient layer paired with a 10 px background-size cell
      When I evaluate codex-grid-background on both rules
      Then the two-axis grid returns an advisory finding naming two hairlines
      And the single hairline rail returns a clear pass result

  Rule: Shape assembled illustration advises on inline SVGs at least 200 px square with at least 8 primitives, one quarter primitive share, and 3 fills outside bar series

    Scenario: Advise on a primitive-heavy large inline SVG and pass small icons or bar-chart series
      Given a 320 by 240 px inline SVG holds 8 primitive shapes across 5 distinct fill colors with no pattern
      And a second inline SVG is 24 by 24 px or holds a single-width variable-height bar-chart series
      When I evaluate shape-assembled-illustration on both SVGs
      Then the 320 by 240 px primitive scene returns an advisory finding
      And the 24 px icon and bar-chart series return clear pass results

  Rule: Organic clip path reports polygons with at least 10 off-grid points outside rectilinear and zigzag shapes, and paths with at least 3 curves outside rounded rectangles

    Scenario: Flag an organic polygon or multi-curve path and pass hexagons, notched rectangles, zigzags, and rounded rectangles
      Given a CSS clip-path declares a 14-point off-grid non-rectilinear polygon or a path with 4 curve commands forming a wave
      And another declaration uses a 6-point hexagon, a 12-point rectilinear notch, a regular zigzag, or a rounded-rectangle path
      When I evaluate organic-clip-path across all declarations
      Then the 14-point organic polygon and wavy path fail with warnings
      And the hexagon, rectilinear notch, regular zigzag, and rounded rectangle return clear pass results

  Rule: Buried raster reports images under near-opaque non-blended gradient washes or rasters below 0.15 opacity outside SVG and state layers

    Scenario: Flag a near-opaque wash over a raster and near-zero opacity images while passing visible tints and state layers
      Given a background stack puts a 0.96 alpha linear gradient before a raster URL without a non-normal blend mode
      And an img element renders a JPEG at opacity 0.04 outside icon sizes, blur placeholders, or crossfade siblings
      And another stack uses a 0.5 alpha tint, declares mix-blend-mode multiply, or fades an SVG source
      When I evaluate buried-raster across all cases
      Then the 0.96 wash and 0.04 opacity JPEG fail with warnings
      And the 0.5 tint, blended raster, and SVG source return clear pass results

  Rule: Unresolved contexts or unsupported surface mechanisms return unknown or not-applicable with an explicit reason

    Scenario: Return unknown when spotlight contrast lacks a dark-page or backdrop read and not-applicable on SVG or native surfaces
      Given a browser or static capture evaluates radial-spotlight-glow with an unreadable backdrop photo or missing page context
      And a standalone SVG defines radialGradient or pattern elements without CSS gradient backgrounds
      And a live browser evaluates shape-assembled-illustration on computed styles alone without page source
      When I evaluate those rules on each surface
      Then missing context returns unknown with a clear reason and unsupported SVG or browser-only cases return not-applicable
```

## Verbs (actions)

| Verb | Kind | Trigger | Effect |
| --- | --- | --- | --- |
| Scan radial and grid layers | Behaviour | Inspection reads background stacks, sizes, opacities, and dark-page flags. | Evaluates `radial-halo`, `radial-spotlight-glow`, `repeating-stripes-gradient`, and `codex-grid-background`. |
| Inspect SVG and clip geometry | Behaviour | Inspection reads inline `<svg>` blocks and `clip-path` coordinates or path commands. | Classifies primitive scenes, bar series, rectilinear notches, zigzags, and rounded rectangles. |
| Inspect raster visibility | Behaviour | Inspection walks background wash stacks and image element opacities. | Detects buried rasters while honoring blend waivers, SVG exclusions, and crossfade state layers. |

## Scope

This feature owns evaluation of `radial-halo`, `radial-spotlight-glow`, `repeating-stripes-gradient`, `codex-grid-background`, `shape-assembled-illustration`, `organic-clip-path`, and `buried-raster`.
It consumes background stacks, opacity products, inline SVG shapes, and `clip-path` declarations across supported surfaces.
It excludes text contrast math, card borders, shadows, and layout spacing rules.

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | `radial-halo` never triggers on light pages or when a stop position sits within 24 px of zero. |
| I2 | `codex-grid-background` requires at least two hairline layers with a pixel cell and never flags a single hairline divider. |
| I3 | `shape-assembled-illustration` never flags bar charts or scenes with more than two text nodes or a pattern element. |
| I4 | `buried-raster` evaluates only gradients painted before the first `url()` in a background stack. |
