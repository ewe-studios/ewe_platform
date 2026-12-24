---
status: completed
completed: 2026-12-24
---

# Inspect paint layers and visible contrast

## Context

- **Ink** is the foreground text color rendered or declared on an element.
- **Backdrop** is the resolved opaque or gradient surface painted behind an element or text run.
- **Relative luminance** measures perceived brightness on a zero-to-one scale from linearized Red, Green, and Blue (RGB) channels.
- **Contrast ratio** compares two luminances under Web Content Accessibility Guidelines (WCAG) AA bars.
- **Paint layer** is one background fill, gradient, shadow, border, mask, or raster stacked in paint order.
- **Chromatic accent** is a non-neutral color whose RGB channel spread, saturation, or chroma clears a visible threshold.
- **Advisory band** marks near-threshold contrast or intentional stylistic directions that inform authors without failing a gate.
- **Oklab Lightness-Chroma-Hue (OKLCH)** and **Hue, Saturation, and Lightness (HSL)** are perceptual color spaces used to judge neutrality and chroma.
- **HyperText Markup Language (HTML)**, **Cascading Style Sheets (CSS)**, and **Scalable Vector Graphics (SVG)** name web source formats.
- **Artificial Intelligence (AI)** identifies recurring generated palette and surface signatures.
- **Pixels (px)** measure rendered and declared lengths.
- **Simplified Technical English (STE)** keeps specifications short, active, and clear.

## Rust runtime

The confirmed asynchronous Rust runtime is `Valtron`, confirmed by the owner on 23 December 2026.
Asynchronous Rust tests use `#[valtron::test]`.

## Goal

[Inspect the running interface](../../GOAL.md).

## Outcome

As an application author, I verify text contrast, neutral vs chromatic surface pairings, and palette tells across rendered and static views.
I catch single-side tabs, rounded border accents, dark-mode shadow glows, repeated hairline-and-shadow rows, and hard offset shadows.
I detect radial halos, spotlight clouds, tiling stripes, grid backgrounds, primitive SVG illustrations, organic clip paths, and buried rasters, while reporting unresolved backdrops or inapplicable formats cleanly.

## Example

I inspect a dark-theme marketing page with purple headings, gradient headline text, gray captions on a navy card, and low-contrast muted labels.
The evaluator flags `ai-color-palette`, `gradient-text`, `gray-on-color`, and `low-contrast` (separating hard failures below 4.2 to 1 from near-bar advisories at 4.3 to 1), while waiving purple forms declared in the design system and returning `unknown` when a backdrop cannot resolve.

Next, I inspect feature cards and pricing panels across the page.
One rounded card carries a 4 px indigo left border, a panel wears a 3 px top border on 4 px corners, a button casts a 20 px cyan shadow on a dark ground, three pricing cards share 1 px borders with 40 px shadow blurs, and a badge uses a 4 px unblurred offset shadow.
The evaluator reports `side-tab`, `border-accent-on-rounded`, `dark-glow`, `gpt-thin-border-wide-shadow`, and `hard-offset-shadow`, distinguishing warnings from design-review advisories.

Finally, I inspect background layers, inline vector artwork, masks, and photos.
A hero section layers a cyan radial spotlight over text, a background tiles repeating 45-degree stripes and a two-axis 40 px hairline grid, an inline SVG assembles 12 primitive shapes, a hero image uses a 14-point organic polygon clip, and a background photo sits behind a 0.96-alpha gradient wash.
The evaluator flags `radial-halo`, `radial-spotlight-glow`, `repeating-stripes-gradient`, `codex-grid-background`, `shape-assembled-illustration`, `organic-clip-path`, and `buried-raster`, clears each finding after I revise the styles, and reproduces the original findings from the saved snapshot.

## Activities and narratives

### Activity 1: Verify palette, text color, and contrast

1. I check gray ink paired with colored backgrounds across computed layers, gradient stops, and resting utility classes.
2. I compute WCAG contrast ratios across opaque and gradient backdrops, scoring gradient-clipped text by its best stop and reporting near-bar pairs as advisory.
3. I detect purple and cyan gradients, purple display text, and dark-ground neon ink released only when both tell hues appear, while honoring design-system purple waivers.
4. I check root page backgrounds and utility classes for warm cream off-white bands and drop browser findings covered by non-cream grounds.
5. I detect multi-color gradients clipped to text glyphs while passing single-color gradient fills.

### Activity 2: Inspect borders, glows, and shadows

1. I check rounded cards for dominant colored side borders, pseudo-element stripes, inset shadow stripes, stripe children, and row stripes, honoring tab and status exemptions.
2. I check rounded elements outside live status regions for dominant colored top or bottom border accents.
3. I check box and text shadows for chromatic zero-offset halos or dark-ground blurred glows within surface lift and area bounds.
4. I inspect sibling card rows of three or more comparable boxes for repeated hairline borders paired with wide diffuse shadows.
5. I inspect box shadows for unblurred hard offset layers of at least 4 px while validating every layer in the declaration.

### Activity 3: Inspect backgrounds, masks, and raster layers

1. I check dark pages for saturated radial gradients fading to transparent while excluding small rings and dark vignettes.
2. I check large radial spotlight boxes behind text for translucent chromatic stops meeting effective alpha and 1.30 contrast gates.
3. I check repeating gradients for tiling ramps while passing single-pass zero-to-full ramps, and check two-axis hairline grid backgrounds with pixel cells.
4. I check large inline SVGs for primitive-heavy scenes with three or more fills while excluding bar-chart series, and check clip paths for organic polygons and multi-curve non-rounded paths.
5. I check raster backgrounds under near-opaque washes without non-normal blend waivers, and check rasters below 0.15 opacity outside SVG or active state layers.

### Activity 4: Enforce surface applicability and unknown reasons

1. I return `unknown` with a clear reason when contrast or surface checks cannot resolve an opaque or gradient backdrop, or when server reads lack layout shadows or rows.
2. I return `not-applicable` with a clear reason when a rule targets a CSS-only or document-only mechanism on an SVG or native surface.
3. I replay saved snapshots with original settings and confirm identical findings, advisories, and measured values.

## Features

- [Palette, text color, and contrast](features/01-palette-text-color-and-contrast.md)
- [Borders, glows, and shadows](features/02-borders-glows-and-shadows.md)
- [Backgrounds, masks, and raster layers](features/03-backgrounds-masks-and-raster-layers.md)

## Checks

| Order | Check | Trigger | Purpose |
| --- | --- | --- | --- |
| 01 | Research approval | during-writing | Confirm owner approval for every research note before planning. |
| 02 | Documentation and style check | during-writing | Verify links, domain language, and Simplified Technical English (STE). |
| 03 | Scenario parity | after-feature | Verify every scenario maps to one named host test on each platform. |
| 04 | Specification lock | after-feature | Freeze confirmed features, plans, and executable specifications together. |
| 05 | Paint and contrast validation | after-story | Prove all 17 paint, layer, and contrast rules across supported surfaces and replay. |
