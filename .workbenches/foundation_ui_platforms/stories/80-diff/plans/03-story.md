# Diff — gallery acceptance plan

The [owner decision](../../../progress.md#kit-review-and-desktop-implementation-on-20-december-2026) covers this audited component.

[Feature](../features/03-story.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## test plan

1. Start each [gallery case](../features/03-story.md#scenarios) with fresh data.
2. I copy the selection. Check that the two lines match the story exactly without the gutter or review.
3. I choose Source file. Check that the review disappears and both arrows are disabled.
4. Compare the [Kit opening view](../../../design/explorer-review/reference/light/24-diff.jpg) separately from interactive results.

## implementation plan

Kit registers DiffStory. Run all 84 gallery scenarios in Local and signed Server modes. Reset the example before each scenario.

Connect the example menu, context, inline changes, separators, indicators and three switches.
Compare all eleven fixtures with the Kit story. Verify the warning, review, selection, copy, search and conflict actions.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.

[Kit visual references](../research/01-source.md#reference-images)

## Restore the Kit example

Use the [Kit Diff image](../../../design/explorer-review/reference/light/24-diff.jpg) and the linked Kit story.
Start with the pull request example in `src/retry.rs`.
Show the change from three attempts to five and the separate delay calculation change.
Show each source line with its old and new line numbers.
Use the Kit colors for added, removed and changed text.
Keep the review comment below modified line 21.
Check both directions of navigation, Unified, Split, search, options and the unchanged file.
Keep the selected change when the mode changes. Copy source text without the gutter.
Check the desktop detail against the image. Keep the compact preview separate.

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
