# Plan for Styled Popup Menu

The owner approves this plan on 15 December 2026.

## Implementation

- Set up the fixture so Rename has the keyboard focus in the popup.
- Use the public control interface to perform the action in the [scenario](../features/02-styled-component.md).
- Expose the result for inspection so the check can confirm that the row has a visible highlight and its text stays readable.

## Test

- Start with a fresh fixture and confirm the starting state.
- Inspect the themed view in light and dark themes at wide and narrow widths.
- Verify that the row has a visible highlight and its text stays readable.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).

[Kit visual references](../research/01-source.md#reference-images)

## Shared menu comparison

Use the [feature](../features/02-styled-component.md) and [Kit source](../research/01-source.md).
The [Menu image](../../../design/explorer-review/reference/light/43-menu.jpg) shows the triggers. Use the source for open states.
Move keyboard focus to Rename. Compare its fill with an idle row. Read the foreground and background at the visible row.
Repeat at wide and narrow widths in both light and dark themes.
Keep setup, input and measurements in the driver. Use explicit Given, When and Then steps.
