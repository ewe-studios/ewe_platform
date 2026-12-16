# Diff — gallery acceptance plan

The owner approves this plan on 15 December 2026.

[Feature](../features/03-story.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## test plan

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. I selected lines after jumping to the second change.
3. I copy the selection. Verify that the copied text matches those source lines without gutter numbers.
4. Prepare the second case. The first file has changes.
5. I load an unchanged file. Verify that Previous change and Next change are both disabled.

Run the same example in Local and signed Server modes. Compare the complete visible result and action count.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## implementation plan

1. Compose the Diff example with named targets. Use the same actions on each supported host.
2. Preserve this rule. The current range belongs to the displayed file.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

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
Keep the review comment beside the changed delay.
Check both directions of navigation, Unified, Split, search, options and the unchanged file.
Keep the selected change when the mode changes. Copy source text without the gutter.
Check the desktop detail against the image. Keep the compact preview separate.
