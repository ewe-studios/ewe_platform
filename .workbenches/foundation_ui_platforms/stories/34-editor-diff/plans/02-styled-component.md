# Plan for EditorDiff · Themed component

The owner requests implementation and validation on 19 December 2026. See the [feature](../features/02-styled-component.md) and [source record](../research/01-source.md).

## Test plan

1. Set up the example so that the original and modified panes display a change.
2. I change the gutter layout.
3. Verify that only the Original number column moves and the source lines stay aligned.

Inspect the themed rendering against the source record. Repeat at both review widths in light and dark themes.

## Proposed verification steps

Use the [Kit image](../../../design/explorer-review/reference/light/27-editor-diff.jpg), [measurements](../checks/04-acceptance/visuals.md) and [gallery scenarios](../features/03-story.md#scenarios).

1. Split the frame equally around a one-pixel rule. Keep the two captions fixed.
2. Check all four gutter arrangements against the visual table. Keep fold controls nearest the source.
3. Verify the danger minus and success plus at lines 10, 38, 44 and 51 only.

Record each difference separately. Use the locked examples to verify the implementation.

## Implementation plan

1. Keep a fixed heading above each equal pane. Use one central divider.
2. Place the fold column nearest the source. Order numbers and marks from the text outward.
3. Apply the danger and success backgrounds only to the four changed rows.

## Verify the running Explorer

![Kit example](../../../design/explorer-review/reference/light/27-editor-diff.jpg)

Check both sources and all four change rows. Switch gutters and scroll both ways. Reject edits in both panes.
Compare the named controls and source text in Local and signed Server modes.
Check the visible layout against the Kit image. Record any difference in [issue 2574](https://github.com/ewe-studios/ewe_platform/issues/2574).
