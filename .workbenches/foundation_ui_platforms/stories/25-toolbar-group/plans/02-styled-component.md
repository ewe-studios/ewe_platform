# Plan for Styled Toolbar Group

The owner approves this plan on 15 December 2026.

## Implementation

- Set up the fixture so the toolbar shows Document beside History.
- Use the public control interface to perform the action in the [scenario](../features/02-styled-component.md).
- Expose the result for inspection so the check can confirm that Document contains New and Save and a visible gap precedes History.

## Test

- Start with a fresh fixture and confirm the starting state.
- Inspect the themed view in light and dark themes at wide and narrow widths.
- Verify that Document contains New and Save and a visible gap precedes History.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).

[Kit visual references](../research/01-source.md#reference-images)

## Check Toolbar Group in its host

Use the [feature](../features/02-styled-component.md) and [Toolbar source](../research/01-source.md).
The [Kit view](../../../design/explorer-review/reference/light/81-toolbar.jpg) shows the initial groups.
Read the named groups and the bounds of their children. Check that New and Save belong to Document.
Measure the visible gap before History. Compare the wide and narrow views in both themes.
Use Given, When and Then steps. Keep setup, input and measurement in the driver.
