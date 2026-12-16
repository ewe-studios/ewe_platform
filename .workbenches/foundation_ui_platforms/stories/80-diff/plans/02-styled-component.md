# Diff — styled component plan

The previous plan records approval on 15 December 2026. This correction awaits review. Product work remains paused.

[Feature](../features/02-styled-component.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## test plan

1. Start each [gallery case](../checks/04-acceptance/gallery.feature) with fresh data.
2. I choose Split. Check that the two delay expressions align and the review stays below the modified line.
3. I choose Unified. Check that no change marks appear beside the source.
4. Compare the [Kit opening view](../../../design/explorer-review/reference/light/24-diff.jpg) separately from interactive results.

## implementation plan

Use one scroll view with pinned headings. Reset horizontal scrolling on mode changes. Compare the light reference at 1141 by 1399 pixels.

Align the search field and Options on the right. Stack removals above additions in Unified. Pair both sides in Split.
Place TriangleAlert beside modified line 21. Put the review before line 22. Check the arrows, disclosures and fold controls.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.

[Kit visual references](../research/01-source.md#reference-images)
