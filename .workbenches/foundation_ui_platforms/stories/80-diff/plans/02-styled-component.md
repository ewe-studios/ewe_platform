# Diff — styled component plan

The [owner decision](../../../progress.md#kit-review-and-desktop-implementation-on-20-december-2026) covers this audited component.

[Feature](../features/02-styled-component.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## test plan

1. Start each [gallery case](../features/03-story.md#scenarios) with fresh data.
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

## Desktop comparison for issue 2573

The [audit](../../../checks/explorer-coverage/kit-audit.md) identifies a single sentence in place of the retry patch.
Use the [original view](../../../design/explorer-review/reference/light/24-diff.jpg) and the [section measurements](../checks/04-acceptance/visuals.md).

1. Keep the existing EditorDiff examples separate from the Diff story. Reuse public source and selection behavior.
2. Start with the supplied retry changes in Unified. Retain source positions when the user switches to Split.
3. Verify the review beside the correct line. Check navigation to lines 12 and 21 and back.
4. Compare all eleven fixtures. Include unchanged, added, deleted, renamed and mode changes.
5. Preserve spaces and Unicode on copy. Exclude numbers and review text from copied source.
6. Check search, folds, wrapping, warning details, conflict choices and undo through visible controls.
7. Keep named targets stable across server updates. Use fresh data in each example.
8. Trace each of the 84 gallery cases and eight other scenarios to a check in both desktop modes.
9. Keep setup and measurements in the driver. Use only named Given, When and Then calls in scenarios.
10. Compare the [required results](../checks/04-acceptance/check.md) with each observation. Record any missing proof.
