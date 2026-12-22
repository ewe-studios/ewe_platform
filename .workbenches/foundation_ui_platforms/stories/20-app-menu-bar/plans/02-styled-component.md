# Plan for Styled App Menu Bar

The owner approves this plan on 15 December 2026.

## Implementation

- Set up the fixture so the application shows an open Edit menu.
- Use the public control interface to perform the action in the [scenario](../features/02-styled-component.md).
- Expose the result for inspection so the check can confirm that Edit shows the active treatment and File shows the idle treatment.

## Test

- Start with a fresh fixture and confirm the starting state.
- Inspect the themed view in light and dark themes at wide and narrow widths.
- Verify that Edit shows the active treatment and File shows the idle treatment.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).

[Kit visual references](../research/01-source.md#reference-images)

## Shared menu comparison

Use the [feature](../features/02-styled-component.md) and [Kit source](../research/01-source.md).
Kit has no capture for this menu. Use the application source for the open state.
Compare the active Edit heading with idle File. Record the visible focus and fill for both headings.
Repeat at wide and narrow widths in both light and dark themes.
Keep setup, input and measurements in the driver. Use explicit Given, When and Then steps.
