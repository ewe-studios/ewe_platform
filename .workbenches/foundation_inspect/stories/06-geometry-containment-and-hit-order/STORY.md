---
status: completed
completed: 2026-12-24
---

# Inspect geometry, containment, and hit order

## Context

- **Card-like containment** describes a bounded box with rounded corners or a shadow that also draws edges or a distinct surface fill.
- **Label composition** describes a small eyebrow chip, icon tile, kicker, or numeric index placed directly before a heading.
- **Declared spacing** records authored padding, margin, and gap tokens before layout runs.
- **Viewport gutter** measures the horizontal distance between rendered body text and the left or right viewport edge.
- **First-viewport column overflow** compares sibling column heights across the opening fold.
- **Hit order** records which element answers at a screen point from front to back.
- **Occlusion** happens when an opaque box, card, or overlapping text run hides another text run.
- **Overflow clipping** happens when a box with hidden or clipped overflow cuts off a positioned popover or spilling text.
- **Document Object Model (DOM)** represents the element tree inside a document or browser page.
- **Scalable Vector Graphics (SVG)** describes vector graphics markup.
- **HyperText Markup Language (HTML)** describes web document markup.
- **Cascading Style Sheets (CSS)** defines declared and computed visual styles.
- **Simplified Technical English (STE)** keeps specifications short, active, and clear.
- **Pixels (px)** measure rendered and declared screen distances.

## Rust runtime

The confirmed asynchronous Rust runtime is `Valtron`, confirmed by the owner on 23 December 2026.
Asynchronous Rust tests use `#[valtron::test]`.

## Goal

[Inspect the running interface](../../GOAL.md).

## Outcome

As an application author, I detect repeated card, icon-tile, eyebrow, kicker, and section-label composition defects across live pages and static HTML.
I verify authored spacing variety, cramped text padding, viewport-edge prose gutters, and balanced opening-viewport columns.
I catch flush scroller cards, occluded text, harmful text overflow, and clipped popover layers, while reporting missing layout or surface bounds explicitly as `unknown` or `not-applicable`.

## Example

I inspect a product landing page in a live browser and in static HTML.
The first feature grid nests an inner bordered card inside an outer card, places an 80 px icon tile above each heading, and puts a tracked uppercase eyebrow chip above a 64 px primary heading.
The evaluator flags `nested-cards`, `icon-tile-stack`, `hero-eyebrow-chip`, `kicker-above-heading`, and `numbered-section-labels` with exact measurements, and lowers `nested-cards` to advisory when the inner card sits inside a drawn product mockup.

Next, I inspect spacing and viewport fit across desktop and 480 px phone viewports.
The static stylesheet repeats 16 px across ten spacing samples, a button label sits 3 px from its border, a paragraph touches the 480 px screen edge at 6 px, and a hero sidebar stretches to 1.8 viewport heights beside a short main column.
The evaluator flags `monotonous-spacing`, `cramped-padding`, `body-text-viewport-edge`, and `first-viewport-column-overflow`, while returning `not-applicable` for browser-only layout checks on static files.

Finally, I inspect a horizontal card track, a hero overlay, a narrow stat cell, and a clipped toolbar menu.
The track leaves zero gap on the right clip edge, a sticky banner covers 40 percent of a heading, a 92 px cell clips spilling digits, and an overflow-hidden toolbar traps an escaped menu.
The evaluator reports `edge-flush-cards`, `text-occlusion`, `text-overflow`, and `clipped-overflow-container` with exact gaps, hit ratios, and clip axes, then clears each finding after I fix the layout and preserves the original snapshot for replay.

## Activities and narratives

### Activity 1: Evaluate card, label, and composition patterns

1. I inspect nested containers for card-like ancestors outside page frames, and downgrade findings inside drawn product mockups to advisory.
2. I check headings and card titles for square rounded icon tiles placed directly above them within 32 to 128 px.
3. I check display-size primary headings for small tracked-caps, accent-bold, or dash-prefixed eyebrow chips.
4. I check level-one through level-four headings for uppercase or small-caps kickers, handing qualified hero chips to `hero-eyebrow-chip`.
5. I check level-two through level-four headings for repeated tiny numeric section labels with at least two distinct indexes.

### Activity 2: Verify spacing, padding, and viewport fit

1. I inspect declared padding, margin, gap, and utility spacing samples for monotonous repetition above 60 percent, excluding zero resets.
2. I measure glyph insets inside text containers and check wrapper children against visible borders, outlines, and backgrounds for cramped padding.
3. I check prose line spans against the 16 px desktop gutter and the 12 px gutter at 480 px or narrower viewports.
4. I inspect multi-column opening sections for a column exceeding 1.4 viewport heights beside an aligned sibling inside one viewport.

### Activity 3: Detect overflow, clipping, and hit occlusion

1. I inspect horizontal scrollers at rest for card rows touching one clip edge while keeping a gutter on the opposite side.
2. I sample hit-test grids across painted text runs, check large headline overhangs on opaque cards, and check inline fill leaks.
3. I measure horizontal text spill past content and border boxes when clipping, adjacent boxes, or viewport edges cause harm.
4. I inspect clipping containers for trapped positioned popovers, menus, dialogs, listboxes, and tooltips extending past clipped axes.

### Activity 4: Enforce surface applicability and replay determinism

1. I return `not-applicable` with a clear reason when a rule requires browser layout on a static file or web-only structure on a native source.
2. I return `unknown` with a clear reason when a server read or partial capture lacks required geometry, hit stacks, or style bounds.
3. I replay saved snapshots with original rule settings and verify identical findings, severities, and measurement values.

## Features

- [Card, label, and composition patterns](features/01-card-label-and-composition-patterns.md)
- [Spacing, padding, and viewport fit](features/02-spacing-padding-and-viewport-fit.md)
- [Overflow, clipping, and hit occlusion](features/03-overflow-clipping-and-hit-occlusion.md)

## Checks

| Order | Check | Trigger | Purpose |
| --- | --- | --- | --- |
| 01 | Research approval | during-writing | Confirm owner approval for every research note before planning. |
| 02 | Documentation and style check | during-writing | Verify links, domain language, and Simplified Technical English (STE). |
| 03 | Scenario parity | after-feature | Verify every scenario maps to one named host test on each platform. |
| 04 | Specification lock | after-feature | Freeze confirmed features, plans, and executable specifications together. |
| 05 | Geometry rule validation | after-story | Prove all 13 geometry, containment, and hit-order rules across supported surfaces and replay. |
