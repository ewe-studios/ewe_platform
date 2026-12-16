# Diff — gallery acceptance plan

The previous plan records approval on 15 December 2026. This correction awaits review. Product work remains paused.

[Feature](../features/03-story.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## test plan

1. Start each [gallery case](../checks/04-acceptance/gallery.feature) with fresh data.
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
