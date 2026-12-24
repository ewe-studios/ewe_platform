# Plan for Styled Context Menu

The owner approves this plan on 15 December 2026.

## Implementation

- Set up the fixture so a context menu opens near the bottom-right edge.
- Use the public control interface to perform the action in the [scenario](../features/02-styled-component.md).
- Expose the result for inspection so the check can confirm that the menu stays inside the viewport and identifies the target through its position.

## Test

- Start with a fresh fixture and confirm the starting state.
- Inspect the themed view in light and dark themes at wide and narrow widths.
- Verify that the menu stays inside the viewport and identifies the target through its position.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).

[Kit visual references](../research/01-source.md#reference-images)

## Shared menu comparison

Use the [feature](../features/02-styled-component.md) and [Kit source](../research/01-source.md).
The [Menu image](../../../design/explorer-review/reference/light/43-menu.jpg) shows the triggers. Use the source for open states.
Open the second menu near the lower right corner. Compare its bounds with the viewport and the pointer position.
Check each line of the first region and the space between them. Each hit must reach the same menu.
Repeat at wide and narrow widths in both light and dark themes.
Keep setup, input and measurements in the driver. Use explicit Given, When and Then steps.
