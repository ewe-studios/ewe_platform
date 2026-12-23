# Plan for Popup Menu gallery example

The owner approves this plan on 15 December 2026.

## Implementation

- Set up the fixture so the Menu panel shows the popup with Rename and Close.
- Use the public control interface to perform the action in the [scenario](../features/03-story.md).
- Expose the result for inspection so the check can confirm that the popup closes and the selected action is Rename.

## Test

- Start with a fresh fixture and confirm the starting state.
- Exercise the example in Local and signed Server modes where supported.
- Verify that the popup closes and the selected action is Rename.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).

## Shared menu comparison

Use the [feature](../features/03-story.md) and [Kit source](../research/01-source.md).
The [Menu image](../../../design/explorer-review/reference/light/43-menu.jpg) shows the triggers. Use the source for open states.
Choose Rename once. Verify dismissal and the selected action.
Move down from Item 4 to Item 0. Check that the caption still reads “Total 100 items”.
Check reverse movement, disabled rows, labels and separators. Check submenu movement on both sides of the parent.
Record separate local and signed server results.
Keep setup, input and measurements in the driver. Use explicit Given, When and Then steps.
