# Plan for EditorDiff · Gallery story

The earlier plan records approval on 15 December 2026. These corrections await review. See the [feature](../features/03-story.md) and [source record](../research/01-source.md).

## Test plan

1. Set up the example so that the Editor Diff panes show the same start position with mirrored gutters.
2. I scroll Original.
3. Verify that Modified follows and the original and modified contents are intact.

Open the matching example in the gallery. Run the case in Local and signed Server modes where supported.

## Proposed verification steps

Use the [Kit image](../../../design/explorer-review/reference/light/27-editor-diff.jpg), [measurements](../checks/04-acceptance/visuals.md) and [gallery scenarios](../checks/04-acceptance/gallery.feature).

1. Compare both complete documents with the gallery cases in each mode and width.
2. Check Options, both layouts and both icon orders. Copy the selected progress text from each pane.
3. Scroll each pane vertically and horizontally. Compare the rows during drag and at line 64.

Record each difference separately. Product implementation remains on hold.

## Implementation plan

1. Load the two reference documents and start with Facing center checked.
2. Align Options right. Put the two layout choices above the separator and the icon toggle below it.
3. Connect the selected layout to the Original gutter and track. Apply the icon toggle to both panes.
