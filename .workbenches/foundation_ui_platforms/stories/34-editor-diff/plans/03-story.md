# Plan for EditorDiff · Gallery story

The owner approves this plan on 15 December 2026. See the [feature](../features/03-story.md) and [source record](../research/01-source.md).

## Test plan

1. Set up the example so that the Editor Diff panes show the same start position with mirrored gutters.
2. I scroll Original.
3. Verify that Modified follows and the original and modified contents are intact.

Open the matching example in the gallery. Run the case in Local and signed Server modes where supported.

## Implementation plan

1. Identify the public behavior or example in the linked Kit source.
2. Connect the gallery story to the outcome in the feature.
3. Run the case and record the observed result.

## Restore the Kit comparison

Use the [Kit Editor Diff image](../../../design/explorer-review/reference/light/27-editor-diff.jpg) and the linked Kit story.
Show the original and modified `editor_preview.rs` source in aligned panes.
Use the Kit replacements for progress, the schedule message and each spacing call.
Mark only the changed rows. Align the number columns at the center by default.
Check both scroll directions, both gutter positions, icons and the source text after each action.
Compare the desktop detail with the reference image at its original size.

[Detailed acceptance examples](../checks/04-acceptance/check.md) apply to this correction.
