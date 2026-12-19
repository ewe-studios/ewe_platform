# Plan for EditorDiff · Gallery story

The owner requests implementation and validation on 19 December 2026. See the [feature](../features/03-story.md) and [source record](../research/01-source.md).

## Test plan

1. Set up the example so that the Editor Diff panes show the same start position with mirrored gutters.
2. I scroll Original.
3. Verify that Modified follows and the original and modified contents are intact.

Open the matching example in the gallery. Run the case in Local and signed Server modes where supported.

## Proposed verification steps

Use the [Kit image](../../../design/explorer-review/reference/light/27-editor-diff.jpg), [measurements](../checks/04-acceptance/visuals.md) and [gallery scenarios](../features/03-story.md#scenarios).

1. Compare both complete documents with the gallery cases in each mode and width.
2. Check Options, both layouts and both icon orders. Copy the selected progress text from each pane.
3. Scroll each pane vertically and horizontally. Compare the rows during drag and at line 64.

Record each difference separately. Use the locked examples to verify the implementation.

## Implementation plan

1. Load the two reference documents and start with Facing center checked.
2. Align Options right. Put the two layout choices above the separator and the icon toggle below it.
3. Connect the selected layout to the Original gutter and track. Apply the icon toggle to both panes.

## Verify the running Explorer

![Kit example](../../../design/explorer-review/reference/light/27-editor-diff.jpg)

Check both sources and all four change rows. Switch gutters and scroll both ways. Reject edits in both panes.
Compare the named controls and source text in Local and signed Server modes.
Check the visible layout against the Kit image. Record any difference in [issue 2574](https://github.com/ewe-studios/ewe_platform/issues/2574).
