# Plan for EditorDiff · Base behavior

The owner requests implementation and validation on 19 December 2026. See the [feature](../features/01-base.md) and [source record](../research/01-source.md).

## Test plan

1. Set up the example so that the original and modified editors have vertical offset zero.
2. I set Original to a vertical offset of 200 pixels.
3. Verify that Modified also has a vertical offset of 200 pixels.

Drive the component through a headless test. Use an injected effect recorder for actions that leave the component.

## Proposed verification steps

Use the [Kit image](../../../design/explorer-review/reference/light/27-editor-diff.jpg), [measurements](../checks/04-acceptance/visuals.md) and [gallery scenarios](../features/03-story.md#scenarios).

1. Keep two independent source values and horizontal offsets.
2. Move either pane vertically. Compare both offsets before releasing the scroll thumb.
3. Select line 10 in each pane. Try typing, cutting, deleting and pasting. Compare both complete documents.

Record each difference separately. Use the locked examples to verify the implementation.

## Implementation plan

1. Keep separate read-only Rust documents and horizontal positions.
2. Copy the changed vertical offset to the other pane before drawing. Preserve its horizontal offset.
3. Keep selections and folds local to each pane.

## Verify the running Explorer

![Kit example](../../../design/explorer-review/reference/light/27-editor-diff.jpg)

Check both sources and all four change rows. Switch gutters and scroll both ways. Reject edits in both panes.
Compare the named controls and source text in Local and signed Server modes.
Check the visible layout against the Kit image. Record any difference in [issue 2574](https://github.com/ewe-studios/ewe_platform/issues/2574).
